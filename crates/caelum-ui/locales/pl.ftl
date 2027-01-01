# Polski

## Used in many places

cancel = Anuluj
back = Wstecz
back-to-conversation = Wróć do rozmowy
delete = Usuń
delete-ask = Usuń…
save = Zapisz
reply = Odpowiedz
join = Dołącz
leave = Opuść
accept = Akceptuj
decline = Odrzuć
try-again = Spróbuj ponownie
close = Zamknij
settings = Ustawienia
sign-out = Wyloguj się
sign-in-again = Zaloguj się ponownie
threads = Wątki
notifications = Powiadomienia
you = Ty
members = { $count ->
    [one] { $count } członek
    [few] { $count } członków
    [many] { $count } członków
   *[other] { $count } członka
}
replies = { $count ->
    [one] { $count } odpowiedź
    [few] { $count } odpowiedzi
    [many] { $count } odpowiedzi
   *[other] { $count } odpowiedzi
}
presence-online = Online
presence-away = Zaraz wracam
presence-busy = Zajęty
presence-offline = Offline

## Days

today = Dzisiaj
yesterday = Wczoraj
date-long = %A, %-d %B
date-long-year = %-d %B %Y
date-short = %-d %b
date-short-year = %b %Y

## The list of conversations

list-not-joined = Nie dołączono
list-requests = Prośby
list-favourites = Ulubione
list-direct = Wiadomości bezpośrednie
list-rooms = Pokoje
list-low-priority = Niski priorytet
list-home = Start
list-all = Wszystkie
list-only-unread = Nieprzeczytane
list-find = Znajdź rozmowę
list-clear-search = Wyczyść wyszukiwanie
list-new = Nowa rozmowa
list-start-chat = Rozpocznij czat
list-join-room = Dołącz do pokoju lub utwórz go
list-no-matches = Brak wyników
list-no-matches-about = Żadna rozmowa tutaj nie nazywa się „{ $query }”.
list-all-read = Wszystko przeczytane
list-all-read-about = Żadna rozmowa tutaj nie ma nieprzeczytanych wiadomości.
list-low-empty = Nic o niskim priorytecie
list-low-empty-about = Nadaj rozmowie niski priorytet w jej menu, aby znaleźć ją tutaj.
list-loading = Wczytywanie rozmów
list-loading-about = Pojawiają się tutaj w miarę, jak wysyła je serwer.
list-offline = Jesteś offline
list-offline-about = Twoje rozmowy pojawią się tutaj po nawiązaniu połączenia.
list-signed-out-about = Zaloguj się ponownie, aby zobaczyć swoje rozmowy.
list-empty = Nie ma jeszcze rozmów
list-no-messages = Nie ma jeszcze wiadomości
list-wants-chat = Chce z tobą czatować
list-invited-by = Zaproszenie od: { $name }
list-invited = Masz zaproszenie
list-mentioned = { $name }, wzmianka o tobie
list-unread = { $name }, nieprzeczytane

## The menu of a conversation in the list

row-move-up = Przenieś w górę
row-move-down = Przenieś w dół
row-add-favourite = Dodaj do ulubionych
row-remove-favourite = Usuń z ulubionych
row-low-priority = Niski priorytet
row-normal-priority = Przywróć normalny priorytet
row-mark-read = Oznacz jako przeczytane
row-mark-unread = Oznacz jako nieprzeczytane
notify-default = Domyślne
notify-all = Wszystkie wiadomości
notify-mentions = Tylko wzmianki
notify-off = Wyłączone
leave-room = Opuść { $name }…
leave-chat = Opuść ten czat…
leave-room-ask = Opuścić { $name }? Nie będziesz już otrzymywać stamtąd wiadomości.
leave-chat-ask = Opuścić czat z { $name }? Nie będziesz już otrzymywać wiadomości od tej osoby.
leave-forgotten = Wcześniejsze też znikną, na wszystkich twoich urządzeniach.

## Folders in the list, and closing a conversation

