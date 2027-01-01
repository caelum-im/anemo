# 繁體中文

## Used in many places

cancel = 取消
back = 返回
back-to-conversation = 返回對話
delete = 刪除
delete-ask = 刪除…
save = 儲存
reply = 回覆
join = 加入
leave = 離開
accept = 接受
decline = 拒絕
try-again = 重試
close = 關閉
settings = 設定
sign-out = 登出
sign-in-again = 重新登入
threads = 討論串
notifications = 通知
you = 你
members = { $count ->
   *[other] { $count } 位成員
}
replies = { $count ->
   *[other] { $count } 則回覆
}
presence-online = 上線
presence-away = 離開
presence-busy = 忙碌
presence-offline = 離線

## Days

today = 今天
yesterday = 昨天
date-long = %-m月%-d日 %A
date-long-year = %Y年%-m月%-d日
date-short = %-m月%-d日
date-short-year = %Y年%-m月

## The list of conversations

list-not-joined = 尚未加入
list-requests = 請求
list-favourites = 我的最愛
list-direct = 私人訊息
list-rooms = 聊天室
list-low-priority = 低優先順序
list-home = 首頁
list-all = 全部
list-only-unread = 未讀
list-find = 尋找對話
list-clear-search = 清除搜尋
list-new = 新對話
list-start-chat = 開始聊天
list-join-room = 加入或建立聊天室
list-no-matches = 沒有符合的結果
list-no-matches-about = 這裡沒有名為「{ $query }」的對話。
list-all-read = 全部已讀
list-all-read-about = 這裡的對話都沒有未讀訊息。
list-low-empty = 沒有低優先順序的對話
list-low-empty-about = 從對話的選單將它設為低優先順序，就會出現在這裡。
list-loading = 正在載入對話
list-loading-about = 伺服器傳來後就會顯示在這裡。
list-offline = 你已離線
list-offline-about = 連線後，你的對話會顯示在這裡。
list-signed-out-about = 重新登入以查看你的對話。
list-empty = 還沒有對話
list-no-messages = 還沒有訊息
list-wants-chat = 想和你聊天
list-invited-by = { $name } 邀請了你
list-invited = 你收到邀請
list-mentioned = { $name }，提及了你
list-unread = { $name }，未讀

## The menu of a conversation in the list

row-move-up = 上移
row-move-down = 下移
row-add-favourite = 加入我的最愛
row-remove-favourite = 從我的最愛移除
row-low-priority = 低優先順序
row-normal-priority = 恢復一般優先順序
row-mark-read = 標示為已讀
row-mark-unread = 標示為未讀
notify-default = 預設
notify-all = 所有訊息
notify-mentions = 僅限提及
notify-off = 關閉
leave-room = 離開 { $name }…
leave-chat = 離開此聊天…
leave-room-ask = 要離開 { $name } 嗎？你將不再收到那裡的訊息。
leave-chat-ask = 要離開與 { $name } 的聊天嗎？你將不再收到對方的訊息。
leave-forgotten = 先前的訊息也會從你的所有裝置上消失。

## Folders in the list, and closing a conversation

row-move = 移至
row-move-out = 從資料夾移出
row-close = 關閉聊天
chat-closed = 已關閉 { $name }。有新訊息時它會再次出現，你也可以透過搜尋找到它。
chat-closed-muted = 已關閉 { $name }。由於已設為靜音，你搜尋並開啟它後才會再次出現。
folder-new = 新增資料夾
folder-rename = 重新命名資料夾
folder-name = 名稱
folder-name-hint = 家人
folder-create = 建立
folder-rename-confirm = 重新命名
folder-delete = 刪除資料夾
folder-delete-ask = 要刪除資料夾「{ $name }」嗎？
folder-close-chats = 關閉其中的所有聊天
folder-close-chats-on = 它們會從清單中消失，但不會被刪除。
folder-close-chats-off = 它們會回到清單的其餘部分。
folder-open-label = { $name }，已展開的資料夾
folder-closed-label = { $name }，已收合的資料夾
folder-unread-label = { $name }，已收合的資料夾，未讀

## Above the messages

header-thread = 討論串
header-identity-changed = 身分已變更
header-call = 通話
header-search = 搜尋此對話
header-go-to-day = 前往某一天
header-follow-thread = 此討論串有回覆時通知我
header-unfollow-thread = 停止此討論串的通知
side-info = 資訊
side-members = 成員
header-more = 更多
header-show-members = 顯示成員清單
header-hide-members = 隱藏成員清單
header-server-notices = 來自伺服器的公告

