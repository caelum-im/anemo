# Suomi

## Used in many places

cancel = Peruuta
back = Takaisin
back-to-conversation = Takaisin keskusteluun
delete = Poista
delete-ask = Poista…
save = Tallenna
reply = Vastaa
join = Liity
leave = Poistu
accept = Hyväksy
decline = Hylkää
try-again = Yritä uudelleen
close = Sulje
settings = Asetukset
sign-out = Kirjaudu ulos
sign-in-again = Kirjaudu uudelleen
threads = Ketjut
notifications = Ilmoitukset
you = Sinä
members = { $count ->
    [one] { $count } jäsen
   *[other] { $count } jäsentä
}
replies = { $count ->
    [one] { $count } vastaus
   *[other] { $count } vastausta
}
presence-online = Paikalla
presence-away = Poissa
presence-busy = Varattu
presence-offline = Ei paikalla

## Days

today = Tänään
yesterday = Eilen
date-long = %A %-d. %Bta
date-long-year = %-d. %Bta %Y
date-short = %-d.%-m.
date-short-year = %-m/%Y

## The list of conversations

list-not-joined = Ei liitytty
list-requests = Pyynnöt
list-favourites = Suosikit
list-direct = Yksityisviestit
list-rooms = Huoneet
list-low-priority = Matala prioriteetti
list-home = Koti
list-all = Kaikki
list-only-unread = Lukemattomat
list-find = Etsi keskustelu
list-clear-search = Tyhjennä haku
list-new = Uusi keskustelu
list-start-chat = Aloita keskustelu
list-join-room = Liity huoneeseen tai luo uusi
list-no-matches = Ei osumia
list-no-matches-about = Minkään keskustelun nimi täällä ei ole ”{ $query }”.
list-all-read = Kaikki luettu
list-all-read-about = Täällä ei ole lukemattomia viestejä.
list-low-empty = Ei mitään matalalla prioriteetilla
list-low-empty-about = Anna keskustelulle matala prioriteetti sen valikosta, niin se löytyy täältä.
list-loading = Ladataan keskusteluja
list-loading-about = Ne näkyvät täällä sitä mukaa kuin palvelin lähettää niitä.
list-offline = Olet offline-tilassa
list-offline-about = Keskustelusi näkyvät täällä, kun yhteys on muodostettu.
list-signed-out-about = Kirjaudu uudelleen nähdäksesi keskustelusi.
list-empty = Ei vielä keskusteluja
list-no-messages = Ei vielä viestejä
list-wants-chat = Haluaa keskustella kanssasi
list-invited-by = { $name } kutsui sinut
list-invited = Sinut on kutsuttu
list-mentioned = { $name }, mainitsi sinut
list-unread = { $name }, lukematta

## The menu of a conversation in the list

row-move-up = Siirrä ylös
row-move-down = Siirrä alas
row-add-favourite = Lisää suosikkeihin
row-remove-favourite = Poista suosikeista
row-low-priority = Matala prioriteetti
row-normal-priority = Takaisin normaaliin prioriteettiin
row-mark-read = Merkitse luetuksi
row-mark-unread = Merkitse lukemattomaksi
notify-default = Oletus
notify-all = Kaikki viestit
notify-mentions = Vain maininnat
notify-off = Pois
leave-room = Poistu: { $name }…
leave-chat = Poistu tästä keskustelusta…
leave-room-ask = Poistutaanko: { $name }? Et saa enää viestejä sieltä.
leave-chat-ask = Poistutaanko keskustelusta, jossa on { $name }? Et saa enää viestejä tältä henkilöltä.
leave-forgotten = Myös aiemmat katoavat kaikilta laitteiltasi.

## Folders in the list, and closing a conversation

row-move = Siirrä kansioon
row-move-out = Ota pois kansiosta
row-close = Sulje keskustelu
chat-closed = { $name } on suljettu. Uusi viesti tuo sen takaisin, ja löydät sen haulla.
chat-closed-muted = { $name } on suljettu. Koska se on mykistetty, se palaa, kun haet sen ja avaat sen.
folder-new = Uusi kansio
folder-rename = Nimeä kansio uudelleen
folder-name = Nimi
folder-name-hint = Perhe
folder-create = Luo
folder-rename-confirm = Nimeä uudelleen
folder-delete = Poista kansio
folder-delete-ask = Poistetaanko kansio ”{ $name }”?
folder-close-chats = Sulje kaikki sen keskustelut
folder-close-chats-on = Ne poistuvat luettelosta, mutta niitä ei poisteta.
folder-close-chats-off = Ne palaavat muuhun luetteloon.
folder-open-label = { $name }, avoin kansio
folder-closed-label = { $name }, suljettu kansio
folder-unread-label = { $name }, suljettu kansio, lukematta

## Above the messages

header-thread = Ketju
header-identity-changed = Identiteetti vaihtunut
header-call = Soita
header-search = Etsi tästä keskustelusta
header-go-to-day = Siirry päivään
header-follow-thread = Ilmoita vastauksista tässä ketjussa
header-unfollow-thread = Lopeta tämän ketjun ilmoitukset
side-info = Tiedot
side-members = Jäsenet
header-more = Lisää
header-show-members = Näytä jäsenluettelo
header-hide-members = Piilota jäsenluettelo
header-server-notices = Palvelimesi tiedotteet

