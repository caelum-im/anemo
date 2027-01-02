# The texts of the interface, in English. The other files here are its
# translations: see README.md beside them.

## Used in many places

cancel = Cancel
back = Back
back-to-conversation = Back to the conversation
delete = Delete
delete-ask = Delete…
save = Save
reply = Reply
join = Join
leave = Leave
accept = Accept
decline = Decline
try-again = Try again
undo = Undo
# Between two ways to do something, such as to sign in.
or = or
close = Close
clear = Clear
loading = Loading…
load-more = Load more
settings = Settings
sign-out = Sign out
sign-in-again = Sign in again
threads = Threads
notifications = Notifications
you = You
members = { $count ->
    [one] 1 member
   *[other] { $count } members
}
replies = { $count ->
    [one] 1 reply
   *[other] { $count } replies
}
presence-online = Online
presence-away = Away
presence-busy = Busy
presence-offline = Offline
hide = Hide
create = Create
name = Name
rename = Rename
copy-link = Copy link
report = Report
emoji = Emoji
more = More
start-chat = Start a chat
go-to-day = Go to a day
ask-to-join = Ask to join
unpin = Unpin
not-sent = Not sent
send = Send
about = About { $app }
about-version = Version { $version }
new-space = New space
new-subspace = New subspace
creating = Creating…
browse-public-rooms = Browse public rooms
location = Location
connecting = Connecting…
mute = Mute
video-call = Video call
voice-call = Voice call
answer = Answer
scan-qr-code = Scan a QR code
reason = Reason
joined = Joined
server = Server
search = Search
custom-emoji = Custom emoji
new-pack = New pack
stickers = Stickers
change-pack = Change pack
identity-changed-since-verified = { $name }'s identity changed since you verified them.
could-not-open-file = Could not open the file: { $error }
reason-optional = Reason (optional)
could-not-save-file = Could not save the file: { $error }
encryption = Encryption
verification = Verification
every-new-message = Every new message
messages-mention-keywords = Messages that mention you or one of your keywords
show = Show
pictures-load-read = Pictures load as you read
manage = Manage
name-you = { $name } (you)
invite = Invite
optional = Optional
what-it-is-about = What it is about
use-picture = Use as picture
could-not-open-picture = Could not open the picture: { $error }
ban = Ban
remove = Remove
message-them = Message
stop-ignoring = Stop ignoring
role-moderator = Moderator
stop = Stop
share-location = Share a location
new-passwords-not-match = The new passwords do not match.
turn-on = Turn on
change-password = Change password
turn-off = Turn off
copied = Copied
go-conversation = Go to a conversation
keyboard-shortcuts = Keyboard shortcuts
send-later = Send later
add = Add
add-picture = Add a picture
change-picture = Change picture
saving = Saving…
and-more = And { $count } more.
open = Open
topic = Topic
choose-picture = Choose a picture
unknown = Unknown
previous-picture = Previous picture
next-picture = Next picture
zoom-in = Zoom in
zoom-out = Zoom out
show-whole-picture = Show the whole picture
stay-connected = Stay connected
sign-in = Sign in
new-password = New password
two-digit-code = Two-digit code
continue = Continue
# An example of a recovery key: letters and numbers that mean nothing.
recovery-key-example = EsTx xxxx xxxx … or your passphrase
verify = Verify
open-again = Open again

## Days. The signs that start with % stand for: %A the day of the week, %a the
## same in short, %B the month, %b the same in short, %-d the day of the month,
## %Y the year.

today = Today
yesterday = Yesterday
date-long = %A, %B %-d
date-long-year = %B %-d, %Y
date-short = %b %-d
date-short-year = %b %Y
# When something happens, in the middle of a sentence, such as "goes out
# tomorrow at 9:00".
at-today = today at { $time }
at-tomorrow = tomorrow at { $time }
at-day = on { $day } at { $time }

## The list of conversations

list-not-joined = Not joined
list-requests = Requests
list-favourites = Favorites
list-direct = Direct messages
list-rooms = Rooms
list-low-priority = Low priority
list-home = Home
list-all = All
list-only-unread = Unread
list-find = Find a conversation
clear-search = Clear the search
list-new = New conversation
list-join-room = Join or create a room
list-no-matches = No matches
list-no-matches-about = No conversation here is called “{ $query }”.
list-all-read = All read
list-all-read-about = No conversation here has unread messages.
list-low-empty = Nothing in low priority
list-low-empty-about = Give a conversation low priority from its menu to find it here.
list-loading = Loading conversations
list-offline = You are offline
list-offline-about = Your conversations show here once you are connected.
list-signed-out-about = Sign in again to see your conversations.
list-empty = No conversations yet
list-no-messages = No messages yet
list-wants-chat = Wants to chat with you
list-invited-by = { $name } invited you
list-invited = You are invited
list-mentioned = { $name }, mentioned you
list-unread = { $name }, unread
sidebar-spaces-rooms = All the space's rooms
sidebar-none-spaces-rooms-yet = None of this space's rooms yet
sidebar-open-spaces-rooms-grid = Open the space's rooms from the grid above, and join the ones you want.
sidebar-start-someone-join-room = Start one with someone, or join a room by its address.
sidebar-stay-connected-close-otherwise = Stay connected when you close { $app }? Otherwise you miss new messages until you open it again.
sidebar-not-now = Not now
sidebar-server-signed-device-out = Your server signed this device out. Sign in again to go on.
sidebar-account-came-backup-sign = This account came from a backup. Sign in to use it on this device.
sidebar-server-suspended-account-read = Your server suspended this account. You can read, but not write or join rooms, until its administrators lift that.
sidebar-server-locked-account-nothing = Your server locked this account. Nothing comes in or goes out until its administrators unlock it.
sidebar-whom-contact = Whom to contact
sidebar-server-says = Your server says: { $text }
listed-news = { $count ->
    [one] Someone on a list you follow is in a room you moderate.
   *[other] { $count } people on lists you follow are in rooms you moderate.
}
sidebar-sign-out-device-forgets = Sign out of { $user }? This device forgets the account and its messages.
account-menu-others = { $name }. Account menu and other accounts
account-menu = { $name }. Account menu
sidebar-a-space-in = { $name }, a space in { $outer }
sidebar-space = { $name }, a space
sidebar-review-request = Review request from { $name }. { $preview }
# "count" messages mention the user.
rail-for-you = { $name }, { $count } for you

## Searching messages, in one conversation or in all

search-hint = Words to find
search-here = This conversation
search-everywhere = All conversations
search-all = Search messages
search-all-for = Search messages for “{ $query }”
search-all-about = Finds messages in all your conversations, encrypted ones too.
search-all-nothing = No message with “{ $query }” was found.
searching = Searching…
search-failed = The search failed: { $error }
search-results = { $count ->
    [one] 1 result
   *[other] { $count } results
}
# Read out by screen readers. "sender" may be a name, or such as "Ann in Book
# club".
search-show = { $sender }: { $text }. Show in the conversation
# After the name of who wrote a message: the conversation it is in.
search-in = in { $place }
search-reach-loaded = Searched the messages this device has loaded.
search-reach-filling = Searched the messages this device has loaded. It is still loading those of the last three months.
search-reach-months = Searched the messages of about the last three months, or less in very busy rooms.
# "thousands" is 20 or 100.
search-reach-newest = Searched about the newest { $thousands },000 messages of this chat.
search-reach-everything = Searched all messages of your chats, but for the oldest of very long ones.
search-searched-whole-conversation = Searched the whole conversation.
search-searching-older-messages = Searching older messages…
search-searching-older-messages-now = Searching older messages, now at { $day }…
search-searched-back = Searched back to { $day }.
search-loading-messages-back = Loading the messages back to that one…
search-message-no-longer = That message is no longer there.
search-search = Search { $name }
search-loading-older-messages = Loading older messages…
search-older-messages = Search older messages
search-no-messages-match = No messages match
search-no-matches-far = No matches so far
search-no-matches-loaded-messages = No matches in loaded messages
search-looking-further-back-matches = Looking further back. Matches show here as older messages load.
search-no-results-available-history = No results for “{ $query }” in the available history.
search-choose-search-older-messages = Choose “Search older messages” to look further back.
search-no-results = No results for “{ $query }” in { $name }.
search-results-show-type-choose = Results show as you type. Choose one to see it in the conversation.

## Pages in the place of a conversation

back-to-conversations = Back to the conversations
page-failed = Couldn’t load the list: { $error }

## The menu of a conversation in the list

row-move-up = Move up
row-move-down = Move down
row-add-favourite = Add to favorites
row-remove-favourite = Remove from favorites
row-low-priority = Low priority
row-normal-priority = Back to normal priority
row-mark-read = Mark as read
row-mark-unread = Mark as unread
notify-default = Default
notify-all = All messages
notify-mentions = Mentions only
notify-off = Off
leave-room = Leave { $name }…
leave-chat = Leave this chat…
leave-room-ask = Leave { $name }? You will stop getting its messages.
leave-chat-ask = Leave your chat with { $name }? You will stop getting their messages.
leave-forgotten = The earlier ones go too, on all your devices.

## Folders in the list, and closing a conversation

