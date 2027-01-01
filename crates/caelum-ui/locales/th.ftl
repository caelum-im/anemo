# ไทย

## Used in many places

cancel = ยกเลิก
back = กลับ
back-to-conversation = กลับไปที่การสนทนา
delete = ลบ
delete-ask = ลบ…
save = บันทึก
reply = ตอบกลับ
join = เข้าร่วม
leave = ออก
accept = ยอมรับ
decline = ปฏิเสธ
try-again = ลองอีกครั้ง
close = ปิด
settings = การตั้งค่า
sign-out = ออกจากระบบ
sign-in-again = เข้าสู่ระบบอีกครั้ง
threads = เธรด
notifications = การแจ้งเตือน
you = คุณ
members = { $count ->
   *[other] สมาชิก { $count } คน
}
replies = { $count ->
   *[other] { $count } การตอบกลับ
}
presence-online = ออนไลน์
presence-away = ไม่อยู่
presence-busy = ไม่ว่าง
presence-offline = ออฟไลน์

## Days

today = วันนี้
yesterday = เมื่อวาน
date-long = %Aที่ %-d %B
date-long-year = %-d %B %Y
date-short = %-d %b
date-short-year = %b %Y

## The list of conversations

list-not-joined = ยังไม่ได้เข้าร่วม
list-requests = คำขอ
list-favourites = รายการโปรด
list-direct = ข้อความส่วนตัว
list-rooms = ห้อง
list-low-priority = ความสำคัญต่ำ
list-home = หน้าแรก
list-all = ทั้งหมด
list-only-unread = ยังไม่ได้อ่าน
list-find = ค้นหาการสนทนา
list-clear-search = ล้างการค้นหา
list-new = การสนทนาใหม่
list-start-chat = เริ่มแชต
list-join-room = เข้าร่วมหรือสร้างห้อง
list-no-matches = ไม่พบผลลัพธ์
list-no-matches-about = ไม่มีการสนทนาที่นี่ชื่อ “{ $query }”
list-all-read = อ่านครบแล้ว
list-all-read-about = ไม่มีการสนทนาที่นี่ที่มีข้อความยังไม่ได้อ่าน
list-low-empty = ไม่มีรายการที่มีความสำคัญต่ำ
list-low-empty-about = ตั้งการสนทนาเป็นความสำคัญต่ำจากเมนูของการสนทนานั้นเพื่อให้พบได้ที่นี่
list-loading = กำลังโหลดการสนทนา
list-loading-about = จะแสดงที่นี่เมื่อเซิร์ฟเวอร์ส่งมา
list-offline = คุณออฟไลน์อยู่
list-offline-about = การสนทนาของคุณจะแสดงที่นี่เมื่อคุณเชื่อมต่อแล้ว
list-signed-out-about = เข้าสู่ระบบอีกครั้งเพื่อดูการสนทนาของคุณ
list-empty = ยังไม่มีการสนทนา
list-no-messages = ยังไม่มีข้อความ
list-wants-chat = ต้องการแชตกับคุณ
list-invited-by = { $name } เชิญคุณ
list-invited = คุณได้รับคำเชิญ
list-mentioned = { $name } กล่าวถึงคุณ
list-unread = { $name } ยังไม่ได้อ่าน

## The menu of a conversation in the list

row-move-up = เลื่อนขึ้น
row-move-down = เลื่อนลง
row-add-favourite = เพิ่มในรายการโปรด
row-remove-favourite = นำออกจากรายการโปรด
row-low-priority = ความสำคัญต่ำ
row-normal-priority = กลับเป็นความสำคัญปกติ
row-mark-read = ทำเครื่องหมายว่าอ่านแล้ว
row-mark-unread = ทำเครื่องหมายว่ายังไม่ได้อ่าน
notify-default = ค่าเริ่มต้น
notify-all = ทุกข้อความ
notify-mentions = เฉพาะการกล่าวถึง
notify-off = ปิด
leave-room = ออกจาก { $name }…
leave-chat = ออกจากแชตนี้…
leave-room-ask = ออกจาก { $name } ใช่ไหม คุณจะไม่ได้รับข้อความจากที่นั่นอีก
leave-chat-ask = ออกจากแชตกับ { $name } ใช่ไหม คุณจะไม่ได้รับข้อความจากคนนี้อีก
leave-forgotten = ข้อความก่อนหน้านี้จะหายไปจากอุปกรณ์ทั้งหมดของคุณด้วย

