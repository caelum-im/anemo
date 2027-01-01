// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! People whom a policy list the user follows bans, in the rooms the user
//! looks after. If the user wants that, the UI is told of them, and bans them
//! once the user says so. Nothing here bans anyone by itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use caelum_core::rt::time::Instant;
use caelum_core::rt::{BoxedFuture, JoinHandle};
use caelum_core::{AccountEvent, ConversationId, EventSink, ListedPeople, ListedPerson};
use futures_util::StreamExt as _;
use futures_util::stream::FuturesUnordered;
use matrix_sdk::ruma::events::GlobalAccountDataEvent;
use matrix_sdk::ruma::{OwnedRoomId, OwnedUserId, RoomId, UserId};
use matrix_sdk::sync::{JoinedRoomUpdate, RoomUpdates, State};
use matrix_sdk::{Client, Room, RoomMemberships, RoomState};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::watch;

use crate::error::SdkResult as _;
use crate::policies::{self, Followed, PolicyListsEventContent};
use crate::sieve::is_chat;
use crate::strangers::Allowed;

/// How long changes gather before the rooms they are in are looked through.
const SOON: Duration = Duration::from_secs(1);

/// How long to wait before a room is looked through for which the server has
/// to be asked: one that is busy, or whose members did not load.
const LATER: Duration = Duration::from_secs(5 * 60);

/// How long the app runs before it looks through all rooms: not each time a
/// push wakes it for a moment.
const START: Duration = Duration::from_secs(10);

/// Those found in a room, and what they call themselves.
type Found = BTreeMap<OwnedUserId, Option<String>>;

struct Watch {
    client: Client,
    own: OwnedUserId,
    /// The user wants to be told.
    on: bool,
    /// Those the user decided to leave alone.
    spared: BTreeSet<String>,
    lists: Arc<Followed>,
    /// Whom the lists ban, by the room they are in.
    found: BTreeMap<OwnedRoomId, Found>,
    /// The rooms to look through, and when.
    due: BTreeMap<OwnedRoomId, Instant>,
    /// The room that is looked through now, if any: one at a time, as the
    /// server may have to be asked who is there.
    looking: FuturesUnordered<BoxedFuture<(OwnedRoomId, Result<Found>)>>,
    /// Those of all rooms that were not looked through yet.
    unseen: BTreeSet<OwnedRoomId>,
}

impl Watch {
    fn choose(&mut self, content: PolicyListsEventContent) {
        let was = std::mem::replace(&mut self.on, content.tell);
        self.spared = content.spared;
        if was != self.on {
            self.start_over(Duration::ZERO);
        }
    }

    /// Looks through all rooms again, in a while. Whom it found before stays
    /// until then, as far as the lists still ban them.
    fn start_over(&mut self, wait: Duration) {
        self.looking.clear();
        self.due.clear();
        if self.on && !self.lists.is_empty() {
            let at = Instant::now() + wait;
            let rooms = self.client.joined_rooms().into_iter();
            self.due = rooms.map(|room| (room.room_id().to_owned(), at)).collect();
        }
        self.unseen = self.due.keys().cloned().collect();
        self.found.retain(|id, _| self.unseen.contains(id));
    }

    /// Notes the rooms in which a sync changed who is there or who may ban
    /// them.
    fn synced(&mut self, updates: &RoomUpdates) {
        if !self.on || self.lists.is_empty() {
            return;
        }
        for id in updates.left.keys() {
            self.due.remove(id);
            self.unseen.remove(id);
            self.found.remove(id);
        }
        let now = Instant::now();
        for (id, update) in &updates.joined {
            let at = match (changes_members(update), update.timeline.limited) {
                (true, _) => now + SOON,
                // What it left out may be a member, and only the server
                // knows. A busy room is not asked for with each sync.
                (false, true) => now + LATER,
                (false, false) => continue,
            };
            let due = self.due.entry(id.clone()).or_insert(at);
            *due = at.min(*due);
        }
    }