# Leads to the folders to choose from.
row-move = Move to
row-move-out = Take out of the folder
row-close = Close chat
chat-closed = Closed { $name }. A new message brings it back, and searching for it finds it.
chat-closed-muted = Closed { $name }. As it is muted, it comes back once you search for it and open it.
folder-new = New folder
folder-rename = Rename folder
# An example of a folder's name.
folder-name-hint = Family
folder-delete = Delete folder
folder-delete-ask = Delete the folder “{ $name }”?
folder-close-chats = Close all chats in it
# What becomes of the chats, with that ticked and without.
folder-close-chats-on = They leave the list, but are not deleted.
folder-close-chats-off = They go back to the rest of the list.
# Read out by screen readers.
folder-open-label = { $name }, open folder
folder-closed-label = { $name }, closed folder
folder-unread-label = { $name }, closed folder, unread

## Above the messages

header-thread = Thread
header-identity-changed = Identity changed
header-call = Call
header-search = Search this conversation
header-follow-thread = Notify me of replies in this thread
header-unfollow-thread = Stop notifications for this thread
side-info = Info
# The pictures and files of a conversation, beside its info.
side-files = Media
files-others = Files
files-voice = Voice message
files-save = Save the file
files-earlier = Look further back
files-looking = Looking further back…
files-recent = From the messages loaded so far.
files-all = That is all of them.
files-no-pictures = No pictures or videos were sent here.
files-none = No files were sent here.
files-no-recent-pictures = No pictures or videos in the messages loaded so far.
files-none-recent = No files in the messages loaded so far.
members-find = Find a member
members-none = Nobody here is called “{ $query }”.
side-members = Members
members-loading = Loading members…
header-show-members = Show the member list
header-hide-members = Hide the member list
header-server-notices = Notices from your server
header-details = { $name }: details

## A conversation

offline = You are offline.
offline-because = You are offline: { $reason }.
typing-one = { $a } is typing…
typing-two = { $a } and { $b } are typing…
typing-three = { $a }, { $b } and { $c } are typing…
typing-many = Several people are typing…
new-messages = { $count ->
    [one] 1 new message
   *[other] { $count } new messages
}
new-messages-many = 999+ new messages
new-messages-go = { $messages }. Go to the first
jump-to-newest = Jump to the newest message
invite-chat = { $name } wants to chat with you.
invite-room-by = { $name } invited you to join { $room }.
invite-room = You are invited to join { $room }.
invite-block = Block…
knock-waiting = You asked to join { $room }. You can read and write here once a member lets you in.
knock-cancel = Cancel request
visit-reading = You are reading this room without being in it.
history-loading = Loading history…
messages-loading = Loading messages
# Over the messages: one that is pinned in the room. A press goes to it.
pinned-go = Go to the pinned message by { $name }: { $text }
pinned-hide = Hide the pinned messages until there is a new one
messages-start = This is the start of { $name }
messages-start-room = Say hello, or share something with everyone.
messages-start-chat = Messages you send to { $name } show here.
threads-loading = Loading threads…
threads-empty = No threads yet
threads-empty-about = Choose “Reply in a thread” in a message’s menu to start one.
threads-failed = Couldn’t load threads.
threads-more = Load more threads
pick-conversation = Pick a conversation
pick-conversation-about = Choose one on the left, or press { $shortcut } to find one by name. Alt+↑ and Alt+↓ move through the list.
pick-find = Find ({ $shortcut })
no-account = No account yet
no-account-about = Add an account to start chatting.
invite-refuse-person-or-server = Decline, and see no more invitations from { $name }, or from everyone on { $server }? You can take them again in the settings, under Privacy.
chat-whole-server = The whole server
invite-refuse-person = Decline, and see no more invitations from { $name }? You can take them again in the settings, under Privacy.
chat-only-this-person = Only this person
chat-block-invitations = Block invitations
invite-with-reason = { $text } Their reason: { $reason }
chat-show-reason = Show reason
chat-identity-changed-since-verified = { $name }'s identity changed since you verified them. Verify them again, or withdraw the verification to keep chatting unverified.
chat-server-signed-device-out = Your server signed this device out.
chat-reading-room-without-being = You are reading this room without being in it. Only people invited can join.

## A message

message-new = New messages
message-retry = Not sent. Try again
message-read-by = Read by { $names }
message-not-encrypted = Not encrypted
message-open-thread = Open the thread, { $replies }
message-locked = Couldn’t decrypt this message.
message-locked-help = Show decryption help
message-locked-help-hide = Hide decryption help
message-locked-about = The key may still arrive. If the message stays locked, ask the sender to send it again.
message-verify = Verify this device
message-edited = Edited. Show the edit history
message-history = Edit history
message-edited-mark = (edited)
message-sending = Sending…
message-uploading = Uploading…
message-downloading = Downloading… { $progress }
image-load = Load image
image-loading = Loading image…
image-broken = Cannot display image
show-sticker = Show sticker
show-picture = Show picture
show-video = Show video
show-audio = Show audio
show-file = Show file
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
# Names, such as "Ann, Bo and Cleo".
names-and = { $names } and { $last }
# Names that do not all fit, such as "Ann, Bo and 5 more".
names-more = { $names } and { $count } more
reacted-with = { $names } reacted with { $emoji }
reply-go = Go to the message this answers
reply-go-to = Go to the message by { $name } that this answers
message-couldnt-decrypt-message = Couldn’t decrypt this message. { $label }
message-loading-image = Loading image… { $done }
message-sent-device-owner-not = Sent from a device its owner has not verified, so it may be someone else’s
message-sent-session-not-verified = Sent from a session of yours that is not verified
message-sent-device-not-known = Sent from a device that is not known, or was removed
message-identity-sender-changed-since = The identity of its sender changed since you verified them, so it may be someone else
message-encrypted-device-not-senders = Encrypted by a device that is not its sender’s
message-thread-open = Open thread
message-react = React
message-copy-code = Copy code
message-show-hidden-text = Show the hidden text

## The menu of a message

menu-delete-ask = Delete this message for everyone?
menu-more-reactions = More reactions
menu-react = React { $emoji }
menu-reply-thread = Reply in a thread
menu-who-reacted = Who reacted
menu-edit = Edit
menu-copy-text = Copy text
menu-show-pictures = Show pictures
menu-show-emoji = Show custom emoji
menu-forward = Forward
menu-save-gif = Save GIF
menu-remove-gif = Remove from saved GIFs
menu-save-file = Save { $name }
menu-pin = Pin
menu-translate = Translate
menu-save-file-number = Save file { $number }

## Translating a message

translating = Translating…
translation-downloading = Downloading what this language needs, { $megabytes } MB…
translation-from = Translated from { $language }
translation-hide-label = Hide the translation
translation-unknown = Couldn’t tell which language this message is in.
translation-same = This message is in your language already.
translation-none = There is no translation into your language yet.
translation-download-failed = Couldn’t download what this language needs. Check your connection and try again.
translation-failed = Couldn’t translate this message.

## Writing a message

write-message = Message
write-message-to = Message { $name }
write-thread = Reply in the thread
write-attach = Attach
write-record = Record a voice message
write-nothing = Write a message to send
write-everyone = Everyone here
write-mention = Mention { $name }
write-write = Write { $name }
write-remove = Remove { $name }
files-waiting = { $count ->
    [one] 1 file
   *[other] { $count } files
}

## The bar over what is selected while writing

format-bold = Bold
format-italic = Italic
format-strike = Strikethrough
format-code = Code
format-link = Link
format-quote = Quote
format-color = Color
color-red = Red
color-orange = Orange
color-gold = Gold
color-green = Green
color-blue = Blue
color-purple = Purple
color-teal = Teal
color-violet = Violet
color-rose = Rose
write-replying = Replying to { $name }
write-cancel-reply = Cancel reply
write-editing = Editing your message
write-cancel-edit = Cancel editing
write-remove-file = Remove file
write-spoiler = Send as spoiler
write-spoiler-reason = Reason for the spoiler
write-together = Send as one message
preview = Preview
preview-add = Add a preview of { $site }
preview-loading = Loading the preview of { $site }…
preview-none = { $site } has no preview
preview-remove = Remove preview

## Settings: the pages

page-profile = Profile
page-privacy = Privacy and security
page-sessions = Sessions
page-account = Account
page-device = This device
page-appearance = Appearance
page-data = Data and backup
page-lock = App lock
settings-find = Find a setting
settings-find-nothing = No setting matches “{ $query }”.
settings-name = Your name
settings-meeting-holiday = In a meeting, on holiday…
settings-word-name = A word or a name
settings-anything-like-others-know = Anything you would like others to know
settings-spammers = Spammers
settings-example-org = you@example.org or +44 …

## Settings: the parts of the pages

