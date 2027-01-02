# matrix-sdk 0.21.0, patched for Caelum

Upstream: <https://github.com/matrix-org/matrix-rust-sdk> (`matrix-sdk`,
Apache-2.0). The workspace uses this copy through `[patch.crates-io]`.
Every change is in `patches/matrix-sdk.patch`, which `scripts/vendor.py` checks and
applies.

The changes to the code, marked "Caelum patch" in the source:

- The event cache subscribes the user to a thread (MSC4306) when a reply in it
  mentions them, not when one merely notifies. In a room that notifies of
  every message, any reply does, so a thread the user stopped following was
  followed again at the next reply.
- A poll by its name in the specification (`m.poll.start`) can be a room's
  latest event, as one by its unstable name can.
- In the browser, `Encryption::room_key_export` and `import_room_key_export`
  write and read what `export_room_keys` and `import_room_keys` do with files
  elsewhere, which upstream leaves out there.
- `Client::set_room_key_recipient_strategy` changes which devices get room keys
  while the client runs. Upstream takes that only from the client's builder.
- When an OAuth 2.0 sign-in service rejects the refresh token,
  `SessionChange::UnknownToken` says whether the homeserver keeps the device
  (`soft_logout`). Upstream always says that it doesn't, so its keys would be
  thrown away.
- `DehydratedDevices::renew` replaces the dehydrated device (MSC3814) with a
  fresh one after the client was restarted. Upstream does that every week, but
  only for as long as the client runs that opened the secret storage.
  `DehydratedDevices::cache_key` is public.
- `Client::room_to_read` gives a `Room` for one the user is not in, to read it
  where its history is world-readable.
- `Client::set_hidden_senders` says whose messages the app does not show in a
  room. They do not count as unread there or in its threads, and are not its
  latest event. `EventCache::hidden_senders_changed` has a room look again.
- A timeline around an event (`TimelineFocus::Event`) can go on forwards after
  it reached the newest, and then finds what came meanwhile. Upstream gives up
  there for good.
- Sliding sync asks for message retention (MSC1763) as `m.room.retention` too,
  the only name Synapse has for it. Upstream only asks for
  `org.matrix.msc1763.retention`, so it misses what a room set long ago.
- Sliding sync says how available the user is in the body of the request too,
  where the accepted proposal (MSC4186) has it. Upstream only puts it in the
  URL, where Palpo does not look.
- `SlidingSyncBuilder::with_presence_extension` asks for others' presence
  (MSC4559). `Client::subscribe_to_presence_updates` tells of whom there is
  news, and `Client::synced_presence` reads it. Ruma has types for this, but
  only with those of MSC4532, with which Synapse refuses the presence set.
- `EventCache::subscribe_to_linked_chunk_updates` tells of every change of the
  saved events, for the search index in the browser. Upstream only has that for
  its own index, which does not run there.
- `Room::leave_with_reason` and `Room::invite_user_by_id_with_reason` say why
  the user leaves or invites someone.
- Before it claims one-time keys, the sync uploads this device's keys and asks
  for others' devices. Upstream claims first, and waits there for any other
  claim, such as the one for passing on the key of a new backup, which itself
  waits up to five seconds for that answer. Until then no news of others'
  devices came, and messages were encrypted for none of the devices of someone
  who had just signed in.

- When another device of the user that is not known yet asks to verify this one,
  or answers that it is ready to, the sync asks for the user's devices before it
  handles that. Upstream drops the request or answer, as the sync that tells of
  a new device often brings it too, and only then asks for the device.
- The answers to key queries are taken in one after the other. Upstream takes
  them in at the same time, so a device could stay known, and get keys, that an
  answer said is gone, if the one before had only just told of it.
- Joining a room and knocking on it wait two minutes for the answer rather than
  30 seconds, and ask again if the connection fails. A homeserver can take
  minutes to join a large room of another server, and joins it also if nobody
  waits any more, so upstream reports an error for rooms that the user gets
  into.

The integration tests are left out, and with them their entry in `Cargo.toml`.

Drop this patch once a matrix-sdk release does all of it.
