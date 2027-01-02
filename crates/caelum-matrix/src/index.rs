// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The search index of the browser, which cannot run the one that the SDK
//! has elsewhere: the texts of the saved messages of every room.
//!
//! A search has to go through all texts of a room, and to read them from the
//! messages means decrypting and parsing every one of those. The index has
//! the texts of a whole chunk of messages in one piece, without the rest. It
//! is in the SDK's own store, encrypted like everything there, and goes with
//! that when the user signs out.
//!
//! Only chunks that no more messages are added to are in it, and only once
//! all of their messages could be decrypted: a search reads the others from
//! the messages. The texts of a chunk go as soon as one of its messages
//! changes or is deleted, and [`keep_filled`] adds them again.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use matrix_sdk::Client;
use matrix_sdk::event_cache::RoomEventCacheLinkedChunkUpdate;
use matrix_sdk::ruma::{OwnedRoomId, RoomId};
use matrix_sdk_common::linked_chunk::{ChunkIdentifier, OwnedLinkedChunkId, Update};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::sync::broadcast::{Receiver, error::RecvError, error::TryRecvError};
use tokio::sync::watch;

use crate::search::Text;
use crate::texts::Held;
use caelum_core::SearchReach;

/// Which rooms the index has. Those of a room are under this name and its
/// number, and the texts of a chunk under that and the chunk's. The names in
/// the store are not encrypted, so they do not say which room it is.
const ROOMS: &str = "im.caelum.anemo.search_index";

/// How long the messages leave the index time to catch up.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
const QUIET: Duration = Duration::from_secs(5);

/// The least time between two chunks read to fill the index.
const PAUSE: Duration = Duration::from_millis(20);

#[derive(Clone)]
pub(crate) struct Index(Arc<Inner>);

struct Inner {
    client: Client,
    changes: Mutex<Changes>,
    kept: tokio::sync::Mutex<Kept>,
}

/// What happened to the saved messages since the app started.
struct Changes {
    news: Receiver<RoomEventCacheLinkedChunkUpdate>,
    /// Counts the changes.
    now: u64,
    rooms: HashMap<OwnedRoomId, RoomChanges>,
    /// When changes last went by unseen.
    missed: Option<u64>,
    /// What has to leave the index.
    outdated: HashMap<OwnedRoomId, Outdated>,
    /// All of it has to.
    empty: bool,
}

#[derive(Default)]
struct RoomChanges {
    /// When anything changed last.
    last: u64,
    /// When all messages went.
    cleared: u64,
    /// When messages of a chunk last changed.
    chunks: HashMap<u64, u64>,
}

#[derive(Default)]
struct Outdated {
    all: bool,
    chunks: HashSet<u64>,
    /// There are more chunks than before.
    grown: bool,
}

/// What the store has, as far as it was needed.
#[derive(Default)]
struct Kept {
    rooms: Option<Rooms>,
    /// How many messages each chunk of a room had, by the room's number.
    chunks: HashMap<u32, BTreeMap<u64, usize>>,
}

#[derive(Default, Serialize, Deserialize)]
struct Rooms {
    next: u32,
    rooms: BTreeMap<OwnedRoomId, Room>,
}

#[derive(Serialize, Deserialize)]
struct Room {
    number: u32,
    /// Nothing is missing that could be there.
    filled: bool,
}

impl Index {
    /// `None` where the client saves no messages.
    pub(crate) fn new(client: &Client) -> Option<Self> {
        let news = client.event_cache()?.subscribe_to_linked_chunk_updates();
        Some(Self(Arc::new(Inner {
            client: client.clone(),
            changes: Mutex::new(Changes {
                news,
                now: 0,
                rooms: HashMap::new(),
                missed: None,
                outdated: HashMap::new(),
                empty: false,
            }),
            kept: Default::default(),
        })))
    }

    /// The number of the last change so far.
    pub(crate) fn now(&self) -> u64 {
        self.changes().now
    }

    /// Whether anything changed in `room` after the change `since`.
    pub(crate) fn room_changed(&self, room: &RoomId, since: u64) -> bool {
        let changes = self.changes();
        changes.missed.is_some_and(|at| at > since)
            || (changes.rooms.get(room)).is_some_and(|room| room.last > since)
    }

    /// Whether the messages of a chunk may be others than they were at the
    /// change `since`.
    pub(crate) fn chunk_changed(&self, room: &RoomId, chunk: ChunkIdentifier, since: u64) -> bool {
        self.changes().chunk_changed(room, chunk.index(), since)
    }