## A conversation

offline = 你已離線。
offline-because = 你已離線：{ $reason }。
typing-one = { $a } 正在輸入…
typing-two = { $a } 和 { $b } 正在輸入…
typing-three = { $a }、{ $b } 和 { $c } 正在輸入…
typing-many = 多人正在輸入…
new-messages = { $count ->
   *[other] { $count } 則新訊息
}
new-messages-many = 超過 999 則新訊息
new-messages-go = { $messages }。前往第一則
jump-to-newest = 跳至最新訊息
invite-chat = { $name } 想和你聊天。
invite-room-by = { $name } 邀請你加入 { $room }。
invite-room = 你受邀加入 { $room }。
invite-block = 封鎖…
knock-waiting = 你已請求加入 { $room }。成員允許你進入後，你就能在這裡閱讀和發言。
knock-cancel = 取消請求
visit-ask = 請求加入
visit-reading = 你正在閱讀此聊天室，但尚未加入。
history-loading = 正在載入歷史訊息…
messages-loading = 正在載入訊息
messages-loading-about = 稍後就會顯示在這裡。
messages-start = 這是 { $name } 的開頭
messages-start-room = 打個招呼，或和大家分享些什麼。
messages-start-chat = 你傳送給 { $name } 的訊息會顯示在這裡。
threads-loading = 正在載入討論串…
threads-empty = 還沒有討論串
threads-empty-about = 在訊息的選單中選擇「在討論串中回覆」即可開始。
threads-failed = 無法載入討論串。
threads-more = 載入更多討論串
pick-conversation = 選擇對話
pick-conversation-about = 從左側選擇，或按 { $shortcut } 依名稱尋找。Alt+↑ 和 Alt+↓ 可在清單中移動。
pick-find = 尋找（{ $shortcut }）
no-account = 還沒有帳號
no-account-about = 新增帳號即可開始聊天。

## A message

message-new = 新訊息
message-not-sent = 未傳送
message-retry = 未傳送。重試
message-read-by = { $names } 已讀
message-not-encrypted = 未加密
message-open-thread = 開啟討論串，{ $replies }
message-locked = 無法解密此訊息。
message-locked-help = 顯示解密說明
message-locked-help-hide = 隱藏解密說明
message-locked-about = 金鑰可能稍後才會送達。如果訊息仍然鎖定，請寄件者重新傳送。
message-verify = 驗證此裝置
message-edited = 已編輯。顯示編輯紀錄
message-history = 編輯紀錄
message-edited-mark = （已編輯）
message-uploading = 正在上傳…
message-downloading = 正在下載… { $progress }
image-load = 載入圖片
image-loading = 正在載入圖片…
image-broken = 無法顯示圖片
show-sticker = 顯示貼圖
show-picture = 顯示圖片
show-video = 顯示影片
show-audio = 顯示音訊
show-file = 顯示檔案
spoiler = 劇透
spoiler-because = 劇透：{ $reason }
names-and = { $names } 和 { $last }
names-more = { $names } 和另外 { $count } 人
reacted-with = { $names } 回應了 { $emoji }

## The menu of a message

menu-delete-ask = 要為所有人刪除此訊息嗎？
menu-more-reactions = 更多回應
menu-react = 以 { $emoji } 回應
menu-reply-thread = 在討論串中回覆
menu-who-reacted = 誰回應了
menu-edit = 編輯
menu-copy-text = 複製文字
menu-copy-link = 複製連結
menu-show-pictures = 顯示圖片
menu-show-emoji = 顯示自訂表情符號
menu-forward = 轉傳
menu-save-gif = 儲存 GIF
menu-remove-gif = 從已儲存的 GIF 移除
menu-save-file = 儲存 { $name }
menu-pin = 釘選
menu-unpin = 取消釘選
menu-report = 檢舉
menu-translate = 翻譯

## Translating a message

translating = 正在翻譯…
translation-downloading = 正在下載此語言所需的檔案，{ $megabytes } MB…
translation-from = 翻譯自{ $language }
translation-hide = 隱藏
translation-hide-label = 隱藏翻譯
translation-unknown = 無法判斷此訊息的語言。
translation-same = 此訊息已經是你的語言。
translation-none = 目前還無法翻譯成你的語言。
translation-download-failed = 無法下載此語言所需的檔案。請檢查連線後重試。
translation-failed = 無法翻譯此訊息。

## Writing a message