part-profile = How others see you
part-notifies = What notifies you
part-mobile = Android notifications
pause-mobile = Pause message alerts while active on desktop
pause-mobile-about = Share the time you last used this account in the desktop app with your other devices. Android message alerts resume within a minute of inactivity. Calls still ring.
part-closed = While the app is closed
part-read-receipts = Read receipts
part-encryption = Encryption and recovery
part-key-recipients = Who can read encrypted messages
part-keys = Message keys
part-who-sees = Who sees your availability
part-invitations = Invitations
part-pictures = Pictures and videos
hide-notifications = Hide notifications
hide-notifications-about = Notifications make no sound and say only how many new messages you have, not who wrote or what. Calls still ring, without saying who calls. Applies to all accounts on this device.
part-gif-links = GIF links
gif-links-load = Load automatically
gif-links-about = In encrypted rooms, loading the picture a link leads to tells your homeserver the link. In other rooms, such links always load. Applies to all accounts on this device.
part-ignored = Ignored people
part-lists = Lists of people to keep away from
part-sessions = Where you are signed in
part-signed-out = While you are signed out everywhere
part-sign-out-everywhere = Sign out everywhere
part-addresses = Email and phone
part-password = Password
part-support = Help from your server
part-delete = Delete account
part-theme = Theme
part-accent = Accent color
part-size = Size
part-messages = Messages
part-list = Conversation list
part-clock = Clock
part-emojis = Emojis
part-avatar = Account avatar on this device
part-search = Message search
part-passphrase = Passphrase
part-language = Language
part-backup = Backup
part-screenshots = Screenshots
part-about = About

## Settings: receipts

read-receipts-send = Send read receipts
read-receipts-send-about = People see how far you read, with ticks on their messages
read-receipts-private-about = Your other devices still know what you read; others do not

## Settings: this app

theme-system = Like the system
theme-light = Light
theme-dark = Dark
theme-contrast = High contrast
theme-contrast-about = Text and outlines stand out more
avatar-picture = Your picture
avatar-choose = { $color }, as the account’s avatar
avatar-about = Tells your accounts apart. Only you see it.
messages-roomy = Roomy
messages-compact = Compact
list-names = Names
list-pictures = Pictures and last messages
clock-24 = 24 hours
clock-12 = 12 hours
emojis-twemoji = Twemoji
emojis-system = From the system
size-smaller = Smaller
size-larger = Larger
size-reset = Reset
language-about = What has no translation yet is in English. Messages you translate from their menu come in this language too.
backup-about = Saves your accounts, settings and drafts in one file, sealed with a passphrase of at least 8 characters. Encryption keys are not in it: where you restore it becomes a new device, which you sign in to and which reads earlier messages with your recovery key.
backup-passphrase = Passphrase of the backup
backup-export = Export backup
backup-restore = Restore backup

## The app lock: its settings, and what shows while it is locked

lock-toggle = Lock the app
screenshots-toggle = Black out screenshots
lock-title = The app is locked
lock-password = App password
lock-password-wrong = That is not the app password.
lock-open = Unlock
lock-unlock = Unlock { $app }
lock-device-nothing-set-up = This device has nothing set up to unlock { $app } with, so it opened. Settings, App lock changes this.
lock-lock = Lock { $app }
lock-stop-locking = Stop locking { $app }
lock-password-short = Choose a password of at least { $count } characters.
lock-not-current-app-password = That is not the current app password.
lock-the-lock-is-on = The lock is on.
lock-app-password-changed = The app password is changed.
lock-off = The lock is off.
lock-app-password = your app password
lock-asks-starts-come-back = { $app } asks for { $method } when it starts, and when you come back to it after more than { $seconds } seconds. Notifications still show messages.
lock-cannot-tell-password-nor = { $app } cannot tell you this password, nor set a new one without it.
lock-current-app-password = Current app password
lock-new-app-password = New app password
lock-new-app-password-again = New app password again
lock-black-screenshots-recordings-shared = { $app } is black in screenshots, recordings, shared screens and the recent apps
lock-app-lock-cannot-read = The app lock cannot be read: { $error }. Restore or remove { $path }, then try again.

## About the app

about-license = License
about-app-store-exception = App store exception
about-third-party-licenses = Third-party licenses
about-free-software-use-study = { $app } is free software: you can use, study, share and change it under the GNU Affero General Public License, version 3 or later. An additional permission allows distributing it through app stores. It comes without any warranty.
about-get-source-code = Get the source code
about-licenses-could-not-read = The licenses could not be read.
about-changed = changed by Caelum
about-source = Source

## Starting chats, joining and making rooms

add-join-room = Join a room
add-new-room = New room
add-look-up = Look up
add-joining = Joining…
add-chat = Chat
add-starting = Starting…
add-no-longer-add-space = You can no longer add to the space it is for.
add-room-id-alias = Room ID or alias
add-user-id-name-look = User ID, or a name to look for
add-private = Private
add-public = Public
add-members-space-people-invite = Members of the space it is in and people you invite can join.
add-anyone-address-join = Anyone with its address can join.
add-space-groups-rooms-people = A space groups rooms. Only people you invite can join this one.
add-space-groups-rooms-anyone = A space groups rooms. Anyone with this one's address can join it.
add-members-space-people-invite-join = Members of the space and people you invite can join, and messages are end-to-end encrypted.
add-people-invite-join-messages = Only people you invite can join, and messages are end-to-end encrypted.
add-anyone-rooms-address-join = Anyone with the room's address can join.
add-in = In { $name }
add-invite-optional-separate-commas = Invite (optional; separate with commas)

## A message as a screen reader says it, all in one go

aloud-reply = { $sender }, { $time }, in reply to { $name }
aloud-poll = Poll: { $question }
aloud-location = Location: { $about }
aloud-couldnt-decrypt-message = Couldn’t decrypt this message
aloud-sending = Sending

## Calls

call-calling = Calling…
call-ringing = Ringing…
call-connection-lost-waiting-come = Connection lost. Waiting for it to come back…
call-turn-microphone = Turn the microphone on
call-turn-loudspeaker-off = Turn the loudspeaker off
call-turn-loudspeaker = Turn the loudspeaker on
call-turn-camera-off = Turn the camera off
call-turn-camera = Turn the camera on
call-use-other-camera = Use the other camera
call-stop-sharing-screen-sound = Stop sharing your screen and its sound
call-stop-sharing-screen = Stop sharing your screen
call-share-screen = Share your screen
call-hang-up = Hang up
call-show-call = Show the call with { $name }
call-make-call-smaller = Make the call smaller
call-fill-window-call = Fill the window with the call
call-rang-everyone-nobody-else = It rang for everyone. Nobody else is here yet.
call-nobody-else-yet = Nobody else is here yet.
call-goes-on-one = { $a } is in a call.
call-goes-on-two = { $a } and { $b } are in a call.
call-goes-on-many = { $count ->
    [one] { $a }, { $b } and 1 other are in a call.
   *[other] { $a }, { $b } and { $count } others are in a call.
}
video-call-in = Video call in { $name }
voice-call-in = Voice call in { $name }
call-video = With video
call-hang-up-answer = Hang up and answer
call-over = The call is over.
call-declined-call = { $name } declined the call.
call-another-call = { $name } is in another call.
call-not-answer = { $name } did not answer.
call-goes-another-device = The call goes on on another device.

## Scanning QR codes

scan-starting-camera = Starting the camera…
scan-point-camera-code-other = Point the camera at the code on your other device.

## Changes to a room among its messages. “who” is a name or several, such as
## “You, Ann and 3 others”, and "count" how many people that is

changes-room = { $count ->
    [one] 1 change to the room
   *[other] { $count } changes to the room
}
changes-came-and-went = { $count ->
    [one] { $who } joined and left
   *[other] { $who } joined and left
}
changes-went-and-came = { $count ->
    [one] { $who } left and came back
   *[other] { $who } left and came back
}
changes-joined = { $count ->
    [one] { $who } joined
   *[other] { $who } joined
}
changes-left = { $count ->
    [one] { $who } left
   *[other] { $who } left
}
changes-invited = { $count ->
    [one] { $who } was invited
   *[other] { $who } were invited
}
changes-declined = { $count ->
    [one] { $who } declined their invitation
   *[other] { $who } declined their invitation
}
changes-uninvited = { $count ->
    [one] { $who } was invited no longer
   *[other] { $who } were invited no longer
}
changes-removed = { $count ->
    [one] { $who } was removed
   *[other] { $who } were removed
}
changes-banned = { $count ->
    [one] { $who } was banned
   *[other] { $who } were banned
}
changes-unbanned = { $count ->
    [one] { $who } was unbanned
   *[other] { $who } were unbanned
}
changes-asked = { $count ->
    [one] { $who } asked to join
   *[other] { $who } asked to join
}
changes-not-let-in = { $count ->
    [one] { $who } was not let in
   *[other] { $who } were not let in
}
changes-profile = { $count ->
    [one] { $who } changed their name or picture
   *[other] { $who } changed their name or picture
}
changes-you-came-and-went = You joined and left
changes-you-went-and-came = You left and came back
changes-you-joined = You joined
changes-you-left = You left
changes-you-invited = You were invited
changes-you-declined = You declined your invitation
changes-you-uninvited = You were invited no longer
changes-you-removed = You were removed
changes-you-banned = You were banned
changes-you-unbanned = You were unbanned
changes-you-asked = You asked to join
changes-you-not-let-in = You were not let in
changes-you-profile = You changed your name or picture
# Names that do not all fit, such as "You, Ann and 3 others".
names-others = { $count ->
    [one] { $names } and 1 other
   *[other] { $names } and { $count } others
}

