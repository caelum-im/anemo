// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Searching a room's messages: in the index the SDK keeps of the messages
//! this device loaded, or in the browser in one of our own (see `index` and
//! `texts`); loading the last months of every room for that; going on
//! through a room's older history; and searching all rooms at once.

use std::collections::HashSet;
use std::time::Duration;

use caelum_core::{ConversationId, Message, MessageKind, SearchReach};
use matrix_sdk::Room;
use matrix_sdk::deserialized_responses::TimelineEvent;
use matrix_sdk::event_cache::RoomEventCache;
use matrix_sdk::ruma::events::relation::RelationType;
use matrix_sdk::ruma::events::room::message::{MessageType, Relation};
use matrix_sdk::ruma::events::{
    AnySyncMessageLikeEvent, AnySyncTimelineEvent, SyncMessageLikeEvent,
};
use matrix_sdk::ruma::{EventId, OwnedEventId, UserId};

use crate::error::SdkResult as _;
use crate::sieve::Sieve;
use crate::spoiler;

/// The most results a search shows.
const LIMIT: usize = 50;

/// The most that a search of all rooms does.
const LIMIT_EVERYWHERE: usize = 100;

/// What the index is asked: the words of `query`, without the signs its
/// query language reads, which a person typing does not mean.
pub fn index_query(query: &str) -> String {
    query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// How the SDK's index is asked for messages with every word of `query`, one
/// of [`index_query`]'s, rather than with any of them.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
fn every_word(query: &str) -> String {
    let words: Vec<_> = query.split(' ').map(|word| format!("+{word}")).collect();
    words.join(" ")
}

/// Loads the last three months of every joined room into the store, and into
/// the index where there is one. Rooms go one after another, the ones active
/// last first, so other requests are not held up. Does so once a day:
/// `marker` is the file that says when it last did. Messages that arrive
/// meanwhile are indexed as they come.
pub(crate) async fn fill_index(
    client: matrix_sdk::Client,
    marker: std::path::PathBuf,
    reach: tokio::sync::watch::Sender<SearchReach>,
) {
    use matrix_sdk::event_cache::SearchBackfillStrategy;

    let now = caelum_core::now_ms();
    if filled_lately(caelum_core::fs::read(&marker).ok().as_deref(), now) {
        reach.send_replace(SearchReach::Months);
        return;
    }
    let Some(cache) = client.event_cache() else {
        return;
    };
    reach.send_replace(SearchReach::Filling);
    // After signing in, the rooms come in over several syncs.
    let mut rooms = 0;
    while rooms != client.joined_rooms().len() {
        rooms = client.joined_rooms().len();
        caelum_core::rt::time::sleep(ROOMS_SETTLE).await;
    }
    cache
        .run_search_backfill(SearchBackfillStrategy::Foreground)
        .await;
    reach.send_replace(SearchReach::Months);
    if let Err(e) = caelum_core::fs::write_atomic(&marker, now.to_string().as_bytes()) {
        log::warn!("could not note that the search index is filled: {e}");
    }
}

/// The file that says when [`fill_index`] last did, in the account's
/// directory. It goes with the stores natively. The browser keeps those
/// elsewhere, and no file in their folder.
pub(crate) fn marker(account_dir: &std::path::Path) -> std::path::PathBuf {
    if cfg!(target_family = "wasm") {
        account_dir.join("matrix-search-filled")
    } else {
        account_dir.join("matrix").join("search-filled")
    }
}

/// How long no more rooms come in before the index is filled.
const ROOMS_SETTLE: Duration = Duration::from_secs(5);

/// Whether a marker with this content says the index was filled within a
/// day before `now_ms`.
fn filled_lately(marker: Option<&[u8]>, now_ms: i64) -> bool {
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    marker
        .and_then(|bytes| std::str::from_utf8(bytes).ok()?.trim().parse::<i64>().ok())
        .is_some_and(|filled| (0..DAY_MS).contains(&(now_ms - filled)))
}

/// What searches in the browser go by. Elsewhere the SDK has it.
#[derive(Clone)]
pub(crate) struct Texts {
    /// `None` where no messages are saved.
    #[cfg(target_family = "wasm")]
    pub(crate) index: Option<crate::index::Index>,
    /// Of the room searched last.
    #[cfg(target_family = "wasm")]
    held: std::sync::Arc<tokio::sync::Mutex<Option<crate::texts::Held>>>,
}

impl Texts {
    pub(crate) fn new(client: &matrix_sdk::Client) -> Self {
        #[cfg(not(target_family = "wasm"))]
        let _ = client;
        Self {
            #[cfg(target_family = "wasm")]
            index: crate::index::Index::new(client),
            #[cfg(target_family = "wasm")]
            held: Default::default(),
        }
    }
}

/// The messages of `room` that match `query`, newest first, each with its
/// latest edit, and without what the `sieve` leaves out.
#[cfg(not(target_family = "wasm"))]
pub(crate) async fn search(
    room: &Room,
    query: &str,
    own: &UserId,
    _texts: &Texts,
    sieve: &Sieve,
    _report: impl FnMut(Vec<Message>),
) -> anyhow::Result<Vec<Message>> {
    let query = index_query(query);
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let client = room.client();
    let Some(client_cache) = client.event_cache() else {
        return Ok(Vec::new());
    };
    let (cache, _tasks) = client_cache.room(room.room_id()).await.into_anyhow()?;
    let query = every_word(&query);
    let mut messages = Vec::new();
    let mut read = 0;
    loop {
        // The newest first, an edited message by its latest edit.
        let page = room.search(&query, LIMIT, Some(read)).await?.events;
        for (at, event_id) in &page {
            let oldest = messages.last().filter(|_| messages.len() == LIMIT);
            if oldest.is_some_and(|oldest| complete(oldest, at.0.into())) {
                return Ok(messages);
            }
            // Only what this device holds: the index has nothing else.
            if let Some((message, _)) = describe(room, &cache, event_id, own).await
                // New messages move those already read to the next page.
                && messages.iter().all(|m: &Message| m.id != message.id)
                && sieve.passes(&message)
            {
                messages.push(message);
                keep_newest(&mut messages, LIMIT);
            }
        }
        if page.len() < LIMIT {
            return Ok(messages);
        }
        read += page.len();
    }
}

/// Leaves the newest `limit` messages, newest first.
fn keep_newest(messages: &mut Vec<Message>, limit: usize) {
    messages.sort_by_key(|message| std::cmp::Reverse(message.timestamp_ms));
    messages.truncate(limit);
}

/// The same in the browser. What is found is told to `report` as the search
/// goes on, which can take seconds the first time a room is searched.
#[cfg(target_family = "wasm")]
pub(crate) async fn search(
    room: &Room,
    query: &str,
    own: &UserId,
    texts: &Texts,
    sieve: &Sieve,
    report: impl FnMut(Vec<Message>),
) -> anyhow::Result<Vec<Message>> {
    newest_of(room, query, own, texts, LIMIT, sieve, report).await
}

/// The newest `limit` messages of `room` that match, without what the
/// `sieve` leaves out.
#[cfg(target_family = "wasm")]
async fn newest_of(
    room: &Room,
    query: &str,
    own: &UserId,
    texts: &Texts,
    limit: usize,
    sieve: &Sieve,
    mut report: impl FnMut(Vec<Message>),
) -> anyhow::Result<Vec<Message>> {
    /// How often it is told.
    const PAUSE: Duration = Duration::from_millis(300);
    let query = index_query(query);
    let client = room.client();
    let (Some(client_cache), Some(index)) = (client.event_cache(), &texts.index) else {
        return Ok(Vec::new());
    };
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let began = web_time::Instant::now();
    let (cache, _tasks) = client_cache.room(room.room_id()).await.into_anyhow()?;
    let mut held = texts.held.lock().await;
    let id = room.room_id().to_owned();
    if held.as_ref().is_none_or(|held| !held.is_of(&id)) {
        let store = client.event_cache_store().clone();
        *held = Some(crate::texts::Held::new(id, store, index.clone()));
    }
    let held = held.as_mut().expect("it is there now");
    held.refresh().await?;
    let mut messages = Vec::new();
    let mut seen = HashSet::new();
    let mut reading = Reading::default();
    let (mut told, mut last) = (0, web_time::Instant::now());
    let mut ix = 0;
    while ix < held.len() {
        let Some(texts) = held.texts(ix).await? else {
            // What was read is still held, and what was found is in `seen`.
            held.refresh().await?;
            ix = 0;
            continue;
        };
        ix += 1;
        for text in texts {
            // An edit may have taken the words out again.
            if holds(&text.text, &query)
                && seen.insert(text.message.clone())
                && let Some((message, now)) = describe(room, &cache, &text.message, own).await
                && holds(&now, &query)
                && sieve.passes(&message)
            {
                reading.found(text.message.clone());
                messages.push(message);
            }
            if reading.reaches(text, limit) {
                keep_newest(&mut messages, limit);
                return Ok(messages);
            }
        }
        if messages.len() > told && last.elapsed() > PAUSE {
            (told, last) = (messages.len(), web_time::Instant::now());
            let mut newest = messages.clone();
            keep_newest(&mut newest, limit);
            report(newest);
        }
    }
    log::debug!("searched {} chunks in {:?}", held.len(), began.elapsed());
    keep_newest(&mut messages, limit);
    Ok(messages)
}

/// How far a search has read a room's texts, the newest first. An edit leads
/// to its message long before that has its turn, when newer ones are still
/// to come.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[derive(Default)]
struct Reading {
    /// The messages found that have not had their turn.
    ahead: HashSet<OwnedEventId>,
    /// How many found ones had it.
    passed: usize,
}

#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
impl Reading {
    fn found(&mut self, message: OwnedEventId) {
        self.ahead.insert(message);
    }

    /// Goes past `text`, and says whether the newest `limit` messages have
    /// been found with it: all that come after are older.
    fn reaches(&mut self, text: &Text, limit: usize) -> bool {
        if !text.edit && self.ahead.remove(&text.message) {
            self.passed += 1;
        }
        self.passed >= limit
    }
}

/// What a search of all rooms found, newest first.
pub(crate) type Found = Vec<(ConversationId, Message)>;

/// Leaves out of `found` what the `sieve` of its room does by now, which may
/// have changed since the search found it.
pub(crate) fn sift(client: &matrix_sdk::Client, found: &mut Found, sieve: impl Fn(&Room) -> Sieve) {
    let mut sieves = std::collections::HashMap::new();
    found.retain(|(id, message)| {
        let sieve = sieves.entry(id.clone()).or_insert_with(|| {
            let id = matrix_sdk::ruma::RoomId::parse(&id.0).ok()?;
            Some(sieve(&client.get_room(&id)?))
        });
        // Of a room that was left meanwhile, nothing is known any more.
        sieve.as_ref().is_some_and(|sieve| sieve.passes(message))
    });
}

/// The newest messages of all joined rooms that match `query`, newest first,
/// each with its latest edit, and without what the `sieve` of their room
/// leaves out. Tells `report` all it has found so far whenever that is more.
#[cfg(not(target_family = "wasm"))]
pub(crate) async fn everywhere(
    client: &matrix_sdk::Client,
    query: &str,
    _texts: &Texts,
    sieve: impl Fn(&Room) -> Sieve,
    mut report: impl FnMut(&Found),
) -> anyhow::Result<()> {
    use futures_util::StreamExt as _;
    use std::collections::HashMap;

    let query = index_query(query);
    let own = client.user_id().map(ToOwned::to_owned);
    let (Some(client_cache), Some(own)) = (client.event_cache(), own) else {
        return Ok(());
    };
    if query.is_empty() {
        return Ok(());
    }
    let mut rooms = HashMap::new();
    let mut found = Found::new();
    let mut pages = std::pin::pin!(client.search_messages(every_word(&query)).build());
    // The index gives the newest first too, an edited message by its latest
    // edit.
    let mut done = false;
    while !done && let Some(page) = pages.next().await {
        let mut news = false;
        for (id, at, event_id) in page? {
            let oldest = found.last().filter(|_| found.len() == LIMIT_EVERYWHERE);
            done = oldest.is_some_and(|(_, oldest)| complete(oldest, at.0.into()));
            if done {
                break;
            }
            if !rooms.contains_key(&id) {
                let Some(room) = client.get_room(&id) else {
                    continue;
                };
                let cache = client_cache.room(&id).await.into_anyhow()?;
                let sieve = sieve(&room);
                rooms.insert(id.clone(), (room, cache, sieve));
            }
            let (room, (cache, _tasks), sieve) = &rooms[&id];
            // Only what this device holds: the index has nothing else.
            let Some((message, _)) = describe(room, cache, &event_id, &own).await else {
                continue;
            };
            keep(&mut found, room, sieve, vec![message]);
            news = true;
        }
        if news {
            report(&found);
        }
    }
    Ok(())
}

/// Whether nothing that is indexed at `at_ms` or before belongs with what was
/// found, which is as much as there may be, and none of it older than
/// `oldest`. A message is never indexed at a time before its own, but for the
/// part of a second, which the index leaves out.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
fn complete(oldest: &Message, at_ms: i64) -> bool {
    oldest.timestamp_ms >= at_ms + 999
}

/// The same in the browser, one room after the other, the ones active last
/// first.
#[cfg(target_family = "wasm")]
pub(crate) async fn everywhere(
    client: &matrix_sdk::Client,
    query: &str,
    texts: &Texts,
    sieve: impl Fn(&Room) -> Sieve,
    mut report: impl FnMut(&Found),
) -> anyhow::Result<()> {
    let Some(own) = client.user_id() else {
        return Ok(());
    };
    let mut rooms = client.joined_rooms();
    rooms.retain(|room| !room.is_space());
    rooms.sort_by_key(|room| std::cmp::Reverse(room.recency_stamp()));
    let mut found = Found::new();
    for room in rooms {
        // One room that cannot be read does not keep the others from it.
        let sieve = sieve(&room);
        let found_here =
            newest_of(&room, query, own, texts, LIMIT_EVERYWHERE, &sieve, |_| ()).await;
        let messages = match found_here {
            Ok(messages) => messages,
            Err(e) => {
                log::warn!("searching {}: {e:#}", room.room_id());
                continue;
            }
        };
        if !messages.is_empty() {
            keep(&mut found, &room, &sieve, messages);
            report(&found);
        }
    }
    Ok(())
}

/// Adds what was found in `room` to what was before, as far as the user gets
/// to see it: the newest first, and not more than are shown.
fn keep(found: &mut Found, room: &Room, sieve: &Sieve, mut messages: Vec<Message>) {
    sieve.keep(&mut messages);
    let id = ConversationId(room.room_id().to_string());
    add(found, messages.into_iter().map(|m| (id.clone(), m)));
}

fn add(found: &mut Found, messages: impl IntoIterator<Item = (ConversationId, Message)>) {
    for (room, message) in messages {
        // New messages move those already read to the next page.
        found.retain(|(id, known)| *id != room || known.id != message.id);
        found.push((room, message));
    }
    found.sort_by_key(|(_, message)| std::cmp::Reverse(message.timestamp_ms));
    found.truncate(LIMIT_EVERYWHERE);
}

/// The message with this id, or that the event with it edits, where the
/// device holds it, with its latest edit; and the text that a search finds it
/// by: the same, or the name of a file its sender hides.
async fn describe(
    room: &Room,
    cache: &RoomEventCache,
    event_id: &EventId,
    own: &UserId,
) -> Option<(Message, String)> {
    let find = async |id: &EventId| {
        let found = cache.find_event_with_relations(id, Some(vec![RelationType::Replacement]));
        found.await.ok().flatten()
    };
    let (mut event, mut edits) = find(event_id).await?;
    let mut message = original(event.raw())?;
    // The SDK's index has an edited message by its latest edit.
    if let Some(Relation::Replacement(edit)) = &message.content.relates_to {
        (event, edits) = find(&edit.event_id).await?;
        message = original(event.raw())?;
    }
    let original = message;
    let event_id = &original.event_id;
    // Only a message's sender can edit it.
    let edits = edits
        .iter()
        .filter(|edit| edit.sender().as_ref() == Some(&original.sender))
        .collect::<Vec<_>>();
    let latest = (edits.iter().rev()).find_map(|edit| Some((new_content(edit.raw())?, edit.raw())));
    let (msgtype, edit) = latest.unzip();
    let msgtype = msgtype.unwrap_or(original.content.msgtype);
    let hidden = spoiler::of_json(Some(event.raw()), edit);
    let (kind, body) = match &msgtype {
        MessageType::Emote(e) => (MessageKind::Emote, e.body.clone()),
        MessageType::Notice(n) => (MessageKind::Notice, n.body.clone()),
        other => (MessageKind::Text, other.body().to_owned()),
    };
    let shown = match crate::convert::message_type(&msgtype) {
        (_, caption, Some(file)) if caption.is_empty() && hidden.iter().any(Option::is_some) => {
            let more = crate::gallery::files(&msgtype).len() - 1;
            crate::convert::files_line(file, more, hidden)
        }
        _ => body.clone(),
    };
    let sender_name = match room.get_member_no_sync(&original.sender).await {
        Ok(Some(member)) => member.name().to_owned(),
        _ => original.sender.localpart().to_owned(),
    };
    // Not later than it came, as in the index: the clock of who sent it may be
    // ahead.
    let sent = event.timestamp().unwrap_or(original.origin_server_ts);
    let mut message = Message::text(
        event_id.to_string(),
        original.sender.to_string(),
        shown,
        i64::from(sent.0),
    );
    message.sender_name = sender_name;
    message.own = original.sender == own;
    message.kind = kind;
    message.formatted = crate::convert::rich(&msgtype);
    message.event_id = Some(event_id.to_string());
    message.edited = !edits.is_empty();
    Some((message, body))
}

/// How many events going on asks the server for at a time.
const PAGE: u16 = 100;

/// Going on stops once it found this many messages.
const ENOUGH: usize = 20;

/// How often keys for messages that could not be read are waited for, and
/// how long each time.
const KEY_WAITS: u32 = 4;
const KEY_WAIT: Duration = Duration::from_millis(750);

/// How going on with a search goes.
#[derive(Debug, Default)]
pub struct Progress {
    /// Matches found since the last time.
    pub messages: Vec<Message>,
    /// The time of the oldest message searched.
    pub back_to_ms: Option<i64>,
    /// The whole history has been searched.
    pub whole: bool,
}

/// Goes on with a search through the room's older history, loading it from
/// the server where the device does not hold it, until enough is found that
/// is not `known` or nothing is left. What it loads is kept for later
/// searches. Tells `report` after each page.
pub async fn further(
    room: &Room,
    query: &str,
    known: HashSet<String>,
    own: &UserId,
    mut report: impl FnMut(Progress),
) -> anyhow::Result<()> {
    let query = index_query(query);
    let client = room.client();
    let Some(client_cache) = client.event_cache() else {
        anyhow::bail!("messages are not kept here");
    };
    let (cache, _tasks) = client_cache.room(room.room_id()).await.into_anyhow()?;
    let mut looked = Looked {
        done: known
            .iter()
            .filter_map(|id| EventId::parse(id).ok())
            .collect(),
        ..Looked::default()
    };
    let mut found = 0;
    // What is in memory first, newest first, as pages come.
    let mut held = cache.events().await.into_anyhow()?;
    let mut page = newest(&mut held);
    let mut back_to_ms = None;
    let mut whole = false;
    loop {
        back_to_ms = page.iter().rev().find_map(time_of).or(back_to_ms);
        let messages = look(room, &cache, &query, own, &page, &mut looked).await;
        found += messages.len();
        report(Progress {
            messages,
            back_to_ms,
            whole,
        });
        if whole || found >= ENOUGH {
            break;
        }
        if !held.is_empty() {
            page = newest(&mut held);
            continue;
        }
        let outcome = cache
            .pagination()
            .run_backwards_once(PAGE)
            .await
            .into_anyhow()?;
        whole = outcome.reached_start;
        page = outcome.events;
    }
    // Asking for a page also asks the backup for the keys it lacks, which
    // come in a moment later.
    for _ in 0..KEY_WAITS {
        if looked.unread.is_empty() || found >= ENOUGH {
            break;
        }
        caelum_core::rt::time::sleep(KEY_WAIT).await;
        let mut page = cache.events().await.into_anyhow()?;
        page.reverse();
        let messages = look(room, &cache, &query, own, &page, &mut looked).await;
        found += messages.len();
        if !messages.is_empty() {
            report(Progress {
                messages,
                back_to_ms,
                whole,
            });
        }
    }
    Ok(())
}

/// Takes the newest page off `events`, which end with the newest, and turns
/// it around.
fn newest(events: &mut Vec<TimelineEvent>) -> Vec<TimelineEvent> {
    let mut page = events.split_off(events.len().saturating_sub(PAGE.into()));
    page.reverse();
    page
}

/// What going on with a search has been through.
#[derive(Default)]
struct Looked {
    /// The messages found or turned down.
    done: HashSet<OwnedEventId>,
    /// Messages whose edits match, which have not come yet.
    wanted: HashSet<OwnedEventId>,
    /// Events that could not be decrypted.
    unread: HashSet<OwnedEventId>,
}

/// The messages among `events` that match and were not looked at before.
async fn look(
    room: &Room,
    cache: &RoomEventCache,
    query: &str,
    own: &UserId,
    events: &[TimelineEvent],
    looked: &mut Looked,
) -> Vec<Message> {
    for event in events {
        if let Some(id) = event.event_id() {
            if event.kind.is_utd() {
                looked.unread.insert(id.to_owned());
            } else {
                looked.unread.remove(id);
            }
        }
    }
    let texts: Vec<Text> = events.iter().filter_map(Text::of).collect();
    let mut candidates = matching(&texts, query, &looked.wanted);
    candidates.retain(|id| !looked.done.contains(id));
    let mut messages = Vec::new();
    for id in candidates {
        let Some((message, text)) = describe(room, cache, &id, own).await else {
            looked.wanted.insert(id);
            continue;
        };
        looked.wanted.remove(&id);
        if holds(&text, query) {
            messages.push(message);
        }
        looked.done.insert(id);
    }
    messages
}

/// A text that a message has, or that an edit gives it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Text {
    message: OwnedEventId,
    edit: bool,
    pub(crate) text: String,
}

