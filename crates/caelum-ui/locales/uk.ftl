# Українська

## Used in many places

cancel = Скасувати
back = Назад
back-to-conversation = Назад до розмови
delete = Видалити
delete-ask = Видалити…
save = Зберегти
reply = Відповісти
join = Приєднатися
leave = Вийти
accept = Прийняти
decline = Відхилити
try-again = Спробувати ще раз
close = Закрити
settings = Налаштування
sign-out = Вийти з облікового запису
sign-in-again = Увійти знову
threads = Гілки
notifications = Сповіщення
you = Ви
members = { $count ->
    [one] { $count } учасник
    [few] { $count } учасники
    [many] { $count } учасників
   *[other] { $count } учасника
}
replies = { $count ->
    [one] { $count } відповідь
    [few] { $count } відповіді
    [many] { $count } відповідей
   *[other] { $count } відповіді
}
presence-online = У мережі
presence-away = Немає на місці
presence-busy = Не турбувати
presence-offline = Не в мережі

## Days

today = Сьогодні
yesterday = Учора
date-long = %A, %-d %B
date-long-year = %-d %B %Y
date-short = %-d %b
date-short-year = %b %Y

## The list of conversations

list-not-joined = Ви не учасник
list-requests = Запити
list-favourites = Вибране
list-direct = Особисті повідомлення
list-rooms = Кімнати
list-low-priority = Низький пріоритет
list-home = Головна
list-all = Усі
list-only-unread = Непрочитані
list-find = Знайти розмову
list-clear-search = Очистити пошук
list-new = Нова розмова
list-start-chat = Почати чат
list-join-room = Приєднатися до кімнати або створити її
list-no-matches = Нічого не знайдено
list-no-matches-about = Жодна розмова тут не називається «{ $query }».
list-all-read = Усе прочитано
list-all-read-about = Жодна розмова тут не має непрочитаних повідомлень.
list-low-empty = Немає нічого з низьким пріоритетом
list-low-empty-about = Надайте розмові низький пріоритет у її меню, щоб знайти її тут.
list-loading = Завантаження розмов
list-loading-about = Вони з’являються тут, щойно сервер їх надсилає.
list-offline = Ви не в мережі
list-offline-about = Ваші розмови з’являться тут, коли ви під’єднаєтеся.
list-signed-out-about = Увійдіть знову, щоб побачити свої розмови.
list-empty = Розмов ще немає
list-no-messages = Повідомлень ще немає
list-wants-chat = Хоче спілкуватися з вами
list-invited-by = Запрошення від { $name }
list-invited = Вас запрошено
list-mentioned = { $name }, згадка про вас
list-unread = { $name }, непрочитане

## The menu of a conversation in the list

row-move-up = Перемістити вгору
row-move-down = Перемістити вниз
row-add-favourite = Додати до вибраного
row-remove-favourite = Вилучити з вибраного
row-low-priority = Низький пріоритет
row-normal-priority = Повернути звичайний пріоритет
row-mark-read = Позначити прочитаним
row-mark-unread = Позначити непрочитаним
notify-default = Типово
notify-all = Усі повідомлення
notify-mentions = Лише згадки
notify-off = Вимкнено
leave-room = Вийти з { $name }…
leave-chat = Вийти з цього чату…
leave-room-ask = Вийти з { $name }? Ви більше не отримуватимете звідти повідомлень.
leave-chat-ask = Вийти з чату з { $name }? Ви більше не отримуватимете повідомлень від цієї людини.
leave-forgotten = Попередні теж зникнуть на всіх ваших пристроях.

## Folders in the list, and closing a conversation

row-move = Перемістити до
row-move-out = Вийняти з папки
row-close = Закрити чат
chat-closed = Закрито: { $name }. Нове повідомлення поверне чат, а знайти його можна через пошук.
chat-closed-muted = Закрито: { $name }. Сповіщення чату вимкнено, тож він повернеться, коли ви знайдете його й відкриєте.
folder-new = Нова папка
folder-rename = Перейменувати папку
folder-name = Назва
folder-name-hint = Родина
folder-create = Створити
folder-rename-confirm = Перейменувати
folder-delete = Видалити папку
folder-delete-ask = Видалити папку «{ $name }»?
folder-close-chats = Закрити всі чати в ній
folder-close-chats-on = Вони зникнуть зі списку, але не будуть видалені.
folder-close-chats-off = Вони повернуться до решти списку.
folder-open-label = { $name }, відкрита папка
folder-closed-label = { $name }, закрита папка
folder-unread-label = { $name }, закрита папка, непрочитане

## Above the messages

header-thread = Гілка
header-identity-changed = Ідентичність змінилася
header-call = Зателефонувати
header-search = Шукати в цій розмові
header-go-to-day = Перейти до дня
header-follow-thread = Сповіщати мене про відповіді в цій гілці
header-unfollow-thread = Вимкнути сповіщення цієї гілки
side-info = Відомості
side-members = Учасники
header-more = Більше
header-show-members = Показати список учасників
header-hide-members = Сховати список учасників
header-server-notices = Повідомлення від вашого сервера