## What time it is for someone else

clock-same = Their time is the same as yours
clock-minutes = { $count } min
clock-hours = { $count } h
clock-hours-minutes = { $hours } h { $minutes } min
# "apart" is such as "2 h 30 min".
clock-ahead = Their time is { $time }, { $apart } ahead of yours
clock-behind = Their time is { $time }, { $apart } behind yours

## What messages hold: polls, links

poll-choose-up-to = Choose up to { $count }
poll-votes = { $count ->
    [one] 1 vote
   *[other] { $count } votes
}
poll-ended = Ended
poll-vote-to-see = Vote to see the results
poll-results-later = Results show when it ends
content-change = Change
content-end-poll = End poll
content-show-preview = Show a preview of { $host }
content-preview = Preview { $host }

## Public rooms

directory-servers = This server’s
directory-name-topic-whole-name = Name or topic, or a whole name such as { $example }
directory-name-topic = Name or topic
directory-public-rooms = Public rooms of { $name } on { $server }
directory-public-rooms-on = Public rooms on { $server }
directory-server-lists-no-public = This server lists no public rooms of { $name } yet. Search for the whole name of one, such as { $example }, to join it.
directory-server-lists-no-public-rooms = This server lists no public rooms.
directory-no-public-room-matches = No public room matches.

## Picking emoji, stickers and GIFs

emoji-recently-used = Recently used
emoji-smileys-emotion = Smileys and emotion
emoji-people-body = People and body
emoji-animals-nature = Animals and nature
emoji-food-drink = Food and drink
emoji-travel-places = Travel and places
emoji-activities = Activities
emoji-objects = Objects
emoji-symbols = Symbols
emoji-flags = Flags
emoji-search-emoji = Search emoji
emoji-search-gifs = Search GIFs
emoji-search-stickers = Search stickers
emoji-search-emoji-react = Search emoji to react with
emoji-saved-gifs = Saved GIFs
emoji-skin-tone = Skin tone
emoji-no-saved-gifs-save = You have no saved GIFs. Save one from its menu, or with the star when you look at it.
emoji-no-gif-name = No GIF has that name.
emoji-loading-stickers = Loading your stickers…
emoji-room-no-stickers-yet = This room has no stickers yet. Make a pack of pictures, for everyone in it to use.
emoji-no-sticker-name = No sticker has that name.
emoji-no-emoji-name = No emoji has that name.
emoji-stop-using-rooms = Stop using in all rooms
emoji-use-rooms = Use in all rooms
gifs-could-not-save-gif = Could not save the GIF: { $error }
gifs-gif-webp-pictures-saved = Only GIF and WebP pictures can be saved as GIFs.
gifs-saved-gifs-emoji-picker = Saved to your GIFs, in the emoji picker.
gifs-could-not-send-gif = Could not send the GIF: { $error }

## Who someone is, checked by comparing emoji

identity-reset-happens-set-up = { $name }'s identity was reset. This happens when they set up encryption again, or when someone tries to read their messages.
identity-withdraw-verification = Withdraw verification
identity-verify-again = Verify again
identity-ok = OK
identity-verify = Verify { $name }
identity-verified-warn-identity-changes = You verified { $name } ({ $user }). { $app } will warn you if their identity changes.
identity-not-verified-compare-emojis = { $name } ({ $user }) is not verified. Compare emojis with them, in person or on a call, to make sure your messages reach them and no one else.
identity-changed-since-verified-happens = { $name }'s identity ({ $user }) changed since you verified them. This happens when they reset their encryption, or when someone tries to read their messages.
identity-verify-device-first-verify = Verify this device first; then you can verify others.

## Opening and saving files

files-not-attached = { $count ->
    [one] Chat changed. File not attached.
   *[other] Chat changed. Files not attached.
}
files-could-not-paste-picture = Could not paste the picture: { $error }
files-chat-changed-file-not = Chat changed. File not saved.
files-saved = Saved { $name }
files-saved-to = Saved { $name } to { $place }
link-copied = Link copied
link-cannot-tell-link-leads = { $app } cannot tell where that link leads.

## About a conversation and its people

info-messages-end-end-encrypted = Messages are end-to-end encrypted.
info-verified = You verified { $name }.
info-not-verified-yet = { $name } is not verified yet.
info-follows-accounts-notification-settings = Follows your account's notification settings
info-nothing-notifies = Nothing here notifies you
info-picture-shows-once-ask = A picture shows once you ask for it, and people show by their initials
info-picture-once-asked = A picture shows once you ask for it
info-follows-accounts-privacy-settings = Follows your account’s privacy settings
info-except-hide-privacy-settings = Except for those you hide it from in your privacy settings
info-nobody-sees-now-room = Nobody sees it here for now, as the room does not let its members share it
info-show-members = Show it to the members
info-see-online = They see when you are online
info-never-see-online = They never see when you are online
info-availability = Your availability
info-pictures = Pictures
info-organize = Organize
info-pinned-messages = Pinned messages
info-show-picture-large = Show the picture large
info-no-other-rooms-common = No other rooms in common.
info-open = Open { $name }
info-rooms-common = Rooms in common
info-report-room = Report room
info-leave-room = Leave this room
info-leave-chat = Leave this chat
info-invite-user-id = Invite by user ID
info-read-messages-sent-before = Once they have joined, they can read the earlier messages here too: inviting them also sends them the keys to those.
info-read-messages-sent-before-join = Once they have joined, they can read the earlier messages here too.
info-requests-join = Requests to join
info-admins = Admins
info-moderators = Moderators
info-bots-bridges = Bots and bridges
info-invited = Invited
info-banned = Banned
info-asks-join = Asks to join
rooms-alias = #name:server, or just a name
rooms-what-is-wrong = What is wrong
rooms-search-rooms = Search rooms
rooms-server = Your server
rooms-people-found = People found
rooms-favorite = Favorite
rooms-marked-unread = Marked unread
pinned-missing = { $count ->
    [one] 1 more is loading or cannot be shown.
   *[other] { $count } more are loading or cannot be shown.
}
rooms-show = Show all
rooms-level = Level
rooms-whole-number-up-own = A whole number, up to your own level. Moderators usually have 50, admins 100.
rooms-set-level = Set level
rooms-ban-removed-cannot-join = Ban { $name }? They are removed and cannot join again until unbanned.
rooms-remove-join-again = Remove { $name }? They can join again.
rooms-reason = Reason: { $reason }
rooms-let = Let in
rooms-member-right-invite-let = A member with the right to invite can let them in.
rooms-unban = Unban
rooms-make-admin = Make admin
rooms-make-moderator = Make moderator
rooms-make-member = Make member
rooms-other-level = Other level
rooms-as-for-others = As for others
rooms-notifications-messages-rooms-default = Notifications of their messages, in rooms on the default level
rooms-room-replaced-new = This room was replaced by a new one: { $reason }
rooms-room-replaced-new-new = This room was replaced by a new one. New messages go there.
rooms-go-new-room = Go to the new room
rooms-see-rules = See its rules
rooms-follow = Follow it
rooms-room-list-people-servers = This room is a list of people, servers and rooms to keep away from. You follow it.
rooms-room-list-people-servers-rooms = This room is a list of people, servers and rooms to keep away from. Follow it to not see them.
rooms-report-message = Report message
report-name = Report { $name }
rooms-delete-message = Delete message
rooms-delete-message-everyone-give = Delete this message from { $sender } for everyone? If you give a reason, everyone here sees it.
rooms-members-decide-whether-let = The members of { $name } decide whether to let you in. If you give a reason, they see it.
report-message-about = Tell your server's administrators about this message from { $name }. They see the message and your reason.
rooms-tell-servers-administrators-about = Tell your server's administrators about this room. They see your reason.
report-user-about = Tell your server's administrators about { $name }. They see your reason.
rooms-ignore = Ignore
role-owner = Owner
role-admin = Admin
role-custom = Custom role

## Places on a map

location-write-latitude-longitude-paste = Write a latitude and a longitude, or paste a link to a place on a map.
location-sharing-open = You share your live location here until { $time }, while { $app } is open.
location-sharing = You share your live location here until { $time }.
location-finding-out-share = Finding out where you are, to share that here…
location-closed-too = When closed too
location-share-live-location-move = Or share your live location, as you move, for
location-finding-out = Finding out where you are…
location-use-am = Use where I am
location-coordinates-link-map = Coordinates or a link to a map
location-what-is-there-optional = What is there (optional)
location-share = Share
location-live-location = Live location
location-within-km = within { $distance } km
location-within-m = within { $distance } m
location-shared-until = Shared until { $until }
location-no-longer-shared-last = No longer shared; this is where it was last
location-open-map = { $title }: open the map
location-open = Open map

## Sound and video

media-voice-message = Your voice message
media-voice-message-from = Voice message from { $name }
media-could-not-play = Could not play it: { $error }
media-downloading = Downloading…
media-could-not-download = Could not download it: { $error }
media-could-not-record = Could not record: { $error }
media-too-short-send = Too short to send
pause = Pause
play = Play
media-show = Show { $title }
media-waiting-microphone = Waiting for the microphone…
media-discard-recording = Discard the recording
media-send-voice-message = Send the voice message
video-no-player = There is no player
video-unmute = Unmute
video-position = Position

