// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The texts of a room's saved messages, to search them in the browser: the
//! index that the SDK has elsewhere needs threads and files.
//!
//! They are read a chunk at a time, as the event cache keeps the messages,
//! the newest first: from the index (see `index`), or where that lacks a
//! chunk from its messages, which means decrypting every one of them on the
//! only thread the page has. They stay in memory for as long as the same room
//! is searched. After that, only chunks that changed are read again.

use std::collections::HashMap;

use matrix_sdk::ruma::OwnedRoomId;
use matrix_sdk_base::event_cache::store::{EventCacheStoreLock, EventCacheStoreLockGuard};
use matrix_sdk_common::cross_process_lock::MappedCrossProcessLockState::{Clean, Dirty};
use matrix_sdk_common::linked_chunk::{
    ChunkContent, ChunkIdentifier, ChunkMetadata, LinkedChunkId, RawChunk,
};

use crate::error::SdkResult as _;
use crate::index::Index;
use crate::search::Text;

/// What is held of the room searched last.
pub(crate) struct Held {
    room: OwnedRoomId,
    store: EventCacheStoreLock,
    index: Index,
    /// The last change in the index's count when the chunks were listed.
    /// `None` if they have to be listed again anyway.
    listed: Option<u64>,
    /// The newest first, without those that stand for missing messages.
    chunks: Vec<Chunk>,
}

struct Chunk {
    id: ChunkIdentifier,
    /// The one with newer messages, by which the store finds this one.
    newer: Option<ChunkIdentifier>,
    events: usize,
    /// Nothing before it was read.
    read: Option<Read>,
}

struct Read {
    /// The last change in the index's count before.
    since: u64,
    /// The newest first.
    texts: Vec<Text>,
}

impl Held {
    pub(crate) fn new(room: OwnedRoomId, store: EventCacheStoreLock, index: Index) -> Self {
        Self {
            room,
            store,
            index,
            listed: None,
            chunks: Vec::new(),
        }
    }

    pub(crate) fn is_of(&self, room: &OwnedRoomId) -> bool {
        self.room == *room
    }

    /// How many chunks there are.
    pub(crate) fn len(&self) -> usize {
        self.chunks.len()
    }

    /// Which chunk is at `ix`, how many messages it has, and whether no more
    /// are added to it.
    pub(crate) fn about(&self, ix: usize) -> (ChunkIdentifier, usize, bool) {
        let chunk = &self.chunks[ix];
        (chunk.id, chunk.events, chunk.newer.is_some())
    }

    /// Forgets the texts of the chunk at `ix`.
    pub(crate) fn let_go(&mut self, ix: usize) {
        self.chunks[ix].read = None;
    }

    /// Finds out which chunks there are now, keeping what was read of those
    /// that are the same.
    pub(crate) async fn refresh(&mut self) -> anyhow::Result<()> {
        let now = self.index.now();
        let listed = self.listed.replace(now);
        if listed.is_some_and(|listed| !self.index.room_changed(&self.room, listed)) {
            return Ok(());
        }
        // Until that worked.
        self.listed = None;
        let store = self.lock().await?;
        let there = store.load_all_chunks_metadata(LinkedChunkId::Room(&self.room));
        let there = newest_first(there.await.into_anyhow()?);
        let mut before: HashMap<_, _> = std::mem::take(&mut self.chunks)
            .into_iter()
            .map(|chunk| (chunk.id, chunk))
            .collect();
        for mut chunk in there {
            let same = before.remove(&chunk.id);
            chunk.read = same
                .filter(|before| before.events == chunk.events)
                .and_then(|before| before.read)
                .filter(|read| !self.index.chunk_changed(&self.room, chunk.id, read.since));
            self.chunks.push(chunk);
        }
        self.listed = Some(now);
        Ok(())
    }

    /// The texts of the chunk at `ix`, the newest first. `None` if it is no
    /// longer where it was, as older messages came in next to it: then the
    /// chunks have to be listed again.
    pub(crate) async fn texts(&mut self, ix: usize) -> anyhow::Result<Option<&[Text]>> {
        if self.chunks[ix].read.is_none() {
            let Some(read) = self.read(&self.chunks[ix]).await? else {
                self.listed = None;
                return Ok(None);
            };
            self.chunks[ix].read = Some(read);
        }
        let read = self.chunks[ix].read.as_ref();
        Ok(read.map(|read| read.texts.as_slice()))
    }