## A conversation

offline = Ви не в мережі.
offline-because = Ви не в мережі: { $reason }.
typing-one = { $a } пише…
typing-two = { $a } і { $b } пишуть…
typing-three = { $a }, { $b } і { $c } пишуть…
typing-many = Кілька людей пишуть…
new-messages = { $count ->
    [one] { $count } нове повідомлення
    [few] { $count } нові повідомлення
    [many] { $count } нових повідомлень
   *[other] { $count } нового повідомлення
}
new-messages-many = Понад 999 нових повідомлень
new-messages-go = { $messages }. Перейти до першого
jump-to-newest = Перейти до найновішого повідомлення
invite-chat = { $name } хоче спілкуватися з вами.
invite-room-by = { $name } запрошує вас до { $room }.
invite-room = Вас запрошено до { $room }.
invite-block = Заблокувати…
knock-waiting = Ви попросилися до { $room }. Ви зможете читати й писати тут, коли вас впустить один з учасників.
knock-cancel = Скасувати запит
visit-ask = Попроситися
visit-reading = Ви читаєте цю кімнату, не перебуваючи в ній.
history-loading = Завантаження історії…
messages-loading = Завантаження повідомлень
messages-loading-about = За мить вони з’являться тут.
messages-start = Це початок { $name }
messages-start-room = Привітайтеся або поділіться чимось з усіма.
messages-start-chat = Повідомлення, які ви надішлете { $name }, з’являться тут.
threads-loading = Завантаження гілок…
threads-empty = Гілок ще немає
threads-empty-about = Щоб почати гілку, виберіть «Відповісти в гілці» в меню повідомлення.
threads-failed = Не вдалося завантажити гілки.
threads-more = Завантажити більше гілок
pick-conversation = Виберіть розмову
pick-conversation-about = Виберіть її ліворуч або натисніть { $shortcut }, щоб знайти за назвою. Alt+↑ і Alt+↓ переміщують списком.
pick-find = Знайти ({ $shortcut })
no-account = Облікового запису ще немає
no-account-about = Додайте обліковий запис, щоб почати спілкуватися.

## A message

message-new = Нові повідомлення
message-not-sent = Не надіслано
message-retry = Не надіслано. Спробувати ще раз
message-read-by = Прочитали: { $names }
message-not-encrypted = Не зашифровано
message-open-thread = Відкрити гілку, { $replies }
message-locked = Не вдалося розшифрувати це повідомлення.
message-locked-help = Показати довідку про розшифрування
message-locked-help-hide = Сховати довідку про розшифрування
message-locked-about = Ключ ще може надійти. Якщо повідомлення залишиться заблокованим, попросіть відправника надіслати його знову.
message-verify = Підтвердити цей пристрій
message-edited = Змінено. Показати історію змін
message-history = Історія змін
message-edited-mark = (змінено)
message-uploading = Вивантаження…
message-downloading = Завантаження… { $progress }
image-load = Завантажити зображення
image-loading = Завантаження зображення…
image-broken = Не вдається показати зображення
show-sticker = Показати наліпку
show-picture = Показати зображення
show-video = Показати відео
show-audio = Показати аудіо
show-file = Показати файл
spoiler = Спойлер
spoiler-because = Спойлер: { $reason }
names-and = { $names } і { $last }
names-more = { $names } і ще { $count }
reacted-with = { $names }: реакція { $emoji }

## The menu of a message

menu-delete-ask = Видалити це повідомлення для всіх?
menu-more-reactions = Більше реакцій
menu-react = Реакція { $emoji }
menu-reply-thread = Відповісти в гілці
menu-who-reacted = Хто відреагував
menu-edit = Редагувати
menu-copy-text = Копіювати текст
menu-copy-link = Копіювати посилання
menu-show-pictures = Показати зображення
menu-show-emoji = Показати власні емодзі
menu-forward = Переслати
menu-save-gif = Зберегти GIF
menu-remove-gif = Вилучити зі збережених GIF
menu-save-file = Зберегти { $name }
menu-pin = Закріпити
menu-unpin = Відкріпити
menu-report = Поскаржитися
menu-translate = Перекласти

## Translating a message

translating = Переклад…
translation-downloading = Завантаження потрібного для цієї мови, { $megabytes } МБ…
translation-from = Перекладено, мова оригіналу: { $language }
translation-hide = Сховати
translation-hide-label = Сховати переклад
translation-unknown = Не вдалося визначити мову цього повідомлення.
translation-same = Це повідомлення вже вашою мовою.
translation-none = Перекладу вашою мовою ще немає.
translation-download-failed = Не вдалося завантажити потрібне для цієї мови. Перевірте з’єднання та спробуйте ще раз.
translation-failed = Не вдалося перекласти це повідомлення.

## Writing a message