## Folders in the list, and closing a conversation

row-move = ย้ายไปที่
row-move-out = นำออกจากโฟลเดอร์
row-close = ปิดแชต
chat-closed = ปิด { $name } แล้ว ข้อความใหม่จะทำให้แชตกลับมา และคุณค้นหาแชตนี้ได้
chat-closed-muted = ปิด { $name } แล้ว เนื่องจากปิดเสียงไว้ แชตจะกลับมาเมื่อคุณค้นหาและเปิดแชตนี้
folder-new = โฟลเดอร์ใหม่
folder-rename = เปลี่ยนชื่อโฟลเดอร์
folder-name = ชื่อ
folder-name-hint = ครอบครัว
folder-create = สร้าง
folder-rename-confirm = เปลี่ยนชื่อ
folder-delete = ลบโฟลเดอร์
folder-delete-ask = ลบโฟลเดอร์ “{ $name }” ใช่ไหม
folder-close-chats = ปิดแชตทั้งหมดในโฟลเดอร์
folder-close-chats-on = แชตจะหายไปจากรายการ แต่ไม่ถูกลบ
folder-close-chats-off = แชตจะกลับไปอยู่ในรายการตามเดิม
folder-open-label = { $name } โฟลเดอร์ที่เปิดอยู่
folder-closed-label = { $name } โฟลเดอร์ที่ปิดอยู่
folder-unread-label = { $name } โฟลเดอร์ที่ปิดอยู่ ยังไม่ได้อ่าน

## Above the messages

header-thread = เธรด
header-identity-changed = ข้อมูลประจำตัวเปลี่ยนไป
header-call = โทร
header-search = ค้นหาในการสนทนานี้
header-go-to-day = ไปยังวันที่
header-follow-thread = แจ้งเตือนฉันเมื่อมีการตอบกลับในเธรดนี้
header-unfollow-thread = หยุดการแจ้งเตือนของเธรดนี้
side-info = ข้อมูล
side-members = สมาชิก
header-more = เพิ่มเติม
header-show-members = แสดงรายชื่อสมาชิก
header-hide-members = ซ่อนรายชื่อสมาชิก
header-server-notices = ประกาศจากเซิร์ฟเวอร์ของคุณ

## A conversation

