# Lietuvių

## Used in many places

cancel = Atšaukti
back = Atgal
back-to-conversation = Grįžti į pokalbį
delete = Ištrinti
delete-ask = Ištrinti…
save = Išsaugoti
reply = Atsakyti
join = Prisijungti
leave = Išeiti
accept = Priimti
decline = Atmesti
try-again = Bandyti dar kartą
close = Užverti
settings = Nustatymai
sign-out = Atsijungti
sign-in-again = Prisijungti iš naujo
threads = Gijos
notifications = Pranešimai
you = Jūs
members = { $count ->
    [one] { $count } narys
    [few] { $count } nariai
   *[other] { $count } narių
}
replies = { $count ->
    [one] { $count } atsakymas
    [few] { $count } atsakymai
   *[other] { $count } atsakymų
}
presence-online = Prisijungęs
presence-away = Pasitraukęs
presence-busy = Užsiėmęs
presence-offline = Neprisijungęs

## Days

today = Šiandien
yesterday = Vakar
date-long = %A, %B %-d d.
date-long-year = %Y m. %B %-d d.
date-short = %b %-d
date-short-year = %Y %b

## The list of conversations

list-not-joined = Neprisijungta
list-requests = Užklausos
list-favourites = Mėgstami
list-direct = Tiesioginės žinutės
list-rooms = Kambariai
list-low-priority = Žemas prioritetas
list-home = Pradžia
list-all = Visi
list-only-unread = Neskaityti
list-find = Rasti pokalbį
list-clear-search = Išvalyti paiešką
list-new = Naujas pokalbis
list-start-chat = Pradėti pokalbį
list-join-room = Prisijungti prie kambario arba jį sukurti
list-no-matches = Nieko nerasta
list-no-matches-about = Nė vienas pokalbis čia nevadinamas „{ $query }“.
list-all-read = Viskas perskaityta
list-all-read-about = Nė viename pokalbyje čia nėra neskaitytų žinučių.
list-low-empty = Nėra nieko su žemu prioritetu
list-low-empty-about = Pokalbio meniu suteikite jam žemą prioritetą, kad rastumėte jį čia.
list-loading = Įkeliami pokalbiai
list-loading-about = Jie pasirodo čia, kai serveris juos atsiunčia.
list-offline = Esate neprisijungę
list-offline-about = Jūsų pokalbiai pasirodys čia, kai prisijungsite.
list-signed-out-about = Prisijunkite iš naujo, kad matytumėte savo pokalbius.
list-empty = Pokalbių dar nėra
list-no-messages = Žinučių dar nėra
list-wants-chat = Nori su jumis susirašinėti
list-invited-by = Jus pakvietė { $name }
list-invited = Jūs pakviesti
list-mentioned = { $name }, jus paminėjo
list-unread = { $name }, neskaityta

## The menu of a conversation in the list

row-move-up = Perkelti aukštyn
row-move-down = Perkelti žemyn
row-add-favourite = Pridėti prie mėgstamų
row-remove-favourite = Pašalinti iš mėgstamų
row-low-priority = Žemas prioritetas
row-normal-priority = Grąžinti įprastą prioritetą
row-mark-read = Pažymėti kaip skaitytą
row-mark-unread = Pažymėti kaip neskaitytą
notify-default = Numatytasis
notify-all = Visos žinutės
notify-mentions = Tik paminėjimai
notify-off = Išjungta
leave-room = Išeiti iš { $name }…
leave-chat = Išeiti iš šio pokalbio…
leave-room-ask = Išeiti iš { $name }? Nebegausite iš ten žinučių.
leave-chat-ask = Išeiti iš pokalbio su { $name }? Nebegausite šio žmogaus žinučių.
leave-forgotten = Ankstesnės taip pat dings visuose jūsų įrenginiuose.

## Folders in the list, and closing a conversation

