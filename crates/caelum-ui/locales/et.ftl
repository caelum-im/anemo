# Eesti

## Used in many places

cancel = Loobu
back = Tagasi
back-to-conversation = Tagasi vestlusesse
delete = Kustuta
delete-ask = Kustuta…
save = Salvesta
reply = Vasta
join = Liitu
leave = Lahku
accept = Nõustu
decline = Keeldu
try-again = Proovi uuesti
close = Sulge
settings = Seaded
sign-out = Logi välja
sign-in-again = Logi uuesti sisse
threads = Jutulõngad
notifications = Teavitused
you = Sina
members = { $count ->
    [one] { $count } liige
   *[other] { $count } liiget
}
replies = { $count ->
    [one] { $count } vastus
   *[other] { $count } vastust
}
presence-online = Võrgus
presence-away = Eemal
presence-busy = Hõivatud
presence-offline = Võrgust väljas

## Days

today = Täna
yesterday = Eile
date-long = %A, %-d. %B
date-long-year = %-d. %B %Y
date-short = %-d. %b
date-short-year = %b %Y

## The list of conversations

list-not-joined = Pole liitunud
list-requests = Taotlused
list-favourites = Lemmikud
list-direct = Otsesõnumid
list-rooms = Jututoad
list-low-priority = Madal prioriteet
list-home = Avaleht
list-all = Kõik
list-only-unread = Lugemata
list-find = Otsi vestlust
list-clear-search = Tühjenda otsing
list-new = Uus vestlus
list-start-chat = Alusta vestlust
list-join-room = Liitu jututoaga või loo uus
list-no-matches = Vasteid pole
list-no-matches-about = Ühegi vestluse nimi siin pole „{ $query }“.
list-all-read = Kõik on loetud
list-all-read-about = Ühelgi vestlusel siin pole lugemata sõnumeid.
list-low-empty = Madala prioriteediga pole midagi
list-low-empty-about = Anna vestlusele selle menüüst madal prioriteet, et see siit leida.
list-loading = Vestluste laadimine
list-loading-about = Need ilmuvad siia, kui server need saadab.
list-offline = Sul pole võrguühendust
list-offline-about = Sinu vestlused ilmuvad siia, kui oled ühendatud.
list-signed-out-about = Oma vestluste nägemiseks logi uuesti sisse.
list-empty = Vestlusi veel pole
list-no-messages = Sõnumeid veel pole
list-wants-chat = Soovib sinuga vestelda
list-invited-by = { $name } kutsus sind
list-invited = Sind on kutsutud
list-mentioned = { $name }, mainis sind
list-unread = { $name }, lugemata

## The menu of a conversation in the list

row-move-up = Liiguta üles
row-move-down = Liiguta alla
row-add-favourite = Lisa lemmikutesse
row-remove-favourite = Eemalda lemmikutest
row-low-priority = Madal prioriteet
row-normal-priority = Tagasi tavalisele prioriteedile
row-mark-read = Märgi loetuks
row-mark-unread = Märgi lugemata
notify-default = Vaikimisi
notify-all = Kõik sõnumid
notify-mentions = Ainult mainimised
notify-off = Väljas
leave-room = Lahku: { $name }…
leave-chat = Lahku sellest vestlusest…
leave-room-ask = Kas lahkuda: { $name }? Sa ei saa sealt enam sõnumeid.
leave-chat-ask = Kas lahkuda vestlusest, kus on { $name }? Sa ei saa sellelt inimeselt enam sõnumeid.
leave-forgotten = Kaovad ka varasemad, kõigist sinu seadmetest.

## Folders in the list, and closing a conversation

row-move = Teisalda kausta
row-move-out = Võta kaustast välja
row-close = Sulge vestlus
chat-closed = { $name } on suletud. Uus sõnum toob selle tagasi ja otsing leiab selle üles.
chat-closed-muted = { $name } on suletud. Kuna see on vaigistatud, tuleb see tagasi, kui selle otsid ja avad.
folder-new = Uus kaust
folder-rename = Nimeta kaust ümber
folder-name = Nimi
folder-name-hint = Pere
folder-create = Loo
folder-rename-confirm = Nimeta ümber
folder-delete = Kustuta kaust
folder-delete-ask = Kas kustutada kaust „{ $name }“?
folder-close-chats = Sulge kõik selles olevad vestlused
folder-close-chats-on = Need kaovad loendist, kuid neid ei kustutata.
folder-close-chats-off = Need lähevad tagasi ülejäänud loendisse.
folder-open-label = { $name }, avatud kaust
folder-closed-label = { $name }, suletud kaust
folder-unread-label = { $name }, suletud kaust, lugemata

## Above the messages

header-thread = Jutulõng
header-identity-changed = Identiteet on muutunud
header-call = Helista
header-search = Otsi sellest vestlusest
header-go-to-day = Mine kuupäevale
header-follow-thread = Teavita mind vastustest selles jutulõngas
header-unfollow-thread = Lõpeta selle jutulõnga teavitused
side-info = Teave
side-members = Liikmed
header-more = Rohkem
header-show-members = Näita liikmete loendit
header-hide-members = Peida liikmete loend
header-server-notices = Sinu serveri teated