    async fn read(&self, chunk: &Chunk) -> anyhow::Result<Option<Read>> {
        let since = self.index.now();
        let (room, index) = (&self.room, &self.index);
        if chunk.newer.is_some()
            && let Some(texts) = index.texts(room, chunk.id, chunk.events).await
        {
            return Ok(Some(Read { since, texts }));
        }
        let Some((whole, texts)) = self.read_messages(chunk).await? else {
            return Ok(None);
        };
        // What could not be decrypted may be later.
        if whole && chunk.newer.is_some() {
            index.add(room, chunk.id, chunk.events, &texts, since).await;
        }
        Ok(Some(Read { since, texts }))
    }

    /// The texts of a chunk's messages, the newest first, and whether all of
    /// them could be decrypted.
    async fn read_messages(&self, chunk: &Chunk) -> anyhow::Result<Option<(bool, Vec<Text>)>> {
        let store = self.lock().await?;
        let room = LinkedChunkId::Room(&self.room);
        let found = match chunk.newer {
            Some(newer) => store.load_previous_chunk(room, newer).await.into_anyhow()?,
            None => store.load_last_chunk(room).await.into_anyhow()?.0,
        };
        // The store finds a chunk only by the one after it.
        let Some(RawChunk {
            content: ChunkContent::Items(events),
            ..
        }) = found.filter(|found| found.identifier == chunk.id)
        else {
            return Ok(None);
        };
        let whole = events.iter().all(|event| !event.kind.is_utd());
        let texts = events.iter().rev().filter_map(Text::of).collect();
        Ok(Some((whole, texts)))
    }

    /// Held only as long as something is read, as syncing waits for it.
    async fn lock(&self) -> anyhow::Result<EventCacheStoreLockGuard> {
        let (Clean(store) | Dirty(store)) = self.store.lock().await.into_anyhow()?;
        Ok(store)
    }
}

