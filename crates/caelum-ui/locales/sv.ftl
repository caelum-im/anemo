# Svenska

## Used in many places

cancel = Avbryt
back = Tillbaka
back-to-conversation = Tillbaka till konversationen
delete = Ta bort
delete-ask = Ta bort…
save = Spara
reply = Svara
join = Gå med
leave = Lämna
accept = Acceptera
decline = Avböj
try-again = Försök igen
close = Stäng
settings = Inställningar
sign-out = Logga ut
sign-in-again = Logga in igen
threads = Trådar
notifications = Aviseringar
you = Du
members = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemmar
}
replies = { $count ->
    [one] { $count } svar
   *[other] { $count } svar
}
presence-online = Online
presence-away = Borta
presence-busy = Upptagen
presence-offline = Offline

## Days

today = Idag
yesterday = Igår
date-long = %A %-d %B
date-long-year = %-d %B %Y
date-short = %-d %b
date-short-year = %b %Y

## The list of conversations

list-not-joined = Inte med
list-requests = Förfrågningar
list-favourites = Favoriter
list-direct = Direktmeddelanden
list-rooms = Rum
list-low-priority = Låg prioritet
list-home = Hem
list-all = Alla
list-only-unread = Olästa
list-find = Hitta en konversation
list-clear-search = Rensa sökningen
list-new = Ny konversation
list-start-chat = Starta en chatt
list-join-room = Gå med i eller skapa ett rum
list-no-matches = Inga träffar
list-no-matches-about = Ingen konversation här heter ”{ $query }”.
list-all-read = Allt är läst
list-all-read-about = Ingen konversation här har olästa meddelanden.
list-low-empty = Inget med låg prioritet
list-low-empty-about = Ge en konversation låg prioritet från dess meny för att hitta den här.
list-loading = Läser in konversationer
list-loading-about = De visas här allt eftersom servern skickar dem.
list-offline = Du är offline
list-offline-about = Dina konversationer visas här när du är ansluten.
list-signed-out-about = Logga in igen för att se dina konversationer.
list-empty = Inga konversationer än
list-no-messages = Inga meddelanden än
list-wants-chat = Vill chatta med dig
list-invited-by = { $name } bjöd in dig
list-invited = Du är inbjuden
list-mentioned = { $name }, nämnde dig
list-unread = { $name }, oläst

## The menu of a conversation in the list

row-move-up = Flytta upp
row-move-down = Flytta ner
row-add-favourite = Lägg till i favoriter
row-remove-favourite = Ta bort från favoriter
row-low-priority = Låg prioritet
row-normal-priority = Tillbaka till normal prioritet
row-mark-read = Markera som läst
row-mark-unread = Markera som oläst
notify-default = Standard
notify-all = Alla meddelanden
notify-mentions = Bara omnämnanden
notify-off = Av
leave-room = Lämna { $name }…
leave-chat = Lämna den här chatten…
leave-room-ask = Lämna { $name }? Du får inte längre meddelanden därifrån.
leave-chat-ask = Lämna chatten med { $name }? Du får inte längre personens meddelanden.
leave-forgotten = De tidigare försvinner också, på alla dina enheter.

## Folders in the list, and closing a conversation

row-move = Flytta till
row-move-out = Ta ut ur mappen
row-close = Stäng chatt
chat-closed = Stängde { $name }. Ett nytt meddelande tar tillbaka den, och du hittar den genom att söka.
chat-closed-muted = Stängde { $name }. Eftersom den är tystad kommer den tillbaka när du söker efter den och öppnar den.
folder-new = Ny mapp
folder-rename = Byt namn på mappen
folder-name = Namn
folder-name-hint = Familj
folder-create = Skapa
folder-rename-confirm = Byt namn
folder-delete = Ta bort mapp
folder-delete-ask = Ta bort mappen ”{ $name }”?
folder-close-chats = Stäng alla chattar i den
folder-close-chats-on = De försvinner från listan men tas inte bort.
folder-close-chats-off = De går tillbaka till resten av listan.
folder-open-label = { $name }, öppen mapp
folder-closed-label = { $name }, stängd mapp
folder-unread-label = { $name }, stängd mapp, oläst

## Above the messages

header-thread = Tråd
header-identity-changed = Identiteten har ändrats
header-call = Ring
header-search = Sök i den här konversationen
header-go-to-day = Gå till en dag
header-follow-thread = Avisera mig om svar i den här tråden
header-unfollow-thread = Sluta avisera om den här tråden
side-info = Info
side-members = Medlemmar
header-more = Mer
header-show-members = Visa medlemslistan
header-hide-members = Dölj medlemslistan
header-server-notices = Meddelanden från din server

