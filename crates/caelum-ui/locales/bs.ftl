# Bosanski

## Used in many places

cancel = Otkaži
back = Nazad
back-to-conversation = Nazad na razgovor
delete = Izbriši
delete-ask = Izbriši…
save = Sačuvaj
reply = Odgovori
join = Pridruži se
leave = Napusti
accept = Prihvati
decline = Odbij
try-again = Pokušaj ponovo
close = Zatvori
settings = Postavke
sign-out = Odjava
sign-in-again = Prijavi se ponovo
threads = Niti
notifications = Obavještenja
you = Ti
members = { $count ->
    [one] { $count } član
    [few] { $count } člana
   *[other] { $count } članova
}
replies = { $count ->
    [one] { $count } odgovor
    [few] { $count } odgovora
   *[other] { $count } odgovora
}
presence-online = Na mreži
presence-away = Odsutno
presence-busy = Zauzeto
presence-offline = Van mreže

## Days

today = Danas
yesterday = Jučer
date-long = %A, %-d. %B
date-long-year = %-d. %B %Y.
date-short = %-d. %b
date-short-year = %b %Y.

## The list of conversations

list-not-joined = Bez pridruživanja
list-requests = Zahtjevi
list-favourites = Favoriti
list-direct = Direktne poruke
list-rooms = Sobe
list-low-priority = Nizak prioritet
list-home = Početna
list-all = Svi
list-only-unread = Nepročitani
list-find = Pronađi razgovor
list-clear-search = Očisti pretragu
list-new = Novi razgovor
list-start-chat = Započni razgovor
list-join-room = Pridruži se sobi ili je napravi
list-no-matches = Nema rezultata
list-no-matches-about = Nijedan razgovor ovdje se ne zove „{ $query }”.
list-all-read = Sve je pročitano
list-all-read-about = Nijedan razgovor ovdje nema nepročitanih poruka.
list-low-empty = Ništa s niskim prioritetom
list-low-empty-about = Daj razgovoru nizak prioritet u njegovom meniju da ga nađeš ovdje.
list-loading = Učitavanje razgovora
list-loading-about = Pojavljuju se ovdje kako ih server šalje.
list-offline = Nisi na mreži
list-offline-about = Tvoji razgovori će se pojaviti ovdje kad se uspostavi veza.
list-signed-out-about = Prijavi se ponovo da vidiš svoje razgovore.
list-empty = Još nema razgovora
list-no-messages = Još nema poruka
list-wants-chat = Želi razgovarati s tobom
list-invited-by = Pozivnicu šalje { $name }
list-invited = Imaš pozivnicu
list-mentioned = { $name }, spominje te
list-unread = { $name }, nepročitano

## The menu of a conversation in the list

row-move-up = Pomjeri gore
row-move-down = Pomjeri dolje
row-add-favourite = Dodaj u favorite
row-remove-favourite = Ukloni iz favorita
row-low-priority = Nizak prioritet
row-normal-priority = Vrati na uobičajen prioritet
row-mark-read = Označi kao pročitano
row-mark-unread = Označi kao nepročitano
notify-default = Zadano
notify-all = Sve poruke
notify-mentions = Samo spominjanja
notify-off = Isključeno
leave-room = Napusti: { $name }…
leave-chat = Napusti ovaj razgovor…
leave-room-ask = Napustiti: { $name }? Više nećeš primati poruke odatle.
leave-chat-ask = Napustiti razgovor ({ $name })? Više nećeš primati poruke te osobe.
leave-forgotten = Nestaju i ranije poruke, na svim tvojim uređajima.

## Folders in the list, and closing a conversation

row-move = Premjesti u
row-move-out = Izvadi iz foldera
row-close = Zatvori razgovor
chat-closed = Zatvoreno: { $name }. Vraća se s novom porukom, a možeš ga naći i pretragom.
chat-closed-muted = Zatvoreno: { $name }. Pošto je utišan, vraća se kad ga potražiš i otvoriš.
folder-new = Novi folder
folder-rename = Preimenuj folder
folder-name = Naziv
folder-name-hint = Porodica
folder-create = Napravi
folder-rename-confirm = Preimenuj
folder-delete = Izbriši folder
folder-delete-ask = Izbrisati folder „{ $name }“?
folder-close-chats = Zatvori sve razgovore u njemu
folder-close-chats-on = Nestaju s liste, ali se ne brišu.
folder-close-chats-off = Vraćaju se među ostale na listi.
folder-open-label = { $name }, otvoren folder
folder-closed-label = { $name }, zatvoren folder
folder-unread-label = { $name }, zatvoren folder, nepročitano

## Above the messages

header-thread = Nit
header-identity-changed = Identitet je promijenjen
header-call = Pozovi
header-search = Pretraži ovaj razgovor
header-go-to-day = Idi na dan
header-follow-thread = Obavijesti me o odgovorima u ovoj niti
header-unfollow-thread = Prekini obavještenja za ovu nit
side-info = Informacije
side-members = Članovi
header-more = Više
header-show-members = Prikaži listu članova
header-hide-members = Sakrij listu članova
header-server-notices = Obavještenja tvog servera