row-move = Przenieś do
row-move-out = Wyjmij z folderu
row-close = Zamknij czat
chat-closed = Zamknięto { $name }. Przywróci go nowa wiadomość, a znajdziesz go przez wyszukiwanie.
chat-closed-muted = Zamknięto { $name }. Jest wyciszony, więc wróci, gdy go wyszukasz i otworzysz.
folder-new = Nowy folder
folder-rename = Zmień nazwę folderu
folder-name = Nazwa
folder-name-hint = Rodzina
folder-create = Utwórz
folder-rename-confirm = Zmień nazwę
folder-delete = Usuń folder
folder-delete-ask = Usunąć folder „{ $name }”?
folder-close-chats = Zamknij wszystkie czaty w folderze
folder-close-chats-on = Znikną z listy, ale nie zostaną usunięte.
folder-close-chats-off = Wrócą do reszty listy.
folder-open-label = { $name }, otwarty folder
folder-closed-label = { $name }, zamknięty folder
folder-unread-label = { $name }, zamknięty folder, nieprzeczytane

## Above the messages

header-thread = Wątek
header-identity-changed = Tożsamość się zmieniła
header-call = Zadzwoń
header-search = Szukaj w tej rozmowie
header-go-to-day = Przejdź do dnia
header-follow-thread = Powiadamiaj mnie o odpowiedziach w tym wątku
header-unfollow-thread = Wyłącz powiadomienia z tego wątku
side-info = Informacje
side-members = Członkowie
header-more = Więcej
header-show-members = Pokaż listę członków
header-hide-members = Ukryj listę członków
header-server-notices = Komunikaty z twojego serwera

## A conversation

offline = Jesteś offline.
offline-because = Jesteś offline: { $reason }.
typing-one = { $a } pisze…
typing-two = { $a } i { $b } piszą…
typing-three = { $a }, { $b } i { $c } piszą…
typing-many = Kilka osób pisze…
new-messages = { $count ->
    [one] { $count } nowa wiadomość
    [few] { $count } nowe wiadomości
    [many] { $count } nowych wiadomości
   *[other] { $count } nowej wiadomości
}
new-messages-many = Ponad 999 nowych wiadomości
new-messages-go = { $messages }. Przejdź do pierwszej
jump-to-newest = Przejdź do najnowszej wiadomości
invite-chat = { $name } chce z tobą czatować.
invite-room-by = { $name } zaprasza cię do { $room }.
invite-room = Masz zaproszenie do { $room }.
invite-block = Zablokuj…
knock-waiting = Wysłano prośbę o dołączenie do { $room }. Możesz tu czytać i pisać, gdy wpuści cię jeden z członków.
knock-cancel = Anuluj prośbę
visit-ask = Poproś o dołączenie
visit-reading = Czytasz ten pokój, nie należąc do niego.
history-loading = Wczytywanie historii…
messages-loading = Wczytywanie wiadomości
messages-loading-about = Za chwilę pojawią się tutaj.
messages-start = To początek { $name }
messages-start-room = Przywitaj się albo podziel się czymś ze wszystkimi.
messages-start-chat = Wiadomości, które wyślesz do { $name }, pojawią się tutaj.
threads-loading = Wczytywanie wątków…
threads-empty = Nie ma jeszcze wątków
threads-empty-about = Wybierz „Odpowiedz w wątku” w menu wiadomości, aby rozpocząć wątek.
threads-failed = Nie udało się wczytać wątków.
threads-more = Wczytaj więcej wątków
pick-conversation = Wybierz rozmowę
pick-conversation-about = Wybierz rozmowę po lewej albo naciśnij { $shortcut }, aby znaleźć ją po nazwie. Alt+↑ i Alt+↓ przechodzą po liście.
pick-find = Znajdź ({ $shortcut })
no-account = Nie ma jeszcze konta
no-account-about = Dodaj konto, aby zacząć czatować.

## A message