    fn changes(&self) -> MutexGuard<'_, Changes> {
        let mut changes = self.0.changes.lock().expect("nothing panics with it");
        changes.catch_up();
        changes
    }

    /// The texts of a chunk with this many messages, the newest first, if
    /// the index has them.
    pub(crate) async fn texts(
        &self,
        room: &RoomId,
        chunk: ChunkIdentifier,
        events: usize,
    ) -> Option<Vec<Text>> {
        self.drop_outdated().await;
        let mut kept = self.0.kept.lock().await;
        let number = self.rooms(&mut kept).await.rooms.get(room)?.number;
        let chunks = self.chunks(&mut kept, number).await;
        if chunks.get(&chunk.index()) != Some(&events) {
            return None;
        }
        self.read(&chunk_name(number, chunk.index())).await
    }

    /// Whether the index has the texts of a chunk with this many messages.
    async fn has(&self, room: &RoomId, chunk: ChunkIdentifier, events: usize) -> bool {
        self.drop_outdated().await;
        let mut kept = self.0.kept.lock().await;
        let Some(number) = (self.rooms(&mut kept).await.rooms.get(room)).map(|room| room.number)
        else {
            return false;
        };
        let chunks = self.chunks(&mut kept, number).await;
        chunks.get(&chunk.index()) == Some(&events)
    }

    /// Adds the texts of a chunk with this many messages, which were read
    /// after the change `since`.
    pub(crate) async fn add(
        &self,
        room: &RoomId,
        chunk: ChunkIdentifier,
        events: usize,
        texts: &[Text],
        since: u64,
    ) {
        let mut kept = self.0.kept.lock().await;
        let rooms = self.rooms(&mut kept).await;
        let number = match rooms.rooms.get(room) {
            Some(room) => room.number,
            None => {
                let number = rooms.next;
                rooms.next += 1;
                let filled = false;
                rooms.rooms.insert(room.to_owned(), Room { number, filled });
                self.write(ROOMS, rooms).await;
                number
            }
        };
        self.chunks(&mut kept, number).await;
        // One that changes from here on is dropped after this.
        if self.chunk_changed(room, chunk, since) {
            return;
        }
        // Noted first, so that nothing is in the store that is not noted.
        let chunks = kept.chunks.get_mut(&number).expect("they were just read");
        if chunks.insert(chunk.index(), events) != Some(events) {
            self.write(&room_name(number), chunks).await;
        }
        self.write(&chunk_name(number, chunk.index()), &texts).await;
    }

    /// Takes what no longer holds out of the index.
    async fn drop_outdated(&self) {
        let mut kept = self.0.kept.lock().await;
        let (outdated, empty) = {
            let mut changes = self.changes();
            let outdated = std::mem::take(&mut changes.outdated);
            (outdated, std::mem::take(&mut changes.empty))
        };
        if outdated.is_empty() && !empty {
            return;
        }
        let rooms = self.rooms(&mut kept).await;
        let mut less = Vec::new();
        let mut unfilled = false;
        for (id, room) in &mut rooms.rooms {
            let gone = match outdated.get(id) {
                _ if empty => None,
                Some(gone) if gone.all => None,
                Some(gone) => Some(gone),
                None => continue,
            };
            less.push((room.number, gone));
            if gone.is_none_or(|gone| gone.grown) {
                unfilled |= std::mem::take(&mut room.filled);
            }
        }
        for (number, gone) in less {
            let chunks = self.chunks(&mut kept, number).await;
            let gone: Vec<u64> = match gone {
                None => chunks.keys().copied().collect(),
                Some(gone) => (gone.chunks.iter().copied())
                    .filter(|chunk| chunks.contains_key(chunk))
                    .collect(),
            };
            if gone.is_empty() {
                continue;
            }
            self.remove_chunks(&mut kept, number, &gone).await;
            let rooms = self.rooms(&mut kept).await;
            let mut all = rooms.rooms.values_mut();
            if let Some(room) = all.find(|room| room.number == number) {
                unfilled |= std::mem::take(&mut room.filled);
            }
        }
        if unfilled {
            self.write(ROOMS, self.rooms(&mut kept).await).await;
        }
    }

    async fn remove_chunks(&self, kept: &mut Kept, number: u32, gone: &[u64]) {
        // The texts first, so that they do not stay behind.
        for chunk in gone {
            self.remove(&chunk_name(number, *chunk)).await;
        }
        let chunks = self.chunks(kept, number).await;
        chunks.retain(|chunk, _| !gone.contains(chunk));
        self.write(&room_name(number), chunks).await;
    }

    /// Whether nothing is missing in the index of `room` that could be there.
    async fn is_filled(&self, room: &RoomId) -> bool {
        self.drop_outdated().await;
        let mut kept = self.0.kept.lock().await;
        let rooms = &self.rooms(&mut kept).await.rooms;
        rooms.get(room).is_some_and(|room| room.filled)
    }

    /// Adds what is missing of `room`.
    async fn fill(&self, room: &RoomId) -> anyhow::Result<()> {
        let store = self.0.client.event_cache_store().clone();
        let mut held = Held::new(room.to_owned(), store, self.clone());
        let mut ix = 0;
        held.refresh().await?;
        let since = self.now();
        let started = web_time::Instant::now();
        while ix < held.len() {
            let (chunk, events, complete) = held.about(ix);
            if !complete || self.has(room, chunk, events).await {
                ix += 1;
                continue;
            }
            let began = web_time::Instant::now();
            if held.texts(ix).await?.is_none() {
                // Another came in next to it: this is done again for that.
                return Ok(());
            }
            held.let_go(ix);
            ix += 1;
            // The page has only one thread, which others need too.
            caelum_core::rt::time::sleep(began.elapsed().max(PAUSE)).await;
        }
        let there: HashSet<u64> = (0..held.len()).map(|ix| held.about(ix).0.index()).collect();
        let mut kept = self.0.kept.lock().await;
        let rooms = self.rooms(&mut kept).await;
        let number = match rooms.rooms.get(room) {
            Some(room) => room.number,
            // Nothing in it is complete.
            None => {
                rooms.next += 1;
                rooms.next - 1
            }
        };
        let chunks = self.chunks(&mut kept, number).await;
        let gone: Vec<u64> = (chunks.keys().copied())
            .filter(|chunk| !there.contains(chunk))
            .collect();
        if !gone.is_empty() && !self.room_changed(room, since) {
            self.remove_chunks(&mut kept, number, &gone).await;
        }
        // What came meanwhile may have completed another chunk.
        let filled = !self.room_changed(room, since);
        let rooms = self.rooms(&mut kept).await;
        rooms.rooms.insert(room.to_owned(), Room { number, filled });
        self.write(ROOMS, rooms).await;
        log::debug!("indexed {} chunks in {:?}", held.len(), started.elapsed());
        Ok(())
    }

    /// Forgets the rooms that the client no longer knows.
    async fn drop_forgotten(&self) {
        let mut kept = self.0.kept.lock().await;
        let rooms = self.rooms(&mut kept).await;
        let known = |room: &OwnedRoomId| self.0.client.get_room(room).is_some();
        let gone: Vec<_> = (rooms.rooms.iter())
            .filter(|(id, _)| !known(id))
            .map(|(id, room)| (id.clone(), room.number))
            .collect();
        for (id, number) in gone {
            let chunks: Vec<u64> = (self.chunks(&mut kept, number).await.keys().copied()).collect();
            self.remove_chunks(&mut kept, number, &chunks).await;
            self.remove(&room_name(number)).await;
            kept.chunks.remove(&number);
            let rooms = self.rooms(&mut kept).await;
            rooms.rooms.remove(&id);
            self.write(ROOMS, rooms).await;
        }
    }

    async fn rooms<'a>(&self, kept: &'a mut Kept) -> &'a mut Rooms {
        if kept.rooms.is_none() {
            kept.rooms = Some(self.read(ROOMS).await.unwrap_or_default());
        }
        kept.rooms.as_mut().expect("they were just read")
    }

    async fn chunks<'a>(&self, kept: &'a mut Kept, number: u32) -> &'a mut BTreeMap<u64, usize> {
        match kept.chunks.entry(number) {
            Entry::Occupied(chunks) => chunks.into_mut(),
            Entry::Vacant(none) => {
                let chunks = self.read(&room_name(number)).await;
                none.insert(chunks.unwrap_or_default())
            }
        }
    }

    async fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let store = self.0.client.state_store();
        match store.get_custom_value(name.as_bytes()).await {
            Ok(value) => serde_json::from_slice(&value?).ok(),
            Err(e) => {
                log::warn!("reading the search index: {e}");
                None
            }
        }
    }

    async fn write(&self, name: &str, value: &impl Serialize) {
        let bytes = serde_json::to_vec(value).expect("strings and numbers are JSON");
        let store = self.0.client.state_store();
        if let Err(e) = store.set_custom_value_no_read(name.as_bytes(), bytes).await {
            log::warn!("writing the search index: {e}");
        }
    }

    async fn remove(&self, name: &str) {
        let store = self.0.client.state_store();
        if let Err(e) = store.remove_custom_value(name.as_bytes()).await {
            log::warn!("removing from the search index: {e}");
        }
    }
}

