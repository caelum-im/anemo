# Čeština

## Used in many places

cancel = Zrušit
back = Zpět
back-to-conversation = Zpět ke konverzaci
delete = Smazat
delete-ask = Smazat…
save = Uložit
reply = Odpovědět
join = Připojit se
leave = Opustit
accept = Přijmout
decline = Odmítnout
try-again = Zkusit znovu
close = Zavřít
settings = Nastavení
sign-out = Odhlásit se
sign-in-again = Přihlásit se znovu
threads = Vlákna
notifications = Oznámení
you = Vy
members = { $count ->
    [one] { $count } člen
    [few] { $count } členové
   *[other] { $count } členů
}
replies = { $count ->
    [one] { $count } odpověď
    [few] { $count } odpovědi
   *[other] { $count } odpovědí
}
presence-online = Online
presence-away = Pryč
presence-busy = Zaneprázdněný
presence-offline = Offline

## Days

today = Dnes
yesterday = Včera
date-long = %A %-d. %B
date-long-year = %-d. %B %Y
date-short = %-d. %-m.
date-short-year = %-m/%Y

## The list of conversations

list-not-joined = Nepřipojeno
list-requests = Žádosti
list-favourites = Oblíbené
list-direct = Přímé zprávy
list-rooms = Místnosti
list-low-priority = Nízká priorita
list-home = Domů
list-all = Vše
list-only-unread = Nepřečtené
list-find = Najít konverzaci
list-clear-search = Vymazat hledání
list-new = Nová konverzace
list-start-chat = Zahájit chat
list-join-room = Připojit se k místnosti nebo ji vytvořit
list-no-matches = Nic nenalezeno
list-no-matches-about = Žádná konverzace se tu nejmenuje „{ $query }“.
list-all-read = Vše přečteno
list-all-read-about = Žádná konverzace tu nemá nepřečtené zprávy.
list-low-empty = Nic s nízkou prioritou
list-low-empty-about = Dejte konverzaci v její nabídce nízkou prioritu a najdete ji tady.
list-loading = Načítání konverzací
list-loading-about = Objevují se tu tak, jak je server posílá.
list-offline = Jste offline
list-offline-about = Vaše konverzace se tu zobrazí, až budete připojeni.
list-signed-out-about = Přihlaste se znovu, abyste viděli své konverzace.
list-empty = Zatím žádné konverzace
list-no-messages = Zatím žádné zprávy
list-wants-chat = Chce si s vámi psát
list-invited-by = Pozvánka od: { $name }
list-invited = Máte pozvánku
list-mentioned = { $name }, zmínka o vás
list-unread = { $name }, nepřečtené

## The menu of a conversation in the list

row-move-up = Posunout nahoru
row-move-down = Posunout dolů
row-add-favourite = Přidat k oblíbeným
row-remove-favourite = Odebrat z oblíbených
row-low-priority = Nízká priorita
row-normal-priority = Vrátit na běžnou prioritu
row-mark-read = Označit jako přečtené
row-mark-unread = Označit jako nepřečtené
notify-default = Výchozí
notify-all = Všechny zprávy
notify-mentions = Jen zmínky
notify-off = Vypnuto
leave-room = Opustit { $name }…
leave-chat = Opustit tento chat…
leave-room-ask = Opustit { $name }? Přestanete odtud dostávat zprávy.
leave-chat-ask = Opustit chat s { $name }? Přestanete od této osoby dostávat zprávy.
leave-forgotten = Zmizí i ty dřívější, na všech vašich zařízeních.

## Folders in the list, and closing a conversation

row-move = Přesunout do
row-move-out = Vyjmout ze složky
row-close = Zavřít chat
chat-closed = { $name }: chat zavřen. Nová zpráva ho vrátí a najdete ho hledáním.
chat-closed-muted = { $name }: chat zavřen. Protože je ztlumený, vrátí se, až ho vyhledáte a otevřete.
folder-new = Nová složka
folder-rename = Přejmenovat složku
folder-name = Název
folder-name-hint = Rodina
folder-create = Vytvořit
folder-rename-confirm = Přejmenovat
folder-delete = Smazat složku
folder-delete-ask = Smazat složku „{ $name }“?
folder-close-chats = Zavřít všechny chaty v ní
folder-close-chats-on = Zmizí ze seznamu, ale nesmažou se.
folder-close-chats-off = Vrátí se do zbytku seznamu.
folder-open-label = { $name }, otevřená složka
folder-closed-label = { $name }, zavřená složka
folder-unread-label = { $name }, zavřená složka, nepřečtené

## Above the messages

header-thread = Vlákno
header-identity-changed = Identita se změnila
header-call = Zavolat
header-search = Hledat v této konverzaci
header-go-to-day = Přejít na den
header-follow-thread = Upozorňovat mě na odpovědi v tomto vlákně
header-unfollow-thread = Vypnout oznámení pro toto vlákno
side-info = Informace
side-members = Členové
header-more = Více
header-show-members = Zobrazit seznam členů
header-hide-members = Skrýt seznam členů
header-server-notices = Sdělení vašeho serveru