## A conversation

offline = Sul pole võrguühendust.
offline-because = Sul pole võrguühendust: { $reason }.
typing-one = { $a } kirjutab…
typing-two = { $a } ja { $b } kirjutavad…
typing-three = { $a }, { $b } ja { $c } kirjutavad…
typing-many = Mitu inimest kirjutab…
new-messages = { $count ->
    [one] { $count } uus sõnum
   *[other] { $count } uut sõnumit
}
new-messages-many = Üle 999 uue sõnumi
new-messages-go = { $messages }. Mine esimese juurde
jump-to-newest = Mine uusima sõnumi juurde
invite-chat = { $name } soovib sinuga vestelda.
invite-room-by = { $name } kutsus sind liituma: { $room }.
invite-room = Sind on kutsutud liituma: { $room }.
invite-block = Blokeeri…
knock-waiting = Oled palunud liituda: { $room }. Saad siin lugeda ja kirjutada, kui mõni liige su sisse laseb.
knock-cancel = Tühista taotlus
visit-ask = Palu luba liituda
visit-reading = Loed seda jututuba, olemata selle liige.
history-loading = Ajaloo laadimine…
messages-loading = Sõnumite laadimine
messages-loading-about = Need ilmuvad siia hetke pärast.
messages-start = Siit algab { $name }
messages-start-room = Ütle tere või jaga kõigiga midagi.
messages-start-chat = Sõnumid, mille saadad ({ $name }), ilmuvad siia.
threads-loading = Jutulõngade laadimine…
threads-empty = Jutulõngu veel pole
threads-empty-about = Alustamiseks vali sõnumi menüüst „Vasta jutulõngas“.
threads-failed = Jutulõngu ei õnnestunud laadida.
threads-more = Laadi veel jutulõngu
pick-conversation = Vali vestlus
pick-conversation-about = Vali vestlus vasakult või vajuta { $shortcut }, et leida see nime järgi. Alt+↑ ja Alt+↓ liiguvad loendis.
pick-find = Otsi ({ $shortcut })
no-account = Kontot veel pole
no-account-about = Vestlemiseks lisa konto.

## A message

message-new = Uued sõnumid
message-not-sent = Saatmata
message-retry = Saatmata. Proovi uuesti
message-read-by = Lugenud: { $names }
message-not-encrypted = Krüptimata
message-open-thread = Ava jutulõng, { $replies }
message-locked = Seda sõnumit ei õnnestunud dekrüptida.
message-locked-help = Näita abi dekrüptimiseks
message-locked-help-hide = Peida dekrüptimise abi
message-locked-about = Võti võib veel saabuda. Kui sõnum jääb lukku, palu saatjal see uuesti saata.
message-verify = Verifitseeri see seade
message-edited = Muudetud. Näita muudatuste ajalugu
message-history = Muudatuste ajalugu
message-edited-mark = (muudetud)
message-uploading = Üleslaadimine…
message-downloading = Allalaadimine… { $progress }
image-load = Laadi pilt
image-loading = Pildi laadimine…
image-broken = Pilti ei saa kuvada
show-sticker = Näita kleebist
show-picture = Näita pilti
show-video = Näita videot
show-audio = Näita heli
show-file = Näita faili
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
names-and = { $names } ja { $last }
names-more = { $names } ja veel { $count }
reacted-with = { $names }: reaktsioon { $emoji }

## The menu of a message

menu-delete-ask = Kas kustutada see sõnum kõigi jaoks?
menu-more-reactions = Veel reaktsioone
menu-react = Reageeri: { $emoji }
menu-reply-thread = Vasta jutulõngas
menu-who-reacted = Kes reageerisid
menu-edit = Muuda
menu-copy-text = Kopeeri tekst
menu-copy-link = Kopeeri link
menu-show-pictures = Näita pilte
menu-show-emoji = Näita kohandatud emojisid
menu-forward = Edasta
menu-save-gif = Salvesta GIF
menu-remove-gif = Eemalda salvestatud GIF-idest
menu-save-file = Salvesta { $name }
menu-pin = Kinnita
menu-unpin = Eemalda kinnitus
menu-report = Teata rikkumisest
menu-translate = Tõlgi

## Translating a message

translating = Tõlkimine…
translation-downloading = Selle keele jaoks vajaliku allalaadimine, { $megabytes } MB…
translation-from = Tõlgitud, algkeel: { $language }
translation-hide = Peida
translation-hide-label = Peida tõlge
translation-unknown = Selle sõnumi keelt ei õnnestunud tuvastada.
translation-same = See sõnum on juba sinu keeles.
translation-none = Sinu keelde veel tõlkida ei saa.
translation-download-failed = Selle keele jaoks vajalikku ei õnnestunud alla laadida. Kontrolli ühendust ja proovi uuesti.
translation-failed = Seda sõnumit ei õnnestunud tõlkida.