    /// Begins to look through the room that is due longest, unless it still
    /// looks through another. Returns when the next is due, if none is now.
    fn look(&mut self) -> Option<Instant> {
        if !self.looking.is_empty() {
            return None;
        }
        let (id, at) = self.due.iter().min_by_key(|(_, at)| **at)?;
        let (id, at) = (id.clone(), *at);
        if at > Instant::now() {
            return Some(at);
        }
        self.due.remove(&id);
        let room = self.client.get_room(&id);
        let (own, lists) = (self.own.clone(), self.lists.clone());
        self.looking.push(Box::pin(async move {
            let found = match room {
                Some(room) => look_through(&room, &own, &lists).await,
                None => Ok(Found::new()),
            };
            (id, found)
        }));
        None
    }

    /// Takes in whom it found in a room.
    fn looked(&mut self, id: OwnedRoomId, found: Result<Found>) {
        self.unseen.remove(&id);
        let room = self.client.get_room(&id);
        let left = room.is_none_or(|room| room.state() != RoomState::Joined);
        match found {
            Ok(found) if found.is_empty() || left => drop(self.found.remove(&id)),
            Ok(found) => drop(self.found.insert(id, found)),
            Err(e) => {
                log::warn!("looking for people to keep out of {id}: {e:#}");
                self.due.entry(id).or_insert(Instant::now() + LATER);
            }
        }
    }

    fn describe(&self) -> Option<ListedPeople> {
        if !self.on {
            return None;
        }
        let room_name = |id: &RoomId| {
            let room = self.client.get_room(id);
            let name = room.and_then(|room| room.cached_display_name());
            name.map_or_else(|| id.to_string(), |name| name.to_string())
        };
        let mut people: BTreeMap<&UserId, ListedPerson> = BTreeMap::new();
        for (id, found) in &self.found {
            for (user, name) in found {
                if self.spared.contains(user.as_str()) {
                    continue;
                }
                let Some((list, reason)) = self.lists.verdict(user) else {
                    continue;
                };
                let person = people.entry(user).or_insert_with(|| ListedPerson {
                    user: user.to_string(),
                    name: name.clone(),
                    list: list.to_owned(),
                    reason: reason.to_owned(),
                    rooms: Vec::new(),
                });
                let room = (ConversationId(id.to_string()), room_name(id));
                person.rooms.push(room);
            }
        }
        Some(ListedPeople {
            people: people.into_values().collect(),
            looking: !self.unseen.is_empty(),
            spared: self.spared.len(),
        })
    }
}

/// Whether a sync brought a member, or who may do what.
fn changes_members(update: &JoinedRoomUpdate) -> bool {
    let tells = |kind: Option<String>| {
        matches!(
            kind.as_deref(),
            Some("m.room.member" | "m.room.power_levels" | "m.room.create")
        )
    };
    let (State::Before(state) | State::After(state)) = &update.state;
    let mut state = state.iter().map(|e| e.get_field("type").ok().flatten());
    let events = &update.timeline.events;
    let mut events = events
        .iter()
        .map(|e| e.raw().get_field("type").ok().flatten());
    state.any(tells) || events.any(tells)
}

/// Those in a room whom the lists ban and the user may ban too.
async fn look_through(room: &Room, own: &UserId, lists: &Followed) -> Result<Found> {
    // The user chose to have that chat.
    if room.state() != RoomState::Joined || is_chat(room) {
        return Ok(Found::new());
    }
    let Ok(levels) = room.power_levels().await else {
        return Ok(Found::new());
    };
    if !levels.user_can_ban(own) {
        return Ok(Found::new());
    }
    let there = RoomMemberships::ACTIVE | RoomMemberships::KNOCK;
    let members = room.members(there).await.into_anyhow()?;
    let banned = members.iter().filter(|member| {
        let user = member.user_id();
        user != own && lists.bans(user) && levels.user_can_ban_user(own, user)
    });
    Ok(banned
        .map(|member| {
            let name = member.display_name().map(str::to_owned);
            (member.user_id().to_owned(), name)
        })
        .collect())
}

/// Tells the UI whom the lists ban in the rooms the user looks after, now and
/// when it changes, until it is stopped or dropped.
pub(crate) struct Lookout(JoinHandle<()>);

