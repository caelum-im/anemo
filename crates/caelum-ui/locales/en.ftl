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

## Days. The signs that start with % stand for: %A the day of the week, %a the
## same in short, %B the month, %b the same in short, %-d the day of the month,
## %Y the year.

today = Today
yesterday = Yesterday
date-long = %A, %B %-d
date-long-year = %B %-d, %Y
date-short = %b %-d
date-short-year = %b %Y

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
list-start-chat = Start a chat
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
search-reach-months = Searched the messages of about the last three months.
# "thousands" is 20 or 100.
search-reach-newest = Searched about the newest { $thousands },000 messages of this chat.
search-reach-everything = Searched all messages of your chats, but for the oldest of very long ones.
search-searched-whole-conversation = Searched the whole conversation.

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
folder-name = Name
# An example of a folder's name.
folder-name-hint = Family
folder-create = Create
folder-rename-confirm = Rename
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
header-go-to-day = Go to a day
header-follow-thread = Notify me of replies in this thread
header-unfollow-thread = Stop notifications for this thread
side-info = Info
# The pictures and files of a conversation, beside its info.
side-files = Media
files-pictures = Pictures and videos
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
header-more = More
header-show-members = Show the member list
header-hide-members = Hide the member list
header-server-notices = Notices from your server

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
visit-ask = Ask to join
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

## A message

message-new = New messages
message-not-sent = Not sent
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

## The menu of a message

menu-delete-ask = Delete this message for everyone?
menu-more-reactions = More reactions
menu-react = React { $emoji }
menu-reply-thread = Reply in a thread
menu-who-reacted = Who reacted
menu-edit = Edit
menu-copy-text = Copy text
menu-copy-link = Copy link
menu-show-pictures = Show pictures
menu-show-emoji = Show custom emoji
menu-forward = Forward
menu-save-gif = Save GIF
menu-remove-gif = Remove from saved GIFs
menu-save-file = Save { $name }
menu-pin = Pin
menu-unpin = Unpin
menu-report = Report
menu-translate = Translate

## Translating a message

translating = Translating…
translation-downloading = Downloading what this language needs, { $megabytes } MB…
translation-from = Translated from { $language }
translation-hide = Hide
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
write-emoji = Emoji
write-record = Record a voice message
write-send = Send
write-nothing = Write a message to send
write-everyone = Everyone here
write-mention = Mention { $name }

## The bar over what is selected while writing

format-bold = Bold
format-italic = Italic
format-strike = Strikethrough
format-code = Code
format-link = Link
format-quote = Quote
format-spoiler = Spoiler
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
lock-open = Unlock