impl Text {
    pub(crate) fn of(event: &TimelineEvent) -> Option<Self> {
        let message = original(event.raw())?;
        Some(match message.content.relates_to {
            Some(Relation::Replacement(edit)) => Self {
                message: edit.event_id,
                edit: true,
                text: edit.new_content.msgtype.body().to_owned(),
            },
            _ => Self {
                message: message.event_id,
                edit: false,
                text: message.content.msgtype.body().to_owned(),
            },
        })
    }
}

/// The messages that `texts` say may match: those whose text does, those an
/// edit gives such a text, and `wanted` ones. In the order of `texts`, each
/// once.
fn matching<'a>(
    texts: impl IntoIterator<Item = &'a Text>,
    query: &str,
    wanted: &HashSet<OwnedEventId>,
) -> Vec<OwnedEventId> {
    let mut seen = HashSet::new();
    texts
        .into_iter()
        .filter(|text| !text.edit && wanted.contains(&text.message) || holds(&text.text, query))
        .filter(|text| seen.insert(&text.message))
        .map(|text| text.message.clone())
        .collect()
}

/// Whether `text` holds every word of `query`, one of [`index_query`]'s.
fn holds(text: &str, query: &str) -> bool {
    caelum_core::matches_query(text, query)
}

fn time_of(event: &TimelineEvent) -> Option<i64> {
    Some(i64::from(event.timestamp()?.0))
}

