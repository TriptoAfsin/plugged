# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Über Plugged
menu-settings = Einstellungen…
quit = Plugged beenden
menu-view = Ansicht
cards = Karten
table = Tabelle
board = Mainboard
tree = Baum
command-palette = Befehlspalette
menu-scan = Nach geänderter Hardware suchen
find = Suchen
menu-details = Detailbereich
menu-theme = Dunkel oder hell
no-vulkan = Plugged konnte sein Fenster nicht öffnen: Dieses System hat keinen funktionierenden Vulkan-Grafiktreiber. Installieren Sie den Vulkan-Treiber Ihrer Distribution (Debian und Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel oder nvidia-utils). Der Befehl funktioniert auch ohne ihn: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: Die Installation des Updates konnte nicht gestartet werden: { $error }

## Settings

appearance = Darstellung
devices = Geräte
notifications = Mitteilungen
log-and-data = Protokoll und Daten
fleet = Flotte
agents = KI-Agenten
updates = Updates
no-home = kein Benutzerordner
settings = Einstellungen
close-esc = Schließen  Esc
settings-apply = Änderungen gelten sofort. Esc schließt.
system = System
dark = Dunkel
light = Hell
theme = Design
theme-system-help = „System“ folgt der Einstellung für hell oder dunkel Ihres Computers.
accent = Akzentfarbe
accent-help = Auswahl, Links und aktivierte Schaltflächen. Statusfarben behalten ihre Bedeutung.
scale = Skalierung
scale-help = Text, Zeilen und Symbole werden gemeinsam größer oder kleiner.
settings-panel = Detailbereich anzeigen (Ctrl+D)
settings-show-hidden = Virtuelle und Software-Geräte anzeigen
show-hidden-help = Software-Geräte, virtuelle Adapter und interne Systemkomponenten. Standardmäßig ausgeblendet, weil sie nirgends eingesteckt sind.
update-check-help = Fragt plugged.t21.dev und GitHub nach der neuesten Version. Sendet nichts über Sie oder Ihre Geräte.
notify-problems = Bei Aussetzern und neuen Problemen benachrichtigen
notify-help = Nur wenn das Plugged-Fenster nicht im Vordergrund ist: ein Laufwerk mit Aussetzern, eine langsame oder fehlerhafte Verbindung, eine Zustandswarnung eines Laufwerks, ein fehlender Treiber.
settings-data-help = Das 30-Tage-Ereignisprotokoll und die Aussetzer werden in events.json gespeichert, Einstellungen, Namen und Platzierungen in settings.json. Nichts verlässt diesen Computer.
clear-history = Verlauf löschen
open-folder = Ordner öffnen
settings-fleet-help = Viele Computer in einer Ansicht: Jeder legt seinen Bericht in einem Ordner ab, den alle erreichen. Der Tab „Flotte“ listet sie auf.
no-folder = Kein Ordner gewählt
open-fleet = Tab „Flotte“ öffnen
copied = Kopiert
copy = Kopieren
mcp-off = MCP-Server ist aus
mcp-waiting = MCP-Server ist an und wartet auf eine KI-App
mcp-switch-off = MCP-Server ausschalten
mcp-switch-on = MCP-Server einschalten
mcp-restart = MCP-Server neu starten
mcp-help = Lässt KI-Apps (Claude Desktop, Claude Code, Cursor, VS Code…) bei Plugged abfragen, was angeschlossen ist, was langsam ist und warum. Nur lesend: Sie können nichts ändern, und Plugged sendet nichts über das Netzwerk. Geräte-IDs, die Seriennummern enthalten können, bleiben außen vor, sofern die App sie nicht anfordert. Beim Ausschalten endet jede Sitzung sofort.
mcp-connect = KI-App verbinden
mcp-connect-help = Schalten Sie den Server ein und fügen Sie ihn dann einmal in der App hinzu.
mcp-claude-terminal = Claude Code, in einem Terminal:
mcp-other-apps = Andere Apps, in deren MCP-Einstellungen:
skill-command = Oder den Befehl nutzen (Agent-Skill)
skill-help = Agenten, die Terminalbefehle ausführen, können stattdessen den Befehl plugged verwenden, ob der Server an oder aus ist. Seine Skill-Datei erklärt wie: Claude Code liest sie aus ~/.claude/skills/plugged/SKILL.md; andere Agenten dort, wo sie Skills oder Anweisungen ablegen.
skill-copy = SKILL.md kopieren
skill-added = Zu Claude Code hinzugefügt
skill-add = Zu Claude Code hinzufügen
skill-save = Speichert den Skill als ~/.claude/skills/plugged/SKILL.md
mcp-running = MCP-Server läuft, verwendet von { $apps }
blue = Blau
violet = Violett
emerald = Smaragd
orange = Orange
pink = Pink
graphite = Graphit
language-name = Deutsch
language = Sprache
language-help = „System“ verwendet die Anzeigesprache Ihres Computers, sofern verfügbar.

## Command palette

problem = Problem
slow = Langsam
actions = Aktionen
scan-hardware = Nach geänderter Hardware suchen
show-cards = Karten anzeigen
show-table = Tabelle anzeigen
show-board = Mainboard anzeigen
show-tree = Baum anzeigen
go-issues = Zu den Problemen
go-log = Zum Protokoll
go-fleet = Zur Flotte
dark-or-light = Dunkel oder hell
show-details = Detailbereich ein- oder ausblenden
search-selected = Ausgewähltes Gerät online suchen
copy-selected-id = ID des ausgewählten Geräts kopieren
export-markdown = Markdown-Bericht exportieren
export-json = JSON-Bericht exportieren
export-csv = CSV-Bericht exportieren
check-updates = Nach Updates suchen
go-leftovers = Zu den Resten
settings-appearance = Einstellungen: Darstellung (Design)
settings-devices = Einstellungen: Geräte (virtuelle Geräte)
settings-updates = Einstellungen: Updates
settings-notifications = Einstellungen: Mitteilungen
settings-data = Einstellungen: Protokoll und Daten
settings-fleet = Einstellungen: Flotte
settings-agents = Einstellungen: KI-Agenten (MCP)
palette-find = Gerät, Aktion oder Einstellung suchen
no-match = Keine Treffer.
palette-choose = Auf und Ab zum Wählen
palette-run = Enter zum Ausführen
eject-device = Sicher auswerfen: { $name }

## Event log

today = Heute
yesterday = Gestern
log-help = Verbindungen, Trennungen, Aussetzer, Geschwindigkeitswechsel und Suchläufe. 30 Tage lang auf diesem Computer gespeichert.
forget-events = Löscht alle Ereignisse und Aussetzer
log-empty = Noch nichts. Hier erscheint, wenn etwas ein- oder ausgesteckt wird, ein Aussetzer, ein Geschwindigkeitswechsel oder ein Suchlauf.
log-no-match = Keine Ereignisse passen zum Suchfeld.
log-date = { $day }. { $month ->
        [1] Jan.
        [2] Feb.
        [3] März
        [4] Apr.
        [5] Mai
        [6] Juni
        [7] Juli
        [8] Aug.
        [9] Sept.
        [10] Okt.
        [11] Nov.
       *[12] Dez.
    } { $year }
connected = Verbunden
disconnected = Getrennt
speed-changed = Tempo geändert
scan-event = Suchlauf
scan-event-name = Nach geänderter Hardware suchen
dropout-event = { $seconds } s lang weg, dann von selbst zurück

## Tray menu

