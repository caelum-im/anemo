# Magyar

## Used in many places

cancel = Mégse
back = Vissza
back-to-conversation = Vissza a beszélgetéshez
delete = Törlés
delete-ask = Törlés…
save = Mentés
reply = Válasz
join = Csatlakozás
leave = Kilépés
accept = Elfogadás
decline = Elutasítás
try-again = Újra
close = Bezárás
settings = Beállítások
sign-out = Kijelentkezés
sign-in-again = Bejelentkezés újra
threads = Szálak
notifications = Értesítések
you = Te
members = { $count ->
    [one] { $count } tag
   *[other] { $count } tag
}
replies = { $count ->
    [one] { $count } válasz
   *[other] { $count } válasz
}
presence-online = Elérhető
presence-away = Nincs a gépnél
presence-busy = Elfoglalt
presence-offline = Nem elérhető

## Days

today = Ma
yesterday = Tegnap
date-long = %B %-d., %A
date-long-year = %Y. %B %-d.
date-short = %b %-d.
date-short-year = %Y. %b

## The list of conversations

list-not-joined = Nem tagja
list-requests = Kérések
list-favourites = Kedvencek
list-direct = Közvetlen üzenetek
list-rooms = Szobák
list-low-priority = Alacsony prioritás
list-home = Kezdőlap
list-all = Mind
list-only-unread = Olvasatlan
list-find = Beszélgetés keresése
list-clear-search = Keresés törlése
list-new = Új beszélgetés
list-start-chat = Csevegés indítása
list-join-room = Csatlakozás szobához vagy új létrehozása
list-no-matches = Nincs találat
list-no-matches-about = Itt egy beszélgetés neve sem „{ $query }”.
list-all-read = Minden elolvasva
list-all-read-about = Itt egy beszélgetésben sincs olvasatlan üzenet.
list-low-empty = Semmi sincs alacsony prioritással
list-low-empty-about = Adj egy beszélgetésnek alacsony prioritást a menüjéből, hogy itt megtaláld.
list-loading = Beszélgetések betöltése
list-loading-about = Itt jelennek meg, ahogy a kiszolgáló elküldi őket.
list-offline = Nincs kapcsolat
list-offline-about = A beszélgetéseid itt jelennek meg, ha létrejött a kapcsolat.
list-signed-out-about = Jelentkezz be újra a beszélgetéseid megtekintéséhez.
list-empty = Még nincs beszélgetés
list-no-messages = Még nincs üzenet
list-wants-chat = Csevegni szeretne veled
list-invited-by = { $name } meghívott
list-invited = Meghívást kaptál
list-mentioned = { $name }, megemlített
list-unread = { $name }, olvasatlan

## The menu of a conversation in the list

row-move-up = Mozgatás fel
row-move-down = Mozgatás le
row-add-favourite = Hozzáadás a kedvencekhez
row-remove-favourite = Eltávolítás a kedvencekből
row-low-priority = Alacsony prioritás
row-normal-priority = Vissza normál prioritásra
row-mark-read = Megjelölés olvasottként
row-mark-unread = Megjelölés olvasatlanként
notify-default = Alapértelmezett
notify-all = Minden üzenet
notify-mentions = Csak említések
notify-off = Ki
leave-room = Kilépés innen: { $name }…
leave-chat = Kilépés ebből a csevegésből…
leave-room-ask = Kilépsz innen: { $name }? Nem kapod meg többé az üzeneteit.
leave-chat-ask = Kilépsz a csevegésből vele: { $name }? Nem kapod meg többé az üzeneteit.
leave-forgotten = A korábbiak is eltűnnek az összes eszközödről.

## Folders in the list, and closing a conversation