offline = คุณออฟไลน์อยู่
offline-because = คุณออฟไลน์อยู่: { $reason }
typing-one = { $a } กำลังพิมพ์…
typing-two = { $a } และ { $b } กำลังพิมพ์…
typing-three = { $a }, { $b } และ { $c } กำลังพิมพ์…
typing-many = หลายคนกำลังพิมพ์…
new-messages = { $count ->
   *[other] { $count } ข้อความใหม่
}
new-messages-many = ข้อความใหม่มากกว่า 999 ข้อความ
new-messages-go = { $messages } ไปที่ข้อความแรก
jump-to-newest = ไปที่ข้อความล่าสุด
invite-chat = { $name } ต้องการแชตกับคุณ
invite-room-by = { $name } เชิญคุณเข้าร่วม { $room }
invite-room = คุณได้รับคำเชิญให้เข้าร่วม { $room }
invite-block = บล็อก…
knock-waiting = คุณขอเข้าร่วม { $room } แล้ว คุณจะอ่านและเขียนที่นี่ได้เมื่อมีสมาชิกให้คุณเข้า
knock-cancel = ยกเลิกคำขอ
visit-ask = ขอเข้าร่วม
visit-reading = คุณกำลังอ่านห้องนี้โดยไม่ได้เข้าร่วม
history-loading = กำลังโหลดประวัติ…
messages-loading = กำลังโหลดข้อความ
messages-loading-about = จะแสดงที่นี่ในอีกสักครู่
messages-start = นี่คือจุดเริ่มต้นของ { $name }
messages-start-room = ทักทายหรือแบ่งปันอะไรกับทุกคน
messages-start-chat = ข้อความที่คุณส่งถึง { $name } จะแสดงที่นี่
threads-loading = กำลังโหลดเธรด…
threads-empty = ยังไม่มีเธรด
threads-empty-about = เลือก “ตอบกลับในเธรด” ในเมนูของข้อความเพื่อเริ่มเธรด
threads-failed = โหลดเธรดไม่สำเร็จ
threads-more = โหลดเธรดเพิ่มเติม
pick-conversation = เลือกการสนทนา
pick-conversation-about = เลือกการสนทนาทางซ้าย หรือกด { $shortcut } เพื่อค้นหาตามชื่อ Alt+↑ และ Alt+↓ ใช้เลื่อนในรายการ
pick-find = ค้นหา ({ $shortcut })
no-account = ยังไม่มีบัญชี
no-account-about = เพิ่มบัญชีเพื่อเริ่มแชต

## A message

message-new = ข้อความใหม่
message-not-sent = ยังไม่ได้ส่ง
message-retry = ยังไม่ได้ส่ง ลองอีกครั้ง
message-read-by = อ่านแล้วโดย { $names }
message-not-encrypted = ไม่ได้เข้ารหัส
message-open-thread = เปิดเธรด { $replies }
message-locked = ถอดรหัสข้อความนี้ไม่สำเร็จ
message-locked-help = แสดงความช่วยเหลือเรื่องการถอดรหัส
message-locked-help-hide = ซ่อนความช่วยเหลือเรื่องการถอดรหัส
message-locked-about = กุญแจอาจยังมาถึงได้ หากข้อความยังล็อกอยู่ ให้ขอผู้ส่งส่งอีกครั้ง
message-verify = ยืนยันอุปกรณ์นี้
message-edited = แก้ไขแล้ว แสดงประวัติการแก้ไข
message-history = ประวัติการแก้ไข
message-edited-mark = (แก้ไขแล้ว)
message-uploading = กำลังอัปโหลด…
message-downloading = กำลังดาวน์โหลด… { $progress }
image-load = โหลดรูปภาพ
image-loading = กำลังโหลดรูปภาพ…
image-broken = แสดงรูปภาพไม่ได้
show-sticker = แสดงสติกเกอร์
show-picture = แสดงรูปภาพ
show-video = แสดงวิดีโอ
show-audio = แสดงเสียง
show-file = แสดงไฟล์
spoiler = สปอยล์
spoiler-because = สปอยล์: { $reason }
names-and = { $names } และ { $last }
names-more = { $names } และอีก { $count } คน
reacted-with = { $names } แสดงความรู้สึก { $emoji }

## The menu of a message

menu-delete-ask = ลบข้อความนี้สำหรับทุกคนใช่ไหม
menu-more-reactions = ความรู้สึกเพิ่มเติม
menu-react = แสดงความรู้สึก { $emoji }
menu-reply-thread = ตอบกลับในเธรด
menu-who-reacted = ใครแสดงความรู้สึกบ้าง
menu-edit = แก้ไข
menu-copy-text = คัดลอกข้อความ
menu-copy-link = คัดลอกลิงก์
menu-show-pictures = แสดงรูปภาพ
menu-show-emoji = แสดงอีโมจิที่กำหนดเอง
menu-forward = ส่งต่อ
menu-save-gif = บันทึก GIF
menu-remove-gif = นำออกจาก GIF ที่บันทึกไว้
menu-save-file = บันทึก { $name }
menu-pin = ปักหมุด
menu-unpin = เลิกปักหมุด
menu-report = รายงาน
menu-translate = แปล