## A conversation

offline = Du är offline.
offline-because = Du är offline: { $reason }.
typing-one = { $a } skriver…
typing-two = { $a } och { $b } skriver…
typing-three = { $a }, { $b } och { $c } skriver…
typing-many = Flera personer skriver…
new-messages = { $count ->
    [one] { $count } nytt meddelande
   *[other] { $count } nya meddelanden
}
new-messages-many = Över 999 nya meddelanden
new-messages-go = { $messages }. Gå till det första
jump-to-newest = Hoppa till det senaste meddelandet
invite-chat = { $name } vill chatta med dig.
invite-room-by = { $name } bjöd in dig till { $room }.
invite-room = Du är inbjuden till { $room }.
invite-block = Blockera…
knock-waiting = Du har bett om att få gå med i { $room }. Du kan läsa och skriva här när en medlem släpper in dig.
knock-cancel = Avbryt förfrågan
visit-ask = Be om att få gå med
visit-reading = Du läser det här rummet utan att vara med i det.
history-loading = Läser in historik…
messages-loading = Läser in meddelanden
messages-loading-about = De visas här om ett ögonblick.
messages-start = Här börjar { $name }
messages-start-room = Säg hej, eller dela något med alla.
messages-start-chat = Meddelanden du skickar till { $name } visas här.
threads-loading = Läser in trådar…
threads-empty = Inga trådar än
threads-empty-about = Välj ”Svara i en tråd” i ett meddelandes meny för att starta en.
threads-failed = Det gick inte att läsa in trådarna.
threads-more = Läs in fler trådar
pick-conversation = Välj en konversation
pick-conversation-about = Välj en till vänster, eller tryck på { $shortcut } för att hitta en efter namn. Alt+↑ och Alt+↓ går genom listan.
pick-find = Hitta ({ $shortcut })
no-account = Inget konto än
no-account-about = Lägg till ett konto för att börja chatta.

## A message

message-new = Nya meddelanden
message-not-sent = Inte skickat
message-retry = Inte skickat. Försök igen
message-read-by = Läst av { $names }
message-not-encrypted = Inte krypterat
message-open-thread = Öppna tråden, { $replies }
message-locked = Det gick inte att dekryptera meddelandet.
message-locked-help = Visa hjälp om dekryptering
message-locked-help-hide = Dölj hjälp om dekryptering
message-locked-about = Nyckeln kan fortfarande komma. Om meddelandet förblir låst, be avsändaren att skicka det igen.
message-verify = Verifiera den här enheten
message-edited = Redigerat. Visa redigeringshistoriken
message-history = Redigeringshistorik
message-edited-mark = (redigerat)
message-uploading = Laddar upp…
message-downloading = Laddar ner… { $progress }
image-load = Läs in bild
image-loading = Läser in bild…
image-broken = Bilden kan inte visas
show-sticker = Visa klistermärke
show-picture = Visa bild
show-video = Visa video
show-audio = Visa ljud
show-file = Visa fil
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
names-and = { $names } och { $last }
names-more = { $names } och { $count } till
reacted-with = { $names } reagerade med { $emoji }

## The menu of a message

menu-delete-ask = Ta bort meddelandet för alla?
menu-more-reactions = Fler reaktioner
menu-react = Reagera med { $emoji }
menu-reply-thread = Svara i en tråd
menu-who-reacted = Vilka som reagerat
menu-edit = Redigera
menu-copy-text = Kopiera text
menu-copy-link = Kopiera länk
menu-show-pictures = Visa bilder
menu-show-emoji = Visa egna emojier
menu-forward = Vidarebefordra
menu-save-gif = Spara GIF
menu-remove-gif = Ta bort från sparade GIF:ar
menu-save-file = Spara { $name }
menu-pin = Fäst
menu-unpin = Lossa
menu-report = Anmäl
menu-translate = Översätt

## Translating a message

translating = Översätter…
translation-downloading = Laddar ner det som språket behöver, { $megabytes } MB…
translation-from = Översatt från { $language }
translation-hide = Dölj
translation-hide-label = Dölj översättningen
translation-unknown = Det gick inte att avgöra vilket språk meddelandet är på.
translation-same = Meddelandet är redan på ditt språk.
translation-none = Det finns ingen översättning till ditt språk än.
translation-download-failed = Det gick inte att ladda ner det som språket behöver. Kontrollera anslutningen och försök igen.
translation-failed = Det gick inte att översätta meddelandet.

## Writing a message