## A conversation

offline = Olet offline-tilassa.
offline-because = Olet offline-tilassa: { $reason }.
typing-one = { $a } kirjoittaa…
typing-two = { $a } ja { $b } kirjoittavat…
typing-three = { $a }, { $b } ja { $c } kirjoittavat…
typing-many = Useat kirjoittavat…
new-messages = { $count ->
    [one] { $count } uusi viesti
   *[other] { $count } uutta viestiä
}
new-messages-many = Yli 999 uutta viestiä
new-messages-go = { $messages }. Siirry ensimmäiseen
jump-to-newest = Siirry uusimpaan viestiin
invite-chat = { $name } haluaa keskustella kanssasi.
invite-room-by = { $name } kutsui sinut: { $room }.
invite-room = Sinut on kutsuttu: { $room }.
invite-block = Estä…
knock-waiting = Olet pyytänyt päästä mukaan: { $room }. Voit lukea ja kirjoittaa täällä, kun joku jäsen päästää sinut sisään.
knock-cancel = Peru pyyntö
visit-ask = Pyydä päästä mukaan
visit-reading = Luet tätä huonetta olematta siinä mukana.
history-loading = Ladataan historiaa…
messages-loading = Ladataan viestejä
messages-loading-about = Ne näkyvät täällä hetken kuluttua.
messages-start = Tästä alkaa { $name }
messages-start-room = Tervehdi tai jaa jotain kaikkien kanssa.
messages-start-chat = Viestisi henkilölle { $name } näkyvät täällä.
threads-loading = Ladataan ketjuja…
threads-empty = Ei vielä ketjuja
threads-empty-about = Aloita ketju valitsemalla viestin valikosta ”Vastaa ketjussa”.
threads-failed = Ketjujen lataaminen epäonnistui.
threads-more = Lataa lisää ketjuja
pick-conversation = Valitse keskustelu
pick-conversation-about = Valitse keskustelu vasemmalta tai etsi nimellä painamalla { $shortcut }. Alt+↑ ja Alt+↓ liikkuvat luettelossa.
pick-find = Etsi ({ $shortcut })
no-account = Ei vielä tiliä
no-account-about = Lisää tili, niin pääset keskustelemaan.

## A message

message-new = Uusia viestejä
message-not-sent = Ei lähetetty
message-retry = Ei lähetetty. Yritä uudelleen
message-read-by = Lukeneet: { $names }
message-not-encrypted = Ei salattu
message-open-thread = Avaa ketju, { $replies }
message-locked = Viestin salausta ei voitu purkaa.
message-locked-help = Näytä ohje salauksen purkuun
message-locked-help-hide = Piilota ohje salauksen purkuun
message-locked-about = Avain voi vielä saapua. Jos viesti pysyy lukittuna, pyydä lähettäjää lähettämään se uudelleen.
message-verify = Vahvista tämä laite
message-edited = Muokattu. Näytä muokkaushistoria
message-history = Muokkaushistoria
message-edited-mark = (muokattu)
message-uploading = Lähetetään…
message-downloading = Ladataan… { $progress }
image-load = Lataa kuva
image-loading = Ladataan kuvaa…
image-broken = Kuvaa ei voi näyttää
show-sticker = Näytä tarra
show-picture = Näytä kuva
show-video = Näytä video
show-audio = Näytä ääni
show-file = Näytä tiedosto
spoiler = Spoileri
spoiler-because = Spoileri: { $reason }
names-and = { $names } ja { $last }
names-more = { $names } ja { $count } muuta
reacted-with = { $names }: reaktio { $emoji }

## The menu of a message

menu-delete-ask = Poistetaanko tämä viesti kaikilta?
menu-more-reactions = Lisää reaktioita
menu-react = Reagoi: { $emoji }
menu-reply-thread = Vastaa ketjussa
menu-who-reacted = Ketkä reagoivat
menu-edit = Muokkaa
menu-copy-text = Kopioi teksti
menu-copy-link = Kopioi linkki
menu-show-pictures = Näytä kuvat
menu-show-emoji = Näytä omat emojit
menu-forward = Välitä
menu-save-gif = Tallenna GIF
menu-remove-gif = Poista tallennetuista GIFeistä
menu-save-file = Tallenna { $name }
menu-pin = Kiinnitä
menu-unpin = Irrota
menu-report = Ilmianna
menu-translate = Käännä

## Translating a message

translating = Käännetään…
translation-downloading = Ladataan kielen tarvitsemia tietoja, { $megabytes } Mt…
translation-from = Käännetty, alkukieli: { $language }
translation-hide = Piilota
translation-hide-label = Piilota käännös
translation-unknown = Viestin kieltä ei tunnistettu.
translation-same = Viesti on jo omalla kielelläsi.
translation-none = Omalle kielellesi ei vielä voi kääntää.
translation-download-failed = Kielen tarvitsemia tietoja ei voitu ladata. Tarkista yhteytesi ja yritä uudelleen.
translation-failed = Viestiä ei voitu kääntää.