## A conversation

offline = Jste offline.
offline-because = Jste offline: { $reason }.
typing-one = { $a } píše…
typing-two = { $a } a { $b } píšou…
typing-three = { $a }, { $b } a { $c } píšou…
typing-many = Píše několik lidí…
new-messages = { $count ->
    [one] { $count } nová zpráva
    [few] { $count } nové zprávy
   *[other] { $count } nových zpráv
}
new-messages-many = Více než 999 nových zpráv
new-messages-go = { $messages }. Přejít na první
jump-to-newest = Přejít na nejnovější zprávu
invite-chat = { $name } si s vámi chce psát.
invite-room-by = { $name } vás zve do { $room }.
invite-room = Máte pozvánku do { $room }.
invite-block = Zablokovat…
knock-waiting = Požádali jste o vstup do { $room }. Číst a psát tu můžete, až vás některý člen pustí dovnitř.
knock-cancel = Zrušit žádost
visit-ask = Požádat o vstup
visit-reading = Čtete tuto místnost, aniž byste v ní byli.
history-loading = Načítání historie…
messages-loading = Načítání zpráv
messages-loading-about = Za chvíli se tu zobrazí.
messages-start = Tady začíná { $name }
messages-start-room = Pozdravte nebo se o něco podělte se všemi.
messages-start-chat = Zprávy, které pošlete { $name }, se zobrazí tady.
threads-loading = Načítání vláken…
threads-empty = Zatím žádná vlákna
threads-empty-about = Vlákno začnete volbou „Odpovědět ve vlákně“ v nabídce zprávy.
threads-failed = Vlákna se nepodařilo načíst.
threads-more = Načíst další vlákna
pick-conversation = Vyberte konverzaci
pick-conversation-about = Vyberte ji vlevo, nebo stiskněte { $shortcut } a najděte ji podle názvu. Alt+↑ a Alt+↓ procházejí seznam.
pick-find = Najít ({ $shortcut })
no-account = Zatím žádný účet
no-account-about = Přidejte účet a začněte si psát.

## A message

message-new = Nové zprávy
message-not-sent = Neodesláno
message-retry = Neodesláno. Zkusit znovu
message-read-by = Přečetli: { $names }
message-not-encrypted = Nešifrováno
message-open-thread = Otevřít vlákno, { $replies }
message-locked = Tuto zprávu se nepodařilo dešifrovat.
message-locked-help = Zobrazit nápovědu k dešifrování
message-locked-help-hide = Skrýt nápovědu k dešifrování
message-locked-about = Klíč ještě může dorazit. Pokud zpráva zůstane zamčená, požádejte odesílatele, aby ji poslal znovu.
message-verify = Ověřit toto zařízení
message-edited = Upraveno. Zobrazit historii úprav
message-history = Historie úprav
message-edited-mark = (upraveno)
message-uploading = Nahrávání…
message-downloading = Stahování… { $progress }
image-load = Načíst obrázek
image-loading = Načítání obrázku…
image-broken = Obrázek nelze zobrazit
show-sticker = Zobrazit nálepku
show-picture = Zobrazit obrázek
show-video = Zobrazit video
show-audio = Zobrazit zvuk
show-file = Zobrazit soubor
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
names-and = { $names } a { $last }
names-more = { $names } a ještě { $count }
reacted-with = { $names }: reakce { $emoji }

## The menu of a message

menu-delete-ask = Smazat tuto zprávu všem?
menu-more-reactions = Další reakce
menu-react = Reagovat { $emoji }
menu-reply-thread = Odpovědět ve vlákně
menu-who-reacted = Kdo reagoval
menu-edit = Upravit
menu-copy-text = Kopírovat text
menu-copy-link = Kopírovat odkaz
menu-show-pictures = Zobrazit obrázky
menu-show-emoji = Zobrazit vlastní emoji
menu-forward = Přeposlat
menu-save-gif = Uložit GIF
menu-remove-gif = Odebrat z uložených GIFů
menu-save-file = Uložit { $name }
menu-pin = Připnout
menu-unpin = Odepnout
menu-report = Nahlásit
menu-translate = Přeložit

## Translating a message

translating = Překládání…
translation-downloading = Stahování toho, co tento jazyk potřebuje, { $megabytes } MB…
translation-from = Přeloženo, původní jazyk: { $language }
translation-hide = Skrýt
translation-hide-label = Skrýt překlad
translation-unknown = Nepodařilo se rozpoznat jazyk této zprávy.
translation-same = Tato zpráva už je ve vašem jazyce.
translation-none = Překlad do vašeho jazyka zatím není k dispozici.
translation-download-failed = Nepodařilo se stáhnout, co tento jazyk potřebuje. Zkontrolujte připojení a zkuste to znovu.
translation-failed = Tuto zprávu se nepodařilo přeložit.

## Writing a message