write-message = Meddelande
write-message-to = Meddelande till { $name }
write-thread = Svara i tråden
write-attach = Bifoga
write-emoji = Emoji
write-record = Spela in ett röstmeddelande
write-send = Skicka
write-nothing = Skriv ett meddelande att skicka
write-everyone = Alla här
write-mention = Nämn { $name }
write-replying = Svarar { $name }
write-cancel-reply = Avbryt svar
write-editing = Redigerar ditt meddelande
write-cancel-edit = Avbryt redigering
write-remove-file = Ta bort fil
write-spoiler = Skicka som spoiler
write-spoiler-reason = Anledning till spoilern
write-together = Skicka som ett meddelande
preview = Förhandsvisning
preview-add = Lägg till en förhandsvisning av { $site }
preview-loading = Läser in förhandsvisningen av { $site }…
preview-none = { $site } har ingen förhandsvisning
preview-remove = Ta bort förhandsvisning

## Settings: the pages

page-profile = Profil
page-privacy = Integritet och säkerhet
page-sessions = Sessioner
page-account = Konto
page-device = Den här enheten
page-app = Den här appen
page-lock = Applås

## Settings: the parts of the pages

part-profile = Hur andra ser dig
part-notifies = Vad som aviserar dig
part-mobile = Android-aviseringar
pause-mobile = Pausa meddelandeaviseringar när du är aktiv på datorn
pause-mobile-about = Delar med dina andra enheter när du senast använde kontot i datorappen. Meddelandeaviseringarna på Android återupptas inom en minut av inaktivitet. Samtal ringer fortfarande.
part-closed = När appen är stängd
part-read-receipts = Läskvitton
part-encryption = Kryptering och återställning
part-key-recipients = Vilka som kan läsa krypterade meddelanden
part-keys = Meddelandenycklar
part-who-sees = Vilka som ser din tillgänglighet
part-invitations = Inbjudningar
part-pictures = Bilder och videor
hide-notifications = Dölj aviseringar
hide-notifications-about = Aviseringarna låter inte och säger bara hur många nya meddelanden du har, inte vem som skrev eller vad. Samtal ringer fortfarande, utan att säga vem som ringer. Gäller alla konton på den här enheten.
part-gif-links = GIF-länkar
gif-links-ask = Fråga först
gif-links-load = Läs in automatiskt
gif-links-about = I krypterade rum får din hemserver veta länken när bilden den leder till läses in. I andra rum läses sådana länkar alltid in. Gäller alla konton på den här enheten.
part-ignored = Ignorerade personer
part-lists = Listor över personer att undvika
part-sessions = Var du är inloggad
part-signed-out = När du är utloggad överallt
part-sign-out-everywhere = Logga ut överallt
part-addresses = E-post och telefon
part-password = Lösenord
part-support = Hjälp från din server
part-delete = Ta bort konto
part-theme = Tema
part-size = Storlek
part-messages = Meddelanden
part-list = Konversationslista
part-clock = Klocka
part-emojis = Emojier
part-avatar = Kontots avatar på den här enheten
part-search = Meddelandesökning
part-passphrase = Lösenfras
part-language = Språk
part-backup = Säkerhetskopia
part-screenshots = Skärmbilder
part-about = Om

## Settings: receipts

read-receipts-send = Skicka läskvitton
read-receipts-send-about = Andra ser hur långt du har läst, med bockar på sina meddelanden
read-receipts-private = Håll läskvitton privata
read-receipts-private-about = Dina andra enheter vet fortfarande vad du har läst, men inte andra personer

## Settings: this app

theme-system = Som systemet
theme-light = Ljust
theme-dark = Mörkt
messages-roomy = Luftigt
messages-compact = Kompakt
list-names = Namn
list-pictures = Bilder och senaste meddelanden
clock-24 = 24 timmar
clock-12 = 12 timmar
emojis-twemoji = Twemoji
emojis-system = Från systemet
size-smaller = Mindre
size-larger = Större
size-reset = Återställ
language-about = Det som inte är översatt än visas på engelska. Meddelanden du översätter från deras meny kommer också på det här språket.
backup-about = Sparar dina konton, inställningar och utkast i en fil, skyddad med en lösenfras på minst 8 tecken. Krypteringsnycklar ingår inte: där du återställer den blir det en ny enhet, som du loggar in på och som läser tidigare meddelanden med din återställningsnyckel.
backup-passphrase = Säkerhetskopians lösenfras
backup-export = Exportera säkerhetskopia
backup-restore = Återställ säkerhetskopia

## The app lock: its settings, and what shows while it is locked

lock-toggle = Lås appen
screenshots-toggle = Svärta skärmbilder
lock-title = Appen är låst
lock-password = Applösenord
lock-open = Lås upp