write-message = 訊息
write-message-to = 傳訊息給 { $name }
write-thread = 在討論串中回覆
write-attach = 附加檔案
write-emoji = 表情符號
write-record = 錄製語音訊息
write-send = 傳送
write-nothing = 請輸入要傳送的訊息
write-everyone = 這裡的所有人
write-mention = 提及 { $name }
write-replying = 正在回覆 { $name }
write-cancel-reply = 取消回覆
write-editing = 正在編輯你的訊息
write-cancel-edit = 取消編輯
write-remove-file = 移除檔案
write-spoiler = 以劇透傳送
write-spoiler-reason = 劇透原因
write-together = 合併為一則訊息傳送
preview = 預覽
preview-add = 新增 { $site } 的預覽
preview-loading = 正在載入 { $site } 的預覽…
preview-none = { $site } 沒有預覽
preview-remove = 移除預覽

## Settings: the pages

page-profile = 個人檔案
page-privacy = 隱私與安全性
page-sessions = 工作階段
page-account = 帳號
page-device = 此裝置
page-app = 此應用程式
page-lock = 應用程式鎖定

## Settings: the parts of the pages

part-profile = 其他人看到的你
part-notifies = 哪些事會通知你
part-mobile = Android 通知
pause-mobile = 在電腦上使用時暫停訊息通知
pause-mobile-about = 與你的其他裝置分享你上次在桌面應用程式中使用此帳號的時間。閒置一分鐘內，Android 的訊息通知就會恢復。來電仍會響鈴。
part-closed = 應用程式關閉時
part-read-receipts = 已讀回條
part-encryption = 加密與復原
part-key-recipients = 誰可以閱讀加密訊息
part-keys = 訊息金鑰
part-who-sees = 誰可以看到你的上線狀態
part-invitations = 邀請
part-pictures = 圖片與影片
hide-notifications = 隱藏通知
hide-notifications-about = 通知不會發出聲音，只顯示你有幾則新訊息，不顯示是誰傳的或內容為何。來電仍會響鈴，但不顯示來電者。適用於此裝置上的所有帳號。
part-gif-links = GIF 連結
gif-links-ask = 先詢問
gif-links-load = 自動載入
gif-links-about = 在加密聊天室中，載入連結指向的圖片會讓你的主伺服器知道該連結。在其他聊天室中，這類連結一律會載入。適用於此裝置上的所有帳號。
part-ignored = 已忽略的人
part-lists = 應避開的人員清單
part-sessions = 你已登入的位置
part-signed-out = 當你在所有裝置上都已登出時
part-sign-out-everywhere = 從所有裝置登出
part-addresses = 電子郵件與電話
part-password = 密碼
part-support = 來自伺服器的協助
part-delete = 刪除帳號
part-theme = 主題
part-size = 大小
part-messages = 訊息
part-list = 對話清單
part-clock = 時鐘
part-emojis = 表情符號
part-avatar = 此裝置上的帳號頭像
part-search = 訊息搜尋
part-passphrase = 密碼短語
part-language = 語言
part-backup = 備份
part-screenshots = 螢幕截圖
part-about = 關於

## Settings: receipts

read-receipts-send = 傳送已讀回條
read-receipts-send-about = 其他人可從自己訊息上的勾號看到你讀到哪裡
read-receipts-private = 不公開已讀回條
read-receipts-private-about = 你的其他裝置仍會知道你讀了什麼，其他人則不會

## Settings: this app

theme-system = 跟隨系統
theme-light = 淺色
theme-dark = 深色
messages-roomy = 寬鬆
messages-compact = 緊湊
list-names = 名稱
list-pictures = 圖片與最後的訊息
clock-24 = 24 小時制
clock-12 = 12 小時制
emojis-twemoji = Twemoji
emojis-system = 系統內建
size-smaller = 縮小
size-larger = 放大
size-reset = 重設
language-about = 尚未翻譯的部分會以英文顯示。你從訊息選單翻譯的訊息也會使用此語言。
backup-about = 將你的帳號、設定與草稿儲存在一個檔案中，並以至少 8 個字元的密碼短語保護。其中不含加密金鑰：還原後會成為一部新裝置，你需要登入，並用復原金鑰閱讀先前的訊息。
backup-passphrase = 備份的密碼短語
backup-export = 匯出備份
backup-restore = 還原備份

## The app lock: its settings, and what shows while it is locked

lock-toggle = 鎖定應用程式
screenshots-toggle = 將螢幕截圖變黑
lock-title = 應用程式已鎖定
lock-password = 應用程式密碼
lock-open = 解鎖
