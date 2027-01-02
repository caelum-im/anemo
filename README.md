<img src="apps/anemo/icons/icon.svg" width="96" alt="">

# Anemo

A chat client for **[Matrix](https://matrix.org)** on Linux, macOS, Windows,
Android, iOS and the web, written in Rust with [GPUI](https://www.gpui.rs/),
[gpui-base](https://crates.io/crates/gpui-base) and
[gpui-mobile](https://github.com/itsbalamurali/gpui-mobile).

> **Status: in development, not released yet.** Text chat, media, and voice and
> video calls work, with end-to-end encryption. Try the latest build
> [in the browser](https://canary.app.anemo.im), or
> [build it yourself](#building).
> Expect rough edges: see the [known limitations](#known-limitations).

## Features

- A Discord-style layout: a rail of spaces, a sidebar of conversations in
  sections (requests, favourites, direct messages, rooms), the timeline, and
  on wide windows the members of the open group chat beside it. **Info** and
  **Members** are the two tabs of that panel.
- The pencil over the list has every way to start a conversation. A right
  click on a conversation in the list, or a long press, opens its menu: what
  of it notifies you, leaving it, marking it unread and filing it, without
  opening it.
- Folders for conversations, made from the pencil. Drag a conversation into
  one, or choose **Move to** in its menu. A folder's menu sets what of
  everything in it notifies you, renames it and deletes it. **Close chat**
  hides a conversation until a new message comes or you search for it and open
  it; a muted one waits for you to open it. Folders and closed conversations
  are kept on this device, and go in backups.
- Several accounts at once, with one conversation list per account. The
  account panel at the foot of the sidebar opens the account menu: switch or
  add accounts, and say whether you are there.
- **Settings**, behind the gear beside it, in pages: for the account, your
  profile, notifications, privacy and security, and the account itself; for
  the app on this device, light or dark, the size of everything, roomy or
  compact messages on desktop, a list of conversations by name or with their
  pictures and last messages, a clock of 24 or 12 hours, and a color to tell
  your accounts apart by.
- Pictures of people, rooms and your own account where they have one, and
  initials where they do not, for people on a tint of their own. Each run of
  messages from one sender starts with their picture and name; the time of the
  others shows on hover.
- A conversation opens at its newest messages. Where the first of the unread
  ones is out of sight, a button over the timeline says how many there are and
  goes to it. A press on the quote above a reply goes to the message it
  answers, and messages that mention you stand out.
- With the pointer over a message, buttons beside it react to it, reply to it
  or answer in a thread; a right click or a long press opens the menu with all
  its actions. On a touch screen, pull a message to the right to reply to it.
- Text you write and do not send stays with its conversation, or thread, as a
  draft, also across restarts. Until the app closes, so do the files attached
  to it, the message it replies to and whom it mentions.
- A message that was not sent says so, and **Try again** beside it sends it once
  more, encrypted if its conversation is.
- While an account is offline, its conversations say so, and why.
- The pointer on a reaction shows who sent it, and **Who reacted** in the
  message's menu lists everyone who did.
- Files to send show in the composer first, pictures as such. The attach button
  takes several at once, and they can be dropped or pasted there too. A file on
  its way says how much of it is uploaded, except in the browser version.
- **Translate** a message from its menu, into the language of the app. That
  happens on the device, except in the browser version, which cannot. The first
  time, it downloads what a language needs, 15 to 40 MB: the models of
  [Firefox Translations](https://github.com/mozilla/translations).
- The list of conversations, the conversations, the message menus and the
  names in the settings come in 36 languages: **Settings → This app →
  Language**. The rest is in English for now. The texts are in
  [`crates/caelum-ui/locales`](crates/caelum-ui/locales/README.md), where
  corrections are welcome: a language model wrote the translations.
- **Settings → This app → Backup** saves the accounts, settings and drafts to a
  file under a passphrase, and restores them, there or on the sign-in page.
  Encryption keys and sessions are not in it, as two devices with the same ones
  break encryption: where it is restored becomes a new device of yours.
- **Settings → App lock** keeps others out of the app on a device that is
  unlocked. When the app starts, and when you come back after its window was out
  of focus or closed for more than 15 seconds, it asks for Windows Hello on
  Windows, and on Android for your fingerprint, face or screen lock. Elsewhere,
  and where the device has none of those set up or cannot use them, you choose a
  password for the app. On Android, the same page keeps the app out of
  screenshots, recordings and the recent apps.
- **Forward** a message, its text, file or poll, to another conversation of the
  same account from the message's actions.
- Keyboard shortcuts to go to a conversation by its name, step through the list,
  search and more. `Ctrl` + `/`, or `⌘` + `/` on a Mac, shows all of them.
- For screen readers, each message is one item with its sender, its time and
  its text, and links in it can be followed. New ones are read out as they
  come. `Tab` stays inside an open dialog.
- Search the open conversation from the magnifier in its header, and tap a
  result to see it in the timeline, which loads back to it.
- An emoji picker, by group or searched by name: the smiley after a message's
  quick reactions reacts with any emoji, and the smiley beside the composer
  writes one. It has every emoji up to Emoji 17.0, drawn as Twemoji on every
  platform, or as your system's own emojis if you choose so in the settings.
- Emojis by name while you write: `:sob:` becomes 😭 once you type its last
  colon, and from two letters on, such as `:so`, the emojis that fit show above
  the composer. The arrows choose one, and `Enter`, `Tab` or a tap writes it.
  The names are those of GitHub and Unicode. Undo brings the text back, and
  code keeps it.
- Spoilers: write `||like this||` to hide text until readers tap it.
- A button on a block of code copies all of it.
- **Voice and video calls**, from the handset in a conversation's header,
  which asks what kind of call. Whoever calls rings on all of your devices
  until you answer or decline on one. The call shows over its conversation, or
  as a bar over the others while you read elsewhere, and can fill the window.
  Mute yourself, turn your camera on or off, share your screen or a single
  window or app with what plays there, and on a phone change between its
  cameras and turn the loudspeaker on. The devices take out echo and noise,
  and send smaller pictures where the connection is slow. A call goes on when
  you leave the Wi-Fi, and its conversation says how each one went: how long
  you talked, or that you missed it.
  - Two people's devices connect to each other where they can, through the
    server's STUN and TURN servers where they cannot, encrypted from one to
    the other.
  - On Android, a call rings over the lock screen, where you can answer, mute
    yourself and hang up without unlocking. It goes on in the background with
    a notification to hang up from, and rings while the app is closed if it
    stays connected or is woken by a push.
- Link previews: a message's first link shows the page's title, description
  and picture under it. Where loading the preview would tell someone about
  you, it waits until you tap **Preview**.
- GIFs: a link that ends in `.gif` or `.webp` shows as the picture itself, as
  if it had been sent. Where loading it would tell someone about you, it waits
  for a tap like other previews, unless you choose **Load automatically** under
  **GIF links** in **Settings → Privacy and security**. **Save GIF** in the menu
  of a moving picture, or the star over it when it shows large, keeps it on this
  device, and the saved ones are in the emoji picker, to send with a tap.
  Backups leave them out.
- Notifications for new messages in chats you are not looking at, with the
  sender, their picture and the start of the
  message. Clicking one opens the chat, and reading the chat, here or on
  another device, removes it. The bell in a chat's header sets what notifies
  you there: the default, every message, only mentions, or nothing.
  **Hide notifications** in **Settings → Privacy and security** has one silent
  notification say only how many new messages you have, for all chats; clicking
  it opens the app. Missed calls and invitations count as messages there, and calls ring without saying who calls.
- **Settings → Notifications → Pause message alerts while active on desktop**
  silences Android message alerts for this account. With it on, typing,
  clicking or scrolling in the focused desktop app shares a timestamp through
  Matrix account data, at most once every 20 seconds. Alerts resume within a minute of the last input. Calls still ring.
  The setting is off by default and needs both devices to sync with the server.
- On the desktop, closing the window leaves the app running, so that messages
  keep arriving. An icon in the tray (on macOS, the Dock's) opens the window
  again, as does starting the app again. To quit, use the icon or **Quit** in
  the account menu. **Settings → Notifications → While the app is closed** makes
  closing the window quit instead, and starts the app, without its window,
  when you sign in to the computer.
- On Android, share text, links, pictures and other files into the app from
  other apps: pick a conversation, and they wait in its composer until you
  send them.
- On Android, the app stays connected in the background while an account is
  signed in, through a foreground service with a silent "Connected"
  notification. It can stay connected after it is closed too, and after the
  phone restarts, so that messages notify without a push distributor: the app
  asks once when the phone has none, and **Settings → Notifications → While
  the app is closed** changes it.
- Push notifications on Android through
  [UnifiedPush](https://unifiedpush.org), with a distributor app such as ntfy.
  Once the app is closed, the server still tells the phone of each message
  that notifies, and the app starts in the background to fetch and decrypt it
  and show the notification. No message content passes through the push
  servers. **Settings → Notifications → While the app is closed** names
  the distributor in use.
- Push notifications in the browser, for messages that come while no tab of
  the app is open, through the browser's own push service (Web Push). A
  service worker starts the account to fetch and decrypt the message, as the
  app does on Android, and says who wrote what; clicking the notification
  opens the conversation. With a passphrase set, or where the message cannot
  be fetched in time, it says only that there is a new one. Pushes say no more
  than those on Android, encrypted. They come through `caelum-push`, a separate
  repository.
- Sessions persist. Passwords, tokens and store keys go in the OS keyring:
  Secret Service on Linux, Keychain on macOS and iOS, and Credential Manager on
  Windows. On Android they are encrypted with a key held in the Android
  Keystore. In the browser they are kept in the site's storage, as other web
  clients keep theirs. Set a passphrase in **Settings → This app** to encrypt
  them there: the app then asks for it each time it opens (see Known
  limitations).
- Animated GIF, WebP, PNG (APNG) and AVIF pictures play inline while the
  window is active. The system’s reduced-motion setting keeps them still.
- Tapping a picture shows it whole over the window, downloading the original
  where the timeline had a thumbnail. It zooms with the wheel, a pinch, a
  double tap or click, or the + and − keys. When zoomed in, it moves by
  dragging. Swiping or the arrow keys step through the conversation's other
  pictures and videos. Pulling the picture up or down closes it, as do Back
  and Escape. Its bar forwards it, saves it, or opens it in another app.
- Audio messages play in the timeline, with a waveform to seek in. They go on
  while you are in another conversation: a bar at the top pauses or stops
  them, and leads back to the message. Voice messages are recorded from the
  microphone button that takes the Send button's place while nothing is typed.
  Desktop and iOS play and record Ogg Opus themselves; Android uses its own media player
  and recorder (Ogg Opus from Android 10, AAC before). The browser plays what
  it knows itself, and records Ogg Opus, or AAC where it has no Opus.
- Tapping a video plays it over the window, in the same viewer as pictures. A
  tap, Space or K pauses it, M mutes it, and a slider seeks. Desktop and iOS
  decode videos in Rust, with no codecs to install: H.264, HEVC, VP8, VP9 and AV1 in
  MP4, MOV, WebM and Matroska files. Android and the browser use their own
  players. A video that cannot be played can be opened in another app from
  there.
- Adaptive layout: three panes on wide windows, a stacked list/chat view on
  phones and narrow windows. Light and dark follow the system.

## What it does on Matrix

[docs/MATRIX-COMPATIBILITY.md](docs/MATRIX-COMPATIBILITY.md) lists the spec
features and MSCs one by one. It is kept true to the code: a change in protocol
behaviour updates it in the same commit.

- Password login, with your user ID, email address or phone number, or signing in
  with the browser on servers that use OAuth 2.0 (the Matrix Authentication
  Service, MSC3861) or have a legacy single sign-on page.
- **Create an account** on servers that take new ones, with a registration token
  or a link sent to your email address where the server asks for it.
- **Forgot your password?** sets a new one with the help of an email, on servers
  that send one.
- Signing in with a code (the OAuth 2.0 device authorization grant): choose
  **Other ways to sign in** and **Use a browser on another device**, open the
  page Anemo shows on any phone or computer, enter the code and approve the
  sign-in there. For devices whose own browser can't come back to Anemo.
- QR sign-in (MSC4108, MSC4388) on servers with OAuth device authorization, which also
  passes on your encryption keys. Either device shows the code: enter your
  homeserver and choose, under **Other ways to sign in**, **Show a QR code to
  scan** on the new device, or **Scan a QR code** there where it has a camera.
  The device that is signed in
  needs to be verified, with recovery set up, and offers both in **Encryption
  and recovery** from the key button. Type the two digits one device shows on
  the other, and approve the sign-in in the browser.
- On servers without OAuth 2.0 that give out sign-in tokens (MSC3882), a
  device that is signed in and verified shows a QR code there too, for your
  password. **Scan a QR code** in Anemo on the new device, which needs a camera
  for it, then signs that in. No encryption keys go with it, so verify the new
  device afterwards.
- Signing in again when the server ends a session: as the same device, with its
  messages and keys, where the server kept it. Anemo says when the server's
  administrators suspended or locked your account, and whom to contact about it
  where the server names someone (MSC1929), as do the **Account** settings.
- Simplified Sliding Sync (MSC4186) room list.
- Timelines with scroll-back. The **New messages** line stands where you
  stopped reading on any of your devices, in threads too.
- **Go to a day** in a room's menu or a thread's header shows its messages from
  that day on, however long ago it is.
- Who joined and left, and what changed about a room, among its messages.
  Several such changes in a row fold into one line.
- Start direct chats by user ID, join rooms by alias or ID, and accept or
  decline invitations. Before you join a room by its address, Anemo shows its
  name, topic, members and who can join. Joining a room that takes requests
  asks to join; its members let you in from the list of them. A room that
  anyone may read can be read first, without joining it.
- Keep strangers out: decline an invitation and block its sender or their whole
  server from inviting you again, with exceptions for those you want to hear
  from, or have your server turn all invitations down (MSC4155, MSC4380). Pictures in public rooms, or in all of them, can
  wait until you ask for them, custom emoji and people's profile pictures
  included; each room can differ (MSC4278).
- Follow lists of people, servers and rooms to keep away from, which others
  keep in a room (moderation policy lists). Those on them cannot invite or
  notify you, and their messages in rooms neither show nor count as unread.
  If you want, Anemo tells you when one of them is in a room you moderate, and
  bans them there once you confirm it. Or keep a list of your own, in
  **Settings**, and share its room with others.
- Links to people, rooms and messages (`matrix:` and `https://matrix.to`) open
  in Anemo, those of other apps too where the system knows `matrix:` links:
  on Linux after `scripts/install-linux.sh`, and on Windows once Anemo
  ran, unless another app has them. **Copy link** makes one to a message, a
  room, a space or a person.
- Create group rooms, private and encrypted or public, and invite people. The
  panel beside a room says what it is about and who is in it, with the bots
  and bridges apart where the room names them (MSC4171), and invites someone
  where your power level allows. You can say why you invite someone, would like
  to join or leave.
- Markdown sending.
- Mention people in a group chat by typing @ and picking them from its
  members; their clients notify them (`m.mentions`). `@room` mentions
  everyone, where your power level allows.
- Coloured text: write `{red|like this}`, `{on gold|like this}` or
  `{#0a7|like this}`.
- Parts that unfold: write what shows first behind `+++`, what is inside on the
  lines after that, and a line with only `+++`.
- **Send later**, from the attach button, has your homeserver send what you
  wrote at a time you choose, even while Anemo is closed (MSC4140). It shows
  over the conversation until then, to send it now or not at all. Only where
  your homeserver can do this.
- Tables, which Markdown can write, and underlined, raised and lowered text
  (`<u>`, `<sup>` and `<sub>`).
- Images in the timeline, and sending files and images (encrypted in encrypted
  rooms), large pictures with a thumbnail, and videos with their first picture,
  size and length. A picture's blurred colours show while it loads (BlurHash).
  What you type goes with the file as its caption.
  Files can go as spoilers, which show the reason you give, if any, until their
  reader asks to see them, and several as one message.
  A large file's message goes ahead of the file (MSC2246), so that what you
  write next does not wait for it.
- Reactions (MSC2677), replies, and editing and deleting your own messages:
  tap or click a message for its actions. **Edit history** shows what an edited
  one said before.
- The emoji you pick lately come first in the picker on all of your devices
  (MSC4356).
- Spaces: the rail at the window's edge holds Home and your spaces, in the order
  you like: right-click one, or hold it, to move it up or down. A space's
  rooms show in the sidebar, those of the spaces inside it, however deep, under
  headings that open these spaces' pages, and the grid button beside its name opens the space's page, with
  all of its rooms, joined or not, to join them. Create spaces, and on their
  page create spaces inside them, invite people, change the name, topic and picture, and choose the
  rooms, the order of these and which to suggest. A room can let the members of a space join without an
  invitation.
- Locations: share a place from the attach button, by its coordinates or a
  link to a map, or where you are, if the system tells Anemo. A place
  someone shared opens on OpenStreetMap; a live location shows where they were
  last.
- Live locations (MSC3489): share where you go for 15 minutes, an hour or
  eight. The conversation says so meanwhile, with a button to stop, and a pin
  marks it in the list. On Android it goes on while the app is in the
  background, whose notification then says so, and, if you allow that with
  **When closed too**, once you closed the app. The room has to let you: often
  only its moderators may, until **Share a live location** in its permissions
  is set to 0.
- Polls (MSC3381): start one from the attach button, vote, change your vote,
  and end your own polls, or change them until someone votes. The votes show
  once you have voted, or for some polls once they end.
- Stickers, as small pictures.
- Formulas (MSC2191) and pictures in the text of messages show as such. A
  formula copies as its TeX. Write `$x^2$` for one among the words, and
  `$$x^2$$` for one on a line of its own.
- Custom emoji and stickers from image packs: the room's, its spaces', and
  those you enabled everywhere. The emoji picker lists them after the recently
  used emoji, and typing `:` and the start of a name offers them too; a custom
  emoji goes in a message as its `:shortcode:`, which is sent as its picture,
  or as a reaction. The sticker button in the picker
  switches to the stickers, sent with a tap. A message of custom emoji alone
  shows their pictures large; among words they show a line tall, and copy as
  their shortcodes. In rooms where you may, the picker's + makes a pack and
  the pencil beside one changes it, its picture and whether it is for emoji,
  stickers or both; the globe beside a pack offers it in all your rooms.
- Search, on the device, of about the last three months of your rooms and
  whatever else it has loaded, encrypted rooms included, and with **Search
  older messages** back to the start of the room. A setting loads the whole
  history of all rooms in the background instead.
- Link previews come from your homeserver; in encrypted rooms only once you
  tap them, as the server learns the link, or with the message, if its sender
  added one (MSC4095). **Add a preview** over the text you write does that.
  A setting has links to GIF and WebP pictures load by themselves in encrypted
  rooms too, so your homeserver learns those, unless you hide pictures there.
- Threads (MSC3440): replies in a thread stay out of the room's timeline, and
  the message that starts one shows how many replies it has and the latest.
  Tapping that, or a message's Thread action, opens the thread, where
  everything sent goes into it. The threads button (two speech bubbles) in the
  room header lists its threads. Unread replies count toward the room total,
  and a reply notification opens its thread. Where the server lets you follow
  threads (MSC4306), only replies in those you follow notify you: ones you
  wrote in, were mentioned in, or turned on with the bell in the thread's
  header.
- Read receipts, shown as the pictures of who has read up to a message, or kept
  private (`m.read.private`), and typing notifications.
- A status with an emoji, such as "🌴 On holiday", which stays in your profile
  until you change it (MSC4426), and your time zone if you choose to show it
  (MSC4175): your direct chats show what time it is for the other person.
  While you are in a call, your profile says so, unless you turn that off.
- Your pronouns and a few words about yourself, if you like, for others to see
  in their chat with you (MSC4592, MSC4440). Not every app shows them.
- **Settings** for the account: your name, picture, availability and status,
  private read receipts, your sessions (rename them, sign one out, or
  all at once), the people you ignore, the email addresses and phone numbers
  linked to the account, changing your password, and closing the account.
- Organize rooms: favourites, which have a section of their own, low priority
  and your own groups, with chips over the list to show only some, and **Mark
  as unread**. The server forgets the rooms you leave.
- See who is online, and their status: in direct chats, and for someone in a
  room once you tap them in its list of members, where your server tells. If
  it tells of every change, the list itself shows who is there. Where your
  server shows your own availability only to those you choose, choose them in
  **Settings**, or in the info of a chat or a room.
- Pinned messages, over the timeline and in a room's info.
- What your server has to say for now, say that it is full, over the list of
  conversations.
- **Browse public rooms**, under the pencil over the list, on your server or
  another one, and find people in the user directory as you type an address.
  Where your server is bridged to other networks, such as IRC, their rooms are
  listed there too.
- **Room settings**, from a room's menu or its info, where your power level
  allows: the name, topic and picture, addresses, the room directory, who can
  join and read the history, how long messages stay, turning on encryption and
  upgrading the room.
  **Permissions** there shows and sets the level that each thing takes, and
  which servers may take part. The list of members changes their roles, and
  removes and bans them; and others' messages can be deleted, with a reason. Report messages,
  rooms and people to your server.
- If you administer your server: the details of the people on it show from
  where their accounts were used, and suspend or lock an account on servers
  that can do that for apps (MSC4323), which Synapse 1.167 can't yet.
- End-to-end encrypted rooms through matrix-sdk, with an encrypted SQLite
  store.
- Device verification with another of your devices by QR code, which either
  side scans (Anemo does where there is a camera), by comparing emojis, or
  with your recovery key. Recovery setup and server-side key backup, so a new
  device can read your earlier encrypted messages, with a recovery key and, if
  you like, a passphrase of your own. A lost recovery key can be replaced from
  the key button, or, with no device left to unlock it, the encryption reset
  with your password or on your server's account page. With recovery set up,
  you can also read encrypted messages sent while you were signed out
  everywhere, where your server supports that (MSC3814); **Settings →
  Sessions** turns it off. **Settings** also saves the keys of your messages
  to a file under a passphrase, and reads such a file from another client.
- Verify the people you chat with by comparing emojis, from the shield in a
  direct chat's header. Anemo warns when someone in a chat resets their
  identity, and offers to verify again someone you had verified.
- A message from a device its owner has not verified has a warning beside it
  (MSC4153). **Settings → Privacy and security** can leave such devices out of
  your encrypted chats, so that only verified ones read what you send.
- **Group calls** in rooms (MatrixRTC, as in Element Call), where your
  homeserver has a media server. A bar over the conversation says who is in
  one, with a button to join. Starting one notifies the others, or rings for
  them all if you choose so and may mention `@room` there. What you say and
  show is encrypted for the others in the call, and the media server cannot
  hear it in an encrypted room. Your camera goes out in up to three sizes, so
  someone with a slow connection makes the picture smaller only for
  themselves.
- What notifies you follows the account's push rules, which your other clients
  share. **Settings → Notifications** changes their defaults and the keywords that
  notify you, whether mentions, invitations and bots notify, whether each kind
  of message makes a sound and is highlighted (servers start with rooms
  silent), or turns all of them off. All of one person's messages can notify
  you, or none but mentions; a person's details in a room say so too. macOS
  leaves the app no say in the sound.
- Voice messages (MSC3245), with their waveform.
- Pushes carry only the event's ID.

## Signing in, and push

- Enter a full ID like `@you:matrix.org`, or a username plus a homeserver. The
  homeserver must support Simplified Sliding Sync. On a server that signs in
  through the Matrix Authentication Service, such as matrix.org, choose "Sign
  in with the browser": only the homeserver (or your full ID) is needed, and
  the server's page opens in your browser. In the browser it opens in a new
  tab ("Sign in on the server's page"), which hands the result back to Anemo's
  tab when you are done.
- For push on Android, Anemo sets a pusher on the homeserver for the endpoint
  the UnifiedPush distributor gives it, through the Matrix gateway of the push
  server when it has one (ntfy does), or else UnifiedPush's public gateway at
  `matrix.gateway.unifiedpush.org`. In the browser, pushes come through a
  `caelum-push` server (see [Web](#web)).

## Building

You need `rustup`, which installs the Rust version `rust-toolchain.toml`
names, a C compiler, CMake and pkg-config.
matrix-sdk bundles SQLite, and the TLS stack (aws-lc-rs) compiles C.

### Linux

```sh
# Arch:          sudo pacman -S --needed base-devel cmake pkgconf dbus fontconfig libxkbcommon libxkbcommon-x11 libxcb wayland vulkan-icd-loader alsa-lib
# Debian/Ubuntu: sudo apt install build-essential cmake pkg-config libdbus-1-dev libfontconfig-dev libxkbcommon-x11-dev libwayland-dev libvulkan1 libasound2-dev
cargo run --release --bin anemo
```

The program is `target/release/anemo`. It runs on Wayland and X11 and needs a
Vulkan driver.

Wayland compositors find a window's icon through the desktop entry named
after its app id (`im.caelum.Anemo`), so without one the window shows a generic
icon. `scripts/install-linux.sh` installs the entry and icons into
`~/.local/share`; with `--bin` it also installs the program into
`~/.local/bin`.
X11 shows the icon the window sets either way.

### macOS

Install the Xcode Command Line Tools (`xcode-select --install`), then build
and open the app bundle. With Homebrew, run

```sh
brew install cmake pkgconf
scripts/build-macos.sh
open target/release/Anemo.app
```

The script builds for the host Mac and signs the app locally with an ad hoc
signature. For a development build, use `scripts/build-macos.sh --debug`
and open `target/debug/Anemo.app`. Launch the bundle so macOS can identify
the app for notifications and microphone access.

### Windows

Install the Visual Studio Build Tools (the "Desktop development with C++"
workload) and CMake, then run:

```sh
cargo run --release --bin anemo
```

Release builds use the GUI subsystem, so no console window opens. To
cross-check from Linux, run
`cargo xwin check --target x86_64-pc-windows-msvc -p anemo-desktop`.

### Android

You need:

- The Android SDK with an NDK (r27 or newer).
- JDK 17 or newer, and python3.
- [cargo-ndk](https://github.com/bbqsrc/cargo-ndk).
- The Rust targets:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
scripts/build-android.sh            # debug APK for arm64 phones and x86_64 emulators
scripts/build-android.sh --release  # release APK, signed with your key (below)
adb install -r target/apk/anemo-debug.apk
```

The script finds the SDK at `$ANDROID_HOME`, or `~/Android/Sdk` if that is
unset. It uses the newest NDK unless `ANDROID_NDK_HOME` is set. The debug
APK is large (about 500 MB) because it is unoptimised and keeps symbols.

To sign release builds, make a key and point `android/keystore.properties`
(gitignored) at it:

```sh
keytool -genkeypair -keystore ~/.config/caelum/release.jks \
    -storetype PKCS12 -alias caelum -keyalg RSA -keysize 4096 -validity 10000
```

```properties
storeFile=/home/you/.config/caelum/release.jks
storePassword=…
keyAlias=caelum
keyPassword=…
```

Without that file the release APK is built unsigned and will not install.
Android refuses to update an app signed with a different key, so uninstall
a debug build before installing a release one, and keep the key: a new key
means reinstalling and signing in again.

The app (`im.caelum.anemo`) is the product flavor `anemo` of the Gradle project.
The Java code finds its name and library in `BuildConfig`; its icons, colors and
part of its manifest are in `apps/anemo/android`.

The activity is a `NativeActivity` (`im.caelum.app.MainActivity`). It extends gpui-mobile's `GpuiInputActivity`, which is vendored under
`android/app/src/main/java/dev/gpui/mobile/`, and adds soft-keyboard height
reporting.

Push uses the UnifiedPush connector library
(`org.unifiedpush.android:connector`), which Gradle fetches from Maven
Central. When a push arrives and the app is not running,
`im.caelum.app.ConnectionService` loads the Rust library and runs the
account without the UI (`crates/caelum-android/src/wake.rs`) for 30
seconds after the last push. If the app is opened meanwhile, that run stops
before the UI starts the account.

TLS trusts the certificate authorities Android lists in its trust store,
read once per process through `im.caelum.app.TrustStore`: the system's,
less any the user turned off, and those the user installed. Elsewhere
Anemo asks the platform's verifier (`rustls-platform-verifier`), which
on Android is not used: it downloads revocation lists during the
handshake, and those can be megabytes. Anemo loads the lists of the
certificates it meets after the handshake instead, once a day, and checks
against those it has (`crates/caelum-core/src/tls/revocation.rs`).

### iOS

The app runs on iPhones and iPads from iOS 12 on, so also on an iPhone 5s. You
need a Mac with Xcode and its iOS platform, CMake, and the Rust targets:

```sh
brew install cmake pkgconf
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
scripts/build-ios.sh              # target/ios/anemo-release.ipa, for devices
scripts/build-ios.sh --simulator  # target/ios/simulator/Anemo.app, a debug build
scripts/run-ios-simulator.sh shot.png  # starts that one and takes a picture of it
```

The two for the simulator need a Mac with Apple silicon.

The `.ipa` is not signed, and iOS installs only what is. A tool that signs apps
with your Apple ID as it installs them, such as AltStore or Sideloadly, takes it
as it is. With a free Apple ID, an app has to be signed again every seven days.

`minimum` in `scripts/build-ios.sh` is the oldest version of iOS the app is for.
Apple's store takes none below 15. The system's libraries are those of the
newest iOS when the app is built, and it would not start where a function of
them is missing, so `scripts/check-ios-symbols.py` looks each one up in Apple's
headers as part of the build. Simulators on a Mac with Apple silicon begin at
iOS 14: what is done differently before that (`available!` in
`crates/caelum-ios` and `patches/gpui_platform_ios`) takes a device to try.

### Web

Anemo also runs in the browser, as a static page with a WebAssembly module, on
GPUI's web platform (WebGPU, or WebGL2 where the browser has no WebGPU). The
accounts run in the page, with matrix-sdk's IndexedDB stores.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <wasm-bindgen's version in Cargo.lock> --locked
scripts/build-web.sh            # debug build in target/web/anemo
scripts/build-web.sh --release  # the same, optimised for size
python3 -m http.server -d target/web/anemo 8000   # then open http://localhost:8000
```

The script stops with the version to install when `wasm-bindgen` does not
match `Cargo.lock`. It copies the bundled Inter fonts into `fonts/`
and downloads Noto Sans Regular for fallback and Noto Sans Mono for code
from a pinned commit of the Noto project. It checks the downloads against
their SHA-256 hashes. The page loads these fonts before the app starts.
The browser supplies emoji, Chinese, Japanese and Korean. The script also
downloads Noto fonts for other scripts and symbols (about 8 MB), which the
page gets one by one when text needs them.

The directory needs nothing but a static web server. Serve it from an origin of
its own, as what a page keeps in the browser goes by origin, and over https:
browsers show notifications only to secure pages, and Matrix sign-in
services accept web apps only from https pages. Debug builds use the
`web-dev` profile, without DWARF, which would make the module gigabytes
large. `.cargo/config.toml` gives the module an 8 MiB stack: matrix-sdk's
futures overflow the default 1 MiB in debug builds, which corrupts memory
rather than failing cleanly.

The servers must answer requests from the page's origin (CORS). Matrix
homeservers and the Matrix Authentication Service do.

The page can be installed as an app where the browser offers that
(`manifest.webmanifest`). Serve that file as `application/manifest+json` or
JSON. On an iPhone or iPad, choose **Add to Home Screen** in Safari's share
menu: only there does Safari give a web app push. An app on the Home Screen
has storage of its own, so sign in there rather than in the tab.

For push, the page registers a service worker (`sw.js`, next to the page) for
each account, at `push/<account>/`. Serve `sw.js` as JavaScript from the
page's own origin. The worker holds the backend without the UI
(`crates/caelum-web-wake`), a module of its own that the browser downloads
once per build (about 8 MB compressed) and keeps. It runs an account only
while no tab does: tabs and workers take turns through a web lock.

Anemo pushes through the gateway that `index.html` names in
`<meta name="push-gateway">`: a `caelum-push` server with
`CAELUM_PUSH_HTTP` set, reachable over https, by default
`https://push.caelum.im`. Without that line, it has no push.

#### Canary builds

The latest commit on `main` that passed CI is at
[canary.app.anemo.im](https://canary.app.anemo.im), as a release build.
The workflow `canary.yml` puts it there after each run of `ci.yml`, or when
started by hand. It is a Cloudflare Worker with static files, set up in
`deploy/canary`. Cloudflare takes no file over 25 MiB, so `prepare.js`
compresses the modules before they go there, and `worker.js` serves those.

The workflow's token (`CLOUDFLARE_API_TOKEN` in the environment `canary`) may
change all of the account's Workers, and their domains too: each deployment
sets the domain that `cloudflare.config.ts` names at its commit, and detaches
any other. To deploy by hand, from a computer signed in with `cf auth login`:

```sh
scripts/build-web.sh --release
cd deploy/canary && npm ci --ignore-scripts
node prepare.js
npx cf deploy
```

## Running

- Data lives in the platform data directory:
  - Linux: `~/.local/share/anemo`
  - macOS: `~/Library/Application Support/anemo`
  - Windows: `%APPDATA%\anemo`
  - Android and iOS: app-private storage
  - Browser: the site's IndexedDB (`anemo-files`, and matrix-sdk's databases
    beside it). Clearing the site's data signs every account out. The page
    asks the browser to keep it when space runs short; browsers grant that to
    sites people use, or ask.
- Set `ANEMO_DATA_DIR` to use another directory. This is
  handy for a second profile or for testing.
- Set `RUST_LOG=info` (or `debug`) for logs on desktop. On Android, run `adb
  logcat -s anemo`. In the browser, logs go to the developer
  console.
- For push on Android, install a UnifiedPush distributor, such as
  [ntfy](https://ntfy.sh), before or after signing in; the app uses the one
  set as default, or asks which one when there are several. A distributor may
  change the endpoint it gives at any time. While the app is closed, it then
  starts the account in the background to tell its server.
- For push in the browser, allow notifications when it asks, at the first
  click in the app. There is no distributor to install.

## Project layout

```
apps/anemo/
  desktop/          the program for Linux, macOS and Windows
  android/          the Android library, manifest and resources
  ios/              the program for iOS, its Info.plist, icon and launch screen
  web/  web-wake/   the modules of the page and of its service worker
  icons/
crates/
  caelum-core/      the app's name and ids, the chat model, the backend bridge,
                    storage and secrets
  caelum-matrix/    the backend (matrix-sdk + matrix-sdk-ui)
  caelum-emoji-runs/ which parts of a text are emojis, for GPUI on macOS and Windows
  caelum-call/      voice and video calls: WebRTC, LiveKit, their sound and pictures
  caelum-audio/     playing audio and recording voice messages on the desktop
  caelum-camera/    pictures from the camera and of the screen on the desktop
  caelum-image/     decoding pictures, sized for the screen
  caelum-video/     video decoding and playback for the desktop
  caelum-translate/ translating messages on the device
  caelum-ui/        GPUI views and app state; `--features demo` adds sample data
  caelum-desktop/   what the program does on Linux, macOS and Windows
  caelum-ios/       what the program does on iOS
  caelum-native/    what those two share: sound, video, Apple's notifications
  caelum-android/   what the library does on Android (android_main)
  caelum-web/       what the page does, with index.html and the service worker
  caelum-web-wake/  what the service worker runs to read a pushed message, and
                    to decline a call from its notification
android/            Gradle project that packages the APK
docs/               the compatibility list
patches/            crates patched for Anemo; each has a README on why, and a
                    `.patch` with every change
scripts/            builds, checks and live tests
```

The programs in `apps/anemo` do two things: they say which app they are, with
`caelum_core::start_app` and the `BACKEND` of `caelum-matrix`, and call into the
other crates. `caelum_core::app()` then gives these the app's name, identifiers,
accent and logo (`caelum-core/src/app.rs`). Only the programs depend on
`caelum-matrix`: the other crates do without it.

Each account's backend runs on a shared tokio runtime and talks to the UI
over channels: commands go in and events come out. GPUI never blocks on the
network. In the browser, where there are no threads, the backends run as
tasks on the page's event loop; `caelum_core::rt` and `caelum_core::fs`
give both builds the same tasks, timers and files.

Commands and events come in groups (`MessageCommand`, `RoomEvent`, …, in
`caelum-core/src/command.rs` and `event.rs`), and `caelum-matrix` has a
module per group in `src/commands/`.

In `caelum-ui`, `state.rs` with the modules in `state/` holds the accounts
and conversations, and `app.rs` with those in `app/` draws them. An account's
state is grouped by what it is about, as in `account.rooms`. State that
belongs to the open conversation goes in `OpenConversation`
(`app/open.rs`), which is forgotten as a whole when another one opens.

Calls are split in two. The backend does the signalling and tells the UI how to connect (`CallCommand` and `CallEvent`). The UI's state
(`state/calls.rs`) then runs the call with `caelum-call`: on
[str0m](https://github.com/algesten/str0m) with Opus and VP8 on the desktop,
Android and iOS, on the browser's own WebRTC on the web, and with the
microphone, speakers, camera and screen the platform gives it as a
`CallDevice`.

### Vendored crates

`patches/NAME/` is what Cargo builds: the upstream release named in
`patches/upstream.json`, less the files we do not build, with
`patches/NAME.patch` applied. `scripts/vendor.py check` tells whether that
holds, and CI runs it. To change a crate, edit its tree and run
`scripts/vendor.py diff NAME`; to move to another version, set it in
`upstream.json` and run `scripts/vendor.py apply NAME`.

`cargo test --workspace` leaves the crates' own unit tests out, and cargo-deny
their advisories. `scripts/vendor.py test NAME` runs the first, which the
workflow `patches.yml` does whenever something in `patches/` changes, and
`scripts/vendor.py advisories` asks [OSV](https://osv.dev) for the second,
which `dependencies.yml` does each week. An advisory that our patch fixes goes
under `fixed` in `upstream.json`.

### Why the GPUI versions are pinned

gpui-mobile (pinned to a git revision) depends on the official `gpui =0.3.0`.
gpui-base **1.0.0** and gpui-icons **0.11.0** are built against that exact
GPUI, so all of them are pinned with `=`. Moving any of them means moving
gpui-mobile, `gpui`, `gpui_platform` with the `gpui_platform_*` crates and
`gpui_renderer_wgpu` (vendored in `patches/`), gpui-base and gpui-icons
together. `cargo tree -i gpui` must show a single version.

## Development

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p caelum-ui --features demo --all-targets -- -D warnings  # and the screenshots
cargo clippy --target wasm32-unknown-unknown -p anemo-web -p anemo-web-wake \
  -p caelum-web -p caelum-web-wake -p caelum-ui -p caelum-call -p caelum-matrix \
  -p caelum-core -- -D warnings
cargo test --workspace
# For Android (needs the NDK and cargo-ndk):
cargo ndk -t arm64-v8a -P 26 clippy -p anemo-android -p caelum-android \
  --profile android-dev -- -D warnings
scripts/check-android-java.py   # Java and Rust agree on the native methods
scripts/check-layout.py         # the interface uses the shared sizes and edges
scripts/licenses.py check       # the licenses screen lists what Anemo is built from
scripts/check-signoff.py        # the branch's commits are signed off (see CONTRIBUTING.md)
cargo deny check advisories sources  # no crate has a known vulnerability
scripts/vendor.py advisories    # nor has one in patches/, which that leaves out
scripts/vendor.py test          # the unit tests of the crates in patches/
# The tests against real servers, which it starts in Podman or Docker:
scripts/test-live.sh            # or some of: matrix oauth livekit
# By hand, Matrix tests against a server need one with open registration, such as a
# local Synapse with enable_registration_without_verification (and, for the
# push test's gateway on this machine, ip_range_whitelist: ["127.0.0.0/8"],
# for following threads and for messages from while signed out
# experimental_features: {msc4306_enabled: true, msc3814_enabled: true}, and
# for a status from another app include_profile_updates_in_sync: true, and for
# signing in another device login_via_existing_session: {enabled: true}, and
# for messages to send later max_event_delay_duration: 365d).
# Some need its administrator's name in CAELUM_TEST_ADMIN, with the password
# anemo-test-password, and mail sent to 127.0.0.1:8025:
CAELUM_TEST_HOMESERVER=http://localhost:8008 cargo test -p caelum-matrix --test e2ee -- --ignored
# Presence with sliding sync (MSC4559) and choosing who sees it (MSC4495), which
# Synapse does not have, with a server that does, such as Palpo built with
# --features unstable-msc4559, its rc_login off:
CAELUM_TEST_PRESENCE_HOMESERVER=http://localhost:8048 cargo test -p caelum-matrix --test e2ee -- --ignored the_sync_tells those_the_user_chose
# Whether this computer's graphics card decodes H.264, and the same as the processor:
cargo test -p caelum-video -- --ignored graphics_card
# Take screenshots into target/screenshots (renders offscreen with demo data; needs Vulkan):
cargo run -p caelum-ui --features demo --example screenshots -- target/screenshots
```

`git config core.hooksPath scripts/hooks` has Git check the formatting and run
the first Clippy command before each push; `git push --no-verify` skips that.

### Live tests

`scripts/test-live.sh` runs all the tests below against throwaway servers on
loopback, and stops them afterwards. The workflow `live.yml` does so every
night, and opens an issue when they fail. The rest of this section says what they cover, and how to set the
servers up by hand.

#### Matrix sign-in

`crates/caelum-matrix/tests/oauth.rs` signs in with the browser against a
Synapse that delegates sign-in to the
[Matrix Authentication Service](https://github.com/element-hq/matrix-authentication-service)
(MAS). A cookie-keeping HTTP client fills in MAS's sign-in and consent
pages. The test then waits for the access token to expire, checks that
the refreshed tokens were saved, restores the session and signs out.
Another test signs in with a code, which the same client enters on MAS's
device page, then allows or declines. To set it up with Podman:

1. Run PostgreSQL for MAS, for example `postgres:17-alpine` with
   `--network host -e PGPORT=5433` and `-c listen_addresses=localhost`.
2. Write a config with `mas-cli config generate`. Bind it to loopback, set
   `http.public_base` and `http.issuer` to `http://localhost:8080/`, point
   `database.uri` at PostgreSQL, set `matrix.homeserver: localhost` and
   `matrix.endpoint` to Synapse, and set `experimental.access_token_ttl: 60`
   so the token expires during the test.
3. Give Synapse (here on port 8018) a `matrix_authentication_service`
   section with `enabled: true`, the MAS `endpoint` and the same `secret`,
   turn off `enable_registration`, and set
   `experimental_features: {msc4108_enabled: true, msc4388_mode: open}`,
   which signing in other devices with a QR code needs, over the older and
   the newer secure channel, and `public_baseurl` to Synapse's address, from
   which it makes that of the older one.
4. Run `mas-cli database migrate`, then `mas-cli server`, both with
   `--network host`, then
   `mas-cli manage register-user --yes -p anemo-test-password oidcuser`.

```sh
CAELUM_TEST_OAUTH_HOMESERVER=http://localhost:8018 \
  CAELUM_TEST_HOMESERVER=http://localhost:8008 \
  cargo test -p caelum-matrix --test oauth -- --ignored
```

`CAELUM_TEST_HOMESERVER` (a server without MAS) is only needed by the test
that expects a refusal there.

#### Calls

`crates/caelum-matrix/tests/calls.rs` has two accounts call each other with
made-up sound and pictures, through a [coturn](https://github.com/coturn/coturn)
relay that Synapse names (`turn_uris` and `turn_shared_secret`), and three
people meet in a room through [LiveKit](https://github.com/livekit/livekit)
with [lk-jwt-service](https://github.com/element-hq/lk-jwt-service), which
gives Matrix users their tokens.
`crates/caelum-call/tests/livekit.rs` needs LiveKit alone. These servers take
some setting up: `scripts/test-live.sh` with `matrix` or `livekit` starts them and says where they are.

#### Cameras through PipeWire

One test of `caelum-camera` needs a PipeWire server with a camera. Where
yours has none, GStreamer's test pattern can stand in for one:

```sh
gst-launch-1.0 videotestsrc is-live=true ! video/x-raw,format=YUY2,width=640,height=480 ! \
  pipewiresink mode=provide stream-properties='props,media.class=Video/Source'
cargo test -p caelum-camera -- --ignored camera
```

#### Sharing the screen on Linux

`scripts/try-screen.py` runs a command where a desktop seems to share its
screen, with a portal and a PipeWire server of its own, for a few more tests:

```sh
scripts/try-screen.py cargo test -p caelum-camera -- --ignored screen --test-threads=1
scripts/try-screen.py cargo test -p caelum-desktop -- --ignored screen
```

## Known limitations

- **Encryption:** in the browser, scanning a QR code needs a page served over
  HTTPS or from localhost. On Linux, the cameras of some newer laptops, made
  for libcamera, need PipeWire with its libcamera plugin.
- **Calls:** tried with Element Web and Element X, besides Anemo itself. A call
  goes on when the device moves to another network, such as from Wi-Fi to
  mobile data, after a few seconds without sound. In calls between two that do
  not go through a media server, a shared screen takes the place of your
  camera until you stop, unless the other side's app can show both, as Anemo
  and Element's legacy calls can. How long a past call took is left out of the
  conversation where the other client does not say when it ended.
  - **Other clients:** where your homeserver has a media server, calls between two go
    through it as well, as in Element X, so someone whose client has only the
    older calls (`m.call.invite`) does not ring. For them, and where there is no
    media server, one-to-one chats offer legacy calls as well, which Element X
    cannot answer. People who are in a call by a sticky event alone (MSC4354)
    are seen only if your homeserver supports those. Group calls in encrypted
    rooms need, on the web, a browser that lets pages encrypt what they send
    (`RTCRtpScriptTransform` or `createEncodedStreams`), as current ones do.
  - **Web:** where the browser shows no buttons on notifications, a call can
    only be answered or declined in the app. Browsers on phones do not let
    pages share the screen, so the button is missing there.
    Which sound goes out with a screen is up to the browser: Chromium has it,
    and where it cannot leave out the voices of the call, only that of a
    shared tab. Firefox and Safari have none.
  - **Desktop:** sharing the screen needs macOS 14 or later, or on Linux a
    desktop with the ScreenCast portal and PipeWire, as GNOME and KDE have.
    What plays goes out with it: all of the computer's with a whole screen,
    and only the program's with its window. On Linux a window goes out without
    sound, as the portal does not say whose it is, and on Windows it needs
    version 2004 of Windows 10 or later.
  - **Android:** a call answered on a locked phone starts with sound only.
    Pictures, and your camera, need the phone unlocked. Until the app may use
    the microphone, answering asks to unlock it too. A shared screen goes out
    with what other apps play from Android 10 on, where they allow it.
- **Live locations:** on Android, sharing yours goes on once you close the app
  only if you let Anemo know where you are "all the time". Otherwise, and in
  the browser, where the page has to stay open, closing it early leaves others
  with the last place, and sharing goes on when it opens again.
- **Your location on the desktop** comes from the system: GeoClue on Linux,
  where it has to be installed, with an agent for it running (a program that
  says which apps may know; not every desktop starts one), and the location
  services of macOS and Windows, which have to be turned on. Many computers
  only know it roughly.
- **Search** reaches back about three months, less in very busy rooms. Further
  back you start it for one room at a time, or let Anemo load the
  whole history of your rooms in the background, which takes data, space and
  maybe days. Of a room with more than 100,000 messages (20,000 on phones and
  in the browser) it loads the newest ones.
- **Notifications:** without a UnifiedPush distributor there is no push: on
  Android, the app then offers to stay connected while it is closed, which
  uses more battery; otherwise notifications come only while it runs, and
  removing it from the recent apps quits it. Until its battery limits are
  lifted, Doze may delay messages. On Wayland, clicking a notification may not
  bring the window forward, as the compositor decides. A desktop without a
  tray, such as GNOME without an extension, shows no icon for the app while
  its window is closed: start the app again to open it. Of the
  messages from while the phone was off, at most the last ten of each room
  notify.
- **Media:** only one audio message plays at a time. A video plays while it
  downloads if it is an MP4 file with its index at the start and was sent
  without encryption; others download whole first, as they all do in the
  browser. (Only the whole of an encrypted file shows that nobody changed it.)
  On desktop the graphics card helps with H.264 videos larger than 720p, where
  its driver can: with Vulkan's video extensions on Linux and Windows, with
  VideoToolbox on macOS. The processor decodes all others (HEVC, VP9 and AV1
  among them), so a large one of those may drop pictures on a slow computer.
  The picture viewer shows a picture of more than 128 megapixels (64 on
  phones and in the browser) with less detail when zoomed in; opening it in
  another app shows all of it. Desktop plays Opus, Vorbis, MP3, AAC (in MP4),
  FLAC and WAV. Downloaded media is kept for 14 days. On Android, saved files
  go to Downloads (on Android 8 and 9, the app's own downloads folder), as
  there is no dialog to choose where.
- **App lock:** it hides the window and encrypts nothing. Someone who can change
  the files in the app's data directory can take it away by removing
  `app-lock.json`, which is also the way back in with a forgotten password. If
  that file is damaged, the app stays locked until the device unlocks it or the
  file is restored or removed. Locking stops audio that plays, and drops a voice
  message being recorded. While locked, the app stays connected, notifications
  still show messages and take replies unless you hide them, and a call goes on.
  During a call, the app locks only once you come back to it.
- **Android secrets:** the Keystore key does not leave the device. If the
  app's data is moved to another device, its accounts must sign in again.
- **Android TLS:** the app trusts the certificate authorities Android does,
  user-installed ones included. Whether a certificate was revoked is checked
  against the lists its issuers publish, as they were up to a day ago. The
  first connection to a server does not wait for them, so a revoked
  certificate is refused from the second one on, and a connection that is
  already open stays open. If a list cannot be loaded, the certificate counts
  as good.
- **Composer on phones:** Enter starts a new line, as in most phone chat apps;
  use the Send button to send.
- **iOS:** new, and tried only in a simulator so far, not on a device with an old
  iOS. It lacks what needs the camera (QR codes and your picture in a call, where
  you still see the others'), sharing where you are, unlocking the app with Face
  ID or Touch ID, and sharing into the app from others. iOS halts an app soon
  after you leave it, unless a call or a recording goes on, so messages
  notify only while it is open. One picture or video can be picked at a time.
  The processor decodes all videos, so a large one may drop pictures on an old
  device. Saved files go to the app's folder in Files. The app's data stays out
  of the device's backups: on a new device, sign in again.
- **Android debug builds:** wgpu's debug object labels are switched off (see
  `Cargo.toml`), because they crash the emulator's Vulkan driver.
- **Web:** while no tab is open and a passphrase locks the accounts,
  notifications say only that there is a message, not from whom or what it
  says. They come only while the browser runs, which on phones is up to the
  system. Hidden notifications count the messages of each account apart where
  service workers show them. Whenever no tab is open, passphrase or not, one the
  app cannot fetch counts too. Browsers without service workers or push, and
  some private windows, notify only while a tab is open. Safari on iPhone and
  iPad gives push only to web apps on the Home Screen, where the app can be added. Unless you set a
  passphrase, passwords, tokens and store keys are kept unencrypted in the
  site's IndexedDB, where anyone with the browser profile can read them. The
  passphrase does not cover the addresses of your accounts, unsent drafts, the
  names of your folders and the addresses of the conversations that are in them
  or closed, or whose new messages a hidden notification counts, nor does it
  keep out scripts running on the same origin while the app is open; serve the app from an origin of its own. Browsers let only pages
  served over HTTPS or from localhost record voice messages. Files to send are
  read into memory, and saved files go to the browser's downloads.

## License

Anemo is licensed under the
[GNU Affero General Public License v3.0 or later](LICENSE), with an additional
permission under its section 7, the
[App Store Distribution Exception](LICENSE-EXCEPTION.md), which allows
distributing it through app stores. Contributions come under the same terms:
see [CONTRIBUTING.md](CONTRIBUTING.md). The exception does not change the
licences of the third-party material below.

"About", in the settings and on the sign-in page, shows these and the licences
of everything Anemo is built from. They are collected in
`apps/anemo/licenses.json`: run `scripts/licenses.py` after changing
dependencies. Android libraries, bundled fonts and other things Cargo does not
know of are listed in that script by hand.

gpui-mobile offers Apache-2.0 among its licences, and we use it under
[that one](android/app/src/main/java/dev/gpui/mobile/LICENSE-APACHE):
the crate in `patches/gpui-mobile`, whose changes its `README.caelum.md` lists,
and the vendored `GpuiInputActivity.java`, `GpuiPathPicker.java` and
`GpuiClipboard.java`. The changes to `GpuiInputActivity.java` are described in
the header of that file; the other two are unchanged.
Messages are translated with the models of
[Firefox Translations](https://github.com/mozilla/translations) (MPL-2.0), which
Anemo downloads from Mozilla and checks against the hashes in
`crates/caelum-translate/models.json` (`scripts/translation-models.py` renews
them). The language of a message is told by
[fastText's model](https://fasttext.cc/docs/en/language-identification.html)
(CC BY-SA 3.0), which is in the desktop and Android builds.
Icons are from [Lucide](https://lucide.dev) (ISC licence), embedded through
[gpui-icons](https://github.com/karyalabs/gpui-icons) (MIT).
All builds bundle [Inter 4.1](https://github.com/rsms/inter/releases/tag/v4.1)
([SIL Open Font License 1.1](crates/caelum-ui/assets/inter/LICENSE.txt))
for the interface and
[Noto Sans Symbols 2](https://github.com/notofonts/symbols)
([SIL Open Font License 1.1](crates/caelum-ui/assets/symbols/LICENSE.txt))
for symbols the system lacks.
Emoji look the same on every platform unless you choose the system's own: all builds, the web's too, bring the
pictures of [Twemoji](https://github.com/jdecked/twemoji), Copyright 2014–2021
Twitter and 2022–present Jason Sofonia & Justine De Caires
([CC-BY 4.0](crates/caelum-ui/assets/twemoji/LICENSE.txt)), in a font from
[colour-fonts](https://github.com/reupen/colour-fonts) that
`scripts/twemoji-font.py` changes slightly. The system's font stands in for
emoji newer than Twemoji's (Unicode 17). The web build serves
[Noto Sans, Noto Sans Mono and Noto fonts for other
scripts](https://github.com/notofonts) (SIL Open Font License 1.1), with their licence, which `scripts/build-web.sh` downloads.