row-move = Perkelti į
row-move-out = Išimti iš aplanko
row-close = Užverti pokalbį
chat-closed = Užverta: { $name }. Nauja žinutė pokalbį sugrąžins, o rasite jį per paiešką.
chat-closed-muted = Užverta: { $name }. Pokalbis nutildytas, todėl grįš, kai jį surasite ir atversite.
folder-new = Naujas aplankas
folder-rename = Pervadinti aplanką
folder-name = Pavadinimas
folder-name-hint = Šeima
folder-create = Sukurti
folder-rename-confirm = Pervadinti
folder-delete = Ištrinti aplanką
folder-delete-ask = Ištrinti aplanką „{ $name }“?
folder-close-chats = Užverti visus jame esančius pokalbius
folder-close-chats-on = Jie dings iš sąrašo, bet nebus ištrinti.
folder-close-chats-off = Jie grįš į likusį sąrašą.
folder-open-label = { $name }, atvertas aplankas
folder-closed-label = { $name }, užvertas aplankas
folder-unread-label = { $name }, užvertas aplankas, neskaityta

## Above the messages

header-thread = Gija
header-identity-changed = Tapatybė pasikeitė
header-call = Skambinti
header-search = Ieškoti šiame pokalbyje
header-go-to-day = Eiti į dieną
header-follow-thread = Pranešti man apie atsakymus šioje gijoje
header-unfollow-thread = Išjungti šios gijos pranešimus
side-info = Informacija
side-members = Nariai
header-more = Daugiau
header-show-members = Rodyti narių sąrašą
header-hide-members = Slėpti narių sąrašą
header-server-notices = Jūsų serverio skelbimai

## A conversation

offline = Esate neprisijungę.
offline-because = Esate neprisijungę: { $reason }.
typing-one = { $a } rašo…
typing-two = { $a } ir { $b } rašo…
typing-three = { $a }, { $b } ir { $c } rašo…
typing-many = Rašo keli žmonės…
new-messages = { $count ->
    [one] { $count } nauja žinutė
    [few] { $count } naujos žinutės
   *[other] { $count } naujų žinučių
}
new-messages-many = Daugiau kaip 999 naujos žinutės
new-messages-go = { $messages }. Eiti prie pirmosios
jump-to-newest = Eiti prie naujausios žinutės
invite-chat = { $name } nori su jumis susirašinėti.
invite-room-by = { $name } kviečia jus į { $room }.
invite-room = Jūs pakviesti į { $room }.
invite-block = Blokuoti…
knock-waiting = Paprašėte prisijungti prie { $room }. Skaityti ir rašyti čia galėsite, kai jus įleis kuris nors narys.
knock-cancel = Atšaukti užklausą
visit-ask = Prašyti prisijungti
visit-reading = Skaitote šį kambarį nebūdami jo nariu.
history-loading = Įkeliama istorija…
messages-loading = Įkeliamos žinutės
messages-loading-about = Netrukus jos pasirodys čia.
messages-start = Čia prasideda { $name }
messages-start-room = Pasisveikinkite arba pasidalykite kuo nors su visais.
messages-start-chat = Žinutės, kurias siunčiate { $name }, rodomos čia.
threads-loading = Įkeliamos gijos…
threads-empty = Gijų dar nėra
threads-empty-about = Norėdami pradėti giją, žinutės meniu pasirinkite „Atsakyti gijoje“.
threads-failed = Nepavyko įkelti gijų.
threads-more = Įkelti daugiau gijų
pick-conversation = Pasirinkite pokalbį
pick-conversation-about = Pasirinkite pokalbį kairėje arba paspauskite { $shortcut }, kad rastumėte jį pagal pavadinimą. Alt+↑ ir Alt+↓ juda per sąrašą.
pick-find = Rasti ({ $shortcut })
no-account = Paskyros dar nėra
no-account-about = Pridėkite paskyrą, kad pradėtumėte susirašinėti.

## A message