## Going to a conversation, and the menus of the account and the conversation

go-forward = Forward to
go-share = Share with
go-forward-conversation = Forward to a conversation
go-share-conversation = Share with a conversation
go-enter-open = Enter to open
go-enter-forward = Enter to forward there
go-enter-share = Enter to share there
go-add-account = Add an account
go-sign-out = Sign out…
go-quit = Quit { $app }
go-voice-call-ring-everyone = Voice call, ring everyone
go-video-call-ring-everyone = Video call, ring everyone
go-legacy-voice-call = Legacy voice call
go-legacy-video-call = Legacy video call
go-room-info = Room info
go-contact-info = Contact info
go-attach-file = Attach a file
go-create-poll = Create a poll
go-choose-conversation = Choose a conversation
go-loading-conversations = Loading conversations…
go-no-conversation-name = No conversation has that name.
go-choose-keys = ↑↓ to choose
go-esc-close = Esc to close

## Packs of stickers and emoji

pack-adding-picture = Adding the picture…
pack-making-pack = Making the pack…
pack-changing-picture = Changing the picture…
pack-save-name = Save name
pack-name-pack-pick-first = Name the pack, then pick the first picture for it. You can add more after. Everyone in this room can use them.
pack-pick-picture = Pick a picture
pack-remove-pack = Remove pack
pack-remove-pictures = Remove “{ $name }” and its pictures?
pack-keep = Keep
pack-set-picture = Set picture
pack-remove-picture = Remove picture
pack-emoji-stickers = Emoji and stickers
pack-name-picture = Name of the picture

## Messages from a day on, and the calendar

month-february = February
month-march = March
month-april = April
month-may = May
month-june = June
month-july = July
month-august = August
month-september = September
month-october = October
month-november = November
month-december = December
# Over the days of a calendar, as a heading.
month-january = January
weekday-monday = Mo
weekday-tuesday = Tu
weekday-wednesday = We
weekday-thursday = Th
weekday-friday = Fr
weekday-saturday = Sa
weekday-sunday = Su
past-no-messages-day = There are no messages from that day on.
past-from = Messages from { $day } on
past-back-newest = Back to the newest

## A room that lists whom to keep away from

rules-who-and-what-it = Who and what it bans
rules-people-address-such-spammer = People, by an address such as @spammer:example.org, servers and rooms. * stands for any text, so *.example.org is every server under example.org.
rules-new-rule = New rule
rules-person-server-room = Person, server or room
rules-take-rule-back = Take the rule back
rules-nobody-nothing-far = Nobody and nothing so far.
# More rules than show.
rules-more-find = And { $count } more. Type an address above to find it.

## Polls

poll-ask-something = Ask something
poll-remove-answer = Remove answer
poll-answer = Answer { $number }
poll-one-answer-each = One answer each
poll-several-answers = Several answers
poll-votes-show-once = Votes show at once
poll-votes-show-end = Votes show at the end
poll-change-poll = Change poll
poll-new-poll = New poll
poll-question = Question
poll-add-answer = Add answer
poll-start-poll = Start poll

## A room or a person before joining

preview-anyone-join = Anyone can join
preview-people-invited-join = Only people invited can join
preview-members-let-people-ask = Its members let people in who ask
preview-members-certain-spaces-people = Members of certain spaces, and people invited, can join
preview-members-certain-spaces-join = Members of certain spaces can join, and its members let others in who ask
preview-own-rule-join = It has its own rule for who can join
preview-looking-up = Looking up { $address }…
preview-server-says-nothing-about = Your server says nothing about this room. You can still try to join it.
preview-a-space-with = A space with { $members }
preview-anyone-read-messages-members = Anyone can read its messages, members or not
preview-reason-ask = Reason, if you have to ask
preview-read-first = Read first

## What a message said before

edits-version-cannot-read-device = This version cannot be read on this device.
edits-original = Original · { $when }
edits-couldnt-load-edits = Couldn’t load the edits: { $error }
edits-loading-edits = Loading the edits…

## Changing a room's settings

room-form-couldnt-load-settings = Couldn’t load the settings: { $error }
room-form-loading-settings = Loading the settings…
room-form-permissions = Permissions in { $name }
room-form-changes-not-saved = The changes were not saved: { $error }
room-form-on = On
room-form-off = Off
room-form-one-on-each-line = One on each line

## A room's settings

room-general = General
room-addresses = Addresses
room-access = Access
room-advanced = Advanced
room-settings = Room settings
room-chat-settings = Chat settings
room-rules = Rules
room-name-topic = Name and topic
room-rooms-moderators-change-name = Only the room's moderators can change its name, topic and picture.
room-permissions = Permissions
room-write-invite-pin-change = Who may write, invite, pin and change the room, and which servers take part.
room-people-find = Where people find it
room-no-address-people-join = It has no address: people join it by invitation or by its ID.
room-main-address = Main address
room-make-main = Make main
room-remove-address = Remove the address
room-new-address = New address
room-listed-room-directory = Listed in the room directory of { $server }.
room-not-listed-room-directory = Not listed in the room directory of { $server }.
room-unlist = Unlist
room-list = List
room-who-can-join = Who can join
room-read-history = Who can read the history
room-long-messages-stay = How long messages stay
room-messages-deleted-after = Messages are deleted after { $span }.
room-asks-servers-delete-messages = The room asks servers to delete messages after { $span }.
room-no-limit = No limit
room-servers-keep-like = Servers keep them as they like
room-delete-messages-once-older = Delete messages once they are older than { $span }? Those that are older now go too, for everyone, and cannot be brought back.
room-ask-servers-delete-messages = Ask servers to delete messages older than { $span }? Those that do also delete the ones that are older now, which cannot be brought back.
room-delete-old-messages = Delete old messages
room-asks-servers-not-say = The room asks this of servers. Yours does not say that it does so.
room-messages-not-end-end = Messages here are not end-to-end encrypted.
room-turn-end-end-encryption = Turn on end-to-end encryption? It cannot be turned off again. People reading the room on the web without joining it, and bots that do not support encryption, will no longer read new messages.
room-policy-server = Policy server
room-such-server-checks-people = Such a server checks what people send before the others get it, to keep spam out. An account of its own has to be in the room.
room-use = Use
room-checks-people-send = { $server } checks what people send here.
room-version = Room version
room-upgrade = Upgrade
room-upgrade-room-servers-preferred = Upgrade the room to your server's preferred version? This makes a new room with the same name and settings, and this one tells its members to move there. Its history stays here.
room-replaced-older-room-keeps = It replaced an older room, which keeps the earlier messages.
room-choose-space-whose-members = Choose the space whose members may join
room-members-spaces-join = Members of these spaces may join
room-space-not = A space you are not in
room-members-invite-people-join = Members invite the people who join
room-others-ask-members-right = Others ask, and members with the right let them in
room-whoever-finds-join = Whoever finds it can join
room-join-without-invitation = They join without an invitation
room-members-right-let-others = Members with the right let the others in
room-set-another-client = Set in another client
room-new-members-read-everything = New members read everything sent before they joined
room-new-members-read-invitation = New members read from their invitation on
room-new-members-read-sent = New members read only what is sent once they joined
room-even-people-never-joined = Even people who never joined can read it
span-days = { $count ->
    [one] 1 day
   *[other] { $count } days
}
span-hours = { $count ->
    [one] 1 hour
   *[other] { $count } hours
}
span-minutes = { $count ->
    [one] 1 minute
   *[other] { $count } minutes
}

## Sending a message later

schedule-in-an-hour = In an hour
schedule-tomorrow = Tomorrow, { $at }
schedule-monday = Monday, { $at }
schedule-edit-cant-wait-sent = An edit can't wait: it is sent at once.
schedule-files-cant-sent-later = Files can't be sent later, only text.
schedule-write-message-first-choose = Write the message first, then choose when to send it.
schedule-time-past-choose-later = That time is past. Choose a later one.
schedule-write-time-such = Write a time such as 9:30 or 21:30.
schedule-message-not-scheduled = Your message was not scheduled: { $error }
schedule-done = Your message goes out { $time }.
schedule-time = Time
schedule-scheduling = Scheduling…
schedule-send = Send { $at }
schedule-waiting = { $count ->
    [one] 1 message waits to be sent, { $time }.
   *[other] { $count } messages wait to be sent, the first { $time }.
}
schedule-goes-out = “{ $short }” goes out { $at }.
schedule-encrypted-message-written-another = An encrypted message, written on another device of yours, goes out { $at }.
schedule-send-now = Send now
schedule-not = Don’t send

## What administrators of a server can do

server-account-as-administrator-of = As administrator of { $server }
server-account-administrator = As administrator
server-account-account-locked-nobody-use = This account is locked: nobody can use it.
server-account-account-suspended-read = This account is suspended: it can only read.
server-account-suspend = Suspend
server-account-lift-suspension = Lift suspension
server-account-lock-account = Lock account
server-account-unlock-account = Unlock account
server-account-hide-sessions = Hide sessions
server-account-show-sessions = Show sessions
server-account-lock-account-no-device = Lock { $name }’s account? No device of theirs can use it until you unlock it.
server-account-lock = Lock
server-account-suspend-account-read-but = Suspend { $name }’s account? They can still read, but not write, join rooms or change their profile, until you lift it.
server-account-server-knows-none = The server knows of none.
server-account-unknown-address = Unknown address