fn original(
    raw: &matrix_sdk::ruma::serde::Raw<AnySyncTimelineEvent>,
) -> Option<matrix_sdk::ruma::events::room::message::OriginalSyncRoomMessageEvent> {
    match raw.deserialize().ok()? {
        AnySyncTimelineEvent::MessageLike(AnySyncMessageLikeEvent::RoomMessage(
            SyncMessageLikeEvent::Original(event),
        )) => Some(event),
        _ => None,
    }
}

/// The new text of an edit.
fn new_content(raw: &matrix_sdk::ruma::serde::Raw<AnySyncTimelineEvent>) -> Option<MessageType> {
    match original(raw)?.content.relates_to? {
        Relation::Replacement(replacement) => Some(replacement.new_content.msgtype),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_is_filled_once_a_day() {
        let day = 24 * 60 * 60 * 1000;
        assert!(!filled_lately(None, day));
        assert!(!filled_lately(Some(b"nonsense"), day));
        assert!(filled_lately(Some(b"1000"), 2000));
        assert!(!filled_lately(Some(b"1000"), 1000 + day));
        // The clock was set back.
        assert!(!filled_lately(Some(b"3000"), 2000));
    }

    #[test]
    fn a_search_finds_messages_by_their_edits() {
        use matrix_sdk::ruma::serde::Raw;
        let event = |id: &str, content: serde_json::Value| {
            TimelineEvent::from_plaintext(
                Raw::new(&serde_json::json!({
                    "type": "m.room.message",
                    "event_id": id,
                    "sender": "@ann:example.org",
                    "origin_server_ts": 5,
                    "content": content,
                }))
                .unwrap()
                .cast_unchecked(),
            )
        };
        let text = |id, body| event(id, serde_json::json!({"msgtype": "m.text", "body": body}));
        let events = [
            event(
                "$edit",
                serde_json::json!({
                    "msgtype": "m.text",
                    "body": "* soup for lunch",
                    "m.new_content": {"msgtype": "m.text", "body": "soup for lunch"},
                    "m.relates_to": {"rel_type": "m.replace", "event_id": "$old"},
                }),
            ),
            text("$both", "Lunch: soup!"),
            text("$one", "only lunch"),
            text("$older", "salad"),
        ];
        let ids = |wanted: &[&str]| {
            let wanted = wanted
                .iter()
                .map(|id| EventId::parse(id).unwrap())
                .collect();
            let texts: Vec<Text> = events.iter().filter_map(Text::of).collect();
            matching(&texts, &index_query("soup, lunch"), &wanted)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&[]), ["$old", "$both"]);
        assert_eq!(ids(&["$older"]), ["$old", "$both", "$older"]);
        assert_eq!(time_of(&events[1]), Some(5));

        let id = |event: &TimelineEvent| event.event_id().unwrap().to_string();
        let mut held = vec![events[0].clone(); 30];
        held.extend(vec![events[1].clone(); 99]);
        held.push(events[2].clone());
        let page = newest(&mut held);
        assert_eq!((page.len(), id(&page[0])), (100, "$one".into()));
        assert_eq!(newest(&mut held).len(), 30);
        assert!(newest(&mut held).is_empty());
    }

    #[test]
    fn a_search_of_all_rooms_has_the_newest_first() {
        let said = |room: &str, at| {
            let id = format!("${room}{at}");
            let message = Message::text(id, "@ann:example.org", "soup", at);
            (ConversationId(room.into()), message)
        };
        let mut found = Found::new();
        add(&mut found, [said("a", 5), said("a", 3)]);
        add(&mut found, [said("b", 9), said("b", 4)]);
        let ids = |found: &Found| found.iter().map(|(_, m)| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&found), ["$b9", "$a5", "$b4", "$a3"]);
        // One that comes again is there once, as it is now.
        let mut edited = said("b", 4);
        edited.1.body = "salad".into();
        add(&mut found, [edited]);
        assert_eq!(ids(&found), ["$b9", "$a5", "$b4", "$a3"]);
        assert_eq!(found[2].1.body, "salad");
        add(&mut found, (10..108).map(|at| said("c", at)));
        assert_eq!(found.len(), LIMIT_EVERYWHERE);
        assert_eq!(found.last().unwrap().1.id, "$a5");
        // Old messages that were edited lately are found before newer ones.
        add(&mut found, [said("d", 6)]);
        assert_eq!(found.last().unwrap().1.id, "$d6");
    }

    #[test]
    fn a_search_reads_all_of_the_last_second() {
        let oldest = Message::text("$a", "@ann:example.org", "soup", 10_500);
        // What is indexed there may be from up to 10,999.
        assert!(!complete(&oldest, 10_000));
        assert!(!complete(&oldest, 11_000));
        assert!(complete(&oldest, 9_000));
    }

    #[test]
    fn a_search_reads_on_past_edits_of_older_messages() {
        let text = |id: &str, edit| Text {
            message: EventId::parse(id).unwrap(),
            edit,
            text: "soup".into(),
        };
        let mut reading = Reading::default();
        let mut reads = |id: &str, edit, found| {
            if found {
                reading.found(EventId::parse(id).unwrap());
            }
            reading.reaches(&text(id, edit), 2)
        };
        assert!(!reads("$old", true, true));
        assert!(!reads("$older", true, true));
        // Two are found, and two newer ones come.
        assert!(!reads("$new", false, true));
        assert!(!reads("$salad", false, false));
        // An edit that comes after another does not count, nor twice.
        assert!(!reads("$old", true, false));
        assert!(!reads("$new", false, false));
        assert!(reads("$newer", false, true));
    }

    #[test]
    fn the_newest_messages_are_kept() {
        let said = |at| Message::text(format!("${at}"), "@ann:example.org", "soup", at);
        let mut messages = vec![said(1), said(3), said(2)];
        keep_newest(&mut messages, 2);
        let times = messages.iter().map(|m| m.timestamp_ms);
        assert_eq!(times.collect::<Vec<_>>(), [3, 2]);
    }

    #[test]
    fn queries_lose_the_index_syntax() {
        assert_eq!(
            index_query("Lunch: \"tomorrow\" OR NOT"),
            "lunch tomorrow or not"
        );
        assert_eq!(index_query("  ++ "), "");
        assert_eq!(
            every_word(&index_query("Lunch: tomorrow")),
            "+lunch +tomorrow"
        );
        assert_eq!(index_query("café-crème"), "café crème");
    }
}