message-new = Naujos žinutės
message-not-sent = Neišsiųsta
message-retry = Neišsiųsta. Bandyti dar kartą
message-read-by = Perskaitė { $names }
message-not-encrypted = Nešifruota
message-open-thread = Atverti giją, { $replies }
message-locked = Nepavyko iššifruoti šios žinutės.
message-locked-help = Rodyti iššifravimo pagalbą
message-locked-help-hide = Slėpti iššifravimo pagalbą
message-locked-about = Raktas dar gali ateiti. Jei žinutė liks užrakinta, paprašykite siuntėjo ją atsiųsti dar kartą.
message-verify = Patvirtinti šį įrenginį
message-edited = Redaguota. Rodyti keitimų istoriją
message-history = Keitimų istorija
message-edited-mark = (redaguota)
message-uploading = Įkeliama…
message-downloading = Atsisiunčiama… { $progress }
image-load = Įkelti paveikslėlį
image-loading = Įkeliamas paveikslėlis…
image-broken = Nepavyksta parodyti paveikslėlio
show-sticker = Rodyti lipduką
show-picture = Rodyti paveikslėlį
show-video = Rodyti vaizdo įrašą
show-audio = Rodyti garso įrašą
show-file = Rodyti failą
spoiler = Spoileris
spoiler-because = Spoileris: { $reason }
names-and = { $names } ir { $last }
names-more = { $names } ir dar { $count }
reacted-with = { $names }: reakcija { $emoji }

## The menu of a message

menu-delete-ask = Ištrinti šią žinutę visiems?
menu-more-reactions = Daugiau reakcijų
menu-react = Reaguoti { $emoji }
menu-reply-thread = Atsakyti gijoje
menu-who-reacted = Kas reagavo
menu-edit = Redaguoti
menu-copy-text = Kopijuoti tekstą
menu-copy-link = Kopijuoti nuorodą
menu-show-pictures = Rodyti paveikslėlius
menu-show-emoji = Rodyti savitus jaustukus
menu-forward = Persiųsti
menu-save-gif = Išsaugoti GIF
menu-remove-gif = Pašalinti iš išsaugotų GIF
menu-save-file = Išsaugoti { $name }
menu-pin = Prisegti
menu-unpin = Atsegti
menu-report = Pranešti apie pažeidimą
menu-translate = Išversti

## Translating a message

translating = Verčiama…
translation-downloading = Atsisiunčiama tai, ko reikia šiai kalbai, { $megabytes } MB…
translation-from = Išversta, originalo kalba: { $language }
translation-hide = Slėpti
translation-hide-label = Slėpti vertimą
translation-unknown = Nepavyko nustatyti šios žinutės kalbos.
translation-same = Ši žinutė jau yra jūsų kalba.
translation-none = Vertimo į jūsų kalbą dar nėra.
translation-download-failed = Nepavyko atsisiųsti to, ko reikia šiai kalbai. Patikrinkite ryšį ir bandykite dar kartą.
translation-failed = Nepavyko išversti šios žinutės.

## Writing a message

write-message = Žinutė
write-message-to = Žinutė, kurią gaus { $name }
write-thread = Atsakyti gijoje
write-attach = Pridėti failą
write-emoji = Jaustukai
write-record = Įrašyti balso žinutę
write-send = Siųsti
write-nothing = Parašykite žinutę, kurią siųsite
write-everyone = Visi čia esantys
write-mention = Paminėti { $name }
write-replying = Atsakoma { $name }
write-cancel-reply = Atšaukti atsakymą
write-editing = Redaguojate savo žinutę
write-cancel-edit = Atšaukti redagavimą
write-remove-file = Pašalinti failą
write-spoiler = Siųsti kaip spoilerį
write-spoiler-reason = Spoilerio priežastis
write-together = Siųsti viena žinute
preview = Peržiūra
preview-add = Pridėti { $site } peržiūrą
preview-loading = Įkeliama { $site } peržiūra…
preview-none = { $site } neturi peržiūros
preview-remove = Pašalinti peržiūrą

## Settings: the pages

page-profile = Profilis
page-privacy = Privatumas ir sauga
page-sessions = Seansai
page-account = Paskyra
page-device = Šis įrenginys
page-app = Ši programa
page-lock = Programos užraktas

## Settings: the parts of the pages