row-move = Áthelyezés ide
row-move-out = Kivétel a mappából
row-close = Csevegés bezárása
chat-closed = Bezárva: { $name }. Egy új üzenet visszahozza, és kereséssel is megtalálod.
chat-closed-muted = Bezárva: { $name }. Mivel némítva van, akkor tér vissza, ha megkeresed és megnyitod.
folder-new = Új mappa
folder-rename = Mappa átnevezése
folder-name = Név
folder-name-hint = Család
folder-create = Létrehozás
folder-rename-confirm = Átnevezés
folder-delete = Mappa törlése
folder-delete-ask = Törlöd a(z) „{ $name }” mappát?
folder-close-chats = A benne lévő összes csevegés bezárása
folder-close-chats-on = Eltűnnek a listából, de nem törlődnek.
folder-close-chats-off = Visszakerülnek a lista többi részébe.
folder-open-label = { $name }, nyitott mappa
folder-closed-label = { $name }, csukott mappa
folder-unread-label = { $name }, csukott mappa, olvasatlan

## Above the messages

header-thread = Szál
header-identity-changed = Az azonosság megváltozott
header-call = Hívás
header-search = Keresés ebben a beszélgetésben
header-go-to-day = Ugrás egy napra
header-follow-thread = Értesítés a szál válaszairól
header-unfollow-thread = Értesítések leállítása ennél a szálnál
side-info = Információ
side-members = Tagok
header-more = Továbbiak
header-show-members = Taglista megjelenítése
header-hide-members = Taglista elrejtése
header-server-notices = A kiszolgáló közleményei

## A conversation

offline = Nincs kapcsolat.
offline-because = Nincs kapcsolat: { $reason }.
typing-one = { $a } ír…
typing-two = { $a } és { $b } ír…
typing-three = { $a }, { $b } és { $c } ír…
typing-many = Többen is írnak…
new-messages = { $count ->
    [one] { $count } új üzenet
   *[other] { $count } új üzenet
}
new-messages-many = Több mint 999 új üzenet
new-messages-go = { $messages }. Ugrás az elsőre
jump-to-newest = Ugrás a legújabb üzenethez
invite-chat = { $name } csevegni szeretne veled.
invite-room-by = { $name } meghívott ide: { $room }.
invite-room = Meghívást kaptál ide: { $room }.
invite-block = Letiltás…
knock-waiting = Kérted, hogy csatlakozhass ide: { $room }. Akkor olvashatsz és írhatsz itt, ha egy tag beenged.
knock-cancel = Kérés visszavonása
visit-ask = Csatlakozás kérése
visit-reading = Úgy olvasod ezt a szobát, hogy nem vagy a tagja.
history-loading = Előzmények betöltése…
messages-loading = Üzenetek betöltése
messages-loading-about = Hamarosan megjelennek itt.
messages-start = Ez a kezdete ennek: { $name }
messages-start-room = Köszönj, vagy ossz meg valamit mindenkivel.
messages-start-chat = Itt jelennek meg az üzenetek, amelyeket neki küldesz: { $name }.
threads-loading = Szálak betöltése…
threads-empty = Még nincs szál
threads-empty-about = Új szál indításához válaszd a „Válasz szálban” lehetőséget egy üzenet menüjében.
threads-failed = Nem sikerült betölteni a szálakat.
threads-more = További szálak betöltése
pick-conversation = Válassz egy beszélgetést
pick-conversation-about = Válassz egyet bal oldalt, vagy a { $shortcut } lenyomásával keress név szerint. Az Alt+↑ és az Alt+↓ végiglépked a listán.
pick-find = Keresés ({ $shortcut })
no-account = Még nincs fiók
no-account-about = Adj hozzá egy fiókot a csevegéshez.

## A message