message-new = Nowe wiadomości
message-not-sent = Nie wysłano
message-retry = Nie wysłano. Spróbuj ponownie
message-read-by = Przeczytane przez: { $names }
message-not-encrypted = Niezaszyfrowana
message-open-thread = Otwórz wątek, { $replies }
message-locked = Nie udało się odszyfrować tej wiadomości.
message-locked-help = Pokaż pomoc dotyczącą odszyfrowywania
message-locked-help-hide = Ukryj pomoc dotyczącą odszyfrowywania
message-locked-about = Klucz może jeszcze nadejść. Jeśli wiadomość pozostanie zablokowana, poproś nadawcę o ponowne wysłanie.
message-verify = Zweryfikuj to urządzenie
message-edited = Edytowano. Pokaż historię edycji
message-history = Historia edycji
message-edited-mark = (edytowano)
message-uploading = Przesyłanie…
message-downloading = Pobieranie… { $progress }
image-load = Wczytaj obraz
image-loading = Wczytywanie obrazu…
image-broken = Nie można wyświetlić obrazu
show-sticker = Pokaż naklejkę
show-picture = Pokaż obraz
show-video = Pokaż film
show-audio = Pokaż nagranie
show-file = Pokaż plik
spoiler = Spoiler
spoiler-because = Spoiler: { $reason }
names-and = { $names } i { $last }
names-more = { $names } i jeszcze { $count }
reacted-with = { $names }: reakcja { $emoji }

## The menu of a message

menu-delete-ask = Usunąć tę wiadomość u wszystkich?
menu-more-reactions = Więcej reakcji
menu-react = Zareaguj { $emoji }
menu-reply-thread = Odpowiedz w wątku
menu-who-reacted = Kto zareagował
menu-edit = Edytuj
menu-copy-text = Kopiuj tekst
menu-copy-link = Kopiuj link
menu-show-pictures = Pokaż obrazy
menu-show-emoji = Pokaż własne emoji
menu-forward = Przekaż dalej
menu-save-gif = Zapisz GIF
menu-remove-gif = Usuń z zapisanych GIF-ów
menu-save-file = Zapisz { $name }
menu-pin = Przypnij
menu-unpin = Odepnij
menu-report = Zgłoś
menu-translate = Przetłumacz

## Translating a message

translating = Tłumaczenie…
translation-downloading = Pobieranie danych dla tego języka, { $megabytes } MB…
translation-from = Przetłumaczono, język oryginału: { $language }
translation-hide = Ukryj
translation-hide-label = Ukryj tłumaczenie
translation-unknown = Nie udało się rozpoznać języka tej wiadomości.
translation-same = Ta wiadomość jest już w twoim języku.
translation-none = Nie ma jeszcze tłumaczenia na twój język.
translation-download-failed = Nie udało się pobrać danych dla tego języka. Sprawdź połączenie i spróbuj ponownie.
translation-failed = Nie udało się przetłumaczyć tej wiadomości.

## Writing a message

write-message = Wiadomość
write-message-to = Wiadomość do { $name }
write-thread = Odpowiedz w wątku
write-attach = Załącz
write-emoji = Emoji
write-record = Nagraj wiadomość głosową
write-send = Wyślij
write-nothing = Napisz wiadomość, aby ją wysłać
write-everyone = Wszyscy tutaj
write-mention = Wspomnij { $name }
write-replying = Odpowiedź do: { $name }
write-cancel-reply = Anuluj odpowiedź
write-editing = Edytowanie twojej wiadomości
write-cancel-edit = Anuluj edycję
write-remove-file = Usuń plik
write-spoiler = Wyślij jako spoiler
write-spoiler-reason = Powód spoilera
write-together = Wyślij jako jedną wiadomość
preview = Podgląd
preview-add = Dodaj podgląd { $site }
preview-loading = Wczytywanie podglądu { $site }…
preview-none = { $site } nie ma podglądu
preview-remove = Usuń podgląd

## Settings: the pages

page-profile = Profil
page-privacy = Prywatność i bezpieczeństwo
page-sessions = Sesje
page-account = Konto
page-device = To urządzenie
page-app = Ta aplikacja
page-lock = Blokada aplikacji

## Settings: the parts of the pages