## A conversation

offline = Nisi na mreži.
offline-because = Nisi na mreži: { $reason }.
typing-one = { $a } piše…
typing-two = { $a } i { $b } pišu…
typing-three = { $a }, { $b } i { $c } pišu…
typing-many = Više osoba piše…
new-messages = { $count ->
    [one] { $count } nova poruka
    [few] { $count } nove poruke
   *[other] { $count } novih poruka
}
new-messages-many = Više od 999 novih poruka
new-messages-go = { $messages }. Idi na prvu
jump-to-newest = Skoči na najnoviju poruku
invite-chat = { $name } želi razgovarati s tobom.
invite-room-by = { $name } te poziva u: { $room }.
invite-room = Imaš pozivnicu za: { $room }.
invite-block = Blokiraj…
knock-waiting = Zatraženo je pridruživanje: { $room }. Moći ćeš čitati i pisati ovdje kad te neki član pusti unutra.
knock-cancel = Otkaži zahtjev
visit-ask = Zatraži pridruživanje
visit-reading = Čitaš ovu sobu, a nisi u njoj.
history-loading = Učitavanje historije…
messages-loading = Učitavanje poruka
messages-loading-about = Uskoro će se pojaviti ovdje.
messages-start = Ovo je početak: { $name }
messages-start-room = Pozdravi ili podijeli nešto sa svima.
messages-start-chat = Ovdje se prikazuju poruke koje šalješ. Prima ih { $name }.
threads-loading = Učitavanje niti…
threads-empty = Još nema niti
threads-empty-about = Za početak izaberi „Odgovori u niti” u meniju poruke.
threads-failed = Učitavanje niti nije uspjelo.
threads-more = Učitaj još niti
pick-conversation = Izaberi razgovor
pick-conversation-about = Izaberi razgovor lijevo ili pritisni { $shortcut } da ga nađeš po imenu. Alt+↑ i Alt+↓ kreću se kroz listu.
pick-find = Pronađi ({ $shortcut })
no-account = Još nema računa
no-account-about = Dodaj račun da započneš razgovor.

## A message

message-new = Nove poruke
message-not-sent = Nije poslano
message-retry = Nije poslano. Pokušaj ponovo
message-read-by = Pročitali: { $names }
message-not-encrypted = Nije šifrirano
message-open-thread = Otvori nit, { $replies }
message-locked = Ovu poruku nije moguće dešifrirati.
message-locked-help = Prikaži pomoć za dešifriranje
message-locked-help-hide = Sakrij pomoć za dešifriranje
message-locked-about = Ključ još može stići. Ako poruka ostane zaključana, zamoli pošiljaoca da je pošalje ponovo.
message-verify = Potvrdi ovaj uređaj
message-edited = Uređeno. Prikaži historiju izmjena
message-history = Historija izmjena
message-edited-mark = (uređeno)
message-uploading = Slanje fajla…
message-downloading = Preuzimanje… { $progress }
image-load = Učitaj sliku
image-loading = Učitavanje slike…
image-broken = Sliku nije moguće prikazati
show-sticker = Prikaži naljepnicu
show-picture = Prikaži sliku
show-video = Prikaži video
show-audio = Prikaži zvuk
show-file = Prikaži fajl
spoiler = Spojler
spoiler-because = Spojler: { $reason }
names-and = { $names } i { $last }
names-more = { $names } i još { $count }
reacted-with = { $names }: reakcija { $emoji }

## The menu of a message

menu-delete-ask = Izbrisati ovu poruku za sve?
menu-more-reactions = Još reakcija
menu-react = Reaguj: { $emoji }
menu-reply-thread = Odgovori u niti
menu-who-reacted = Ko je reagovao
menu-edit = Uredi
menu-copy-text = Kopiraj tekst
menu-copy-link = Kopiraj link
menu-show-pictures = Prikaži slike
menu-show-emoji = Prikaži prilagođene emodžije
menu-forward = Proslijedi
menu-save-gif = Sačuvaj GIF
menu-remove-gif = Ukloni iz sačuvanih GIF-ova
menu-save-file = Sačuvaj { $name }
menu-pin = Zakači
menu-unpin = Otkači
menu-report = Prijavi
menu-translate = Prevedi

## Translating a message

translating = Prevođenje…
translation-downloading = Preuzimanje podataka za ovaj jezik, { $megabytes } MB…
translation-from = Prevedeno, izvorni jezik: { $language }
translation-hide = Sakrij
translation-hide-label = Sakrij prijevod
translation-unknown = Jezik ove poruke nije prepoznat.
translation-same = Ova poruka je već na tvom jeziku.
translation-none = Prijevod na tvoj jezik još nije dostupan.
translation-download-failed = Preuzimanje podataka za ovaj jezik nije uspjelo. Provjeri vezu i pokušaj ponovo.
translation-failed = Ovu poruku nije moguće prevesti.