message-new = Új üzenetek
message-not-sent = Nincs elküldve
message-retry = Nincs elküldve. Újra
message-read-by = Olvasta: { $names }
message-not-encrypted = Nincs titkosítva
message-open-thread = Szál megnyitása, { $replies }
message-locked = Nem sikerült visszafejteni ezt az üzenetet.
message-locked-help = Visszafejtési súgó megjelenítése
message-locked-help-hide = Visszafejtési súgó elrejtése
message-locked-about = A kulcs még megérkezhet. Ha az üzenet zárolva marad, kérd meg a feladót, hogy küldje el újra.
message-verify = Eszköz ellenőrzése
message-edited = Szerkesztve. Szerkesztési előzmények megjelenítése
message-history = Szerkesztési előzmények
message-edited-mark = (szerkesztve)
message-uploading = Feltöltés…
message-downloading = Letöltés… { $progress }
image-load = Kép betöltése
image-loading = Kép betöltése…
image-broken = A kép nem jeleníthető meg
show-sticker = Matrica megjelenítése
show-picture = Kép megjelenítése
show-video = Videó megjelenítése
show-audio = Hang megjelenítése
show-file = Fájl megjelenítése
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
names-and = { $names } és { $last }
names-more = { $names } és még { $count }
reacted-with = { $names } reakciója: { $emoji }

## The menu of a message

menu-delete-ask = Törlöd ezt az üzenetet mindenkinél?
menu-more-reactions = További reakciók
menu-react = Reagálás: { $emoji }
menu-reply-thread = Válasz szálban
menu-who-reacted = Ki reagált
menu-edit = Szerkesztés
menu-copy-text = Szöveg másolása
menu-copy-link = Hivatkozás másolása
menu-show-pictures = Képek megjelenítése
menu-show-emoji = Egyéni emodzsik megjelenítése
menu-forward = Továbbítás
menu-save-gif = GIF mentése
menu-remove-gif = Eltávolítás a mentett GIF-ek közül
menu-save-file = { $name } mentése
menu-pin = Kitűzés
menu-unpin = Kitűzés megszüntetése
menu-report = Jelentés
menu-translate = Fordítás

## Translating a message

translating = Fordítás…
translation-downloading = A nyelvhez szükséges fájlok letöltése, { $megabytes } MB…
translation-from = Lefordítva, eredeti nyelv: { $language }
translation-hide = Elrejtés
translation-hide-label = Fordítás elrejtése
translation-unknown = Nem sikerült megállapítani az üzenet nyelvét.
translation-same = Ez az üzenet már a te nyelveden van.
translation-none = A te nyelvedre még nincs fordítás.
translation-download-failed = Nem sikerült letölteni a nyelvhez szükséges fájlokat. Ellenőrizd a kapcsolatot, és próbáld újra.
translation-failed = Nem sikerült lefordítani ezt az üzenetet.

## Writing a message

write-message = Üzenet
write-message-to = Üzenet neki: { $name }
write-thread = Válasz a szálban
write-attach = Csatolás
write-emoji = Emodzsi
write-record = Hangüzenet felvétele
write-send = Küldés
write-nothing = Írj egy üzenetet a küldéshez
write-everyone = Mindenki itt
write-mention = { $name } megemlítése
write-replying = Válasz neki: { $name }
write-cancel-reply = Válasz elvetése
write-editing = Üzenet szerkesztése
write-cancel-edit = Szerkesztés elvetése
write-remove-file = Fájl eltávolítása
write-spoiler = Küldés spoilerként
write-spoiler-reason = A spoiler oka
write-together = Küldés egy üzenetként
preview = Előnézet
preview-add = { $site } előnézetének hozzáadása
preview-loading = { $site } előnézetének betöltése…
preview-none = Ennek nincs előnézete: { $site }
preview-remove = Előnézet eltávolítása

## Settings: the pages

page-profile = Profil
page-privacy = Adatvédelem és biztonság
page-sessions = Munkamenetek
page-account = Fiók
page-device = Ez az eszköz
page-app = Ez az alkalmazás
page-lock = Alkalmazászár

## Settings: the parts of the pages