part-profile = Jak widzą cię inni
part-notifies = O czym dostajesz powiadomienia
part-mobile = Powiadomienia na Androidzie
pause-mobile = Wstrzymuj alerty o wiadomościach podczas pracy na komputerze
pause-mobile-about = Udostępnia twoim pozostałym urządzeniom czas ostatniego użycia tego konta w aplikacji na komputerze. Alerty o wiadomościach na Androidzie wracają w ciągu minuty bezczynności. Połączenia nadal dzwonią.
part-closed = Gdy aplikacja jest zamknięta
part-read-receipts = Potwierdzenia przeczytania
part-encryption = Szyfrowanie i odzyskiwanie
part-key-recipients = Kto może czytać zaszyfrowane wiadomości
part-keys = Klucze wiadomości
part-who-sees = Kto widzi twoją dostępność
part-invitations = Zaproszenia
part-pictures = Obrazy i filmy
hide-notifications = Ukryj powiadomienia
hide-notifications-about = Powiadomienia są bezgłośne i podają tylko liczbę nowych wiadomości, a nie kto napisał ani co. Połączenia nadal dzwonią, ale bez informacji, kto dzwoni. Dotyczy wszystkich kont na tym urządzeniu.
part-gif-links = Linki do GIF-ów
gif-links-ask = Najpierw pytaj
gif-links-load = Wczytuj automatycznie
gif-links-about = W zaszyfrowanych pokojach wczytanie obrazu, do którego prowadzi link, ujawnia ten link twojemu serwerowi domowemu. W innych pokojach takie linki zawsze się wczytują. Dotyczy wszystkich kont na tym urządzeniu.
part-ignored = Ignorowane osoby
part-lists = Listy osób, których lepiej unikać
part-sessions = Gdzie jesteś zalogowany
part-signed-out = Gdy nie jesteś nigdzie zalogowany
part-sign-out-everywhere = Wyloguj się wszędzie
part-addresses = E-mail i telefon
part-password = Hasło
part-support = Pomoc twojego serwera
part-delete = Usuń konto
part-theme = Motyw
part-size = Rozmiar
part-messages = Wiadomości
part-list = Lista rozmów
part-clock = Zegar
part-emojis = Emoji
part-avatar = Awatar konta na tym urządzeniu
part-search = Wyszukiwanie wiadomości
part-passphrase = Hasło szyfrujące
part-language = Język
part-backup = Kopia zapasowa
part-screenshots = Zrzuty ekranu
part-about = Informacje

## Settings: receipts

read-receipts-send = Wysyłaj potwierdzenia przeczytania
read-receipts-send-about = Inni widzą po znacznikach przy swoich wiadomościach, dokąd przeczytano
read-receipts-private = Zachowaj potwierdzenia przeczytania dla siebie
read-receipts-private-about = Twoje pozostałe urządzenia nadal wiedzą, co przeczytano; inne osoby nie

## Settings: this app

theme-system = Jak w systemie
theme-light = Jasny
theme-dark = Ciemny
messages-roomy = Przestronne
messages-compact = Zwarte
list-names = Nazwy
list-pictures = Obrazy i ostatnie wiadomości
clock-24 = 24-godzinny
clock-12 = 12-godzinny
emojis-twemoji = Twemoji
emojis-system = Z systemu
size-smaller = Mniejszy
size-larger = Większy
size-reset = Przywróć
language-about = To, co nie jest jeszcze przetłumaczone, jest po angielsku. Wiadomości tłumaczone z ich menu też będą w tym języku.
backup-about = Zapisuje twoje konta, ustawienia i szkice w jednym pliku, zabezpieczonym hasłem szyfrującym o długości co najmniej 8 znaków. Nie zawiera kluczy szyfrowania: miejsce, w którym ją przywrócisz, stanie się nowym urządzeniem, na którym trzeba się zalogować i które odczyta wcześniejsze wiadomości za pomocą twojego klucza odzyskiwania.
backup-passphrase = Hasło szyfrujące kopii zapasowej
backup-export = Eksportuj kopię zapasową
backup-restore = Przywróć kopię zapasową

## The app lock: its settings, and what shows while it is locked

lock-toggle = Blokuj aplikację
screenshots-toggle = Zaczerniaj zrzuty ekranu
lock-title = Aplikacja jest zablokowana
lock-password = Hasło aplikacji
lock-open = Odblokuj