impl Drop for Lookout {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Lookout {
    pub(crate) fn start(
        client: &Client,
        own: OwnedUserId,
        allowed: watch::Receiver<Allowed>,
        events: EventSink,
    ) -> Self {
        let follow = follow(client.clone(), own, allowed, events);
        Self(caelum_core::rt::spawn(follow))
    }

    pub(crate) fn stop(&self) {
        self.0.abort();
    }
}

async fn follow(
    client: Client,
    own: OwnedUserId,
    mut allowed: watch::Receiver<Allowed>,
    events: EventSink,
) {
    let chosen = client.observe_events::<GlobalAccountDataEvent<PolicyListsEventContent>, ()>();
    let mut changes = chosen.subscribe();
    let mut updates = client.subscribe_to_all_room_updates();
    let mut watch = Watch {
        client: client.clone(),
        own,
        on: false,
        spared: BTreeSet::new(),
        lists: allowed.borrow_and_update().lists().clone(),
        found: BTreeMap::new(),
        due: BTreeMap::new(),
        looking: FuturesUnordered::new(),
        unseen: BTreeSet::new(),
    };
    watch.choose(policies::chosen(&client).await);
    watch.start_over(START);
    let mut told = watch.describe();
    events.send(AccountEvent::ListedPeople(told.clone()));
    loop {
        let next = watch.look();
        let due = async {
            match next {
                Some(at) => caelum_core::rt::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            changed = allowed.changed() => {
                if changed.is_err() {
                    break;
                }
                let lists = allowed.borrow_and_update().lists().clone();
                if !Arc::ptr_eq(&lists, &watch.lists) {
                    watch.lists = lists;
                    watch.start_over(Duration::ZERO);
                }
            }
            Some((event, ())) = changes.next() => watch.choose(event.content),
            update = updates.recv() => match update {
                Ok(updates) => watch.synced(&updates),
                Err(RecvError::Lagged(_)) => watch.start_over(Duration::ZERO),
                Err(RecvError::Closed) => break,
            },
            Some((id, found)) = watch.looking.next(), if !watch.looking.is_empty() => {
                watch.looked(id, found);
            }
            () = due => {}
        }
        let now = watch.describe();
        if now != told {
            events.send(AccountEvent::ListedPeople(now.clone()));
            told = now;
        }
    }
}

/// Bans people from the rooms named with them, as the user confirmed. Each
/// that a list no longer bans is left alone.
pub(crate) async fn ban(
    client: &Client,
    lists: &Followed,
    people: Vec<ListedPerson>,
) -> Result<()> {
    let (mut failed, mut why, mut all) = (0, None, 0);
    for person in people {
        let user = UserId::parse(&person.user).context("that is no user ID")?;
        let Some((_, reason)) = lists.verdict(&user) else {
            continue;
        };
        let reason = Some(reason).filter(|reason| !reason.is_empty());
        for (id, _) in &person.rooms {
            let room = <&RoomId>::try_from(id.0.as_str()).ok();
            let Some(room) = room.and_then(|id| client.get_room(id)) else {
                continue;
            };
            all += 1;
            if let Err(e) = room.ban_user(&user, reason).await {
                log::warn!("banning someone on a list from {id}: {e}");
                failed += 1;
                why.get_or_insert((person.user.clone(), e));
            }
        }
    }
    let Some((user, e)) = why else {
        return Ok(());
    };
    let e = Err::<(), _>(e).into_anyhow().unwrap_err();
    match all {
        1 => Err(e).with_context(|| format!("banning {user}")),
        _ => bail!(
            "{failed} of {all} bans did not work. The first was that of {user}: {}",
            crate::error::plain(&e)
        ),
    }
}

/// Changes what the user chose about being told.
pub(crate) enum Choice {
    Tell(bool),
    /// Leave someone alone.
    Spare(String),
    /// Tell of those left alone again.
    ForgetSpared,
}

pub(crate) async fn choose(client: &Client, choice: Choice) -> Result<()> {
    policies::change(client, |content| match choice {
        Choice::Tell(on) => content.tell = on,
        Choice::Spare(user) => drop(content.spared.insert(user)),
        Choice::ForgetSpared => content.spared.clear(),
    })
    .await
    .context("changing whom of your lists you are told of")
}