fn room_name(number: u32) -> String {
    format!("{ROOMS}.{number}")
}

fn chunk_name(number: u32, chunk: u64) -> String {
    format!("{ROOMS}.{number}.{chunk}")
}

impl Changes {
    fn catch_up(&mut self) {
        loop {
            match self.news.try_recv() {
                Ok(update) => self.note(update),
                Err(TryRecvError::Lagged(_)) => {
                    self.now += 1;
                    self.missed = Some(self.now);
                    self.empty = true;
                }
                Err(TryRecvError::Empty | TryRecvError::Closed) => return,
            }
        }
    }

    fn note(&mut self, update: RoomEventCacheLinkedChunkUpdate) {
        // Threads and pinned messages have copies of the room's.
        let OwnedLinkedChunkId::Room(id) = update.linked_chunk_id else {
            return;
        };
        self.now += 1;
        let room = self.rooms.entry(id.clone()).or_default();
        let outdated = self.outdated.entry(id).or_default();
        room.last = self.now;
        for update in update.updates {
            let chunk = match update {
                Update::NewItemsChunk { new, .. } | Update::NewGapChunk { new, .. } => {
                    // The one before is complete now. Should one of this
                    // number have been there, it was dropped unseen.
                    outdated.grown = true;
                    new
                }
                Update::RemoveChunk(chunk) => chunk,
                Update::PushItems { at, .. }
                | Update::ReplaceItem { at, .. }
                | Update::RemoveItem { at }
                | Update::DetachLastItems { at } => at.chunk_identifier(),
                Update::StartReattachItems | Update::EndReattachItems => continue,
                Update::Clear => {
                    outdated.all = true;
                    room.cleared = self.now;
                    continue;
                }
            };
            room.chunks.insert(chunk.index(), self.now);
            outdated.chunks.insert(chunk.index());
        }
    }