write-message = Zpráva
write-message-to = Zpráva pro { $name }
write-thread = Odpovědět ve vlákně
write-attach = Přiložit
write-emoji = Emoji
write-record = Nahrát hlasovou zprávu
write-send = Odeslat
write-nothing = Napište zprávu k odeslání
write-everyone = Všichni tady
write-mention = Zmínit { $name }
write-replying = Odpověď pro { $name }
write-cancel-reply = Zrušit odpověď
write-editing = Upravujete svou zprávu
write-cancel-edit = Zrušit úpravy
write-remove-file = Odebrat soubor
write-spoiler = Odeslat jako spoiler
write-spoiler-reason = Důvod spoileru
write-together = Odeslat jako jednu zprávu
preview = Náhled
preview-add = Přidat náhled { $site }
preview-loading = Načítání náhledu { $site }…
preview-none = { $site } nemá náhled
preview-remove = Odebrat náhled

## Settings: the pages

page-profile = Profil
page-privacy = Soukromí a zabezpečení
page-sessions = Relace
page-account = Účet
page-device = Toto zařízení
page-app = Tato aplikace
page-lock = Zámek aplikace

## Settings: the parts of the pages

part-profile = Jak vás vidí ostatní
part-notifies = Na co vás upozorňovat
part-mobile = Oznámení na Androidu
pause-mobile = Pozastavit upozornění na zprávy, když jste aktivní na počítači
pause-mobile-about = Sdílí s vašimi ostatními zařízeními, kdy jste tento účet naposledy použili v aplikaci pro počítač. Upozornění na zprávy se na Androidu obnoví do minuty nečinnosti. Hovory stále vyzvánějí.
part-closed = Když je aplikace zavřená
part-read-receipts = Potvrzení o přečtení
part-encryption = Šifrování a obnovení
part-key-recipients = Kdo může číst šifrované zprávy
part-keys = Klíče zpráv
part-who-sees = Kdo vidí vaši dostupnost
part-invitations = Pozvánky
part-pictures = Obrázky a videa
hide-notifications = Skrýt oznámení
hide-notifications-about = Oznámení nevydávají zvuk a říkají jen, kolik máte nových zpráv, ne kdo psal nebo co. Hovory stále vyzvánějí, ale neříkají, kdo volá. Platí pro všechny účty na tomto zařízení.
part-gif-links = Odkazy na GIFy
gif-links-ask = Nejdřív se zeptat
gif-links-load = Načítat automaticky
gif-links-about = V šifrovaných místnostech prozradí načtení obrázku, na který odkaz vede, tento odkaz vašemu domovskému serveru. V ostatních místnostech se takové odkazy načítají vždy. Platí pro všechny účty na tomto zařízení.
part-ignored = Ignorovaní lidé
part-lists = Seznamy lidí, kterým se vyhnout
part-sessions = Kde jste přihlášeni
part-signed-out = Když jste všude odhlášeni
part-sign-out-everywhere = Odhlásit se všude
part-addresses = E-mail a telefon
part-password = Heslo
part-support = Pomoc od vašeho serveru
part-delete = Smazat účet
part-theme = Motiv
part-size = Velikost
part-messages = Zprávy
part-list = Seznam konverzací
part-clock = Hodiny
part-emojis = Emoji
part-avatar = Avatar účtu na tomto zařízení
part-search = Hledání ve zprávách
part-passphrase = Heslová fráze
part-language = Jazyk
part-backup = Záloha
part-screenshots = Snímky obrazovky
part-about = O aplikaci

## Settings: receipts

read-receipts-send = Odesílat potvrzení o přečtení
read-receipts-send-about = Ostatní vidí podle značek u svých zpráv, kam až jste četli
read-receipts-private = Ponechat potvrzení o přečtení soukromá
read-receipts-private-about = Vaše ostatní zařízení stále vědí, co jste přečetli; ostatní lidé ne

## Settings: this app

theme-system = Podle systému
theme-light = Světlý
theme-dark = Tmavý
messages-roomy = Vzdušné
messages-compact = Kompaktní
list-names = Názvy
list-pictures = Obrázky a poslední zprávy
clock-24 = 24 hodin
clock-12 = 12 hodin
emojis-twemoji = Twemoji
emojis-system = Ze systému
size-smaller = Menší
size-larger = Větší
size-reset = Obnovit
language-about = Co ještě není přeloženo, je v angličtině. V tomto jazyce budou i zprávy, které přeložíte z jejich nabídky.
backup-about = Uloží vaše účty, nastavení a koncepty do jednoho souboru, chráněného heslovou frází o délce alespoň 8 znaků. Šifrovací klíče v něm nejsou: kde ho obnovíte, vznikne nové zařízení, na kterém se přihlásíte a které dřívější zprávy přečte pomocí vašeho klíče pro obnovení.
backup-passphrase = Heslová fráze zálohy
backup-export = Exportovat zálohu
backup-restore = Obnovit ze zálohy

## The app lock: its settings, and what shows while it is locked

lock-toggle = Zamykat aplikaci
screenshots-toggle = Začernit snímky obrazovky
lock-title = Aplikace je zamčená
lock-password = Heslo aplikace
lock-open = Odemknout