## Sharing from another app

share-unreadable = The file could not be read.
share-some-unreadable = { $count ->
    [one] One of the files could not be read.
   *[other] { $count } files could not be read.
}
share-sign-share = Sign in to { $app } to share that.

## What keys do

keys-next-conversation = Next conversation
keys-previous-conversation = Previous conversation
keys-search-conversation = Search the conversation
keys-search-conversations = Search all conversations
keys-close-open-go-back = Close what is open, or go back to writing
keys-make-everything-larger = Make everything larger
keys-make-everything-smaller = Make everything smaller
keys-back-normal-size = Back to the normal size
keys-show-shortcuts = Show these shortcuts
keys-quit = Quit
keys-start-new-line = Start a new line
keys-edit-last-message-nothing = Edit your last message, with nothing typed
keys-pick-person-mention-emoji = Pick the person to mention, or the emoji
keys-paste-text-picture-files = Paste text, a picture or files
keys-make-selected-bold = Make what is selected bold
keys-make-italic = Make it italic
keys-strike-through = Strike it through
keys-make-code = Make it code
keys-play-pause-video = Play or pause a video
keys-turn-sound-off = Turn its sound off or on
keys-everywhere = Everywhere
keys-writing-message = Writing a message
keys-looking-picture = Looking at a picture

## Spaces

space-suggested = Suggested
space-take-out-space = Take it out of the space
space-settings = Space settings
space-lists-no-rooms = This space lists no rooms.
space-stop-suggesting = Stop suggesting it
space-suggest-members = Suggest it to members
space-add-rooms = Add rooms
space-arrange = Arrange
space-everyone-space-sees-order = Everyone in the space sees this order. The star suggests a room to them.
space-user-id = User ID
space-leave-space = Leave this space…
space-leave-stay-rooms = Leave { $name }? You stay in its rooms.
space-lists-rooms = It lists all your rooms.

## Looking at a picture or a video

viewer-could-not-download-video = Could not download the video
viewer-could-not-download-whole = Could not download the whole picture
viewer-cannot-show-picture-whole = { $app } cannot show this picture whole
viewer-loading-video = Loading the video…
viewer-loading-whole-picture = Loading the whole picture…
viewer-cannot-play-video = { $app } cannot play this video
viewer-open-another-app = Open in another app
viewer-portrait = Picture of { $name }
viewer-video = Video from { $name }
viewer-picture = Picture from { $name }
viewer-could-not-read-picture = Could not read the picture: { $error }

## The app

did-not-work = { $what } did not work: { $why }
errors-server-could-not-reached = the server could not be reached, or it does not accept requests from this page (CORS)
window-is-still-running = { $app } is still running
window-messages-keep-arriving-icon = Messages keep arriving. Its icon opens the window again, and quits. The settings change this.
window-messages-keep-arriving-start = Messages keep arriving. Start it again to open its window. The account menu quits, and the settings change this.
app-offline = Offline: { $reason }
app-signed-out-server = signed out by the server
app-settings-not-saved = The settings were not saved: { $error }
app-could-not-change-pack = Could not change the pack: { $reason }
app-image-format-cannot-shown = This image format cannot be shown
app-image-damaged = The image is damaged
app-uploading = Uploading… { $percent }%

## Signing in

login-browser = Continue in the browser
login-browser-about = Use your browser for single sign-on.
login-browser-wait = Continue in your browser
login-browser-wait-about = Sign in on your homeserver's page, which opened in your browser.
login-browser-step = Your server has one more step on its own page, which opened in your browser. { $app } creates your account once you are done there.
login-tab = Sign in on the server's page
login-tab-about = Opens in a new tab, for single sign-on.
login-tab-wait = Continue in the new tab
login-tab-wait-about = Sign in on your homeserver's page, in the tab that opened. If the browser blocked it, open it again.
login-tab-step = Your server has one more step on its own page, in the tab that opened. If the browser blocked it, open it again. { $app } creates your account once you are done there.
login-server-asks-sign-again = Your server asks you to sign in again. Your messages and their keys are still on this device.
login-server-removed-device-signing = Your server removed this device, so signing in makes it a new one. To read earlier encrypted messages, it needs your recovery key or another device of yours. Messages that were still waiting to be sent are lost.
login-account-came-backup-signing = This account came from a backup. Signing in makes this a new device of yours. To read earlier encrypted messages, it needs your recovery key or another device of yours.
login-server-asks = Only if your server asks
login-enter-full-user-id = Enter your full user ID, or your homeserver.
login-enter-email-address-new = Enter your email address and a new password.
login-choose-both = Choose a user name and a password.
login-enter-user-name-password = Enter your user name and password.
login-enter-password = Enter your password.
login-enter-homeserver-account = Enter the homeserver your account is on.
login-enter-homeserver-create-account = Enter the homeserver to create the account on.
login-restore-backup = Restore a backup
login-brings-back-accounts-settings = Brings back your accounts and settings from a file saved in the settings of another device, or of this one before. This becomes a new device of yours.
login-choose-backup-file = Choose backup file
login-reset-password = Reset your password
login-server-sends-email-link = The server sends an email with a link to the address of your account. Once you open the link, your new password works.
login-create-matrix-account = Create a Matrix account
login-choose-user-name-password = Choose a user name and a password on a homeserver that lets people sign up.
login-sign-in-to = Sign in to { $app }
login-use-matrix-account = Use your Matrix account.
login-create-account = Create an account
login-already-account = I already have an account
login-back-signing = Back to signing in
login-new-matrix = New to Matrix?
login-email-address = Email address
login-user-name = User name
login-user-id-email-address = User ID, email address or phone number
login-needed-id-doesnt-find = Only needed when your ID doesn't find it.
login-homeserver = Homeserver
login-server-asks-reset-forgotten = Only if your server asks, or to reset a forgotten password later.
login-registration-token = Registration token
login-hide-password = Hide the password
login-show-password = Show the password
login-keep-other-devices-signed = Keep my other devices signed in
login-forgot-password = If you only forgot the password.
login-sign-out-other-devices = Sign out all other devices
login-someone-else-know-old = If someone else may know the old one. Earlier encrypted messages can then only be read with your recovery key.
login-forgot = Forgot your password?
login-use-another-homeserver = Use another homeserver
login-signing = Signing in…
login-create = Create account
login-send-email = Send the email
login-create-servers-page = Create it on the server's page
login-servers-make-accounts-own = For servers that make accounts on their own site, or with single sign-on.
login-other-ways-sign = Other ways to sign in
login-use-browser-another-device = Use a browser on another device
login-show-qr-code-scan = Show a QR code to scan
login-sign-qr-code = Sign in with a QR code
login-device-youre-signed-choose = On the device where you’re signed in, choose to sign in a new device by scanning a code: in { $app }, under “Encryption and recovery” in the account’s menu.
login-enter-two-digits-other = Enter the two digits the other device shows now. Cancel if you didn’t scan the code yourself.
login-connecting-other-device = Connecting to the other device…
login-server-sent-email-open = Your server sent an email to { $address }. Open the link in it, on any device. { $app } then creates your account.
login-no-email-look-among = No email? Look among your spam, or check the address.
login-account-address-server-sent = If your account has the address { $address }, your server sent an email there. Open the link in it and confirm, on any device. { $app } then signs you in with your new password.
login-no-email-look-among-spam = No email? Look among your spam, or try another address of yours.
login-check-email = Check your email
login-open-page-again = Open the page again
login-open-it-here = Open it here
login-scan-other-devices-camera = Or scan this with the other device’s camera.
login-sign-another-device = Sign in on another device
login-phone-computer-open-page = On a phone or computer, open this page, sign in there and enter the code. { $app } carries on once you approve it.

## Encryption: verifying devices and people, and recovery