write-message = Повідомлення
write-message-to = Повідомлення для { $name }
write-thread = Відповісти в гілці
write-attach = Прикріпити
write-emoji = Емодзі
write-record = Записати голосове повідомлення
write-send = Надіслати
write-nothing = Напишіть повідомлення, щоб надіслати
write-everyone = Усі тут
write-mention = Згадати { $name }
write-replying = Відповідь для { $name }
write-cancel-reply = Скасувати відповідь
write-editing = Редагування вашого повідомлення
write-cancel-edit = Скасувати редагування
write-remove-file = Вилучити файл
write-spoiler = Надіслати як спойлер
write-spoiler-reason = Причина спойлера
write-together = Надіслати одним повідомленням
preview = Попередній перегляд
preview-add = Додати попередній перегляд { $site }
preview-loading = Завантаження попереднього перегляду { $site }…
preview-none = { $site } не має попереднього перегляду
preview-remove = Вилучити попередній перегляд

## Settings: the pages

page-profile = Профіль
page-privacy = Приватність і безпека
page-sessions = Сеанси
page-account = Обліковий запис
page-device = Цей пристрій
page-app = Цей застосунок
page-lock = Блокування застосунку

## Settings: the parts of the pages

part-profile = Яким вас бачать інші
part-notifies = Про що вас сповіщати
part-mobile = Сповіщення на Android
pause-mobile = Призупиняти сповіщення про повідомлення, поки ви активні на комп’ютері
pause-mobile-about = Повідомляє іншим вашим пристроям, коли ви востаннє користувалися цим обліковим записом у застосунку на комп’ютері. Сповіщення про повідомлення на Android відновляться протягом хвилини бездіяльності. Виклики все одно дзвонять.
part-closed = Поки застосунок закрито
part-read-receipts = Сповіщення про прочитання
part-encryption = Шифрування та відновлення
part-key-recipients = Хто може читати зашифровані повідомлення
part-keys = Ключі повідомлень
part-who-sees = Хто бачить вашу доступність
part-invitations = Запрошення
part-pictures = Зображення та відео
hide-notifications = Приховувати сповіщення
hide-notifications-about = Сповіщення беззвучні й показують лише кількість нових повідомлень, а не хто і що написав. Виклики все одно дзвонять, але не показують, хто телефонує. Діє для всіх облікових записів на цьому пристрої.
part-gif-links = Посилання на GIF
gif-links-ask = Спершу запитувати
gif-links-load = Завантажувати автоматично
gif-links-about = У зашифрованих кімнатах завантаження зображення за посиланням розкриває це посилання вашому домашньому серверу. В інших кімнатах такі посилання завантажуються завжди. Діє для всіх облікових записів на цьому пристрої.
part-ignored = Ігноровані люди
part-lists = Списки людей, яких слід уникати
part-sessions = Де ви ввійшли
part-signed-out = Поки ви ніде не ввійшли
part-sign-out-everywhere = Вийти всюди
part-addresses = Електронна пошта й телефон
part-password = Пароль
part-support = Допомога від вашого сервера
part-delete = Видалити обліковий запис
part-theme = Тема
part-size = Розмір
part-messages = Повідомлення
part-list = Список розмов
part-clock = Годинник
part-emojis = Емодзі
part-avatar = Аватар облікового запису на цьому пристрої
part-search = Пошук повідомлень
part-passphrase = Парольна фраза
part-language = Мова
part-backup = Резервна копія
part-screenshots = Знімки екрана
part-about = Про застосунок

## Settings: receipts

read-receipts-send = Надсилати сповіщення про прочитання
read-receipts-send-about = Люди бачать за позначками на своїх повідомленнях, доки ви прочитали
read-receipts-private = Не показувати іншим сповіщення про прочитання
read-receipts-private-about = Інші ваші пристрої все одно знають, що ви прочитали, а інші люди — ні

## Settings: this app

theme-system = Як у системі
theme-light = Світла
theme-dark = Темна
messages-roomy = Просторо
messages-compact = Компактно
list-names = Назви
list-pictures = Зображення та останні повідомлення
clock-24 = 24 години
clock-12 = 12 годин
emojis-twemoji = Twemoji
emojis-system = Системні
size-smaller = Менше
size-larger = Більше
size-reset = Скинути
language-about = Те, що ще не перекладено, показано англійською. Повідомлення, які ви перекладаєте з їхнього меню, теж будуть цією мовою.
backup-about = Зберігає ваші облікові записи, налаштування та чернетки в одному файлі, захищеному парольною фразою щонайменше з 8 символів. Ключів шифрування в ньому немає: там, де ви його відновите, буде новий пристрій, на якому ви ввійдете і який прочитає попередні повідомлення за допомогою вашого ключа відновлення.
backup-passphrase = Парольна фраза резервної копії
backup-export = Експортувати резервну копію
backup-restore = Відновити з резервної копії

## The app lock: its settings, and what shows while it is locked

lock-toggle = Блокувати застосунок
screenshots-toggle = Затемнювати знімки екрана
lock-title = Застосунок заблоковано
lock-password = Пароль застосунку
lock-open = Розблокувати