no-issues = Keine Probleme
recently-connected = Kürzlich verbunden
tray-mcp-running = MCP-Server · läuft
tray-mcp-waiting = MCP-Server · an, keine KI-App verbunden
tray-mcp-off = MCP-Server ausschalten
tray-mcp-on = MCP-Server einschalten
open-plugged = Plugged öffnen
tray-settings = Einstellungen…
an-ai-app = einer KI-App
tray-devices = Plugged · { $count ->
        [one] 1 Gerät
       *[other] { $count } Geräte
    }
tray-issues = Probleme · { $count }
tray-all-issues = Alle { $count } Probleme…
tray-used-by = Verwendet von { $app }
tray-has-issues = Plugged: Es gibt Probleme

## About and updates

open-store = Microsoft Store öffnen
open-store-tip = Öffnet die Seite „Downloads“ im Store, auf der die Updates stehen
update-daily = Sucht einmal täglich nach einer neuen Version.
update-off = Automatische Suche ist aus.
checking-busy = Suche läuft…
latest-version = Dies ist die neueste Version.
checking = Suche läuft
check-now = Jetzt suchen
check-daily = Einmal täglich nach Updates suchen
restart-now = Jetzt neu starten
restart-tip = Beendet Plugged, installiert das Update und öffnet es wieder
downloading = Wird geladen
downloading-tip = Das Update wird heruntergeladen und geprüft
install = Installieren
install-tip = Lädt das Update herunter und prüft es; installiert wird es beim Beenden von Plugged
update-copied = Kopiert. Plugged beenden, dann ausführen
download = Herunterladen
release-page-tip = Öffnet die Release-Seite im Browser
whats-new = Neuigkeiten
changelog-tip = Öffnet das Änderungsprotokoll auf GitHub
skip = Überspringen
skip-tip = Diese Version überspringen: blendet die Update-Schaltfläche der Titelleiste bis zu einer neueren aus
auto-install = Updates automatisch installieren
about-summary = Sehen, was angeschlossen ist, wie es verbunden ist und ob es so schnell läuft, wie es kann.
source = Quellcode
licence = Lizenz
licence-name = AGPL-3.0-or-later, freie Open-Source-Software
privacy = Datenschutz
privacy-summary = Keine Telemetrie, keine Konten
safety = Sicherheit
safety-summary = Nur lesend: ändert nie Treiber oder Hardware
report-issue = Problem melden
releases = Releases
privacy-policy = Datenschutzerklärung
terms = Nutzungsbedingungen
update-available = Version { $version } ist da.
update-downloading = Version { $version } wird heruntergeladen…
update-ready = Version { $version } ist bereit. Sie wird beim Beenden von Plugged installiert.
copy-cmd = { $command } kopieren
copy-cmd-tip = Kopiert { $command } für ein Terminal
open-url = Öffnet { $url } im Browser
version = Version { $version }
store-hint = Der Microsoft Store installiert neue Versionen selbst.
flatpak-hint = Ihr Software-Center installiert neue Versionen, oder führen Sie aus: flatpak update
github-response = GitHub hat etwas Unerwartetes gesendet
github-empty = Auf GitHub gibt es noch kein Release
website-response = Die Website hat etwas Unerwartetes gesendet
update-check-failed = Die Suche nach Updates ist fehlgeschlagen. Prüfen Sie die Verbindung und versuchen Sie es erneut.
update-no-curl = Suche nach Updates nicht möglich: curl ist nicht verfügbar
github-busy = GitHub ist ausgelastet und hat Plugged gebeten zu warten. Versuchen Sie es in einer Stunde erneut.
setup-hint = Lädt eine neue Version herunter, prüft sie und installiert sie beim Beenden von Plugged. Windows fragt dann nach Administratorrechten.
portable-hint = Lädt eine neue Version herunter, prüft sie und legt sie beim Beenden von Plugged in diesem Ordner ab.
install-hint = Lädt eine neue Version herunter, prüft sie und installiert sie beim Beenden von Plugged.
bad-version = Die Versionsnummer des Releases sieht falsch aus
download-folder = Für den Download konnte kein Ordner angelegt werden
checksum-read = Die Prüfsummen des Releases konnten nicht gelesen werden
checksum-failed = Der Download passte nicht zur Prüfsumme und wurde deshalb nicht installiert
download-no-curl = Download nicht möglich (curl ist nicht verfügbar)
download-failed = Der Download ist fehlgeschlagen. Prüfen Sie die Verbindung und versuchen Sie es erneut.
download-read = Der Download konnte nicht gelesen werden
update-folder = Für das Update konnte kein Ordner angelegt werden
update-no-tar = Das Update konnte nicht entpackt werden (tar ist nicht verfügbar)
unpack-failed = Das Update konnte nicht entpackt werden
make-runnable = Das Update konnte nicht ausführbar gemacht werden
dmg-open = Das Disk-Image konnte nicht geöffnet werden
dmg-copy = Die neue Version konnte nicht aus dem Disk-Image kopiert werden
checksum-missing = Das Release hat keine Prüfsumme für { $name }

## Fleet

use-folder = Diesen Ordner verwenden
unknown-time = Zeit unbekannt
just-now = gerade eben
fleet-title = Alle Ihre Computer an einem Ort
fleet-help = Wählen Sie einen Ordner, den jeder Computer erreicht: eine Netzwerkfreigabe, ein NFS-Mount oder ein Syncthing-Ordner. Jeder Computer legt seinen Bericht dort ab, aus diesem Tab oder mit plugged report --json --to <folder> in einer geplanten Aufgabe, und dieser Tab listet alle auf, die schlimmsten zuerst. Es gibt keinen Server und kein Konto; nichts verlässt einen Computer, wenn Sie es dort nicht einschalten.
choose-folder = Ordner wählen
reading = Wird gelesen…
refresh = Aktualisieren
change-folder = Ordner ändern
fleet-share = Bericht dieses Computers hier ablegen (aktualisiert, sobald etwas ein- oder ausgesteckt wird)
fleet-empty = Noch keine Berichte in diesem Ordner. Aktivieren Sie das Kästchen oben hier und auf jedem Computer, oder führen Sie dort plugged report --json --to <folder> aus.
ok = OK
fleet-no-issues = Keine Probleme.
minutes-ago = vor { $count } Min.
hours-ago = vor { $count } Std.
days-ago =
    { $count ->
        [one] vor 1 Tag
       *[other] vor { $count } Tagen
    }
count-problems =
    { $count ->
        [one] 1 Problem
       *[other] { $count } Probleme
    }
count-warnings =
    { $count ->
        [one] 1 Warnung
       *[other] { $count } Warnungen
    }
count-devices =
    { $count ->
        [one] 1 Gerät
       *[other] { $count } Geräte
    }