## Translating a message

translating = กำลังแปล…
translation-downloading = กำลังดาวน์โหลดสิ่งที่ภาษานี้ต้องใช้ { $megabytes } MB…
translation-from = แปลจาก { $language }
translation-hide = ซ่อน
translation-hide-label = ซ่อนคำแปล
translation-unknown = ระบุไม่ได้ว่าข้อความนี้เป็นภาษาใด
translation-same = ข้อความนี้เป็นภาษาของคุณอยู่แล้ว
translation-none = ยังไม่มีการแปลเป็นภาษาของคุณ
translation-download-failed = ดาวน์โหลดสิ่งที่ภาษานี้ต้องใช้ไม่สำเร็จ ตรวจสอบการเชื่อมต่อแล้วลองอีกครั้ง
translation-failed = แปลข้อความนี้ไม่สำเร็จ

## Writing a message

write-message = ข้อความ
write-message-to = ข้อความถึง { $name }
write-thread = ตอบกลับในเธรด
write-attach = แนบ
write-emoji = อีโมจิ
write-record = บันทึกข้อความเสียง
write-send = ส่ง
write-nothing = เขียนข้อความเพื่อส่ง
write-everyone = ทุกคนที่นี่
write-mention = กล่าวถึง { $name }
write-replying = กำลังตอบกลับ { $name }
write-cancel-reply = ยกเลิกการตอบกลับ
write-editing = กำลังแก้ไขข้อความของคุณ
write-cancel-edit = ยกเลิกการแก้ไข
write-remove-file = นำไฟล์ออก
write-spoiler = ส่งเป็นสปอยล์
write-spoiler-reason = เหตุผลของสปอยล์
write-together = ส่งเป็นข้อความเดียว
preview = ตัวอย่าง
preview-add = เพิ่มตัวอย่างของ { $site }
preview-loading = กำลังโหลดตัวอย่างของ { $site }…
preview-none = { $site } ไม่มีตัวอย่าง
preview-remove = นำตัวอย่างออก

## Settings: the pages

page-profile = โปรไฟล์
page-privacy = ความเป็นส่วนตัวและความปลอดภัย
page-sessions = เซสชัน
page-account = บัญชี
page-device = อุปกรณ์นี้
page-app = แอปนี้
page-lock = ล็อกแอป

## Settings: the parts of the pages

