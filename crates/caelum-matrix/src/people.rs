// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What people say about themselves: their availability, and the status
//! (MSC4426) and time zone (MSC4175) in their profile. What else it says is in
//! [`crate::about`].
//!
//! A status is kept in the profile, where it stays until its owner changes
//! it, and goes with the availability too: servers do not pass on the one in
//! the profile yet, and older apps know no other.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use anyhow::{Context as _, Result, bail};
use caelum_core::{About, AccountEvent, EventSink, OwnPresence, Presence};
use matrix_sdk::ruma::presence::PresenceState;
use matrix_sdk::ruma::profile::{
    Call, CallProfileField, ProfileFieldName, ProfileFieldValue, Status, StatusProfileField,
    TimeZone, UserProfile,
};
use matrix_sdk::ruma::{OwnedRoomId, OwnedUserId, UserId};
use matrix_sdk::sliding_sync::PresenceNews;
use matrix_sdk::{Client, Room, RoomMemberships};
use tokio::sync::mpsc::UnboundedSender;
use web_time::{Duration, Instant};

use crate::Session;
use crate::error::SdkResult as _;
use crate::room_list::RoomList;
use crate::server::{News, Server};

/// The emoji of a status that has none: the profile's must have one. It does
/// not show here.
const NO_EMOJI: &str = "💬";

/// Shows for people who are in a call and have no status.
const IN_CALL: &str = "📞 In a call";

/// How long the text and the emoji of a status can be, in bytes.
const TEXT_LIMIT: usize = 256;
const EMOJI_LIMIT: usize = 32;

/// Someone may have been in a call for this long. After that, it rather is
/// that their app did not get to say it ended.
const LONGEST_CALL: Duration = Duration::from_secs(24 * 60 * 60);

/// How long what people say is gathered before it is handed on: each time,
/// the whole conversation list is sent again.
const GATHER: Duration = Duration::from_secs(1);

/// What a person says about themselves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Person {
    /// `None` where the server does not share it.
    pub availability: Option<Availability>,
    /// When a sync last said how available they are, as long as it says each
    /// change.
    synced: Option<Instant>,
    pub profile: Profile,
}

/// How available a person is, with the message their app sent along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Availability {
    pub presence: Presence,
    message: Option<String>,
}

/// What a profile has beside the name and the picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Profile {
    /// Starts with its emoji, if it has one.
    status: Option<String>,
    in_call: bool,
    /// As the IANA names it.
    pub time_zone: Option<String>,
    pub about: About,
}

/// Something learned about a person.
#[derive(Debug)]
pub(crate) enum Found {
    /// `None` if the server did not say. With when it was asked for.
    Availability(Option<Availability>, Instant),
    /// As a sync just said.
    Synced(Availability),
    /// With when it was asked for.
    Profile(Profile, Instant),
}

pub(crate) type FoundPeople = Vec<(OwnedUserId, Found)>;

impl Person {
    /// What they are up to: what they say, before what their app does.
    pub(crate) fn status(&self) -> Option<&str> {
        let call = self.profile.in_call.then_some(IN_CALL);
        let status = self.profile.status.as_deref();
        status.or(call).or(self.message())
    }

    /// What they say they are up to.
    fn said(&self) -> Option<&str> {
        self.profile.status.as_deref().or(self.message())
    }

    fn message(&self) -> Option<&str> {
        self.availability.as_ref()?.message.as_deref()
    }

    /// Takes in what was found. Says whether that was news.
    pub(crate) fn learn(&mut self, found: Found) -> bool {
        match found {
            Found::Availability(now, asked) => {
                // The sync knows better than no answer, or one from before.
                let known = |synced| now.is_none() || asked < synced;
                !self.synced.is_some_and(known)
                    && std::mem::replace(&mut self.availability, now.clone()) != now
            }
            Found::Synced(now) => {
                self.synced = Some(Instant::now());
                self.availability.replace(now.clone()) != Some(now)
            }
            Found::Profile(now, _) => std::mem::replace(&mut self.profile, now.clone()) != now,
        }
    }

    /// The server begins anew to say who is available. It may not say that
    /// they no longer are, so whoever is asked knows better.
    pub(crate) fn forget_synced(&mut self) {
        self.synced = None;
    }
}

/// The profiles that people were asked for, for where the sync does not bring
/// them.
#[derive(Clone, Default)]
pub(crate) struct Profiles(Arc<Mutex<HashMap<OwnedUserId, Profile>>>);