reported-by = Gemeldet von Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Bluetooth-Einstellungen
no-pairings = Keine. Jedes gekoppelte Gerät ist verbunden, oder nichts ist gekoppelt.
pairings-tip = Windows behält eine Kopplung, bis Sie sie entfernen. Öffnen Sie unter Einstellungen › Bluetooth und Geräte › Geräte das Menü ⋯ des Geräts › Gerät entfernen. Um es wieder zu nutzen, koppeln Sie es erneut.
pairings-caution = Tastaturen und Mäuse. Ein Gerät, das nur schläft, ist vielleicht das, das Sie benutzen, und zum erneuten Koppeln brauchen Sie eine andere Möglichkeit zu tippen oder zu klicken.
never-connected = nie verbunden
leftovers-help = Was Windows sich merkt, aber derzeit nicht nutzt. Plugged entfernt nie etwas: Kopieren Sie einen Befehl und führen Sie ihn in Terminal (Administrator) aus, oder wählen Sie im Geräte-Manager Ansicht › Ausgeblendete Geräte anzeigen und dann per Rechtsklick › Gerät deinstallieren. Bluetooth-Kopplungen werden in den Einstellungen entfernt.
device-manager = Geräte-Manager
reading-short = Lesen läuft
reading-busy = Wird gelesen…
ghosts-safe = USB-Sticks, Telefone, Mäuse, Headsets und Ähnliches. Kommt eines wieder, richtet Windows es neu ein.
ghosts-careful = Beim Entfernen kann eine Einstellung verloren gehen: die feste IP eines Netzwerkadapters, der Laufwerksbuchstabe, eine COM-Port-Nummer, die Einrichtung eines Druckers.
ghosts-leave = Teil des Computers oder von Windows. Nicht anfassen.
copy-all-commands = Befehle für alle diese kopieren
copy-command = Befehl kopieren
packages-safe = Kein Gerät verwendet diese. Stecken Sie später ein Gerät ein, das eines braucht, bringt Windows Update oder das Installationsprogramm des Herstellers es zurück.
packages-careful = Nur nicht verbundene Geräte verwenden diese. Entfernen Sie zuerst diese Geräte, oder behalten Sie das Paket, falls sie wiederkommen.
packages-leave = In Verwendung oder auf Wegen eingebunden, die Plugged nicht sieht (Erweiterungen, Audioeffekte, Systemteile). Verwendete lehnt pnputil ohnehin ab.
unknown-maker = Unbekannter Hersteller
offline-pairings = Gekoppelte, nicht verbundene Bluetooth-Geräte ({ $count })
last-connected = zuletzt verbunden { $date }
offline-devices = Nicht verbundene Geräte ({ $count })
last-seen = zuletzt gesehen { $date }
driver-packages = Treiberpakete ({ $count })
care-safe = Kann entfernt werden
care-caution = Mit Vorsicht entfernen
care-leave = Nicht anfassen
package-unused = Kein Gerät nutzt es
package-offline =
    { $count ->
        [one] Nur 1 nicht verbundenes Gerät
       *[other] Nur { $count } nicht verbundene Geräte
    }
package-used =
    { $count ->
        [one] Von 1 verbundenen Gerät verwendet
       *[other] Von { $count } verbundenen Geräten verwendet
    }

## Devices

running-at = Läuft mit
capable-of = Möglich
status = Status
no-driver = Kein Treiber
device = Gerät
problem-code = Code { $code }

## Filters

display = Bildschirm
memory = Speicher
problems = Probleme
free-ports = Freie Ports
filter-usb = Geräte an USB
filter-usbc = Geräte an einem USB-C-Anschluss
filter-pcie = PCIe-Geräte und -Steckplätze: Grafikkarten, NVMe-Laufwerke, Netzwerkkarten
filter-nvme = NVMe-Laufwerke
filter-sata = SATA-Laufwerke
filter-bluetooth = Bluetooth-Geräte und -Funkmodule
filter-display = Monitore und Grafik
filter-memory = RAM-Module
filter-system = Die CPU und das BIOS bzw. die Systemfirmware
filter-slow = Nur Verbindungen, die langsamer laufen, als das Gerät kann
filter-problems = Nur Geräte mit fehlendem Treiber, Problemcode oder Aussetzer
filter-free = USB-Anschlüsse, PCIe- und M.2-Steckplätze und SATA-Ports, an denen nichts steckt
find-help = Wörter eingeben oder nach Feld eingrenzen: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Ein - davor schließt aus: -bus:bluetooth
find-placeholder = Gerät, Port oder Problem suchen
clear-esc = Leeren  Esc
show-panel = Detailbereich anzeigen  Ctrl+D
hide-panel = Detailbereich ausblenden  Ctrl+D
details = Details
back-to-devices = Zurück zu den Geräten  Esc
more-views = Weitere Ansichten
filter-tip = Nur bestimmte Verbindungen oder Zustände anzeigen
filter = Filter
connection-filter = Verbindung: eine dieser anzeigen
state-filter = Zustand: nur Geräte, die so sind
instead-of-devices = Anstelle der Geräte
clear-filters = Filter löschen
range-count = { $shown } von { $total }
show-view = { $view } hier anzeigen
remove-filter = Filter { $filter } entfernen

## Main window

disconnected-tip = nicht verbunden
click-details = für Details klicken
kpi-slow = Geräte, die langsamer laufen, als sie können · klicken, um das erste zu sehen
kpi-dropout = Laufwerke, die sich heute von selbst getrennt haben · klicken, um eines zu sehen
kpi-driver = Fehlende Treiber und Geräte, bei denen das System ein Problem meldet · klicken, um das erste zu sehen
kpi-no-drivers = Fehlende Treiber und Geräte, bei denen das System ein Problem meldet · keine
reading-devices = Geräte werden gelesen…
nothing-here = Auf diesem System gibt es noch nichts anzuzeigen
more = Mehr
more-connections = Weitere Verbindungen
cards-tip = Karten  Ctrl+1
table-tip = Tabelle  Ctrl+2
board-tip = Mainboard: Lanes, Steckplätze und wo was eingesteckt ist  Ctrl+3
tree-tip = Baum: Controller, Port, Gerät  Ctrl+4
scan-tip = Nach geänderter Hardware suchen  F5
scanning = Suche läuft
scan = Suchen
restart-update = Neu starten und updaten
update = Update
settings-tip = Einstellungen  Ctrl+,
theme-system-tip = Dunkel oder hell (folgt derzeit dem System)  Ctrl+Shift+L
theme-tip = Dunkel oder hell  Ctrl+Shift+L
no-speeds = keine Verbindungstempos gemeldet
none = keine
today-short = heute
all-fine = alles gut
nothing-connected = Nichts eingesteckt
nothing-matches = Nichts passt zu diesen Filtern.
off-short = aus
bus = Bus
port = Port
off = Aus
everything-ok = Keine Probleme. Alles läuft so schnell, wie es kann.
no-matching-issues = Keine Probleme passen zum Suchfeld oder zu den Filtern.
copy-message = Meldung kopieren
copy-advice = Meldung und Rat kopieren
new-issues = { $count } neue Probleme
safe-to-unplug = { $name } kann jetzt abgezogen werden.
running-of = läuft mit { $running } von { $capable }
running = läuft mit { $speed }
reachable-ports = { $port } · freie, für Personen zugängliche Ports
click-issue = { $title } · zum Anzeigen klicken
full-speed = Volles Tempo
slow-links = Zu langsam
dropouts = Aussetzer
drivers = Treiber
kpi-devices = Jetzt verbundene Geräte und die Ports, an denen sie stecken
kpi-full = Verbindungen mit dem besten Tempo, das das Gerät schafft
kpi-no-slow = Geräte, die langsamer laufen, als sie können · derzeit keine
kpi-no-dropouts = Laufwerke, die sich heute von selbst getrennt haben · keine
update-ready-tip = Plugged { $version } ist bereit: jetzt neu starten, oder es wird beim Beenden installiert
update-out-tip = Plugged { $version } ist da: Neuigkeiten ansehen
count-ports =
    { $count ->
        [one] 1 Port
       *[other] { $count } Ports
    }
nothing-found = Keine Treffer für „{ $query }“.

## Device details