security-setting-up-recovery = Setting up recovery…
security-recovery-setup-failed = Recovery setup failed: { $reason }
security-retry = Retry
security-verify-device-read-encrypted = Verify this device to read your encrypted history.
security-enter-recovery-key-finish = Enter your recovery key to finish setting up encryption here.
security-enter-key = Enter key
security-set-up-recovery-new = Set up recovery so a new device can read your encrypted messages.
security-set-up = Set up
security-passphrase-again = Passphrase again
security-password-not-accepted = That password was not accepted.
security-waiting = Waiting for { $name }
security-waiting-other-device = Waiting for your other device
security-scan-code = Scan their code
security-compare-emojis = Compare emojis
security-verification-request = Verification request
security-wants-verify-knows-others = { $name } wants to verify you, so each of you knows the other's messages really come from them. Accept if you are in touch with { $name } now, in person or on a call.
security-wants-verify-device-accept = “{ $device }” wants to verify this device. Accept only if you started this on your other device.
security-needs-accept-request-app = { $name } needs to accept the request in their app. Stay in touch while you verify, in person or on a call.
security-open-client-already-signed = Open a client that is already signed in, such as Element, and accept the verification request there.
security-starting-verification = Starting verification…
security-exchanging-keys = Exchanging keys with { $name }.
security-exchanging-keys-other-device = Exchanging keys with the other device.
security-compare-numbers = Compare numbers
security-check-sees-same-numbers = Check that { $name } sees the same numbers.
security-check-sees-same-emojis = Check that { $name } sees the same emojis in the same order.
security-check-other-device-shows = Check that the other device shows the same numbers.
security-check-other-device-shows-same = Check that the other device shows the same emojis in the same order.
security-they-dont-match = They don't match
security-match = They match
security-needs-confirm-match-too = { $name } needs to confirm the match too.
security-confirm-match-other-device = Confirm the match on the other device too.
security-ask-scan-code-app = Ask { $name } to scan this code in their app, or compare emojis instead.
security-ask-scan-code-app-scan = Ask { $name } to scan this code in their app, scan the code their app shows, or compare emojis instead.
security-scan-code-other-device = Scan this code with your other device, such as Element on your phone, or compare emojis instead.
security-scan-code-other-device-scan = Scan this code with your other device, scan the code it shows, or compare emojis instead.
security-scan-this = Scan this code
security-app-shows-qr-code = { $name }'s app shows a QR code. Scan it with this device's camera, or compare emojis instead.
security-other-device-shows-qr = Your other device shows a QR code. Scan it with this device's camera, or compare emojis instead.
security-confirm-device = Confirm on { $name }'s device
security-confirm-other-device = Confirm on the other device
security-code-scanned-needs-confirm = The code is scanned. { $name } needs to confirm in their app that it shows the scan worked.
security-code-scanned-confirm-other = The code is scanned. Confirm on the other device that it shows the scan worked.
security-device-finishing-verification = { $name }'s device is finishing the verification.
security-other-device-finishing-verification = The other device is finishing the verification.
security-code-scanned = Code scanned
security-device-show-scanned-code = Does { $name }'s device show that it scanned the code and the verification succeeded? Answer no if it shows anything else.
security-other-device-show-scanned = Does the other device show that it scanned the code and the verification succeeded? Answer no if it shows anything else.
security-no = No
security-yes = Yes
security-verified = { $name } is verified
security-device-verified = Device verified
security-warn-identity-changes-now = { $app } will warn you if { $name }'s identity changes from now on.
security-older-encrypted-messages-become = Older encrypted messages become readable as their keys arrive.
security-done = Done
security-verification-stopped = Verification stopped
security-save-recovery-key = Save your recovery key
security-passphrase-reads-encrypted-messages = Your passphrase reads your encrypted messages on a new device, and so does this key if you forget it. Store it somewhere safe, such as a password manager. It will not be shown again.
security-need-key-read-encrypted = You need this key to read your encrypted messages on a new device. Store it somewhere safe, such as a password manager. It will not be shown again.
security-copy = Copy
security-i-saved-it = I saved it
security-waiting-sign = Waiting for sign-in…
security-enter-account-password-get = Enter your account password to get a code for your new device.
security-open-page = Open the page
security-server-wants-know-confirm = Your server wants to know that this is you. Confirm it on its page in the browser. The code for your new device then shows here.
security-new-device-open-app = On your new device, open this app, choose “Scan a QR code” under “Other ways to sign in”, and scan this code. It works once, for a few minutes. Whoever scans it can sign in as you, so keep it to yourself.
security-scan-code-new-device = Scan this code on your new device. Anyone you approve can read your encrypted messages.
security-check-code = Check code
security-enter-two-digits-shown = Enter the two digits shown on your new device. Cancel if you didn’t scan the code yourself.
security-enter-digits-new-device = Enter these digits on your new device. Anyone you approve can read your encrypted messages.
security-open-sign-page = Open sign-in page
security-i-approved-it = I approved it
security-approve-new-device-browser = Approve your new device in the browser, with the code it shows if the page asks for one. Then come back to transfer your encryption keys.
security-transferring-encryption-keys = Transferring encryption keys…
security-new-device-signed = Your new device is signed in.
security-new-device-signed-read = Your new device is signed in. To read your encrypted messages there, choose “Verify with another device” on it and go on here.
security-sign-another-device = Sign in another device
security-resetting = Resetting…
security-making-new-recovery-key = Making a new recovery key.
security-setting-up-encryption-again = Setting up your encryption again. This takes a moment.
security-confirm-password = Confirm with your password
security-enter-account-password-reset = Enter your account password to reset your encryption.
security-reset = Reset
security-approve-browser = Approve in your browser
security-accounts-page-opened-browser = Your account's page opened in the browser. Approve the reset there to go on.
security-set-up-recovery = Set up recovery
security-get-recovery-key-save = You get a recovery key to save, which lets a new device read your encrypted messages. You can choose a passphrase that does so too.
security-make-new-recovery-key = Make a new recovery key?
security-old-recovery-key-passphrase = Your old recovery key and passphrase stop working. This device keeps your encryption, so nothing is lost. You can choose a passphrase that works like the new key.
security-make-new-key = Make a new key
security-reset-encryption = Reset your encryption?
security-lost-recovery-key-no = Only do this if you have lost your recovery key and have no other signed-in device. Encrypted messages this device cannot read stay unreadable, and people who verified you will see that your identity changed. You get a new recovery key, and can choose a passphrase that works like it.
security-recovery-key-unlocked-device = Your recovery key unlocked this device. Older encrypted messages become readable as their keys download.
security-recovery-key-passphrase = Recovery key or passphrase
security-unlocking = Unlocking…
security-verify-another-device = Verify with another device
security-encrypted-messages-read-devices = Encrypted messages can only be read on devices you trust. Enter the recovery key you saved when you set up encryption, or verify with a device that is already signed in, by QR code or emojis.
security-lost-recovery-key = Lost your recovery key?
security-sign-another-device-qr = Sign in another device with a QR code
security-scan-code-another-device = Scan the code another device shows
security-device-verified-recovery-set = This device is verified, and recovery is set up: your recovery key, or the passphrase if you chose one, lets a new device read your encrypted messages. If you lost them, make a new key.
security-new-recovery-key = New recovery key
security-device-verified-set-up = This device is verified. Set up recovery so a new device can read your encrypted messages.
security-choose-least-characters-such = Choose at least 12 characters, such as a few words.
security-passphrases-not-match = The passphrases do not match.

## Settings: the account

account-enter-email-address-phone = Enter an email address, or a phone number that starts with + and the country's code.
account-enter-current-password = Enter your current password.
account-choose-new-password-least = Choose a new password of at least 8 characters.
account-new-password = The new password is the one you have.
account-server-manages-password-own = Your server manages your password on its own page, where you change it.
account-open-servers-page = Open your server's page
account-other-sessions-signed-out = Your other sessions will be signed out.
account-current-password = Current password
account-new-password-again = New password again
account-password-changed = Your password is changed.
account-servers-page = Your server's page has these.
account-server-use-let-reset = Your server can use these to let you reset a forgotten password.
account-couldnt-list-addresses = Couldn’t list your addresses: { $error }
account-add-email-address-phone = Add an email address or phone number
account-adding = Adding…
account-server-sent-code-enter = Your server sent a code to { $shown }. Enter it with your password.
account-server-sent-message-open = Your server sent a message to { $shown }. Open the link in it, then enter your password here.
account-code = Code
account-add-address = Add address
account-remove-no-longer-reset = Remove { $shown }? You can no longer reset your password with it.
account-administrator = Administrator
account-security = Security
account-data-protection = Data protection
account-contact = Contact
account-whom-says-turn = Whom { $server } says to turn to.
account-open-support-page = Open the support page
account-close-account-servers-page = Close the account on your server's page. Nobody can sign in to it again.
account-close-account-server-good = Close the account on its server for good. Nobody can sign in to it again, and you are signed out here.
account-delete-account = Delete account…
account-delete-good-messages-contacts = Delete { $user } for good? Your messages and contacts on the server go with it, and the address may never work again. Enter your password to confirm.
account-delete-good = Delete for good

## Settings: the file with the keys of messages

key-file-about = A file with the keys of your encrypted messages lets another device or app read them, also without recovery.
key-file-export-about = Choose a passphrase to protect the file. Whoever has both can read your encrypted messages up to now.
key-file-import-about = Enter the passphrase the file was saved with.
key-file-export = Export keys
key-file-import = Import keys
key-file-saved = Your keys are in { $name }.
key-file-had-all = You had all the keys of that file.
key-file-read = { $count ->
    [one] Read { $count } new key.
   *[other] Read { $count } new keys.
}

## Settings: a backup of the app

backup-enter-passphrase-backup-first = Enter the passphrase of the backup first.
backup-saved = Backup saved to { $place }.
backup-restored = Restored { $names }.
backup-already-signed = Already signed in: { $names }.
backup-no-accounts-backup = There are no accounts in that backup.

## Settings: this device