part-profile = Hogyan látnak mások
part-notifies = Miről kapsz értesítést
part-mobile = Androidos értesítések
pause-mobile = Üzenetértesítések szüneteltetése, amíg a számítógépen aktív vagy
pause-mobile-about = Megosztja a többi eszközöddel, hogy mikor használtad utoljára ezt a fiókot az asztali alkalmazásban. Az androidos üzenetértesítések egy percnyi tétlenségen belül folytatódnak. A hívások továbbra is csengenek.
part-closed = Amíg az alkalmazás be van zárva
part-read-receipts = Olvasási visszajelzések
part-encryption = Titkosítás és helyreállítás
part-key-recipients = Ki olvashatja a titkosított üzeneteket
part-keys = Üzenetkulcsok
part-who-sees = Ki látja, hogy elérhető vagy-e
part-invitations = Meghívások
part-pictures = Képek és videók
hide-notifications = Értesítések elrejtése
hide-notifications-about = Az értesítések nem adnak hangot, és csak azt mondják meg, hány új üzeneted van, azt nem, hogy ki írt vagy mit. A hívások továbbra is csengenek, de nem mondják meg, ki hív. Az eszközön lévő összes fiókra vonatkozik.
part-gif-links = GIF-hivatkozások
gif-links-ask = Előbb kérdezzen
gif-links-load = Automatikus betöltés
gif-links-about = Titkosított szobákban a hivatkozott kép betöltése felfedi a hivatkozást a saját kiszolgálód előtt. Más szobákban az ilyen hivatkozások mindig betöltődnek. Az eszközön lévő összes fiókra vonatkozik.
part-ignored = Mellőzött emberek
part-lists = Elkerülendő emberek listái
part-sessions = Hol vagy bejelentkezve
part-signed-out = Amíg mindenhol ki vagy jelentkezve
part-sign-out-everywhere = Kijelentkezés mindenhol
part-addresses = E-mail és telefon
part-password = Jelszó
part-support = Segítség a kiszolgálódtól
part-delete = Fiók törlése
part-theme = Téma
part-size = Méret
part-messages = Üzenetek
part-list = Beszélgetéslista
part-clock = Óra
part-emojis = Emodzsik
part-avatar = A fiók képe ezen az eszközön
part-search = Keresés az üzenetekben
part-passphrase = Jelmondat
part-language = Nyelv
part-backup = Biztonsági mentés
part-screenshots = Képernyőképek
part-about = Névjegy

## Settings: receipts

read-receipts-send = Olvasási visszajelzések küldése
read-receipts-send-about = Mások az üzeneteiken lévő pipákból látják, meddig olvastál
read-receipts-private = Olvasási visszajelzések titokban tartása
read-receipts-private-about = A többi eszközöd továbbra is tudja, mit olvastál el; mások nem

## Settings: this app

theme-system = A rendszer szerint
theme-light = Világos
theme-dark = Sötét
messages-roomy = Tágas
messages-compact = Tömör
list-names = Nevek
list-pictures = Képek és utolsó üzenetek
clock-24 = 24 órás
clock-12 = 12 órás
emojis-twemoji = Twemoji
emojis-system = A rendszeré
size-smaller = Kisebb
size-larger = Nagyobb
size-reset = Visszaállítás
language-about = Ami még nincs lefordítva, angolul jelenik meg. A menüjükből lefordított üzenetek is ezen a nyelven jelennek meg.
backup-about = A fiókjaidat, beállításaidat és piszkozataidat egyetlen fájlba menti, amelyet egy legalább 8 karakteres jelmondat véd. A titkosítási kulcsok nincsenek benne: ahol visszaállítod, az új eszköz lesz, amelyen bejelentkezel, és amely a helyreállítási kulcsoddal olvassa a korábbi üzeneteket.
backup-passphrase = A biztonsági mentés jelmondata
backup-export = Biztonsági mentés exportálása
backup-restore = Biztonsági mentés visszaállítása

## The app lock: its settings, and what shows while it is locked

lock-toggle = Alkalmazás zárolása
screenshots-toggle = Képernyőképek elsötétítése
lock-title = Az alkalmazás zárolva van
lock-password = Az alkalmazás jelszava
lock-open = Feloldás