select-device = Wählen Sie ein Gerät, um zu sehen, wie es verbunden ist.
rename-help = Enter speichert, Esc bricht ab. Leer stellt den Modellnamen wieder her.
rename-tip = Umbenennen (nur in Plugged, auf diesem Computer)
paired-not-connected = Gekoppelt, aber derzeit nicht verbunden.
lanes-from = Lanes von
slot = Steckplatz
health = Zustand
type = Typ
temperature = Temperatur
used-for = Verwendung
link = Verbindung
interface = Schnittstelle
signal = Signal
errors = Fehler
standard = Standard
polling = Abfragerate
removable = Wechselbar
yes = Ja
vendor = Anbieter
maker = Hersteller
driver = Treiber
version-label = Version
date = Datum
provider = Anbieter
none-installed = Keiner installiert
battery = Akku
last-known = zuletzt bekannt
search-online-tip = Online suchen  Ctrl+Shift+G
choose-engine = Suchmaschine wählen
eject-tip = Bittet das System, fertig zu schreiben und das Laufwerk freizugeben, wie „Hardware sicher entfernen“
ejecting = Wird ausgeworfen…
safe-eject = Sicher auswerfen
copy-id = ID kopieren
system-information = Systeminformationen
windows-system-tip = Öffnet „Systeminformationen“, den Windows-eigenen Bericht zu Mainboard, Prozessor und BIOS
properties = Eigenschaften
device-properties-tip = Öffnet die Eigenschaften dieses Geräts aus dem Geräte-Manager: Treiber, Ereignisse und Einstellungen
mac-system-tip = Öffnet „Systeminformationen“, den Hardwarebericht von macOS
copy-all = Alles kopieren
wear = Abnutzung
wear-percent = { $wear } % der Nennlebensdauer
link-errors = { $received } eingehend, { $sent } ausgehend
power = Strom
power-request = fordert { $current } mA an
kind = Art
search-online = Online suchen · { $engine }
searches-for = Sucht nach „{ $query }“.
copy-version-tip = Version kopieren  Ctrl+Shift+C
copy-name-tip = Name kopieren  Ctrl+Shift+C
copy-hardware-id-tip = Hardware-ID kopieren  Ctrl+Shift+C
copy-part-tip = Teilenummer kopieren  Ctrl+Shift+C
copy-device-id-tip = Geräte-ID kopieren  Ctrl+Shift+C
copy-id-tip = ID kopieren  Ctrl+Shift+C
raw-properties = Rohdaten ({ $count })

## Export and status bar

export-md-note = zum Lesen oder Einfügen
export-json-note = alle Details
export-csv-note = für eine Tabellenkalkulation
export-tip = Bericht aller Geräte und Probleme speichern
export-ids = Seriennummern einschließen
export-ids-tip = Nur JSON: ergänzt die Geräte-IDs und Rohdaten des Systems, die Seriennummern enthalten können
export = Exportieren
scanning-busy = Suche läuft…
live-tip = Live: Das System meldet Plugged, wenn etwas ein- oder ausgesteckt wird
manual-tip = Manuell: Dieses System lässt Plugged nicht auf Änderungen achten; drücken Sie nach dem Einstecken „Suchen“ (F5)
live = Live
manual = Manuell
saved = Gespeichert: { $path }
save-error = { $path } konnte nicht gespeichert werden: { $error }
scanned = Gesucht { $time } · { $count ->
        [one] 1 Änderung
       *[other] { $count } Änderungen
    }
last-scan = Letzte Suche { $time }
not-reported-count =
    { $count ->
        [one] 1 Angabe nicht gemeldet
       *[other] { $count } Angaben nicht gemeldet
    }
report-title = Plugged-Bericht

## Connections

all = Alle
issues = Probleme
log = Protokoll
leftovers = Reste
not-connected = Nicht verbunden
built-in-audio = Integriertes Audio
built-in = { $bus } · fest eingebaut
count-connected = { $count } verbunden
count-displays =
    { $count ->
        [one] 1 Bildschirm
       *[other] { $count } Bildschirme
    }
free-usb =
    { $count ->
        [one] 1 freier { $port }-Port
       *[other] { $count } freie { $port }-Ports
    }
free-slot = Die Firmware führt { $slot } als leer
free-slot-source = Die Firmware führt { $slot } als leer · { $source }
free-sata = Der { $chip } hat { $ports } SATA-Ports, und { $used ->
        [one] 1 Laufwerk belegt
       *[other] { $used } Laufwerke belegen
    } sie. Ein Mainboard kann weniger Ports herausführen, als der Chip hat.

## Snapshot field names and device classes

storage = Datenträger
audio = Audio
network = Netzwerk
other = Sonstige
input = Eingabe
video-capture = Videoaufnahme
unknown = Unbekannt
hardware-id = Hardware-ID
model = Modell
part-number = Teilenummer
size = Größe
bank = Bank
socket = Sockel
cores = Kerne
performance-cores = Performance-Kerne
efficiency-cores = Effizienzkerne
threads = Threads
base-clock = Basistakt
max-clock = Maximaltakt
clock-speed = Taktfrequenz
cache-l1 = L1-Cache
cache-l2 = L2-Cache
cache-l3 = L3-Cache
firmware = Firmware
release-date = Erscheinungsdatum
revision = Revision
chipset = Chipsatz
chipset-link = Chipsatzanbindung
expansion-slots = Erweiterungssteckplätze
mode = Modus
modules = Module
internal-link = Interne Verbindung
slot-link = Anbindung an den Steckplatz
slot-link-unknown = Von Windows für diese Karte nicht gemeldet
built-in-label = Fest eingebaut
left-battery = Akku links
right-battery = Akku rechts
case-battery = Akku Ladecase
computer = Computer
phone = Telefon
access-point = Netzwerk-Zugangspunkt
headset = Headset
speaker = Lautsprecher
headphones = Kopfhörer
car-audio = Autoradio
portable-audio = Mobiles Audiogerät
video-device = Videogerät
audio-device = Audiogerät
keyboard = Tastatur
mouse = Maus
keyboard-mouse = Tastatur und Maus
game-controller = Gamecontroller
tablet = Grafiktablett
remote-control = Fernbedienung
input-device = Eingabegerät
printer-camera = Drucker oder Kamera
wearable = Wearable
toy = Spielzeug
health-device = Gesundheitsgerät
instance-id = Instanz-ID
class = Klasse
enumerator = Enumerator
service = Dienst
location = Ort
pcie-link = PCIe-Verbindung
interfaces = Schnittstellen
bluetooth-classic = Bluetooth Classic

## Board

this-computer = Dieser Computer
lane-map = Lane-Plan
lane-map-tip = Welche Geräte Lanes von der CPU erhalten und welche sich die Anbindung des Chipsatzes teilen
placement = Position
placement-tip = Rückseite, Vorderseite oder auf dem Mainboard
drawing = Zeichnung
drawing-tip = Zeichnung eines typischen Mainboards mit Ihren Steckplätzen und Geräten
no-lane-info = Dieses System meldet nicht, woher PCIe-Lanes kommen. „Position“ funktioniert trotzdem.
cpu-lanes = CPU-Lanes
no-chipset-link = Die Anbindung des Chipsatzes an die CPU wird auf diesem System nicht gemeldet.
processor = Prozessor
via-chipset = über den Chipsatz
memory-direct = Der Arbeitsspeicher spricht direkt mit der CPU, nicht über PCIe-Lanes
lanes = Lanes
back-empty = Nichts an der Rückseite.
back-guess = Aus dem Gerätetyp geschätzt. Zum Korrigieren ein Gerät wählen.
front-empty = Noch nichts als vorn markiert. Wählen Sie ein Gerät und dann „Vorn“.
placement-saved = Von Ihnen festgelegt. Auf diesem Computer gespeichert.
placement-board = Steckplätze, M.2, Arbeitsspeicher und interne Header.
where-connected = Wo ist es eingesteckt?
placement-windows = Eine Schätzung: Windows meldet die meisten Ports als hinten, auch interne.
placement-guess = Eine Schätzung aus den Systemangaben. Wählen Sie die richtige, falls sie falsch ist.
no-board = Die Firmware beschreibt dieses Mainboard nicht, daher gibt es nichts zu zeichnen.
back-panel = Rückseite
memory-unknown = Arbeitsspeicher: nicht gemeldet
used-chipset = Belegt, an Chipsatz-Lanes
in-use = Belegt
free = Frei
no-sata-drives = SATA: keine Laufwerke
unknown-link = Verbindung nicht gemeldet
front-tip = Als Vorderseite markierte Geräte. Gerät wählen und „Vorn“ anklicken, um es hierher zu verschieben.
lanes-cpu = Lanes von der CPU
lanes-chipset = Lanes vom Chipsatz
below-best = Läuft unter seinem Bestwert
drawing-note = Steckplätze, Ports und Lanes stammen aus der Firmware und dem PCI-Baum; die Positionen folgen einem typischen ATX-Layout, nicht genau Ihrem Mainboard.
front-panel = Vorderseite
on-board = Auf dem Mainboard
back = Hinten
front = Vorn
lanes-of = x{ $used } von { $total }
details-sentence = Für Details klicken.
chipset-name = Chipsatz { $name }
chipset-lanes = x{ $width } zum Chipsatz
lanes-used = { $count } belegt
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }sowie { $other } an USB und SATA des Chipsatzes
    } · eine { $link }-Verbindung zur CPU, insgesamt etwa { $speed } GB/s.