device-choose-passphrase-least-characters = Choose a passphrase of at least 8 characters.
device-new-passphrases-not-match = The new passphrases do not match.
device-asks-passphrase-next-time = { $app } asks for the passphrase the next time it opens.
device-opens-without-passphrase = { $app } opens without a passphrase.
device-not-current-passphrase = That is not the current passphrase.
device-passphrase-not-changed = The passphrase is not changed: { $error }
device-asks-passphrase-time-opens = { $app } asks for your passphrase each time it opens here. If you forget it, you have to sign in to all your accounts again.
device-browser-keeps-passwords-sign = This browser keeps your passwords, sign-ins and encryption keys where others who use its profile can read them. With a passphrase they are encrypted, and { $app } asks for it each time it opens. It goes for all your accounts here.
device-current-passphrase = Current passphrase
device-new-passphrase = New passphrase
device-new-passphrase-again = New passphrase again
device-change-passphrase = Change passphrase
device-set-passphrase = Set passphrase
device-load-older-messages = Load all older messages
device-background-searches-find-take = In the background, for searches to find them. This can take days, and uses data and space on this device. Otherwise, those from before the last three months are loaded when you ask for them in a search.

## Settings: people on lists in the rooms the user moderates

listed-rooms-more = { $count ->
    [one] { $names } and 1 more room
   *[other] { $names } and { $count } more rooms
}
listed-ban-one = Ban { $name } from { $rooms }?
listed-ban-many = { $count ->
    [one] Ban 1 person from the rooms of yours they are in?
   *[other] Ban { $count } people from the rooms of yours they are in?
}
listed-ban-lasts = They cannot come back until someone lifts the ban.
listed-ban-reasons = Everyone there can see the reason, which is the one in the list.
listed-tell-rooms-moderate = Tell me when they are in rooms I moderate
listed-looks-through-members-rooms = Looks through the members of the rooms you may ban people from. Nobody is banned unless you say so.
listed-looking-through-rooms = Looking through your rooms…
listed-none-rooms = None of them are in your rooms.
listed-ban = Ban all { $count }…
listed-ask-again = Ask me again
listed-spared = { $count ->
    [one] You decided to leave 1 person alone.
   *[other] You decided to leave { $count } people alone.
}
listed-on = On “{ $list }”
listed-on-because = On “{ $list }”: { $reason }
listed-ban-ask = Ban…
listed-leave-alone = Leave alone
listed-in = In { $rooms }

## Settings: notifications

notify-wakes-new-messages = { $name } wakes { $app } for new messages
notify-push-service-wakes-new = Your push service wakes { $app } for new messages
notify-messages-arrive-while-open = Messages arrive only while { $app } is open or in your recent apps
notify-notify = Notify me
notify-set-below-chat = As set below and in each chat
notify-none-accounts-apps-notifies = None of the account’s apps notifies you, not even of mentions
notify-chats-person = Chats with one person
notify-how-they-notify = How they notify
notify-remove-keyword = Remove the keyword { $keyword }
notify-keywords-notify = Keywords that notify you
notify-rules-other-apps = Rules of other apps
notify-others = Notify me of theirs as of all others
notify-people-setting-own = People with a setting of their own
notify-remove-rule = Remove the rule
notify-mentions-of-you = Mentions of you
notify-mentions-everyone = Mentions of everyone
notify-keywords = Your keywords
notify-calls = Calls
notify-messages-bots = Messages from bots
alert-on = { $name }: { $label }, on
alert-off = { $name }: { $label }, off
notify-alert = Notify
notify-sound = Sound
notify-highlight = Highlight
notify-messages-keep-arriving-icon = Messages keep arriving; its icon opens the window again, and quits
notify-messages-keep-arriving-starting = Messages keep arriving; starting { $app } again opens its window
notify-keep-running-close-window = Keep running when I close the window
notify-start-sign-computer = Start { $app } when I sign in to this computer
notify-starts-without-window = It starts without its window
notify-opens-window = It opens its window
notify-goes-accounts-computer = Goes for all your accounts on this computer.
notify-could-not-change = Could not change that: { $error }
notify-messages-arrive-while-closed = Messages arrive while { $app } is closed; uses more battery
notify-goes-accounts-device = Goes for all your accounts on this device.
notify-goes-accounts-device-save = Goes for all your accounts on this device. To save battery, install a UnifiedPush app such as ntfy instead: it wakes { $app } when a message arrives.
notify-android-limits-background-delay = Android limits what { $app } does in the background, which can delay messages or stop them.
notify-lift-limits = Lift the limits

## Settings: privacy

count-people = { $count ->
    [one] 1 person
   *[other] { $count } people
}
count-servers = { $count ->
    [one] 1 server
   *[other] { $count } servers
}
count-rooms = { $count ->
    [one] 1 room
   *[other] { $count } rooms
}
privacy-bans-nobody-far = Bans nobody so far
privacy-show-am-call = Show when I am in a call
privacy-anyone-see-call-since = Anyone can see that you are in a call, and since when, but not with whom
privacy-send-verified-devices = Send only to verified devices
privacy-keeps-out-devices-someone = Keeps out devices someone else may have added to an account. People who have not set up verification cannot read what you send, or hear you in calls.
privacy-nobody-ignore-someone-rooms = Nobody. Ignore someone from a room's members.
privacy-let-people-invite = Let people invite you
privacy-except-ones-block-below = Except the ones you block below
privacy-server-turns-invitations-down = Your server turns all invitations down
privacy-block-invitations-person-server = Block invitations from a person or a server
privacy-block = Block
privacy-unblock = Unblock
privacy-make-exception-person-server = Make an exception for a person or a server
privacy-allow = Allow
privacy-invitations-show-although-server = Their invitations show although their server is blocked, or a list you follow bans them.
privacy-stop-following = Stop following
privacy-some-communities-keep-lists = Some communities keep lists of spammers and abusers. What those on a list you follow write in rooms does not show, and they cannot invite you. Chats you have with one of them stay as they are. A list is a room, which you join to follow it.
privacy-address-list = Address of a list
privacy-follow = Follow
privacy-make-own-called = Or make your own, called
privacy-show-rooms = Show them in all rooms
privacy-hide-public-rooms = Hide them in public rooms
privacy-rooms-anyone-join-picture = In rooms anyone can join, a picture shows once you ask for it, and people show by their initials
privacy-hide-everywhere = Hide them everywhere
privacy-picture-shows-once-ask = Each picture shows once you ask for it, and people in group chats show by their initials
privacy-show-pictures-invitations = Show pictures with invitations
privacy-people-rooms-invited = Of the people and rooms you are invited by
privacy-device-verified = This device is verified.
privacy-device-not-verified-yet = This device is not verified yet.

## Settings: the profile

profile-invisible = Invisible
profile-pronouns = Pronouns
profile-about = About you
profile-anyone-see-both-not = Anyone can see both. Not every app shows them.
profile-name-others-see = Name others see
profile-your-address-is = Your address is { $user }.
profile-availability = Availability
profile-status-message = Status message
profile-anyone-see-status-start = Anyone can see your status, which can start with an emoji. Not every server keeps the availability you set.
profile-anyone-see = Anyone can see that you are in { $zone }
profile-anyone-see-time-zone = Anyone can see your time zone, which says roughly where you are
profile-show-time-zone = Show my time zone

## Settings: devices

# When a device was last in use.
seen-today = active today { $time }
seen-yesterday = active yesterday
seen-on = active on { $day }
sessions-couldnt-list-sessions = Couldn’t list your sessions: { $error }
sessions-keep-new-messages-readable = Keep new messages readable
sessions-server-holds-keys-recovery = Your server holds their keys for you, and only your recovery key opens them. Otherwise you cannot read encrypted messages sent in that time.
sessions-recovery-key = Recovery key
sessions-moment = One moment…
sessions-end-sessions-once-device = End all sessions at once, the one on this device too.
sessions-sign-out-everywhere = Sign out everywhere…
sessions-end-all-ask = Sign { $user } out on all devices, this one too? To read earlier encrypted messages after signing in again, you need your recovery key or a file with your exported keys.
sessions-end-all-away = Encrypted messages sent until then won’t be readable. To keep those, sign out of your sessions one by one.
sessions-verified = Verified
sessions-not-verified = Not verified
sessions-session-name = Session name
sessions-password-not-right-try = That password is not right. Try again.
sessions-enter-password-sign-session = Enter your password to sign the session out.
sessions-server-signs-sessions-out = Your server signs sessions out on its account page, which opened in your browser. Refresh the list once you are done.
sessions-refresh = Refresh
sessions-sign-out-stops-getting = Sign out { $name }? It stops getting messages and must sign in again.

## Settings: who sees whether the user is there

sharing-nobody = Nobody sees it for now: your server shows it only to those you choose.
sharing-server-shows-choose = Your server shows it only to those you choose.
sharing-choose-sees = Choose who sees it
sharing-people = People on { $server }
sharing-people-server = People on your server
sharing-everyone-room-chat = Everyone there who is in a room or a chat with you
sharing-show-person = Show it to a person
sharing-once-room-chat = Once you are in a room or a chat with them.
sharing-hide-person-server = Hide it from a person or a server
sharing-person-never-sees-hiding = A person never sees it then. Hiding it from a server covers its people in the rooms above, but not those you add by name.
sharing-members-rooms = Members of rooms
sharing-add-room-info-room = Add a room from its info, if the room lets its members share it.