    fn chunk_changed(&self, room: &RoomId, chunk: u64, since: u64) -> bool {
        if self.missed.is_some_and(|at| at > since) {
            return true;
        }
        self.rooms.get(room).is_some_and(|room| {
            room.cleared > since || room.chunks.get(&chunk).is_some_and(|at| *at > since)
        })
    }
}

/// Keeps the index as complete as it can be, for as long as this runs: takes
/// out at once what changed, and adds what is missing once the last months
/// are loaded and whenever nothing came in for a while.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub(crate) async fn keep_filled(index: Index, mut reach: watch::Receiver<SearchReach>) {
    let client = index.0.client.clone();
    let Some(cache) = client.event_cache() else {
        return;
    };
    let mut news = cache.subscribe_to_linked_chunk_updates();
    let grown = tokio::sync::Notify::new();
    let dropping = async {
        while !matches!(news.recv().await, Err(RecvError::Closed)) {
            index.drop_outdated().await;
            grown.notify_one();
        }
    };
    let filling = async {
        let months = reach.wait_for(|reach| *reach == SearchReach::Months).await;
        if months.is_err() {
            return;
        }
        drop(months);
        loop {
            index.drop_forgotten().await;
            for room in client.joined_rooms() {
                if index.is_filled(room.room_id()).await {
                    continue;
                }
                if let Err(e) = index.fill(room.room_id()).await {
                    log::warn!("filling the search index: {e:#}");
                }
            }
            grown.notified().await;
            caelum_core::rt::time::sleep(QUIET).await;
        }
    };
    futures_util::future::join(dropping, filling).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::tests::{Room as SavedRoom, chunk, said};
    use matrix_sdk_common::linked_chunk::Position;

    fn at(chunk: u64, index: usize) -> Position {
        Position::new(ChunkIdentifier::new(chunk), index)
    }

    /// The names of what the index of the first room has in the store.
    async fn chunks(room: &SavedRoom) -> Vec<u64> {
        let index = &room.index;
        index.drop_outdated().await;
        let noted: BTreeMap<u64, usize> = index.read(&room_name(0)).await.unwrap_or_default();
        for chunk in 0..9 {
            let texts: Option<Vec<Text>> = index.read(&chunk_name(0, chunk)).await;
            assert_eq!(texts.is_some(), noted.contains_key(&chunk), "{chunk}");
        }
        noted.into_keys().collect()
    }

    #[tokio::test]
    async fn complete_chunks_are_kept_until_they_change() {
        let mut room = SavedRoom::new().await;
        let id = room.id.clone();
        let index = room.index.clone();
        room.change(chunk(None, 0, None, &["one", "two"])).await;
        room.change(chunk(Some(0), 1, None, &["three"])).await;
        room.change(chunk(Some(1), 2, None, &["four"])).await;
        assert!(!index.is_filled(&id).await);
        index.fill(&id).await.unwrap();
        // More may come into the last one.
        assert_eq!(chunks(&room).await, [0, 1]);
        assert!(index.is_filled(&id).await);

        // What comes there does not matter, and a search reads only that.
        let items = vec![said("five")];
        room.change(vec![Update::PushItems {
            at: at(2, 1),
            items,
        }])
        .await;
        assert!(index.is_filled(&id).await);
        room.start_again();
        let all = ["five", "four", "three", "two", "one"];
        assert_eq!(room.texts().await, (all.map(str::to_owned).to_vec(), 1));

        // The texts of a changed message go at once.
        let item = said("deleted");
        room.change(vec![Update::ReplaceItem { at: at(0, 1), item }])
            .await;
        assert_eq!(chunks(&room).await, [1]);
        assert!(!index.is_filled(&id).await);
        room.start_again();
        let all = ["five", "four", "three", "deleted", "one"];
        assert_eq!(room.texts().await, (all.map(str::to_owned).to_vec(), 2));
        // The search added them again.
        assert_eq!(chunks(&room).await, [0, 1]);

        // Another chunk completes the last.
        index.fill(&id).await.unwrap();
        room.change(chunk(Some(2), 3, None, &["six"])).await;
        assert!(!index.is_filled(&id).await);
        index.fill(&id).await.unwrap();
        assert_eq!(chunks(&room).await, [0, 1, 2]);

        room.change(vec![Update::Clear]).await;
        assert!(chunks(&room).await.is_empty());
        assert!(!index.is_filled(&id).await);
    }

    #[tokio::test]
    async fn texts_read_before_a_change_are_not_added_after_it() {
        let room = SavedRoom::new().await;
        room.change(chunk(None, 0, None, &["one"])).await;
        room.change(chunk(Some(0), 1, None, &["two"])).await;
        let (first, since) = (ChunkIdentifier::new(0), room.index.now());
        let old = Text::of(&said("one")).unwrap();
        let item = said("new");
        room.change(vec![Update::ReplaceItem { at: at(0, 0), item }])
            .await;
        let index = &room.index;
        index.add(&room.id, first, 1, &[old], since).await;
        assert!(index.texts(&room.id, first, 1).await.is_none());

        let new = Text::of(&said("new")).unwrap();
        index
            .add(&room.id, first, 1, &[new], room.index.now())
            .await;
        let texts = index.texts(&room.id, first, 1).await.unwrap();
        assert_eq!(texts[0].text, "new");
        // Not with another number of messages, as after a change that
        // nobody told of.
        assert!(index.texts(&room.id, first, 2).await.is_none());
    }

    #[tokio::test]
    async fn changes_that_went_by_unseen_empty_the_index() {
        let room = SavedRoom::new().await;
        room.change(chunk(None, 0, None, &["one"])).await;
        room.change(chunk(Some(0), 1, None, &["two"])).await;
        room.index.fill(&room.id).await.unwrap();
        assert_eq!(chunks(&room).await, [0]);
        // More than are waited for, all in the last chunk.
        for n in 1..200 {
            let items = vec![said("more")];
            room.tell(vec![Update::PushItems {
                at: at(1, n),
                items,
            }]);
        }
        assert!(chunks(&room).await.is_empty());
        assert!(!room.index.is_filled(&room.id).await);
        room.index.fill(&room.id).await.unwrap();
        assert_eq!(chunks(&room).await, [0]);
        // The room is none that the client knows.
        room.index.drop_forgotten().await;
        assert!(chunks(&room).await.is_empty());
        assert!(!room.index.is_filled(&room.id).await);
    }
}