chipset-limit = Die Geräte hinter dem Chipsatz könnten zusammen x{ $requested } nutzen, seine Anbindung an die CPU ist aber x{ $width }. Sind mehrere gleichzeitig aktiv, bremsen sie sich gegenseitig.
lane-demand = x{ $requested } angefragt bei x{ $width }-Verbindung
lane-capacity = x{ $requested } von x{ $width }
cpu-lanes-used =
    { $count ->
        [one] 1 Lane belegt
       *[other] { $count } Lanes belegt
    }
cpu-link = x{ $width } zur CPU
usb-cpu = { count-devices } an den USB-Controllern der CPU
usb-chipset = { count-devices } an den USB-Controllern des Chipsatzes
count-drives =
    { $count ->
        [one] 1 Laufwerk
       *[other] { $count } Laufwerke
    }
chipset-shared-lanes = x{ $width } zum Chipsatz, geteilt von { count-devices }, die x{ $requested } anfragen
chipset-overview = Chipsatz x{ $width }, geteilt von { $count }
wireless-count =
    { $count ->
        [one] 1 Bluetooth-Gerät ist kabellos verbunden.
       *[other] { $count } Bluetooth-Geräte sind kabellos verbunden.
    }
plugged-back = An der Rückseite eingesteckt
plugged-front = An der Vorderseite eingesteckt
plugged-board = Auf dem Mainboard eingesteckt
more-devices = { $count } weitere
count-free-ports =
    { $count ->
        [one] 1 Port frei
       *[other] { $count } Ports frei
    }
cpu-targets = { $cpu } · Lanes zu { count-devices } und zum Chipsatz
memory-usage = { $used } von { $total } Speichersteckplätzen belegt: { $modules }
slot-tip = { $name } · { $kind }-x{ $width }-Steckplatz · { $description }
chipset-devices = Chipsatz { $name } · { $link } zur CPU · { $count ->
        [one] 1 PCIe-Gerät
       *[other] { $count } PCIe-Geräte
    } dahinter
front-count = Vorderseite: { $count }

## Issues

dropout = Aussetzer
speed = Tempo
missing-driver-help = Kein Treiber installiert. Suchen Sie nach der Hardware-ID, um einen zu finden.
slow-memory-help = Der Arbeitsspeicher läuft unter seinem Nenntakt. Manche Mainboards senken ihn, wenn mehr Module eingebaut sind; prüfen Sie andernfalls die Speichereinstellungen im BIOS (XMP oder EXPO).
slow-chipset-help = Der Steckplatz gibt dem Gerät weniger Lanes, als es nutzen kann, und liegt hinter dem Chipsatz, sodass es sich auch dessen einzige Anbindung an die CPU mit allen anderen Geräten dort teilt. Ein direkt mit der CPU verbundener Steckplatz gäbe ihm alle Lanes: Welche das sind, steht im Mainboard-Handbuch.
slow-pcie-help = Der Steckplatz gibt dem Gerät weniger Lanes, als es nutzen kann. Viele Mainboards führen manche M.2- und PCIe-Steckplätze nur mit x1 oder x2 aus oder teilen Lanes zwischen Steckplätzen: Suchen Sie im Mainboard-Handbuch nach einem Steckplatz mit vollem Tempo.
slow-generation-help = Es hat alle Lanes, aber mit einer älteren PCIe-Generation ({ $running } statt { $capable }). Entweder ist der Steckplatz ein älterer Typ, was bei Steckplätzen hinter dem Chipsatz üblich ist, oder die Verbindung wurde langsamer aufgebaut, als sie sollte. Suchen Sie im Mainboard-Handbuch nach einem schnelleren Steckplatz; falls dieser schneller sein sollte, setzen Sie das Gerät neu ein und prüfen Sie die PCIe-Geschwindigkeit des Steckplatzes im BIOS.
slow-port-help = Der Port oder Steckplatz begrenzt das Tempo. Probieren Sie einen schnelleren.
slow-hub-help = Zwischen Port und Gerät sitzt ein langsamerer Hub. Stecken Sie es direkt am Computer ein.
slow-cable-help = Der Port kann mehr, also begrenzt wahrscheinlich das Kabel oder ein Adapter.
slow-other-help = Etwas zwischen Computer und Gerät hält die Verbindung langsamer, als das Gerät könnte.
issue-hardware-id = Hardware-ID: { $id }
issue-device = Gerät: { $model }
ratio-gbps = { $running } von { $capable } Gbps
ratio-pcie = { $running } statt { $capable }
ratio = { $running } von { $capable }
dropout-times =
    { $count ->
        [one] einmal
       *[other] { $count }-mal
    }
issue-dropout = { $device } ist heute { dropout-times } ausgefallen
dropout-help = Heute { dropout-times } ausgefallen, zuletzt nach { $gap } s zurück. Oft ein loses Kabel, ein ausgeleierter Anschluss oder ein Port, der nicht genug Strom liefert.
issue-driver = { $device } hat keinen Treiber
issue-problem = { $device } meldet ein Problem (Code { $code })
problem-part-help = Windows meldet Problemcode { $code } bei { $part }, einem Teil dieses Geräts; der Rest funktioniert eventuell normal. Details finden Sie im Geräte-Manager.
problem-help = Windows meldet Problemcode { $code }. Details finden Sie im Geräte-Manager.
issue-speed = { $device } läuft mit { $ratio }
slow-refresh-help = Der Bildschirm kann bei dieser Auflösung { $maximum }-mal pro Sekunde aktualisieren, ist aber auf { $running } eingestellt. Wählen Sie { $capable } in den Anzeigeeinstellungen (Windows: Einstellungen › System › Bildschirm › Erweiterte Anzeige; macOS: Systemeinstellungen › Displays). Laptops senken die Rate im Akkubetrieb eventuell, um Strom zu sparen. Wird die höhere Rate nicht angeboten, begrenzt das Kabel oder der Anschluss.

## Drive health