part-profile = คนอื่นเห็นคุณอย่างไร
part-notifies = สิ่งที่แจ้งเตือนคุณ
part-mobile = การแจ้งเตือนบน Android
pause-mobile = หยุดแจ้งเตือนข้อความชั่วคราวขณะใช้งานบนเดสก์ท็อป
pause-mobile-about = แชร์เวลาที่คุณใช้บัญชีนี้ล่าสุดในแอปเดสก์ท็อปให้อุปกรณ์อื่นของคุณ การแจ้งเตือนข้อความบน Android จะกลับมาภายในหนึ่งนาทีเมื่อไม่มีการใช้งาน สายเรียกเข้ายังดังตามปกติ
part-closed = ขณะที่ปิดแอป
part-read-receipts = การแจ้งว่าอ่านแล้ว
part-encryption = การเข้ารหัสและการกู้คืน
part-key-recipients = ใครอ่านข้อความที่เข้ารหัสได้
part-keys = กุญแจของข้อความ
part-who-sees = ใครเห็นสถานะของคุณ
part-invitations = คำเชิญ
part-pictures = รูปภาพและวิดีโอ
hide-notifications = ซ่อนการแจ้งเตือน
hide-notifications-about = การแจ้งเตือนจะไม่มีเสียงและบอกเพียงจำนวนข้อความใหม่ ไม่บอกว่าใครเขียนหรือเขียนอะไร สายเรียกเข้ายังดังแต่ไม่บอกว่าใครโทร มีผลกับทุกบัญชีบนอุปกรณ์นี้
part-gif-links = ลิงก์ GIF
gif-links-ask = ถามก่อน
gif-links-load = โหลดอัตโนมัติ
gif-links-about = ในห้องที่เข้ารหัส การโหลดรูปภาพจากลิงก์จะทำให้โฮมเซิร์ฟเวอร์ของคุณรู้ลิงก์นั้น ในห้องอื่น ลิงก์แบบนี้จะโหลดเสมอ มีผลกับทุกบัญชีบนอุปกรณ์นี้
part-ignored = คนที่เพิกเฉย
part-lists = รายชื่อคนที่ควรหลีกเลี่ยง
part-sessions = ที่ที่คุณเข้าสู่ระบบอยู่
part-signed-out = ขณะที่คุณออกจากระบบทุกที่แล้ว
part-sign-out-everywhere = ออกจากระบบทุกที่
part-addresses = อีเมลและโทรศัพท์
part-password = รหัสผ่าน
part-support = ความช่วยเหลือจากเซิร์ฟเวอร์ของคุณ
part-delete = ลบบัญชี
part-theme = ธีม
part-size = ขนาด
part-messages = ข้อความ
part-list = รายการการสนทนา
part-clock = นาฬิกา
part-emojis = อีโมจิ
part-avatar = อวาตาร์ของบัญชีบนอุปกรณ์นี้
part-search = การค้นหาข้อความ
part-passphrase = วลีรหัสผ่าน
part-language = ภาษา
part-backup = ข้อมูลสำรอง
part-screenshots = ภาพหน้าจอ
part-about = เกี่ยวกับ

## Settings: receipts

read-receipts-send = ส่งการแจ้งว่าอ่านแล้ว
read-receipts-send-about = คนอื่นเห็นว่าคุณอ่านถึงไหนจากเครื่องหมายถูกบนข้อความของพวกเขา
read-receipts-private = เก็บการแจ้งว่าอ่านแล้วเป็นส่วนตัว
read-receipts-private-about = อุปกรณ์อื่นของคุณยังรู้ว่าคุณอ่านอะไรแล้ว แต่คนอื่นไม่รู้

## Settings: this app

theme-system = ตามระบบ
theme-light = สว่าง
theme-dark = มืด
messages-roomy = โปร่ง
messages-compact = กระชับ
list-names = ชื่อ
list-pictures = รูปภาพและข้อความล่าสุด
clock-24 = 24 ชั่วโมง
clock-12 = 12 ชั่วโมง
emojis-twemoji = Twemoji
emojis-system = จากระบบ
size-smaller = เล็กลง
size-larger = ใหญ่ขึ้น
size-reset = รีเซ็ต
language-about = ส่วนที่ยังไม่ได้แปลจะแสดงเป็นภาษาอังกฤษ ข้อความที่คุณแปลจากเมนูของข้อความก็จะเป็นภาษานี้ด้วย
backup-about = บันทึกบัญชี การตั้งค่า และฉบับร่างของคุณไว้ในไฟล์เดียว ซึ่งป้องกันด้วยวลีรหัสผ่านอย่างน้อย 8 อักขระ ไม่มีกุญแจเข้ารหัสอยู่ในไฟล์ ที่ที่คุณกู้คืนจะกลายเป็นอุปกรณ์ใหม่ ซึ่งคุณต้องเข้าสู่ระบบและจะอ่านข้อความก่อนหน้านี้ด้วยกุญแจกู้คืนของคุณ
backup-passphrase = วลีรหัสผ่านของข้อมูลสำรอง
backup-export = ส่งออกข้อมูลสำรอง
backup-restore = กู้คืนข้อมูลสำรอง

## The app lock: its settings, and what shows while it is locked

lock-toggle = ล็อกแอป
screenshots-toggle = ทำให้ภาพหน้าจอเป็นสีดำ
lock-title = แอปถูกล็อกอยู่
lock-password = รหัสผ่านของแอป
lock-open = ปลดล็อก