## Writing a message

write-message = Viesti
write-message-to = Viesti: { $name }
write-thread = Vastaa ketjussa
write-attach = Liitä
write-emoji = Emoji
write-record = Äänitä ääniviesti
write-send = Lähetä
write-nothing = Kirjoita lähetettävä viesti
write-everyone = Kaikki täällä
write-mention = Mainitse { $name }
write-replying = Vastaat: { $name }
write-cancel-reply = Peru vastaus
write-editing = Muokkaat viestiäsi
write-cancel-edit = Peru muokkaus
write-remove-file = Poista tiedosto
write-spoiler = Lähetä spoilerina
write-spoiler-reason = Spoilerin syy
write-together = Lähetä yhtenä viestinä
preview = Esikatselu
preview-add = Lisää esikatselu: { $site }
preview-loading = Ladataan esikatselua: { $site }…
preview-none = { $site }: ei esikatselua
preview-remove = Poista esikatselu

## Settings: the pages

page-profile = Profiili
page-privacy = Yksityisyys ja turvallisuus
page-sessions = Istunnot
page-account = Tili
page-device = Tämä laite
page-app = Tämä sovellus
page-lock = Sovelluslukko

## Settings: the parts of the pages

part-profile = Miten muut näkevät sinut
part-notifies = Mistä saat ilmoituksen
part-closed = Kun sovellus on suljettu
part-read-receipts = Lukukuittaukset
part-encryption = Salaus ja palautus
part-key-recipients = Ketkä voivat lukea salattuja viestejä
part-keys = Viestien avaimet
part-who-sees = Kuka näkee tavoitettavuutesi
part-invitations = Kutsut
part-pictures = Kuvat ja videot
hide-notifications = Piilota ilmoitukset
hide-notifications-about = Ilmoitukset ovat äänettömiä ja kertovat vain, montako uutta viestiä sinulla on, eivät kuka kirjoitti tai mitä. Puhelut soivat yhä, mutta eivät kerro soittajaa. Koskee kaikkia tämän laitteen tilejä.
part-gif-links = GIF-linkit
gif-links-ask = Kysy ensin
gif-links-load = Lataa automaattisesti
gif-links-about = Salatuissa huoneissa palvelimesi saa tietää linkin, kun sen kuva ladataan. Muissa huoneissa tällaiset linkit ladataan aina. Koskee kaikkia tämän laitteen tilejä.
part-ignored = Ohitetut henkilöt
part-lists = Luettelot vältettävistä henkilöistä
part-sessions = Missä olet kirjautuneena
part-signed-out = Kun olet kirjautunut ulos kaikkialta
part-sign-out-everywhere = Kirjaudu ulos kaikkialta
part-addresses = Sähköposti ja puhelin
part-password = Salasana
part-support = Apua palvelimeltasi
part-delete = Poista tili
part-theme = Teema
part-size = Koko
part-messages = Viestit
part-list = Keskusteluluettelo
part-clock = Kello
part-emojis = Emojit
part-avatar = Tilin kuva tällä laitteella
part-search = Viestihaku
part-passphrase = Tunnuslause
part-language = Kieli
part-backup = Varmuuskopio
part-screenshots = Kuvakaappaukset
part-about = Tietoja

## Settings: receipts

read-receipts-send = Lähetä lukukuittaukset
read-receipts-send-about = Muut näkevät viestiensä merkeistä, mihin asti olet lukenut
read-receipts-private = Pidä lukukuittaukset yksityisinä
read-receipts-private-about = Muut laitteesi tietävät yhä, mitä olet lukenut; muut ihmiset eivät

## Settings: this app

theme-system = Kuten järjestelmässä
theme-light = Vaalea
theme-dark = Tumma
messages-roomy = Väljä
messages-compact = Tiivis
list-names = Nimet
list-pictures = Kuvat ja viimeisimmät viestit
clock-24 = 24 tuntia
clock-12 = 12 tuntia
emojis-twemoji = Twemoji
emojis-system = Järjestelmän omat
size-smaller = Pienempi
size-larger = Suurempi
size-reset = Palauta
language-about = Mitä ei ole vielä käännetty, näkyy englanniksi. Myös viestit, jotka käännät niiden valikosta, tulevat tällä kielellä.
backup-about = Tallentaa tilisi, asetuksesi ja luonnoksesi yhteen tiedostoon, joka on suojattu vähintään 8 merkin tunnuslauseella. Salausavaimet eivät ole mukana: palautettaessa syntyy uusi laite, jolla kirjaudut sisään ja joka lukee aiemmat viestit palautusavaimellasi.
backup-passphrase = Varmuuskopion tunnuslause
backup-export = Vie varmuuskopio
backup-restore = Palauta varmuuskopio

## The app lock: its settings, and what shows while it is locked

lock-toggle = Lukitse sovellus
screenshots-toggle = Mustaa kuvakaappaukset
lock-title = Sovellus on lukittu
lock-password = Sovelluksen salasana
lock-open = Avaa lukitus