healthy = In Ordnung
warning = Warnung
failing = Defekt
not-reported = Nicht gemeldet
failing-help = Das Laufwerk meldet selbst, dass es ausfällt. Kopieren Sie jetzt alles, was Sie davon brauchen, und ersetzen Sie es dann.
health-help = Das Laufwerk meldet ein Problem mit sich selbst (Abnutzung, Reserveblöcke oder Fehler). Sorgen Sie für eine Sicherung und planen Sie den Ersatz.
worn-help = SSDs sind für eine bestimmte Schreibmenge ausgelegt. Über 100 % arbeiten viele weiter, sorgen Sie aber für eine Sicherung.
hot-help = Heiße Laufwerke drosseln sich selbst. Ein Kühlkörper auf einem M.2-Laufwerk oder mehr Luftstrom darüber hilft.
issue-failing = { $device } meldet, dass es ausfällt
issue-health = { $device } meldet eine Zustandswarnung
issue-wear = { $device } hat { $percent } % seiner Nennlebensdauer verbraucht
issue-hot = { $device } läuft heiß ({ $temperature } °C)

## Network links

no-link = Kein Kabel oder keine Verbindung
full-duplex = Vollduplex
half-duplex = Halbduplex
ethernet-min = Kabeladapter schaffen mindestens 1 Gbps
gigabit-help = Wenn Ihr Router oder Switch nur 1 Gbps schafft, ist das normal: Die Verbindung läuft mit dem Tempo des langsameren Endes. Ist die Gegenstelle auch schneller, prüfen Sie das Kabel (Cat 5e oder besser für 2.5 Gbps, Cat 6 für 5 und 10 Gbps) und die Geschwindigkeitseinstellung des Ports.
network-speed-help = Die Verbindung wurde langsamer aufgebaut, als der Adapter kann. Übliche Ursachen: ein beschädigtes Kabel oder ein defekter Stecker, ein altes Kabel mit nur zwei von vier beschalteten Adernpaaren (Cat 5 oder Flachkabel), ein langsamerer oder fest eingestellter Port an Switch oder Router oder eine lange Strecke mit schlechter Verbindungsstelle. Probieren Sie ein anderes Kabel und einen anderen Port; ändert sich das Tempo, lag es daran.
half-duplex-help = Halbduplex heißt, dass die Verbindung nicht gleichzeitig senden und empfangen kann, und Kollisionen bremsen sie. Das passiert, wenn ein Ende fest eingestellt ist und das andere aushandelt. Stellen Sie Adapter und Switch-Port auf automatisch, oder ersetzen Sie das Kabel.
wifi-errors-help = Wi-Fi-Frames schlagen fehl: Störungen, Entfernung oder ein überfüllter Kanal. Näher an den Zugangspunkt zu gehen oder ihn auf einen weniger belegten Kanal zu legen, hilft meist.
wired-errors-help = Pakete kommen beschädigt an (falsche Prüfsummen, zu kurze Frames). Bei einer Kabelverbindung liegt das fast immer am Kabel, an einem Stecker oder am Port der Gegenstelle: Probieren Sie zuerst ein anderes Kabel, dann einen anderen Switch-Port.
weak-wifi-help = Ein schwaches Signal bedeutet weniger Tempo und Aussetzer. Gehen Sie näher an den Zugangspunkt oder einen Mesh-Knoten oder weg von Metall und dicken Wänden; für einen ortsfesten Computer ist eine Kabelverbindung stabiler.
channel = Kanal { $channel }
adapter-capable = möglich sind { $speed }
issue-network = { $device } verbindet mit { $speed } ({ $capability })
issue-half-duplex = { $device } läuft im Halbduplex
issue-link-errors = { $device } hat { $errors } Fehler auf der Verbindung
issue-weak-wifi = { $device } hat ein schwaches Wi-Fi-Signal

## Speed notes

integrated-graphics = In die CPU eingebaut. Ihre PCIe-Verbindung ist die interne der CPU: Sie belegt keinen Steckplatz und keine der Lanes, die Grafikkarte und Laufwerke nutzen.
graphics-cards = Grafikkarten
network-adapters = Wi-Fi- und Netzwerkadapter
some-devices = Manche Geräte
wifi-lanes-note = Nutzt { $running } der { $capable } unterstützten PCIe-Lanes. M.2-Wi-Fi-Sockel haben meist eine Lane, und ab PCIe 3.0 überträgt eine Lane etwa 7.9 Gbps, mehr als Wi-Fi in der Praxis liefert. Nichts zu beheben.
network-lanes-note = Läuft mit { $running }, unter den unterstützten { $capable }. Das sind immer noch etwa { $carries } Gbps, genug für einen Netzwerkport mit { $needs }. Nichts zu beheben, außer die Karte hat mehrere gleichzeitig ausgelastete Ports.
laptop-link-note = Läuft mit { $running }; das Gerät selbst unterstützt bis zu { $capable }. In einem Laptop legt der Hersteller fest, wie diese Verbindung verdrahtet ist, es gibt also keinen anderen Steckplatz dafür. Nichts zu beheben.
older-slot-note = Läuft mit { $running }; unterstützt bis zu { $capable }. Das ist normal, wenn der Steckplatz PCIe { $slot }.0 ist. Hat das Mainboard auch einen PCIe-{ $best }.0-Steckplatz, steht im Handbuch, welcher es ist.
idle-note = Läuft jetzt mit PCIe { $running }.0 und kann bis { $capable }.0. { $devices } senken ihr Verbindungstempo, wenn wenig zu tun ist, um Strom zu sparen, und erhöhen es unter Last wieder. Nichts zu beheben.
idle-lanes-note = Läuft jetzt mit { $running } und kann bis { $capable }. Grafikkarten können ihr Verbindungstempo senken und weniger Lanes nutzen, wenn wenig zu tun ist, und erhöhen beides unter Last wieder. Zum Prüfen F5 drücken, während ein Spiel oder eine 3D-App läuft: Bleibt es bei x{ $lanes }, gibt der Steckplatz der Karte weniger Lanes, als sie nutzen kann.
memory-rated-note = Läuft mit { $running } MT/s, dem Basistakt von { $generation }, die Teilenummer ({ $part }) weist ihn aber für { $rated } MT/s aus. Aktivieren Sie das Speicherprofil im BIOS (XMP, oder EXPO bei AMD-Boards), damit er mit dem Nenntakt läuft.
memory-base-note = Läuft mit { $running } MT/s, dem Basistakt von { $generation }. Viele Kits sind schneller spezifiziert: Das Etikett zeigt es, etwa als { $generation }-{ $example }. Falls Ihres dazugehört, aktivieren Sie das Speicherprofil im BIOS (XMP, oder EXPO bei AMD-Boards). Laptops und manche Mainboards bieten keines.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s pro Lane
memory-clock = { $clock } MHz Speichertakt
refresh-rate =
    { $count ->
        [one] 1 Bild pro Sekunde
       *[other] { $count } Bilder pro Sekunde
    }

## System

motherboard = Mainboard
count-cores =
    { $count ->
        [one] 1 Kern
       *[other] { $count } Kerne
    }
count-threads =
    { $count ->
        [one] 1 Thread
       *[other] { $count } Threads
    }
cpu-socket = CPU-Sockel · { $socket }
cpu-processor = Prozessor · { $socket }
count-slots =
    { $count ->
        [one] 1 Steckplatz
       *[other] { $count } Steckplätze
    }