part-profile = Kaip jus mato kiti
part-notifies = Apie ką jums pranešama
part-mobile = „Android“ pranešimai
pause-mobile = Pristabdyti žinučių pranešimus, kol dirbate kompiuteriu
pause-mobile-about = Praneša kitiems jūsų įrenginiams, kada paskutinį kartą naudojote šią paskyrą kompiuterio programoje. Žinučių pranešimai „Android“ įrenginyje atsinaujina per minutę neveikimo. Skambučiai vis tiek skamba.
part-closed = Kol programa užverta
part-read-receipts = Perskaitymo patvirtinimai
part-encryption = Šifravimas ir atkūrimas
part-key-recipients = Kas gali skaityti šifruotas žinutes
part-keys = Žinučių raktai
part-who-sees = Kas mato, ar esate pasiekiami
part-invitations = Kvietimai
part-pictures = Paveikslėliai ir vaizdo įrašai
hide-notifications = Slėpti pranešimų turinį
hide-notifications-about = Pranešimai neskleidžia garso ir nurodo tik naujų žinučių skaičių, o ne kas ir ką parašė. Skambučiai vis tiek skamba, bet nenurodo, kas skambina. Galioja visoms šio įrenginio paskyroms.
part-gif-links = GIF nuorodos
gif-links-ask = Pirmiau klausti
gif-links-load = Įkelti automatiškai
gif-links-about = Šifruotuose kambariuose įkeliant paveikslėlį, į kurį veda nuoroda, ją sužino jūsų namų serveris. Kituose kambariuose tokios nuorodos įkeliamos visada. Galioja visoms šio įrenginio paskyroms.
part-ignored = Ignoruojami žmonės
part-lists = Vengtinų žmonių sąrašai
part-sessions = Kur esate prisijungę
part-signed-out = Kol niekur nesate prisijungę
part-sign-out-everywhere = Atsijungti visur
part-addresses = El. paštas ir telefonas
part-password = Slaptažodis
part-support = Jūsų serverio pagalba
part-delete = Ištrinti paskyrą
part-theme = Apipavidalinimas
part-size = Dydis
part-messages = Žinutės
part-list = Pokalbių sąrašas
part-clock = Laikrodis
part-emojis = Jaustukai
part-avatar = Paskyros avataras šiame įrenginyje
part-search = Žinučių paieška
part-passphrase = Slaptafrazė
part-language = Kalba
part-backup = Atsarginė kopija
part-screenshots = Ekrano nuotraukos
part-about = Apie

## Settings: receipts

read-receipts-send = Siųsti perskaitymo patvirtinimus
read-receipts-send-about = Kiti pagal varneles prie savo žinučių mato, iki kur perskaitėte
read-receipts-private = Laikyti perskaitymo patvirtinimus privačius
read-receipts-private-about = Kiti jūsų įrenginiai vis tiek žino, ką perskaitėte, o kiti žmonės – ne

## Settings: this app

theme-system = Kaip sistemoje
theme-light = Šviesus
theme-dark = Tamsus
messages-roomy = Erdvus
messages-compact = Glaustas
list-names = Pavadinimai
list-pictures = Paveikslėliai ir paskutinės žinutės
clock-24 = 24 valandų
clock-12 = 12 valandų
emojis-twemoji = Twemoji
emojis-system = Sistemos
size-smaller = Mažiau
size-larger = Daugiau
size-reset = Atstatyti
language-about = Tai, kas dar neišversta, rodoma anglų kalba. Žinutės, kurias išverčiate iš jų meniu, taip pat bus šia kalba.
backup-about = Išsaugo jūsų paskyras, nustatymus ir juodraščius viename faile, apsaugotame bent 8 simbolių slaptafraze. Šifravimo raktų jame nėra: ten, kur jį atkursite, atsiras naujas įrenginys, kuriame prisijungsite ir kuris ankstesnes žinutes perskaitys su jūsų atkūrimo raktu.
backup-passphrase = Atsarginės kopijos slaptafrazė
backup-export = Eksportuoti atsarginę kopiją
backup-restore = Atkurti atsarginę kopiją

## The app lock: its settings, and what shows while it is locked

lock-toggle = Užrakinti programą
screenshots-toggle = Užtamsinti ekrano nuotraukas
lock-title = Programa užrakinta
lock-password = Programos slaptažodis
lock-open = Atrakinti