impl Profiles {
    fn lock(&self) -> MutexGuard<'_, HashMap<OwnedUserId, Profile>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn keep(&self, user: &UserId, profile: &Profile) {
        self.lock().insert(user.to_owned(), profile.clone());
    }

    /// Says nothing of those nobody asked.
    fn of(&self, user: &UserId) -> Profile {
        self.lock().get(user).cloned().unwrap_or_default()
    }
}

impl Profile {
    fn read(profile: &UserProfile) -> Self {
        let status = profile.get_static::<Status>().ok().flatten();
        let call = profile.get_static::<Call>().ok().flatten();
        let going_on = |call: CallProfileField| {
            call.call_joined_ts.is_none_or(|joined| {
                let joined = joined.to_system_time();
                joined.is_none_or(|t| t.elapsed().is_ok_and(|passed| passed < LONGEST_CALL))
            })
        };
        Self {
            status: status.as_ref().and_then(shown),
            in_call: call.is_some_and(going_on),
            time_zone: profile.get_static::<TimeZone>().ok().flatten(),
            about: crate::about::read(profile),
        }
    }
}

/// A status as one line: its emoji, if it is one, and its text.
fn shown(status: &StatusProfileField) -> Option<String> {
    let text: String = status.text.chars().take(TEXT_LIMIT).collect();
    let text = one_line(&text);
    let emoji = status.emoji.trim();
    let emoji = Some(emoji).filter(|e| *e != NO_EMOJI && emojis::get(e).is_some());
    let parts: Vec<&str> = emoji
        .into_iter()
        .chain((!text.is_empty()).then_some(text.as_str()))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn one_line(text: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    words
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A status as the user typed it, for their profile: an emoji at the start
/// becomes its emoji.
fn typed(status: &str) -> Result<StatusProfileField> {
    let status = one_line(status);
    let ends = status.char_indices().map(|(at, c)| at + c.len_utf8());
    let emoji = ends
        .take_while(|end| *end <= EMOJI_LIMIT)
        .filter(|end| emojis::get(&status[..*end]).is_some())
        .last()
        .unwrap_or(0);
    let (emoji, text) = status.split_at(emoji);
    if text.len() > TEXT_LIMIT {
        bail!("your status is too long");
    }
    let emoji = if emoji.is_empty() { NO_EMOJI } else { emoji };
    Ok(StatusProfileField::new(
        text.trim().to_owned(),
        emoji.to_owned(),
    ))
}

/// What the names of the states begin with that a proposal adds (MSC4532),
/// until it is accepted.
const REVISED: &str = "org.continuwuity.presence_v2.msc4532.";

/// Matrix's presence states as the UI shows them. Only the revised ones have
/// "busy"; elsewhere that is away with a status message.
fn presence(state: &PresenceState) -> Presence {
    let state = state.as_str();
    match state.strip_prefix(REVISED).unwrap_or(state) {
        "online" | "active" => Presence::Online,
        "unavailable" | "idle" => Presence::Away,
        "busy" => Presence::Busy,
        _ => Presence::Offline,
    }
}

fn presence_state(presence: Presence) -> PresenceState {
    match presence {
        Presence::Online => PresenceState::Online,
        Presence::Away | Presence::Busy => PresenceState::Unavailable,
        Presence::Offline => PresenceState::Offline,
    }
}

impl Availability {
    fn new(state: &PresenceState, message: Option<String>) -> Self {
        Self {
            presence: presence(state),
            message: message.filter(|s| !s.trim().is_empty()),
        }
    }
}

async fn fetch_availability(client: &Client, user: &UserId) -> Option<Availability> {
    match client.fetch_presence(user).await {
        Ok(response) => Some(Availability::new(&response.presence, response.status_msg)),
        Err(e) => {
            log::debug!("presence of {user}: {e}");
            None
        }
    }
}

/// Whether the user can set `field` in their profile.
pub(crate) async fn can_set(client: &Client, field: ProfileFieldName) -> Result<bool> {
    let fields = client.homeserver_capabilities();
    let fields = fields.extended_profile_fields().await.into_anyhow()?;
    Ok(fields.can_set_field(&field))
}

/// Whose profiles to ask for: none where the server has nothing more in them
/// than names and pictures.
async fn with_profiles(client: &Client, users: &[OwnedUserId], again: bool) -> Vec<OwnedUserId> {
    let fields = client.homeserver_capabilities();
    let fields = fields.extended_profile_fields().await;
    if !fields.is_ok_and(|fields| fields.enabled) {
        return Vec::new();
    }
    if !again {
        return users.to_vec();
    }
    let synced = client.is_global_profile_sync_enabled().await;
    let synced = synced.unwrap_or_default();
    let own = client.user_id().map(|own| own.server_name().to_owned());
    let mut asked = Vec::new();
    for user in users {
        // The server asks others for theirs each time, which is too much for
        // what seldom changes.
        if Some(user.server_name()) != own.as_deref() {
            continue;
        }
        // The sync brings those of the people who share a room with the user.
        let known = client.state_store().get_global_profile(user).await;
        if !synced || !matches!(known, Ok(Some(_))) {
            asked.push(user.clone());
        }
    }
    asked
}

/// What to ask of people.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Asking {
    /// All they say about themselves.
    First,
    /// What may have changed since.
    Again,
    /// That, but for their availability, which the sync brings.
    ProfilesAgain,
}

/// Asks what `users` say about themselves, a few at a time, and hands it to
/// the session, together where it comes at about the same time. The user's
/// own availability is not asked for again: the server's idea of it only
/// follows what their devices do.
pub(crate) fn ask(
    client: Client,
    users: Vec<OwnedUserId>,
    asking: Asking,
    found: UnboundedSender<FoundPeople>,
) {
    caelum_core::rt::spawn(async move {
        use futures_util::StreamExt as _;
        let profiles = with_profiles(&client, &users, asking != Asking::First).await;
        let own = client.user_id().map(ToOwned::to_owned);
        let availability = users
            .into_iter()
            .filter(|user| match asking {
                Asking::First => true,
                Asking::Again => Some(user) != own.as_ref(),
                Asking::ProfilesAgain => false,
            })
            .map(|user| (user, false));
        let profiles = profiles.into_iter().map(|user| (user, true));
        let mut answers = futures_util::stream::iter(availability.chain(profiles))
            .map(|(user, profile)| {
                let client = client.clone();
                async move {
                    let asked = Instant::now();
                    if !profile {
                        let now = fetch_availability(&client, &user).await;
                        return Some((user, Found::Availability(now, asked)));
                    }
                    match client.account().fetch_user_profile_of(&user).await {
                        Ok(answer) => {
                            let profile = Profile::read(&answer.data);
                            Some((user, Found::Profile(profile, asked)))
                        }
                        Err(e) => {
                            log::debug!("profile of {user}: {e}");
                            None
                        }
                    }
                }
            })
            .buffer_unordered(4);
        let mut gathered = Vec::new();
        let mut handed = Instant::now();
        while let Some(answer) = answers.next().await {
            gathered.extend(answer);
            if handed.elapsed() >= GATHER {
                if found.send(std::mem::take(&mut gathered)).is_err() {
                    return;
                }
                handed = Instant::now();
            }
        }
        if !gathered.is_empty() {
            let _ = found.send(gathered);
        }
    });
}

/// How available someone is, as the sync said last, if it does.
async fn synced_availability(client: &Client, user: &UserId) -> Option<Availability> {
    let syncs = client.has_presence_in_sliding_sync().await;
    if !syncs.unwrap_or_default() {
        return None;
    }
    let event = client
        .synced_presence(&[user.to_owned()])
        .await
        .ok()?
        .pop()?;
    let content = event.content;
    Some(Availability::new(&content.presence, content.status_msg))
}

/// What someone says about themselves now, as far as the server tells.
async fn look_up(client: &Client, user: OwnedUserId, profiles: &Profiles) -> Person {
    let before = synced_availability(client, &user).await;
    let found = fetch_availability(client, &user).await;
    let synced = synced_availability(client, &user).await;
    let mut person = Person {
        // The sync knows better than no answer, or one from before.
        availability: match synced != before {
            true => synced.or(found),
            false => found.or(synced),
        },
        profile: profiles.of(&user),
        ..Person::default()
    };
    for user in with_profiles(client, &[user], false).await {
        match client.account().fetch_user_profile_of(&user).await {
            Ok(answer) => {
                person.profile = Profile::read(&answer.data);
                profiles.keep(&user, &person.profile);
            }
            Err(e) => log::debug!("profile of {user}: {e}"),
        }
    }
    person
}

/// The profiles of `users` as the sync brought them (MSC4262).
pub(crate) async fn synced(
    client: &Client,
    users: impl Iterator<Item = OwnedUserId>,
) -> FoundPeople {
    let mut found = Vec::new();
    for user in users {
        let profile = client.state_store().get_global_profile(&user).await;
        if let Ok(Some(profile)) = profile {
            let profile = Profile::read(&profile);
            found.push((user, Found::Profile(profile, Instant::now())));
        }
    }
    found
}

/// What these people say about themselves, for those whose availability came
/// with the sync once (MSC4559).
async fn kept(
    client: &Client,
    users: &[OwnedUserId],
    profiles: &Profiles,
) -> Vec<(OwnedUserId, Person)> {
    let store = client.state_store();
    let events = match client.synced_presence(users).await {
        Ok(events) => events,
        Err(e) => {
            log::warn!("reading how available people are: {e}");
            return Vec::new();
        }
    };
    let mut people = Vec::new();
    for event in events {
        let profile = match store.get_global_profile(&event.sender).await {
            Ok(Some(profile)) => Profile::read(&profile),
            _ => profiles.of(&event.sender),
        };
        let availability = Availability::new(&event.content.presence, event.content.status_msg);
        let person = Person {
            availability: Some(availability),
            profile,
            ..Person::default()
        };
        people.push((event.sender, person));
    }
    people
}

fn tell_presence(events: &EventSink, user: &UserId, person: &Person, follows: bool) {
    events.send(AccountEvent::PersonPresence {
        user: user.to_string(),
        presence: person.availability.as_ref().map(|a| a.presence),
        status: person.status().map(ToOwned::to_owned),
        follows,
    });
}

/// Those who are in a room, as far as is known here.
async fn members(room: &Room) -> Vec<OwnedUserId> {
    let members = room.members_no_sync(RoomMemberships::JOIN).await;
    let members = members.unwrap_or_default();
    members.iter().map(|m| m.user_id().to_owned()).collect()
}

/// Tells the UI how available those in a room are, where the sync brings
/// that. The server says only what changes, so what it said before the app
/// last closed is on the device.
pub(crate) fn tell_kept(room: Room, profiles: Profiles, events: EventSink) {
    caelum_core::rt::spawn(async move {
        let client = room.client();
        if !client
            .has_presence_in_sliding_sync()
            .await
            .unwrap_or_default()
        {
            return;
        }
        let users = members(&room).await;
        for (user, person) in kept(&client, &users, &profiles).await {
            tell_presence(&events, &user, &person, true);
        }
    });
}

/// What the user says about themselves, which both the session and what it
/// asks of the server take in.
#[derive(Clone, Default)]
pub(crate) struct Own(Arc<Mutex<OwnState>>);

#[derive(Default)]
struct OwnState {
    person: Person,
    /// When they last changed their profile here.
    changed: Option<Instant>,
}

impl Own {
    fn lock(&self) -> MutexGuard<'_, OwnState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The user changed their profile.
    pub(crate) fn change(&self, change: impl FnOnce(&mut Profile)) {
        let mut own = self.lock();
        own.changed = Some(Instant::now());
        change(&mut own.person.profile);
    }

    /// Takes in what the server has for the user. Says whether that was news,
    /// or `None` if it is out of date.
    fn learn(&self, found: Found) -> Option<bool> {
        let mut own = self.lock();
        if let Found::Profile(_, asked) = &found
            // Asked before the user changed it: that is not what it says now.
            && own.changed.is_some_and(|changed| changed > *asked)
        {
            return None;
        }
        Some(own.person.learn(found))
    }

    pub(crate) fn about(&self) -> About {
        self.lock().person.profile.about.clone()
    }

    fn time_zone(&self) -> Option<String> {
        self.lock().person.profile.time_zone.clone()
    }
}

impl Session {
    /// Answers `LookUpPresence` with what someone says about themselves now,
    /// whether or not there is a direct chat with them.
    pub(crate) fn look_up_presence(&self, user: String) -> Result<()> {
        let id = crate::manage::user_id(&user)?;
        let client = self.client.clone();
        let (events, profiles) = (self.ctx.events.clone(), self.profiles.clone());
        caelum_core::rt::spawn(async move {
            let person = look_up(&client, id.clone(), &profiles).await;
            tell_presence(&events, &id, &person, false);
        });
        Ok(())
    }

    /// Asks again what `users` say about themselves.
    pub(crate) fn ask_again(&self, users: &HashSet<OwnedUserId>) {
        let own = self.client.user_id().map(ToOwned::to_owned);
        let users = users.iter().cloned().chain(own).collect();
        let asking = match self.syncs_presence {
            true => Asking::ProfilesAgain,
            false => Asking::Again,
        };
        ask(
            self.client.clone(),
            users,
            asking,
            self.found_people.0.clone(),
        );
    }

    /// Takes in how available people are, as a sync just said. From then on
    /// the sync says each change, and nobody has to be asked, until it begins
    /// anew: it may not say then which of the peers went offline meanwhile.
    pub(crate) async fn presence_synced(&mut self, news: PresenceNews, list: &mut RoomList) {
        if news.anew {
            self.ctx.events.send(AccountEvent::PresenceAnew);
            list.forget_synced();
            let peers = list.asked_people.iter().cloned().collect();
            let found = self.found_people.0.clone();
            ask(self.client.clone(), peers, Asking::Again, found);
        }
        let users: Vec<_> = news.users.into_iter().collect();
        let own = self.client.user_id().map(ToOwned::to_owned);
        let mut found = Vec::new();
        for (user, person) in kept(&self.client, &users, &self.profiles).await {
            // Some servers know the extension, but are set up without presence.
            self.syncs_presence = true;
            tell_presence(&self.ctx.events, &user, &person, true);
            // What the server has for the user only follows what their devices
            // do, and must not undo what they chose.
            if Some(&user) != own.as_ref()
                && let Some(availability) = person.availability
            {
                found.push((user, Found::Synced(availability)));
            }
        }
        let _ = self.found_people.0.send(found);
    }

    /// Makes up for news of how available people are that came faster than
    /// they were taken in. The device has what the sync said, but not whether
    /// it began anew meanwhile.
    pub(crate) async fn presence_missed(&mut self, list: &mut RoomList) {
        let mut users: BTreeSet<OwnedUserId> = list.asked_people.iter().cloned().collect();
        let open: Vec<OwnedRoomId> = self.open_rooms.borrow().iter().cloned().collect();
        for room in open.iter().filter_map(|id| self.client.get_room(id)) {
            users.extend(members(&room).await);
        }
        let anew = true;
        self.presence_synced(PresenceNews { anew, users }, list)
            .await;
    }

    /// Takes in what the server has for the user, and tells the UI.
    pub(crate) fn learn_own(&mut self, found: Found) {
        let profile = matches!(found, Found::Profile(..));
        let Some(news) = self.server.own.learn(found) else {
            return;
        };
        if news {
            self.server.tell_own_presence();
        }
        if profile {
            self.follow_time_zone();
            let shares = !self.settings.hides_calls;
            self.errand(|server| async move {
                server.tell_time_zone().await;
                server.tell_about().await;
                server.tell_shares_calls(shares).await;
                Ok(())
            });
        }
    }

    /// Lets the user's profile say when they are in a call, or no longer.
    pub(crate) fn share_calls(&mut self, share: bool) -> Result<()> {
        self.settings.hides_calls = !share;
        self.save_settings()?;
        self.in_call.share(share);
        self.errand(move |server| async move {
            server.tell_shares_calls(share).await;
            Ok(())
        });
        Ok(())
    }

    /// Remembers which time zone this device put in the user's profile.
    pub(crate) fn shared_time_zone(&mut self, zone: Option<String>) -> Result<()> {
        self.settings.time_zone = zone;
        self.save_settings()
    }

    /// Changes the time zone in the profile once the device that put it there
    /// is in another. Another device's stays: they may be in two places.
    fn follow_time_zone(&mut self) {
        let Some(shared) = &self.settings.time_zone else {
            return;
        };
        if self.server.own.time_zone().is_none() {
            // The user took it out on another device.
            if let Err(e) = self.shared_time_zone(None) {
                log::warn!("time zone: {e:#}");
            }
            return;
        }
        if iana_time_zone::get_timezone().is_ok_and(|zone| zone != *shared) {
            self.errand(|server| async move {
                if let Err(e) = server.share_time_zone(true).await {
                    log::info!("time zone: {e:#}");
                }
                Ok(())
            });
        }
    }
}

impl Server {
    /// [`can_set`], as far as is known.
    pub(crate) async fn can_set(&self, field: ProfileFieldName) -> bool {
        can_set(&self.client, field).await.unwrap_or(false)
    }

    fn tell_own_presence(&self) {
        let own = self.own.lock();
        let presence = own.person.availability.as_ref().map(|a| a.presence);
        self.events.send(AccountEvent::OwnPresence(OwnPresence {
            // Where the server does not say, the user is here.
            presence: presence.unwrap_or(Presence::Online),
            status: own.person.said().map(ToOwned::to_owned),
        }));
    }

    async fn tell_time_zone(&self) {
        if self.can_set(ProfileFieldName::TimeZone).await {
            self.events
                .send(AccountEvent::TimeZone(self.own.time_zone()));
        }
    }

    async fn tell_shares_calls(&self, shares: bool) {
        if self.can_set(ProfileFieldName::Call).await {
            self.events.send(AccountEvent::SharesCalls(shares));
        }
    }

    pub(crate) async fn set_presence(&self, wanted: OwnPresence) -> Result<()> {
        let mut status = wanted.status.filter(|s| !s.trim().is_empty());
        let changes = status != self.own.lock().person.profile.status;
        if changes && self.can_set(ProfileFieldName::Status).await {
            let account = self.client.account();
            let field = status.as_deref().map(typed).transpose()?;
            status = field.as_ref().and_then(shown);
            let set = match field {
                Some(field) => {
                    let field = ProfileFieldValue::Status(field);
                    account.set_profile_field(field).await
                }
                None => account.clear_status().await,
            };
            set.into_anyhow().context("setting your status")?;
            self.own.change(|profile| profile.status = status.clone());
        }
        self.client
            .set_presence(presence_state(wanted.presence), status.clone(), true)
            .await
            .into_anyhow()
            .context("setting your availability")?;
        self.own.lock().person.availability = Some(Availability {
            presence: wanted.presence,
            message: status,
        });
        self.tell_own_presence();
        Ok(())
    }

    /// Puts the time zone of this device in the user's profile, or takes the
    /// one there out.
    pub(crate) async fn share_time_zone(&self, share: bool) -> Result<()> {
        let account = self.client.account();
        let zone = match share {
            true => Some(iana_time_zone::get_timezone().context("finding your time zone")?),
            false => None,
        };
        let set = match zone.clone() {
            Some(zone) => {
                let field = ProfileFieldValue::TimeZone(zone);
                account.set_profile_field(field).await
            }
            None => {
                account
                    .delete_profile_field(ProfileFieldName::TimeZone)
                    .await
            }
        };
        set.into_anyhow().context("changing your time zone")?;
        self.own.change(|profile| profile.time_zone = zone.clone());
        self.tell(News::SharedTimeZone(zone));
        self.tell_time_zone().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use matrix_sdk::ruma::MilliSecondsSinceUnixEpoch;
    use serde_json::json;

    fn profile(json: serde_json::Value) -> Profile {
        Profile::read(&serde_json::from_value(json).unwrap())
    }

    #[test]
    fn an_emoji_at_the_start_is_the_emoji_of_a_status() {
        for (status, emoji, text) in [
            ("🌴 On holiday", "🌴", "On holiday"),
            ("🧑‍💻Busy  with\nwork", "🧑‍💻", "Busy with work"),
            ("❤️ gardens", "❤️", "gardens"),
            ("🌴", "🌴", ""),
            ("2 weeks off 🌴", NO_EMOJI, "2 weeks off 🌴"),
        ] {
            let typed = typed(status).unwrap();
            assert_eq!((typed.emoji.as_str(), typed.text.as_str()), (emoji, text));
        }
        assert_eq!(
            shown(&typed("🌴On holiday").unwrap()).unwrap(),
            "🌴 On holiday"
        );
        assert_eq!(shown(&typed("At lunch").unwrap()).unwrap(), "At lunch");
        assert!(typed(&"long ".repeat(60)).is_err());
    }

    #[test]
    fn a_status_shows_in_one_line_with_a_real_emoji() {
        let status = |emoji: &str, text: &str| {
            profile(json!({ "org.matrix.msc4426.status": { "emoji": emoji, "text": text } })).status
        };
        assert_eq!(status("🌴", "On\n\nholiday").unwrap(), "🌴 On holiday");
        assert_eq!(status("Admin", "Away").unwrap(), "Away");
        assert_eq!(status("🌴", " ").unwrap(), "🌴");
        assert_eq!(status(NO_EMOJI, ""), None);
        assert_eq!(
            profile(json!({ "org.matrix.msc4426.status": "Away" })).status,
            None
        );
    }

    #[test]
    fn a_call_shows_while_it_may_last_and_nothing_else_is_said() {
        let now = u64::from(MilliSecondsSinceUnixEpoch::now().get()) / 1000;
        let call = |joined: u64| json!({ "call_joined_ts": joined });
        let status = json!({ "emoji": "🌴", "text": "Away" });
        let said = |profile_json| {
            let mut person = Person::default();
            person.learn(Found::Profile(profile(profile_json), Instant::now()));
            // It is no status, which the user could change.
            assert_eq!(person.said(), person.profile.status.as_deref());
            person.status().map(ToOwned::to_owned)
        };
        let in_call = Some("📞 In a call".to_owned());
        assert_eq!(
            said(json!({ "org.matrix.msc4426.call": call(now - 60) })),
            in_call
        );
        assert_eq!(said(json!({ "org.matrix.msc4426.call": {} })), in_call);
        assert_eq!(
            said(json!({ "org.matrix.msc4426.call": call(now - 100_000) })),
            None
        );
        assert_eq!(
            said(json!({
                "org.matrix.msc4426.call": call(now - 60),
                "org.matrix.msc4426.status": status,
            }))
            .unwrap(),
            "🌴 Away"
        );
    }

    #[test]
    fn states_go_by_their_old_and_their_new_names() {
        let read = |state: &str| presence(&PresenceState::from(state));
        assert_eq!(read("online"), Presence::Online);
        assert_eq!(read("unavailable"), Presence::Away);
        assert_eq!(read("offline"), Presence::Offline);
        let revised = |state: &str| read(&format!("{REVISED}{state}"));
        assert_eq!(revised("active"), Presence::Online);
        assert_eq!(revised("idle"), Presence::Away);
        assert_eq!(revised("busy"), Presence::Busy);
        assert_eq!(revised("dancing"), Presence::Offline);
    }

    #[test]
    fn the_status_in_the_profile_comes_first() {
        let mut person = Person::default();
        let online = Availability {
            presence: Presence::Online,
            message: Some("At lunch".into()),
        };
        assert!(person.learn(Found::Availability(Some(online), Instant::now())));
        assert_eq!(person.status().unwrap(), "At lunch");
        let new = profile(json!({
            "org.matrix.msc4426.status": { "emoji": "🌴", "text": "Away" },
            "m.tz": "Europe/Paris",
        }));
        assert!(person.learn(Found::Profile(new.clone(), Instant::now())));
        assert!(!person.learn(Found::Profile(new, Instant::now())));
        assert_eq!(person.status().unwrap(), "🌴 Away");
        assert_eq!(person.profile.time_zone.as_deref(), Some("Europe/Paris"));
        person.learn(Found::Availability(None, Instant::now()));
        assert_eq!(person.status().unwrap(), "🌴 Away");
    }

    #[test]
    fn the_sync_knows_better_than_older_answers() {
        let is = |presence| Availability {
            presence,
            message: None,
        };
        let shown = |person: &Person| person.availability.as_ref().map(|a| a.presence);
        let mut person = Person::default();
        let before = Instant::now();
        assert!(person.learn(Found::Availability(Some(is(Presence::Online)), before)));
        assert!(person.learn(Found::Synced(is(Presence::Away))));
        assert!(!person.learn(Found::Synced(is(Presence::Away))));
        // Asked before the sync came, and answered after it.
        let late = Found::Availability(Some(is(Presence::Online)), before);
        assert!(!person.learn(late));
        // The server did not answer, or not in time.
        assert!(!person.learn(Found::Availability(None, Instant::now())));
        assert_eq!(shown(&person), Some(Presence::Away));
        // It can say more than the sync did.
        let after = Instant::now() + Duration::from_secs(1);
        assert!(person.learn(Found::Availability(Some(is(Presence::Online)), after)));

        // After it began anew, the sync may leave out who is offline.
        person.forget_synced();
        assert!(person.learn(Found::Availability(None, Instant::now())));
        assert_eq!(shown(&person), None);
    }
}