memory-unreported = Speichermodule: von der Firmware nicht gemeldet.
unnamed-slot = Steckplatz
onboard-audio = Onboard-Audio · USB
onboard-audio-tip = Der Soundchip des Mainboards, an einem internen USB-Port
built-in-cpu = In die CPU eingebaut
internal-no-lanes = Interne Verbindung · belegt keine Lanes
memory-spec = { $kind } · { $used } von { $total } Steckplätzen · { $size } GB
memory-channels = { $count ->
        [one] 1 Kanal
       *[other] { $count } Kanäle
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB-Hub
internal-usb = Internes USB
usb2-hub = USB-2.0-Hub
serial-part = sein serieller Port
hid-part = seine HID-Schnittstelle
audio-part = sein Audio-Teil
usb-part = seine USB-Schnittstelle
sata-controller = SATA-Controller
display-outputs = Bildschirmausgänge
controller-number = Controller { $number }
port-name = { $bus } · Port { $number }
radio-on = Bluetooth-Funkmodul · an { $transport }
device-part = sein { $class }-Teil
via = { $speed } · über { $receiver }
gpu-outputs = Ausgänge: { $gpu }
hub = Hub
internal-display = Integrierter Bildschirm
internal = Integriert
radio = Bluetooth-Funkmodul
bus-number = Bus { $number }
unnamed-usb = USB-Gerät { $id }
unnamed-pci = PCI-Gerät { $id }
memory-gb = { $size } GB Arbeitsspeicher
graphics = Grafik
network-adapter = Netzwerkadapter
internal-drive = Integriertes Laufwerk
drive = Laufwerk
internal-ssd = Integrierte SSD
external-display = Externer Bildschirm
system-firmware = Systemfirmware
unified-memory = Gemeinsamer Speicher
usb-bus-number = USB-Bus { $number }
drive-on = { $bus }-Laufwerk
usb-storage = { $speed } · USB-Speicher
radio-chip = Bluetooth-Funkmodul · { $chip }

## Safe eject and probe errors

eject-disconnected = Das Gerät ist nicht mehr verbunden
eject-in-use = Windows konnte es nicht auswerfen: Etwas verwendet es noch. Schließen Sie alle Dateien oder Fenster darauf und versuchen Sie es erneut.
eject-in-use-by = Windows konnte es nicht auswerfen: Es wird verwendet ({ $app }). Schließen Sie alle Dateien oder Fenster darauf und versuchen Sie es erneut.
eject-windows = Windows konnte es nicht auswerfen (Fehler { $code })
eject-mac = macOS konnte es nicht auswerfen: { $error }
eject-linux = Auswerfen nicht möglich: { $error }
health-admin = Temperatur, Abnutzung und Betriebsstunden: Windows zeigt sie nur Administratoren
packages-read = Die Paketliste des Treiberspeichers konnte nicht gelesen werden
unsupported-system = Plugged liest Geräte unter Windows, macOS und Linux; dieses System wird nicht unterstützt.
not-ejectable-disk = Kein Datenträger, den Plugged auswerfen kann
diskutil-missing = diskutil ist nicht verfügbar
eject-unsupported = Sicheres Auswerfen ist auf diesem System nicht verfügbar
not-ejectable-drive = Kein Laufwerk, das Plugged auswerfen kann
udisks-missing = Sicheres Auswerfen braucht udisks (udisksctl), das nicht installiert ist
bluez-note = Gekoppelte Bluetooth-Geräte werden nicht aufgelistet: Der Bluetooth-Dienst (BlueZ) antwortet nicht.
memory-root = Zum Lesen sind Root-Rechte nötig (sudo plugged list)
usb-root = Die Höchsttempos von USB-Geräten werden aus ihrer USB-Version geschätzt: Um sie genau zu lesen, sind Root-Rechte nötig (sudo plugged).
health-root = Der Zustandsbericht des Laufwerks braucht Root-Rechte: sudo smartctl -a
mac-no-bluetooth = Bluetooth-Geräte: Die Systeminformationen lieferten keinen Bluetooth-Bericht.
mac-unreported = Von macOS nicht gemeldet

faster-port-help = { $here } betreibt es mit { $running }. { $free } ist frei und schafft { $speed }: dort anschließen. Ein Laufwerk vorher auswerfen.
issue-hub-power = { $device }: Die Geräte daran dürfen { $asks } mA anfordern, der Hub bekommt aber { $gets } mA
hub-power-help = Dieser Hub hat kein eigenes Netzteil, also teilt sich alles daran den Strom eines einzigen Ports. Geräte können aussetzen, wenn alle gleichzeitig Strom ziehen. Verwenden Sie einen Hub mit eigenem Netzteil oder schließen Sie ein Laufwerk oder Ladegerät direkt am Computer an.
rear-usb = USB hinten
front-usb = USB vorn
port-name-c = { $bus } · USB-C-Port { $number }
port-short = Port { $number }
port-short-c = USB-C-Port { $number }
startup = Start
settings-startup = Einstellungen: Start
start-at-login = Beim Anmelden starten
start-at-login-help = Öffnet sich im Infobereich ohne Fenster: Klicken Sie auf das Symbol, um das Fenster zu sehen. Schließen des Fensters beendet Plugged.
start-at-login-error = Das ließ sich nicht ändern: { $error }
startup-store = Diese Version kann sich nicht selbst zu den Anmelde-Apps hinzufügen. Schalten Sie sie in den Autostart-Einstellungen Ihres Systems ein.
live-stats = Live-Werte
settings-live-stats = Einstellungen: Live-Werte
stats-show = Live-Werte in der Taskleiste anzeigen
stats-help = Verschwindet hinter Vollbild-Apps und liest dann nichts. Solange es an ist, bleibt Plugged beim Schließen des Fensters im Infobereich.
stats-items-help = Einen Wert anklicken, um ihn zu ändern, oder ziehen, um ihn zu verschieben. Grafikwerte brauchen eine NVIDIA-Karte.
stats-upload = Upload
stats-download = Download
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU-Temperatur
stats-layout = Anordnung
stats-two-rows = Zwei Zeilen
stats-one-row = Eine Zeile
stats-colours = Farben
stats-plain = Schlicht
stats-text = Textgröße
stats-small = Klein
stats-medium = Mittel
stats-large = Groß
stats-every = Aktualisieren alle
stats-task-manager = Doppelklick öffnet den Task-Manager
sensor-update = Sensor aktualisieren…
sensor-silent = Pluggeds Sensor ist da, liefert aber keine Temperatur. Starten Sie Windows neu und prüfen Sie, ob ein Anti-Cheat seinen Treiber PawnIO blockiert.
sensor-store = Noch keine CPU-Temperatur: Unter Windows braucht das Auslesen einen Treiber, den die Microsoft-Store-Version nicht hinzufügt. Sie zeigt die Temperatur, wenn Argus, HWiNFO oder Core Temp läuft.
sensor-add = Pluggeds Sensor hinzufügen…
sensor-remove = Sensor entfernen
sensor-confirm = Das fügt einen kleinen Windows-Dienst hinzu, der nur die CPU-Temperatur liest, und den PawnIO-Treiber, von Microsoft signiert und vom Autor geladen, falls er noch fehlt. Windows fragt einmal nach Administratorrechten. Manche Anti-Cheats, etwa von FACEIT, können diesen Treiber blockieren.
sensor-yes = Hinzufügen
sensor-no = Nicht jetzt
sensor-working = Wird ausgeführt… Windows fragt eventuell nach.
sensor-unsupported = Der Sensor kann diesen Prozessor nicht lesen, daher wurde nichts hinzugefügt.
sensor-download = Der Treiber ließ sich nicht laden. Prüfen Sie die Verbindung und versuchen Sie es erneut.
sensor-restart = Der Treiber ist installiert. Starten Sie Windows neu und fügen Sie den Sensor dann erneut hinzu.
sensor-failed = Das hat nicht geklappt. Versuchen Sie es erneut oder starten Sie Windows vorher neu.
stats-network = Netzwerktempo
stats-cpu-temp = CPU-Temperatur
stats-vram = Grafikspeicher
stats-disk = Laufwerksaktivität
stats-bluetooth = Bluetooth-Geräte
stats-drive-temp = Laufwerkstemperatur
stats-free = Freier Speicherplatz
stats-arrived = Gerade verbunden
stats-ping = Ping
preset-classic = Klassisch
preset-quiet = Ruhig
preset-meters = Balken unten
preset-network = Netzwerk
preset-classic-plus = Klassisch Plus
preset-classic-mono = Klassisch einfarbig
preset-colour-values = Farbige Werte
preset-classic-mini = Klassisch Mini
preset-columns = Säulen
preset-colour-columns = Farbige Säulen
preset-just-bars = Nur Balken
preset-history-bars = Verlaufsbalken
preset-cpu-gpu = CPU + GPU
preset-up-down = Upload + Download
preset-two-columns = Zwei Säulen
preset-gpu-care = GPU im Blick
preset-temperatures = Temperaturen
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Klassisch + Bluetooth
preset-batteries = Akkus
stats-all-presets = Alle Vorlagen zeigen
stats-customise = Anpassen…
stats-running = Ausführung
stats-only = Nur die Live-Werte
stats-only-help = Nach dem Anmelden oder Schließen des Fensters bleibt nur der Teil in der Taskleiste: kein Infobereich-Symbol, keine Gerätemeldungen, kein Verlauf, bis Sie Plugged öffnen. Braucht weniger Speicher.
stats-remove = Entfernen
stats-sooner = Nach vorn
stats-later = Nach hinten
stats-order = Reihenfolge
stats-label = Beschriftung
stats-colour = Farbe
stats-own-colour = Standardfarbe
stats-show-as = Anzeigen als
show-text = Text
show-meter = Anzeige
show-column = Säule
show-bar = Balken
show-line = Graph
show-history = Verlauf
stats-look = Aussehen
stats-values = Werte
stats-tint-labels = Beschriftung
stats-tint-values = Werte
stats-font = Schrift
stats-font-fixed = Feste Breite
stats-spacing = Abstand
stats-tight = Eng
stats-normal = Normal
stats-wide = Weit
stats-align = Werte ausrichten
stats-left = Links
stats-right = Rechts
stats-units = Einheiten und %-Zeichen zeigen
stats-names = Namen der Bluetooth-Geräte zeigen
stats-place = Platz und Klicks
stats-side = Seite der Taskleiste
stats-side-help = Links braucht Windows 11 mit zentrierten Symbolen. Schalten Sie dort die Widgets aus, um Platz zu schaffen.
stats-hover = Details zeigen, wenn ich darauf zeige
stats-hide = Live-Werte ausblenden
stats-preset = Vorlage
stats-settings = Einstellungen der Live-Werte
stats-task-manager-name = Task-Manager
stats-source = Die Temperaturen kommen von { $app }.
stats-no-source = Noch keine CPU-Temperatur: Unter Windows braucht das Auslesen einen Treiber. Fügen Sie Pluggeds eigenen Sensor hinzu oder starten Sie Argus, HWiNFO oder Core Temp.
ping-router = Router
ping-lost = Verloren
ping-server = Server
ping-every = Ping alle
ping-help = Sendet je eine kleine Anfrage, nur solange die Live-Werte zu sehen sind. Der Server sieht Ihre IP-Adresse, wie jede Website.
ping-internet = Internet
ping-games = Spiele
ping-cloud = Cloud-Regionen
ping-own = Eigener
ping-custom = Eigene Adresse
ping-valorant-region = Valorant, nach Region (Schätzung)
ping-valorant-entry = Valorant, nächster Zugangspunkt
ping-valorant-region-help = Die Zeit zu einem Amazon-Rechenzentrum in dieser Stadt, nicht zu einem Spielserver. Ihr Ping im Match kann abweichen.
ping-valorant-entry-help = Die Zeit bis dorthin, wo Valorants Daten in Ihrer Nähe in Amazons Netz gelangen: kürzer als Ihr Ping im Match.
ping-cloud-help = Die Zeit zu Amazons Rechenzentrum in dieser Stadt: ein grober Anhalt für Spiele und Apps, die dort laufen.
ping-valve-help = Valves eigenes Relay für dieses Spiel. Die Adresse stammt aus Valves öffentlicher Liste, die Plugged bei jedem Start des Pings liest.
ping-loading = Nächste werden gemessen…
ping-no-list = Valves Liste ist nicht erreichbar
ping-address = Adresse
ping-address-help = Ein Name wie play.example.com oder eine IP-Adresse. Keine Links oder Portnummern. Mit Enter bestätigen.
ping-confirm = { $host } anpingen? Der Server sieht dann Ihre IP-Adresse. Nehmen Sie nur einen eigenen oder einen, dem Sie vertrauen.
ping-confirm-yes = Diesen Server nehmen
ping-confirm-no = Nicht verwenden
ping-refused-name = Das ist kein vollständiger Servername und keine IP-Adresse.
ping-refused-plain = Nur der Name oder die Nummer: kein Link, Port, Pfad oder Leerzeichen.
ping-refused-reserved = Diese Adresse lässt sich nicht anpingen: Sie gehört diesem Computer oder ist reserviert.
startup-blocked = In Windows ausgeschaltet. Schalten Sie es unter Einstellungen › Apps › Autostart ein.
on = Ein
density = Dichte
density-dense = Dicht
density-compact = Kompakt
density-standard = Standard
density-help = Wie hoch Zeilen und Karten sind.
group-ports = Anschlüsse nach Ort gruppieren
group-ports-help = Karten für USB-Anschlüsse stehen unter Überschriften wie „USB hinten“. Ausgeschaltet: eine Liste mit vollen Namen, wie vor 1.0.
group-ports-tip = Anschlüsse nach Ort gruppieren
ungroup-ports-tip = Anschlüsse als eine Liste zeigen
animations = Animationen
animations-help = System folgt der Einstellung Ihres Computers für reduzierte Bewegung.
quiet-hours = Ruhezeiten
quiet-times = Von und bis
quiet-help = Keine Benachrichtigungen in dieser Zeit, nach der Uhr dieses Computers. Probleme erscheinen weiterhin in Plugged.
keep-history = Geräteverlauf speichern
menu-show = Details anzeigen
menu-board = Auf dem Mainboard anzeigen
menu-search = Online suchen
copy-details = Details kopieren
copy-details-tip = Alles hier Gezeigte kopieren, ohne Seriennummern  Ctrl+C
copy-selected-details = Details des ausgewählten Geräts kopieren
unplug-title = Kann jetzt getrennt werden
done = Fertig
ejected-event = Sicher ausgeworfen
history-title = Verlauf, letzte 30 Tage
history-note = Nur auf diesem Computer gespeichert. In den Einstellungen ausschalten oder löschen.
other-ports = Andere Verbindungen
sort-tip = Nach dieser Spalte sortieren. Erneut klicken kehrt um, ein drittes Mal stellt die übliche Reihenfolge her.
find-or-run = Befehl suchen oder ausführen
shortcuts = Tastenkürzel
shortcuts-short = Tastenkürzel
shortcuts-tip = Tastenkürzel  ?
sc-palette = Befehle und Geräte
sc-find = Suchen
sc-scan = Erneut scannen
sc-views = Karten, Tabelle, Mainboard, Baum
sc-step = Voriges oder nächstes Gerät
sc-controls = Zwischen Bedienelementen wechseln
sc-panel = Detailbereich
sc-copy-details = Details kopieren
sc-copy-id = ID kopieren
sc-search = Online suchen
sc-settings = Einstellungen
sc-close = Menü oder Fenster schließen
sc-list = Diese Liste anzeigen