## Writing a message

write-message = Sõnum
write-message-to = Sõnum: { $name }
write-thread = Vasta jutulõngas
write-attach = Lisa manus
write-emoji = Emoji
write-record = Salvesta häälsõnum
write-send = Saada
write-nothing = Kirjuta sõnum, mida saata
write-everyone = Kõik siin
write-mention = Maini: { $name }
write-replying = Vastad: { $name }
write-cancel-reply = Loobu vastusest
write-editing = Muudad oma sõnumit
write-cancel-edit = Loobu muutmisest
write-remove-file = Eemalda fail
write-spoiler = Saada spoilerina
write-spoiler-reason = Spoileri põhjus
write-together = Saada ühe sõnumina
preview = Eelvaade
preview-add = Lisa eelvaade: { $site }
preview-loading = Eelvaate laadimine: { $site }…
preview-none = { $site }: eelvaadet pole
preview-remove = Eemalda eelvaade

## Settings: the pages

page-profile = Profiil
page-privacy = Privaatsus ja turvalisus
page-sessions = Seansid
page-account = Konto
page-device = See seade
page-app = See rakendus
page-lock = Rakenduse lukk

## Settings: the parts of the pages

part-profile = Kuidas teised sind näevad
part-notifies = Millest sind teavitatakse
part-closed = Kui rakendus on suletud
part-read-receipts = Lugemisteatised
part-encryption = Krüptimine ja taastamine
part-key-recipients = Kes saab krüptitud sõnumeid lugeda
part-keys = Sõnumite võtmed
part-who-sees = Kes näeb sinu saadavust
part-invitations = Kutsed
part-pictures = Pildid ja videod
hide-notifications = Peida teavitused
hide-notifications-about = Teavitused on hääletud ja ütlevad ainult, mitu uut sõnumit sul on, mitte kes mida kirjutas. Kõned helisevad endiselt, kuid ei ütle, kes helistab. Kehtib kõigile selle seadme kontodele.
part-gif-links = GIF-lingid
gif-links-ask = Küsi enne
gif-links-load = Laadi automaatselt
gif-links-about = Krüptitud jututubades saab sinu server lingi teada, kui selle pilt laaditakse. Muudes jututubades laaditakse sellised lingid alati. Kehtib kõigile selle seadme kontodele.
part-ignored = Eiratud inimesed
part-lists = Eemal hoitavate inimeste loendid
part-sessions = Kus oled sisse logitud
part-signed-out = Kui oled kõikjalt välja logitud
part-sign-out-everywhere = Logi kõikjalt välja
part-addresses = E-post ja telefon
part-password = Parool
part-support = Abi sinu serverilt
part-delete = Kustuta konto
part-theme = Kujundus
part-size = Suurus
part-messages = Sõnumid
part-list = Vestluste loend
part-clock = Kell
part-emojis = Emojid
part-avatar = Konto pilt selles seadmes
part-search = Sõnumite otsing
part-passphrase = Paroolifraas
part-language = Keel
part-backup = Varukoopia
part-screenshots = Ekraanipildid
part-about = Teave

## Settings: receipts

read-receipts-send = Saada lugemisteatisi
read-receipts-send-about = Teised näevad oma sõnumite juures olevatest märkidest, kui kaugele oled lugenud
read-receipts-private = Hoia lugemisteatised privaatsena
read-receipts-private-about = Sinu teised seadmed teavad endiselt, mida oled lugenud; teised inimesed mitte

## Settings: this app

theme-system = Nagu süsteemis
theme-light = Hele
theme-dark = Tume
messages-roomy = Avar
messages-compact = Tihe
list-names = Nimed
list-pictures = Pildid ja viimased sõnumid
clock-24 = 24 tundi
clock-12 = 12 tundi
emojis-twemoji = Twemoji
emojis-system = Süsteemi omad
size-smaller = Väiksem
size-larger = Suurem
size-reset = Lähtesta
language-about = Mis pole veel tõlgitud, on inglise keeles. Ka sõnumid, mille tõlgid nende menüüst, tulevad selles keeles.
backup-about = Salvestab sinu kontod, seaded ja mustandid ühte faili, mida kaitseb vähemalt 8 märgi pikkune paroolifraas. Krüptimisvõtmeid selles pole: taastamisel tekib uus seade, millesse logid sisse ja mis loeb varasemaid sõnumeid sinu taastevõtmega.
backup-passphrase = Varukoopia paroolifraas
backup-export = Ekspordi varukoopia
backup-restore = Taasta varukoopia

## The app lock: its settings, and what shows while it is locked

lock-toggle = Lukusta rakendus
screenshots-toggle = Muuda ekraanipildid mustaks
lock-title = Rakendus on lukus
lock-password = Rakenduse parool
lock-open = Ava lukk