## Writing a message

write-message = Poruka
write-message-to = Poruka za: { $name }
write-thread = Odgovori u niti
write-attach = Priloži
write-emoji = Emodži
write-record = Snimi glasovnu poruku
write-send = Pošalji
write-nothing = Napiši poruku za slanje
write-everyone = Svi ovdje
write-mention = Spomeni: { $name }
write-replying = Odgovaraš: { $name }
write-cancel-reply = Odustani od odgovora
write-editing = Uređuješ svoju poruku
write-cancel-edit = Odustani od uređivanja
write-remove-file = Ukloni fajl
write-spoiler = Pošalji kao spojler
write-spoiler-reason = Razlog spojlera
write-together = Pošalji kao jednu poruku
preview = Pregled
preview-add = Dodaj pregled: { $site }
preview-loading = Učitavanje pregleda: { $site }…
preview-none = { $site } nema pregled
preview-remove = Ukloni pregled

## Settings: the pages

page-profile = Profil
page-privacy = Privatnost i sigurnost
page-sessions = Sesije
page-account = Račun
page-device = Ovaj uređaj
page-app = Ova aplikacija
page-lock = Zaključavanje aplikacije

## Settings: the parts of the pages

part-profile = Kako te drugi vide
part-notifies = O čemu dobijaš obavještenja
part-closed = Dok je aplikacija zatvorena
part-read-receipts = Potvrde o čitanju
part-encryption = Šifriranje i oporavak
part-key-recipients = Ko može čitati šifrirane poruke
part-keys = Ključevi poruka
part-who-sees = Ko vidi tvoju dostupnost
part-invitations = Pozivnice
part-pictures = Slike i video snimci
hide-notifications = Sakrij obavještenja
hide-notifications-about = Obavještenja su bez zvuka i govore samo koliko novih poruka imate, a ne ko je šta napisao. Pozivi i dalje zvone, ali ne kažu ko zove. Važi za sve račune na ovom uređaju.
part-gif-links = GIF linkovi
gif-links-ask = Prvo pitaj
gif-links-load = Učitaj automatski
gif-links-about = U šifriranim sobama učitavanje slike s linka otkriva link vašem serveru. U ostalim sobama takvi se linkovi uvijek učitavaju. Važi za sve račune na ovom uređaju.
part-ignored = Ignorisane osobe
part-lists = Liste osoba koje treba izbjegavati
part-sessions = Gdje imaš otvorenu prijavu
part-signed-out = Dok nigdje nemaš otvorenu prijavu
part-sign-out-everywhere = Odjavi se svugdje
part-addresses = E-pošta i telefon
part-password = Lozinka
part-support = Pomoć tvog servera
part-delete = Izbriši račun
part-theme = Tema
part-size = Veličina
part-messages = Poruke
part-list = Lista razgovora
part-clock = Sat
part-emojis = Emotikoni
part-avatar = Slika računa na ovom uređaju
part-search = Pretraga poruka
part-passphrase = Pristupna fraza
part-language = Jezik
part-backup = Sigurnosna kopija
part-screenshots = Snimci ekrana
part-about = O aplikaciji

## Settings: receipts

read-receipts-send = Šalji potvrde o čitanju
read-receipts-send-about = Drugi po kvačicama na svojim porukama vide dokle čitaš
read-receipts-private = Zadrži potvrde o čitanju privatnim
read-receipts-private-about = Tvoji drugi uređaji i dalje znaju šta je pročitano, a drugi ljudi ne

## Settings: this app

theme-system = Kao sistem
theme-light = Svijetla
theme-dark = Tamna
messages-roomy = Prostrano
messages-compact = Zbijeno
list-names = Imena
list-pictures = Slike i posljednje poruke
clock-24 = 24 sata
clock-12 = 12 sati
emojis-twemoji = Twemoji
emojis-system = Sistemski
size-smaller = Manje
size-larger = Veće
size-reset = Vrati
language-about = Što još nije prevedeno, prikazuje se na engleskom. I poruke koje prevedeš iz njihovog menija bit će na ovom jeziku.
backup-about = Čuva tvoje račune, postavke i skice u jednom fajlu, zaštićenom pristupnom frazom od najmanje 8 znakova. Ključevi šifriranja nisu u njemu: vraćanjem nastaje novi uređaj, na kojem se prijavljuješ i koji ranije poruke čita pomoću tvog ključa za oporavak.
backup-passphrase = Pristupna fraza sigurnosne kopije
backup-export = Izvezi sigurnosnu kopiju
backup-restore = Vrati sigurnosnu kopiju

## The app lock: its settings, and what shows while it is locked

lock-toggle = Zaključaj aplikaciju
screenshots-toggle = Zatamni snimke ekrana
lock-title = Aplikacija je zaključana
lock-password = Lozinka aplikacije
lock-open = Otključaj