/// The chunks with messages, in order.
fn newest_first(chunks: Vec<ChunkMetadata>) -> Vec<Chunk> {
    let mut next = chunks.iter().find(|c| c.next.is_none());
    let by_id: HashMap<_, _> = chunks.iter().map(|c| (c.identifier, c)).collect();
    let mut ordered = Vec::with_capacity(chunks.len());
    while let Some(chunk) = next.filter(|_| ordered.len() < chunks.len()) {
        ordered.push(Chunk {
            id: chunk.identifier,
            newer: chunk.next,
            events: chunk.num_items,
            read: None,
        });
        next = chunk.previous.and_then(|id| by_id.get(&id).copied());
    }
    ordered.retain(|chunk| chunk.events > 0);
    ordered
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use matrix_sdk::Client;
    use matrix_sdk::deserialized_responses::TimelineEvent;
    use matrix_sdk::event_cache::RoomEventCacheLinkedChunkUpdate;
    use matrix_sdk::ruma::serde::Raw;
    use matrix_sdk_base::event_cache::Gap;
    use matrix_sdk_common::linked_chunk::{OwnedLinkedChunkId, Position, Update};
    use serde_json::json;

    pub(crate) fn said(text: &str) -> TimelineEvent {
        let event = json!({
            "type": "m.room.message",
            "event_id": format!("${text}"),
            "sender": "@ann:example.org",
            "origin_server_ts": 5,
            "content": { "msgtype": "m.text", "body": text },
        });
        TimelineEvent::from_plaintext(Raw::new(&event).unwrap().cast_unchecked())
    }

    /// A room whose messages the test changes, and what is held of it.
    pub(crate) struct Room {
        pub(crate) id: OwnedRoomId,
        pub(crate) index: Index,
        client: Client,
        held: Held,
    }

    impl Room {
        pub(crate) async fn new() -> Self {
            let client = Client::builder().homeserver_url("http://localhost");
            let client = client.build().await.unwrap();
            let id = OwnedRoomId::try_from("!room:example.org").unwrap();
            let index = Index::new(&client).unwrap();
            let store = client.event_cache_store().clone();
            let held = Held::new(id.clone(), store, index.clone());
            assert!(held.is_of(&id));
            Self {
                id,
                index,
                client,
                held,
            }
        }

        /// Forgets what is in memory.
        pub(crate) fn start_again(&mut self) {
            let store = self.client.event_cache_store().clone();
            self.held = Held::new(self.id.clone(), store, self.index.clone());
        }

        /// Changes the messages, and says so.
        pub(crate) async fn change(&self, updates: Vec<Update<TimelineEvent, Gap>>) {
            let store = self.held.lock().await.unwrap();
            let id = LinkedChunkId::Room(&self.id);
            store
                .handle_linked_chunk_updates(id, updates.clone())
                .await
                .unwrap();
            self.tell(updates);
        }

        pub(crate) fn tell(&self, updates: Vec<Update<TimelineEvent, Gap>>) {
            let cache = self.client.event_cache().unwrap();
            let linked_chunk_id = OwnedLinkedChunkId::Room(self.id.clone());
            cache.tell_of_linked_chunk_update(RoomEventCacheLinkedChunkUpdate {
                linked_chunk_id,
                updates,
            });
        }

        /// All texts, and how many chunks had to be read from the messages
        /// for them.
        pub(crate) async fn texts(&mut self) -> (Vec<String>, usize) {
            self.held.refresh().await.unwrap();
            let mut all = Vec::new();
            let mut read = 0;
            for ix in 0..self.held.len() {
                let (id, events, _) = self.held.about(ix);
                if self.held.chunks[ix].read.is_none() {
                    let known = self.index.texts(&self.id, id, events).await;
                    read += usize::from(known.is_none());
                }
                let texts = self.held.texts(ix).await.unwrap().unwrap();
                all.extend(texts.iter().map(|t| t.text.clone()));
            }
            (all, read)
        }
    }

    pub(crate) fn chunk(
        previous: Option<u64>,
        new: u64,
        next: Option<u64>,
        texts: &[&str],
    ) -> Vec<Update<TimelineEvent, Gap>> {
        let id = ChunkIdentifier::new;
        vec![
            Update::NewItemsChunk {
                previous: previous.map(id),
                new: id(new),
                next: next.map(id),
            },
            Update::PushItems {
                at: Position::new(id(new), 0),
                items: texts.iter().map(|text| said(text)).collect(),
            },
        ]
    }

    #[tokio::test]
    async fn only_chunks_that_changed_are_read_again() {
        let mut room = Room::new().await;
        room.change(chunk(None, 0, None, &["one", "two"])).await;
        room.change(chunk(Some(0), 1, None, &["three"])).await;
        let texts = |texts: &[&str], read| (texts.iter().map(|t| t.to_string()).collect(), read);
        assert_eq!(room.texts().await, texts(&["three", "two", "one"], 2));
        assert_eq!(room.texts().await, texts(&["three", "two", "one"], 0));

        // Older messages, and a new one.
        room.change(chunk(None, 2, Some(0), &["zero"])).await;
        let at = Position::new(ChunkIdentifier::new(1), 1);
        let items = vec![said("four")];
        room.change(vec![Update::PushItems { at, items }]).await;
        let all = ["four", "three", "two", "one", "zero"];
        assert_eq!(room.texts().await, texts(&all, 2));

        // One goes from an older chunk, and another is deleted, which leaves
        // as many as there were.
        let at = Position::new(ChunkIdentifier::new(0), 0);
        room.change(vec![Update::RemoveItem { at }]).await;
        let all = ["four", "three", "two", "zero"];
        assert_eq!(room.texts().await, texts(&all, 1));
        let item = said("gone");
        room.change(vec![Update::ReplaceItem { at, item }]).await;
        let all = ["four", "three", "gone", "zero"];
        assert_eq!(room.texts().await, texts(&all, 1));

        // All go, and the chunks are counted from the start again.
        room.change(vec![Update::Clear]).await;
        room.change(chunk(None, 0, None, &["new"])).await;
        room.change(chunk(Some(0), 1, None, &["newer", "newest"]))
            .await;
        assert_eq!(room.texts().await, texts(&["newest", "newer", "new"], 2));
    }

    #[tokio::test]
    async fn a_chunk_that_moved_is_not_taken_for_another() {
        let mut room = Room::new().await;
        room.change(chunk(None, 0, None, &["one"])).await;
        room.change(chunk(Some(0), 1, None, &["three"])).await;
        room.held.refresh().await.unwrap();
        // Messages come in between before the older ones were read.
        room.change(chunk(Some(0), 2, Some(1), &["two"])).await;
        assert!(room.held.texts(0).await.unwrap().is_some());
        assert!(room.held.texts(1).await.unwrap().is_none());
        // The next listing finds all of them.
        let all = ["three", "two", "one"].map(str::to_owned).to_vec();
        assert_eq!(room.texts().await.0, all);
    }
}
