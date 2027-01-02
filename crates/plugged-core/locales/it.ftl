# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Informazioni
menu-settings = Impostazioni...
quit = Esci da Plugged
menu-view = Vista
cards = Riquadri
table = Tabella
board = Scheda
tree = Albero
command-palette = Tavolozza comandi
menu-scan = Rileva modifiche hardware
find = Cerca
menu-details = Pannello dettagli
menu-theme = Scuro o chiaro
no-vulkan = Plugged non è riuscito ad aprire la finestra: in questo sistema non c'è un driver grafico Vulkan funzionante. Installa il driver Vulkan della tua distribuzione (Debian e Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel o nvidia-utils). Il comando funziona anche senza: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: impossibile avviare l'installazione dell'aggiornamento: { $error }

## Settings

appearance = Aspetto
devices = Dispositivi
notifications = Notifiche
log-and-data = Registro e dati
fleet = Parco PC
agents = Agenti IA
updates = Aggiornamenti
no-home = nessuna cartella home
settings = Impostazioni
close-esc = Chiudi  Esc
settings-apply = Le modifiche sono immediate. Esc chiude.
system = Sistema
dark = Scuro
light = Chiaro
theme = Tema
theme-system-help = Sistema segue l'impostazione chiara o scura del computer.
accent = Colore d'accento
accent-help = Selezione, link e pulsanti attivi. I colori di stato mantengono il loro significato.
scale = Scala
scale-help = Testo, righe e icone si ingrandiscono o rimpiccioliscono insieme.
settings-panel = Mostra il pannello dei dettagli (Ctrl+D)
settings-show-hidden = Mostra dispositivi virtuali e software
show-hidden-help = Dispositivi software, adattatori virtuali e componenti interni del sistema. Nascosti per impostazione predefinita perché non sono collegati a nulla.
update-check-help = Chiede a plugged.t21.dev e GitHub qual è l'ultima versione. Non invia nulla su di te o sui tuoi dispositivi.
notify-problems = Avvisami di distacchi e nuovi problemi
notify-help = Solo quando la finestra di Plugged non è in primo piano: un'unità che si disconnette, un collegamento lento o con errori, un avviso sullo stato di un'unità, un driver mancante.
settings-data-help = Il registro eventi degli ultimi 30 giorni e i distacchi sono in events.json; impostazioni, nomi e posizionamenti in settings.json. Nulla lascia questo computer.
clear-history = Cancella cronologia
open-folder = Apri la cartella
settings-fleet-help = Molti computer in un'unica vista: ognuno salva il proprio report in una cartella raggiungibile da tutti. La scheda Parco PC li elenca.
no-folder = Nessuna cartella scelta
open-fleet = Apri Parco PC
copied = Copiato
copy = Copia
mcp-off = Il server MCP è spento
mcp-waiting = Il server MCP è attivo, in attesa di un'app IA
mcp-switch-off = Spegni il server MCP
mcp-switch-on = Attiva il server MCP
mcp-restart = Riavvia server MCP
mcp-help = Consente alle app IA (Claude Desktop, Claude Code, Cursor, VS Code…) di chiedere a Plugged cosa è collegato, cosa è lento e perché. Sola lettura: non possono modificare nulla e Plugged non invia nulla in rete. Gli ID dei dispositivi, che possono contenere numeri di serie, restano esclusi a meno che l'app non li richieda. Spegnendolo, ogni sessione termina subito.
mcp-connect = Collega un'app IA
mcp-connect-help = Attiva il server, poi aggiungilo all'app una volta sola.
mcp-claude-terminal = Claude Code, in un terminale:
mcp-other-apps = Altre app, nelle impostazioni MCP:
skill-command = Oppure usa il comando (skill per agenti)
skill-help = Gli agenti che eseguono comandi nel terminale possono usare invece il comando plugged, con il server acceso o spento. Il suo file skill spiega come: Claude Code lo legge da ~/.claude/skills/plugged/SKILL.md; altri agenti, dove conservano skill o istruzioni.
skill-copy = Copia SKILL.md
skill-added = Aggiunta a Claude Code
skill-add = Aggiungi a Claude Code
skill-save = Salva la skill come ~/.claude/skills/plugged/SKILL.md
mcp-running = Il server MCP è in esecuzione, usato da { $apps }
blue = Blu
violet = Viola
emerald = Smeraldo
orange = Arancione
pink = Rosa
graphite = Grafite
language-name = Italiano
language = Lingua
language-help = Sistema usa la lingua del computer, se disponibile.

## Command palette

problem = Problema
slow = Lento
actions = Azioni
scan-hardware = Rileva modifiche hardware
show-cards = Mostra riquadri
show-table = Mostra tabella
show-board = Mostra scheda madre
show-tree = Mostra albero
go-issues = Vai a Problemi
go-log = Vai a Registro
go-fleet = Vai a Parco PC
dark-or-light = Scuro o chiaro
show-details = Mostra o nascondi il pannello dettagli
search-selected = Cerca online il dispositivo selezionato
copy-selected-id = Copia l'ID del dispositivo selezionato
export-markdown = Esporta un report Markdown
export-json = Esporta un report JSON
export-csv = Esporta un report CSV
check-updates = Controlla aggiornamenti
go-leftovers = Vai a Residui
settings-appearance = Impostazioni: Aspetto (tema)
settings-devices = Impostazioni: Dispositivi (virtuali)
settings-updates = Impostazioni: Aggiornamenti
settings-notifications = Impostazioni: Notifiche
settings-data = Impostazioni: Registro e dati
settings-fleet = Impostazioni: Parco PC
settings-agents = Impostazioni: Agenti IA (MCP)
palette-find = Cerca un dispositivo, un'azione o un'impostazione
no-match = Nessun risultato.
palette-choose = Su e Giù per scegliere
palette-run = Invio per eseguire
eject-device = Rimozione sicura: { $name }

## Event log

today = Oggi
yesterday = Ieri
log-help = Collegamenti, scollegamenti, distacchi, cambi di velocità e scansioni. Conservati per 30 giorni su questo computer.
forget-events = Cancella tutti gli eventi e i distacchi
log-empty = Ancora nulla. Qui compaiono collegamenti e scollegamenti, distacchi, cambi di velocità e scansioni.
log-no-match = Nessun evento corrisponde alla ricerca.
log-date = { $day } { $month ->
        [1] gen
        [2] feb
        [3] mar
        [4] apr
        [5] mag
        [6] giu
        [7] lug
        [8] ago
        [9] set
        [10] ott
        [11] nov
       *[12] dic
    } { $year }
connected = Collegato
disconnected = Scollegato
speed-changed = Nuova velocità
scan-event = Scansione
scan-event-name = Rilevamento modifiche hardware
dropout-event = Assente per { $seconds } s, poi è tornato da solo

## Tray menu

no-issues = Nessun problema
recently-connected = Collegati di recente
tray-mcp-running = Server MCP · in esecuzione
tray-mcp-waiting = Server MCP · attivo, nessuna app IA collegata
tray-mcp-off = Spegni server MCP
tray-mcp-on = Attiva server MCP
open-plugged = Apri Plugged
tray-settings = Impostazioni…
an-ai-app = un'app IA
tray-devices = Plugged · { $count ->
        [one] 1 dispositivo
       *[other] { $count } dispositivi
    }
tray-issues = Problemi · { $count }
tray-all-issues = Tutti i problemi ({ $count })…
tray-used-by = Usato da { $app }
tray-has-issues = Plugged: ci sono problemi

## About and updates

open-store = Apri Microsoft Store
open-store-tip = Apre la pagina Download dello Store, dove si trovano i suoi aggiornamenti
update-daily = Cerca una nuova versione una volta al giorno.
update-off = I controlli automatici sono disattivati.
checking-busy = Controllo…
latest-version = Questa è la versione più recente.
checking = Controllo
check-now = Controlla ora
check-daily = Controlla aggiornamenti ogni giorno
restart-now = Riavvia ora
restart-tip = Chiude Plugged, installa l'aggiornamento e lo riapre
downloading = Download
downloading-tip = Download e verifica dell'aggiornamento in corso
install = Installa
install-tip = Scarica l'aggiornamento e lo verifica; viene installato alla chiusura di Plugged
update-copied = Copiato. Chiudi Plugged, poi eseguilo
download = Scarica
release-page-tip = Apre la pagina della versione nel browser
whats-new = Novità
changelog-tip = Apre il changelog su GitHub
skip = Salta
skip-tip = Salta questa versione: nasconde il pulsante Aggiorna nella barra del titolo fino alla prossima
auto-install = Installa automaticamente gli aggiornamenti
about-summary = Vedi cosa è collegato, come è collegato e se funziona alla massima velocità possibile.
source = Sorgente
licence = Licenza
licence-name = AGPL-3.0-or-later, software libero e open source
privacy = Privacy
privacy-summary = Nessuna telemetria, nessun account
safety = Sicurezza
safety-summary = Sola lettura: non modifica mai driver o hardware
report-issue = Segnala un problema
releases = Versioni
privacy-policy = Informativa sulla privacy
terms = Condizioni d'uso
update-available = È disponibile la versione { $version }.
update-downloading = Download della versione { $version }…
update-ready = La versione { $version } è pronta. Si installa alla chiusura di Plugged.
copy-cmd = Copia { $command }
copy-cmd-tip = Copia { $command } per un terminale
open-url = Apre { $url } nel browser
version = Versione { $version }
store-hint = Microsoft Store installa le nuove versioni da solo.
flatpak-hint = Il gestore software installa le nuove versioni, oppure esegui: flatpak update
github-response = GitHub ha inviato una risposta inattesa
github-empty = GitHub non ha ancora nessuna versione
website-response = Il sito web ha inviato una risposta inattesa
update-check-failed = Impossibile controllare gli aggiornamenti. Verifica la connessione e riprova.
update-no-curl = Impossibile controllare gli aggiornamenti: curl non è disponibile
github-busy = GitHub è occupato e ha chiesto a Plugged di attendere. Riprova tra un'ora.
setup-hint = Scarica la nuova versione, la verifica e la installa alla chiusura di Plugged. In quel momento Windows chiede l'autorizzazione di amministratore.
portable-hint = Scarica la nuova versione, la verifica e la mette in questa cartella alla chiusura di Plugged.
install-hint = Scarica la nuova versione, la verifica e la installa alla chiusura di Plugged.
bad-version = Il numero di versione della release sembra errato
download-folder = Impossibile creare una cartella per il download
checksum-read = Impossibile leggere i checksum della release
checksum-failed = Il file scaricato non corrisponde al checksum, quindi non è stato installato
download-no-curl = Impossibile scaricare (curl non è disponibile)
download-failed = Download non riuscito. Verifica la connessione e riprova.
download-read = Impossibile leggere il file scaricato
update-folder = Impossibile creare una cartella per l'aggiornamento
update-no-tar = Impossibile estrarre l'aggiornamento (tar non è disponibile)
unpack-failed = Impossibile estrarre l'aggiornamento
make-runnable = Impossibile rendere eseguibile l'aggiornamento
dmg-open = Impossibile aprire l'immagine disco
dmg-copy = Impossibile copiare la nuova versione dall'immagine disco
checksum-missing = La release non ha un checksum per { $name }

## Fleet

use-folder = Usa questa cartella
unknown-time = ora sconosciuta
just-now = proprio ora
fleet-title = Tutti i tuoi computer in un unico posto
fleet-help = Scegli una cartella raggiungibile da tutti i computer: una condivisione di rete, un mount NFS o una cartella Syncthing. Ogni computer vi salva il proprio report, da questa scheda o con plugged report --json --to <folder> in un'attività pianificata, e questa scheda li elenca tutti, a partire dal peggiore. Non ci sono server né account; nulla lascia un computer se non lo attivi su quel computer.
choose-folder = Scegli una cartella
reading = Lettura...
refresh = Aggiorna
change-folder = Cambia cartella
fleet-share = Salva qui il report di questo computer (aggiornato a ogni collegamento o scollegamento)
fleet-empty = Nessun report in questa cartella. Attiva la casella qui sopra, qui e su ogni computer, oppure esegui plugged report --json --to <folder> su ciascuno.
ok = OK
fleet-no-issues = Nessun problema.
minutes-ago = { $count } min fa
hours-ago = { $count } h fa
days-ago =
    { $count ->
        [one] 1 giorno fa
       *[other] { $count } giorni fa
    }
count-problems =
    { $count ->
        [one] 1 problema
       *[other] { $count } problemi
    }
count-warnings =
    { $count ->
        [one] 1 avviso
       *[other] { $count } avvisi
    }
count-devices =
    { $count ->
        [one] 1 dispositivo
       *[other] { $count } dispositivi
    }
reported-by = Report di Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Impostazioni Bluetooth
no-pairings = Nessuno. Tutti i dispositivi associati sono connessi, o non c'è nulla di associato.
pairings-tip = Windows conserva un'associazione finché non la rimuovi. In Impostazioni › Bluetooth e dispositivi › Dispositivi, apri il menu ⋯ del dispositivo › Rimuovi dispositivo. Per usarlo di nuovo, associalo di nuovo.
pairings-caution = Tastiere e mouse. Uno che è solo in standby potrebbe essere quello che usi, e per riassociarlo serve un altro modo di digitare o fare clic.
never-connected = mai connesso
leftovers-help = Ciò che Windows ricorda ma ora non usa. Plugged non rimuove mai nulla: copia un comando ed eseguilo in Terminale (Admin), oppure in Gestione dispositivi scegli Visualizza › Mostra dispositivi nascosti, poi clic destro › Disinstalla dispositivo. Le associazioni Bluetooth si rimuovono nelle Impostazioni.
device-manager = Gestione dispositivi
reading-short = Lettura
reading-busy = Lettura…
ghosts-safe = Chiavette USB, telefoni, mouse, cuffie e simili. Se uno torna, Windows lo configura di nuovo.
ghosts-careful = Rimuovendoli si può perdere un'impostazione: l'IP fisso di una scheda di rete, la lettera di un'unità, il numero di una porta COM, la configurazione di una stampante.
ghosts-leave = Parte del computer o di Windows. Non toccarli.
copy-all-commands = Copia i comandi per tutti
copy-command = Copia comando
packages-safe = Nessun dispositivo li usa. Se più avanti colleghi un dispositivo che ne ha bisogno, Windows Update o il programma di installazione del produttore lo ripristina.
packages-careful = Li usano solo dispositivi non collegati. Rimuovi prima quei dispositivi, o conserva il pacchetto se torneranno.
packages-leave = In uso, o agganciati in modi che Plugged non può vedere (estensioni, effetti audio, parti di sistema). pnputil rifiuta comunque quelli in uso.
unknown-maker = Produttore sconosciuto
offline-pairings = Dispositivi Bluetooth associati non connessi ({ $count })
last-connected = ultima connessione { $date }
offline-devices = Dispositivi non collegati ({ $count })
last-seen = visto l'ultima volta { $date }
driver-packages = Pacchetti driver ({ $count })
care-safe = Rimozione sicura
care-caution = Rimuovere con cautela
care-leave = Non toccare
package-unused = Nessun dispositivo lo usa
package-offline =
    { $count ->
        [one] Solo 1 dispositivo non collegato
       *[other] Solo { $count } dispositivi non collegati
    }
package-used =
    { $count ->
        [one] In uso da 1 dispositivo collegato
       *[other] In uso da { $count } dispositivi collegati
    }

## Devices

running-at = Attuale
capable-of = Massimo
status = Stato
no-driver = Senza driver
device = Dispositivo
problem-code = Codice { $code }

## Filters

display = Schermo
memory = Memoria
problems = Problemi
free-ports = Porte libere
filter-usb = Dispositivi su USB
filter-usbc = Dispositivi collegati a una porta USB-C
filter-pcie = Dispositivi e slot PCIe: schede video, unità NVMe, schede di rete
filter-nvme = Unità NVMe
filter-sata = Unità SATA
filter-bluetooth = Dispositivi e radio Bluetooth
filter-display = Monitor e grafica
filter-memory = Moduli RAM
filter-system = CPU e BIOS o firmware di sistema
filter-slow = Solo collegamenti più lenti di quanto il dispositivo consenta
filter-problems = Solo dispositivi con driver mancante, codice di problema o distacchi
filter-free = Porte USB, slot PCIe e M.2 e porte SATA senza nulla collegato
find-help = Digita parole o restringi per campo: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Un - davanti li esclude: -bus:bluetooth
find-placeholder = Cerca dispositivo, porta o problema
clear-esc = Cancella  Esc
show-panel = Mostra il pannello dettagli  Ctrl+D
hide-panel = Nascondi il pannello dettagli  Ctrl+D
details = Dettagli
back-to-devices = Torna ai dispositivi  Esc
more-views = Altre viste
filter-tip = Mostra solo alcuni collegamenti o stati
filter = Filtro
connection-filter = Collegamento: mostra uno qualsiasi di questi
state-filter = Stato: solo dispositivi che sono
instead-of-devices = Al posto dei dispositivi
clear-filters = Azzera filtri
range-count = { $shown } di { $total }
show-view = Mostra { $view } qui
remove-filter = Rimuovi il filtro { $filter }

## Main window

disconnected-tip = non collegato
click-details = clic per i dettagli
kpi-slow = Dispositivi più lenti di quanto possono · clic per vedere il primo
kpi-dropout = Unità disconnesse da sole oggi · clic per vederne una
kpi-driver = Driver mancanti e dispositivi per cui il sistema segnala un problema · clic per vedere il primo
kpi-no-drivers = Driver mancanti e dispositivi per cui il sistema segnala un problema · nessuno
reading-devices = Lettura dispositivi…
nothing-here = Su questo sistema non c'è ancora nulla da mostrare
more = Altro
more-connections = Altri collegamenti
cards-tip = Riquadri  Ctrl+1
table-tip = Tabella  Ctrl+2
board-tip = Scheda madre: linee, slot e dove sono collegati i componenti  Ctrl+3
tree-tip = Albero: controller, porta, dispositivo  Ctrl+4
scan-tip = Rileva modifiche hardware  F5
scanning = Scansione
scan = Rileva
restart-update = Riavvia e aggiorna
update = Aggiorna
settings-tip = Impostazioni  Ctrl+,
theme-system-tip = Scuro o chiaro (ora segue il sistema)  Ctrl+Shift+L
theme-tip = Scuro o chiaro  Ctrl+Shift+L
no-speeds = nessuna velocità indicata
none = nessuno
today-short = oggi
all-fine = tutto ok
nothing-connected = Nulla di collegato
nothing-matches = Nulla corrisponde a questi filtri.
off-short = off
bus = Bus
port = Porta
off = No
everything-ok = Nessun problema. Tutto funziona alla velocità massima possibile.
no-matching-issues = Nessun problema corrisponde alla ricerca o ai filtri.
copy-message = Copia messaggio
copy-advice = Copia messaggio e consiglio
new-issues = { $count } nuovi problemi
safe-to-unplug = Ora puoi scollegare { $name }.
running-of = a { $running } su { $capable }
running = a { $speed }
reachable-ports = { $port } · porte libere raggiungibili
click-issue = { $title } · clic per vederlo
full-speed = Piena velocità
slow-links = Collegamenti lenti
dropouts = Distacchi
drivers = Driver
kpi-devices = Dispositivi collegati ora e porte che occupano
kpi-full = Collegamenti alla massima velocità consentita dal dispositivo
kpi-no-slow = Dispositivi più lenti di quanto possono · nessuno al momento
kpi-no-dropouts = Unità disconnesse da sole oggi · nessuna
update-ready-tip = Plugged { $version } è pronto: riavvia ora, o si installa alla chiusura di Plugged
update-out-tip = È uscito Plugged { $version }: scopri le novità
count-ports =
    { $count ->
        [one] 1 porta
       *[other] { $count } porte
    }
nothing-found = Nessun risultato per «{ $query }».

## Device details

select-device = Seleziona un dispositivo per vedere come è collegato.
rename-help = Invio salva, Esc annulla. Se vuoto, torna il nome del modello.
rename-tip = Rinomina (solo in Plugged, su questo computer)
paired-not-connected = Associato, ma ora non connesso.
lanes-from = Linee da
slot = Slot
health = Salute
type = Tipo
temperature = Temperatura
used-for = Usato per
link = Collegamento
interface = Interfaccia
signal = Segnale
errors = Errori
standard = Standard
polling = Polling
removable = Rimovibile
yes = Sì
vendor = Fornitore
maker = Produttore
driver = Driver
version-label = Versione
date = Data
provider = Provider
none-installed = Nessuno installato
battery = Batteria
last-known = ultimo valore noto
search-online-tip = Cerca online  Ctrl+Shift+G
choose-engine = Scegli un motore di ricerca
eject-tip = Chiede al sistema di terminare la scrittura e rilasciare l'unità, come Rimozione sicura dell'hardware
ejecting = Rimozione…
safe-eject = Rimozione sicura
copy-id = Copia ID
system-information = Informazioni di sistema
windows-system-tip = Apre Informazioni di sistema, il report di Windows su scheda madre, processore e BIOS
properties = Proprietà
device-properties-tip = Apre le Proprietà del dispositivo di Gestione dispositivi: driver, eventi e impostazioni
mac-system-tip = Apre Informazioni di Sistema, il report hardware di macOS
copy-all = Copia tutto
wear = Usura
wear-percent = { $wear } % della durata nominale
link-errors = { $received } in entrata, { $sent } in uscita
power = Alimentazione
power-request = richiede { $current } mA
kind = Tipo
search-online = Cerca online · { $engine }
searches-for = Cerca «{ $query }».
copy-version-tip = Copia la versione  Ctrl+Shift+C
copy-name-tip = Copia il nome  Ctrl+Shift+C
copy-hardware-id-tip = Copia l'ID hardware  Ctrl+Shift+C
copy-part-tip = Copia il numero di parte  Ctrl+Shift+C
copy-device-id-tip = Copia l'ID dispositivo  Ctrl+Shift+C
copy-id-tip = Copia l'ID  Ctrl+Shift+C
raw-properties = Proprietà grezze ({ $count })

## Export and status bar

export-md-note = da leggere o incollare
export-json-note = ogni dettaglio
export-csv-note = per un foglio di calcolo
export-tip = Salva un report di tutti i dispositivi e problemi
export-ids = Includi i numeri di serie
export-ids-tip = Solo JSON: aggiunge gli ID di sistema e le proprietà grezze, che possono contenere numeri di serie
export = Esporta
scanning-busy = Scansione…
live-tip = In tempo reale: il sistema avvisa Plugged quando qualcosa viene collegato o scollegato
manual-tip = Manuale: questo sistema non consente a Plugged di rilevare le modifiche, quindi premi Rileva (F5) dopo aver collegato qualcosa
live = In diretta
manual = Manuale
saved = Salvato { $path }
save-error = Impossibile salvare { $path }: { $error }
scanned = Scansione { $time } · { $count ->
        [one] 1 modifica
       *[other] { $count } modifiche
    }
last-scan = Ultima scansione { $time }
not-reported-count =
    { $count ->
        [one] 1 dato non riportato
       *[other] { $count } dati non riportati
    }
report-title = Report di Plugged

## Connections

all = Tutto
issues = Problemi
log = Registro
leftovers = Residui
not-connected = Non collegati
built-in-audio = Audio integrato
built-in = { $bus } · integrato
count-connected = Collegati: { $count }
count-displays =
    { $count ->
        [one] 1 schermo
       *[other] { $count } schermi
    }
free-usb =
    { $count ->
        [one] 1 porta { $port } libera
       *[other] { $count } porte { $port } libere
    }
free-slot = Secondo il firmware, lo slot { $slot } è vuoto
free-slot-source = Secondo il firmware, lo slot { $slot } è vuoto · { $source }
free-sata = Porte SATA di { $chip }: { $ports }. { $used ->
        [one] 1 unità ne usa una
       *[other] { $used } unità le usano
    }. Una scheda madre può cablarne meno di quante ne abbia il chip.

## Snapshot field names and device classes

storage = Archiviazione
audio = Audio
network = Rete
other = Altro
input = Input
video-capture = Acquisizione video
unknown = Sconosciuto
hardware-id = ID hardware
model = Modello
part-number = Numero di parte
size = Capacità
bank = Banco
socket = Socket
cores = Core
performance-cores = Performance core
efficiency-cores = Efficiency core
threads = Thread
base-clock = Clock base
max-clock = Clock max
clock-speed = Frequenza
cache-l1 = Cache L1
cache-l2 = Cache L2
cache-l3 = Cache L3
firmware = Firmware
release-date = Data di rilascio
revision = Revisione
chipset = Chipset
chipset-link = Link del chipset
expansion-slots = Slot di espansione
mode = Modalità
modules = Moduli
internal-link = Collegamento interno
slot-link = Collegamento allo slot
slot-link-unknown = Non riportato da Windows per questa scheda
built-in-label = Integrato
left-battery = Batteria sinistra
right-battery = Batteria destra
case-battery = Batteria custodia
computer = Computer
phone = Telefono
access-point = Access point di rete
headset = Headset
speaker = Altoparlante
headphones = Cuffie
car-audio = Audio per auto
portable-audio = Audio portatile
video-device = Dispositivo video
audio-device = Dispositivo audio
keyboard = Tastiera
mouse = Mouse
keyboard-mouse = Tastiera e mouse
game-controller = Controller di gioco
tablet = Tavoletta grafica
remote-control = Telecomando
input-device = Dispositivo di input
printer-camera = Stampante o fotocamera
wearable = Indossabile
toy = Giocattolo
health-device = Dispositivo sanitario
instance-id = ID istanza
class = Classe
enumerator = Enumeratore
service = Servizio
location = Posizione
pcie-link = Link PCIe
interfaces = Interfacce
bluetooth-classic = Bluetooth Classic

## Board

this-computer = Questo computer
lane-map = Mappa linee
lane-map-tip = Quali dispositivi ricevono linee dalla CPU e quali condividono il collegamento del chipset
placement = Posizione
placement-tip = Pannello posteriore, pannello frontale o sulla scheda madre
drawing = Disegno
drawing-tip = Disegno di una scheda madre tipica con i tuoi slot e dispositivi
no-lane-info = Questo sistema non indica da dove arrivano le linee PCIe. La vista Posizione funziona comunque.
cpu-lanes = Linee CPU
no-chipset-link = Questo sistema non indica il collegamento tra chipset e CPU.
processor = Processore
via-chipset = via chipset
memory-direct = La memoria comunica direttamente con la CPU, non tramite linee PCIe
lanes = Linee
back-empty = Nulla sul pannello posteriore.
back-guess = Ipotesi in base al tipo di dispositivo. Selezionane uno per correggerla.
front-empty = Ancora nulla segnato come frontale. Seleziona un dispositivo e scegli Fronte.
placement-saved = Impostata da te. Salvata su questo computer.
placement-board = Slot, M.2, memoria e connettori interni.
where-connected = Dove è collegato?
placement-windows = Ipotesi: Windows indica come posteriori quasi tutte le porte, anche quelle interne.
placement-guess = Ipotesi in base a ciò che riporta il sistema. Scegli quella giusta se è errata.
no-board = Il firmware non descrive questa scheda madre, quindi non c'è nulla da disegnare.
back-panel = Pannello posteriore
memory-unknown = Memoria: non riportata
used-chipset = In uso, su linee del chipset
in-use = In uso
free = Libero
no-sata-drives = SATA: nessuna unità
unknown-link = collegamento non riportato
front-tip = Dispositivi che hai segnato nel pannello frontale. Seleziona un dispositivo e scegli Fronte per spostarlo qui.
lanes-cpu = Linee dalla CPU
lanes-chipset = Linee dal chipset
below-best = Sotto il massimo
drawing-note = Slot, porte e linee vengono dal firmware e dall'albero PCI; le posizioni seguono un tipico layout ATX, non la tua scheda esatta.
front-panel = Pannello frontale
on-board = Sulla scheda
back = Retro
front = Fronte
lanes-of = x{ $used } su { $total }
details-sentence = Clic per i dettagli.
chipset-name = Chipset { $name }
chipset-lanes = x{ $width } verso il chipset
lanes-used = { $count } in uso
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }e { $other } su USB e SATA del chipset
    } · un solo collegamento { $link } verso la CPU, circa { $speed } GB/s in totale.
chipset-limit = I dispositivi dietro il chipset potrebbero usare in tutto x{ $requested }, ma il suo collegamento con la CPU è x{ $width }. Quando più dispositivi lavorano insieme, si rallentano a vicenda.
lane-demand = richieste x{ $requested } su un collegamento x{ $width }
lane-capacity = x{ $requested } su x{ $width }
cpu-lanes-used =
    { $count ->
        [one] 1 linea in uso
       *[other] { $count } linee in uso
    }
cpu-link = link x{ $width } alla CPU
usb-cpu = { count-devices } sui controller USB della CPU
usb-chipset = { count-devices } sui controller USB del chipset
count-drives =
    { $count ->
        [one] 1 unità
       *[other] { $count } unità
    }
chipset-shared-lanes = x{ $width } verso il chipset, condiviso da { count-devices } che richiedono x{ $requested }
chipset-overview = chipset x{ $width }, condiviso da { $count }
wireless-count =
    { $count ->
        [one] 1 dispositivo Bluetooth è connesso senza cavo.
       *[other] { $count } dispositivi Bluetooth sono connessi senza cavo.
    }
plugged-back = Collegato al pannello posteriore
plugged-front = Collegato al pannello frontale
plugged-board = Collegato sulla scheda madre
more-devices = altri { $count }
count-free-ports =
    { $count ->
        [one] 1 porta libera
       *[other] { $count } porte libere
    }
cpu-targets = { $cpu } · linee verso { count-devices } e il chipset
memory-usage = Slot di memoria in uso: { $used } su { $total }: { $modules }
slot-tip = { $name } · slot { $kind } x{ $width } · { $description }
chipset-devices = Chipset { $name } · { $link } verso la CPU · { $count ->
        [one] 1 dispositivo PCIe
       *[other] { $count } dispositivi PCIe
    } a valle
front-count = Pannello frontale: { $count }

## Issues

dropout = Distacco
speed = Velocità
missing-driver-help = Nessun driver installato. Cerca l'ID hardware per trovarne uno.
slow-memory-help = La memoria funziona sotto la velocità nominale. Alcune schede madri la riducono con più moduli installati; altrimenti controlla le impostazioni della memoria nel BIOS (XMP o EXPO).
slow-chipset-help = Lo slot gli dà meno linee di quante il dispositivo possa usare ed è dietro il chipset, quindi condivide anche l'unico collegamento del chipset con la CPU con tutti gli altri dispositivi lì. Uno slot collegato alla CPU gli darebbe tutte le linee: controlla nel manuale della scheda madre quali lo sono.
slow-pcie-help = Lo slot gli dà meno linee di quante il dispositivo possa usare. Molte schede madri cablano alcuni slot M.2 e PCIe in x1 o x2, o condividono le linee tra slot: cerca nel manuale della scheda madre uno slot a piena velocità.
slow-generation-help = Ha tutte le sue linee, ma a una generazione PCIe più vecchia ({ $running } invece di { $capable }). O lo slot è di tipo più vecchio, cosa comune per gli slot dietro il chipset, o il collegamento si è stabilito più lento del dovuto. Cerca nel manuale della scheda madre uno slot più veloce; se questo dovrebbe esserlo, reinserisci il dispositivo e controlla la velocità PCIe dello slot nel BIOS.
slow-port-help = Il limite è la porta o lo slot. Provane uno più veloce.
slow-hub-help = Tra la porta e il dispositivo c'è un hub più lento. Collegalo direttamente al computer.
slow-cable-help = La porta supporta di più, quindi il limite è probabilmente il cavo o un adattatore.
slow-other-help = Qualcosa tra il computer e il dispositivo mantiene il collegamento più lento di quanto il dispositivo possa andare.
issue-hardware-id = ID hardware: { $id }
issue-device = Dispositivo: { $model }
ratio-gbps = { $running } su { $capable } Gbps
ratio-pcie = { $running } invece di { $capable }
ratio = { $running } su { $capable }
dropout-times =
    { $count ->
        [one] una volta
       *[other] { $count } volte
    }
issue-dropout = { $device }: oggi si è disconnesso { dropout-times }
dropout-help = Oggi si è disconnesso { dropout-times }, l'ultima volta è tornato dopo { $gap } s. Spesso la causa è un cavo allentato, una porta usurata o una porta che non fornisce abbastanza alimentazione.
issue-driver = { $device }: nessun driver
issue-problem = { $device }: segnala un problema (codice { $code })
problem-part-help = Windows segnala il codice di problema { $code } su { $part }, una parte di questo dispositivo; il resto potrebbe funzionare normalmente. Apri Gestione dispositivi per i dettagli.
problem-help = Windows segnala il codice di problema { $code }. Apri Gestione dispositivi per i dettagli.
issue-speed = { $device }: funziona a { $ratio }
slow-refresh-help = Lo schermo può aggiornarsi { $maximum } volte al secondo a questa risoluzione, ma è impostato su { $running }. Scegli { $capable } nelle impostazioni dello schermo (Windows: Impostazioni › Sistema › Schermo › Schermo avanzato; macOS: Impostazioni di Sistema › Schermi). I portatili possono ridurlo a batteria per risparmiare energia. Se la frequenza più alta non è disponibile, il limite è il cavo o la porta.

## Drive health

healthy = Buona
warning = Avviso
failing = In guasto
not-reported = Non riportato
failing-help = L'unità stessa segnala che si sta guastando. Copia subito ciò che ti serve, poi sostituiscila.
health-help = L'unità segnala un problema proprio (usura, blocchi di riserva o errori). Assicurati di averne un backup e pianifica la sostituzione.
worn-help = Gli SSD sono garantiti per una certa quantità di scritture. Oltre il 100 % molti continuano a funzionare, ma assicurati di avere un backup.
hot-help = Le unità calde rallentano da sole. Aiuta un dissipatore sull'unità M.2 o un maggiore flusso d'aria.
issue-failing = { $device }: segnala che si sta guastando
issue-health = { $device }: segnala un avviso sullo stato di salute
issue-wear = { $device }: ha consumato il { $percent } % della durata nominale
issue-hot = { $device }: temperatura elevata ({ $temperature } °C)

## Network links

no-link = Nessun cavo o nessun collegamento
full-duplex = full duplex
half-duplex = half duplex
ethernet-min = gli adattatori cablati fanno almeno 1 Gbps
gigabit-help = Se il router o lo switch arriva solo a 1 Gbps, è normale: il collegamento va alla velocità del lato più lento. Se anche l'altro lato è più veloce, controlla il cavo (Cat 5e o superiore per 2.5 Gbps, Cat 6 per 5 e 10 Gbps) e l'impostazione di velocità della porta.
network-speed-help = Il collegamento si è stabilito più lento di quanto l'adattatore possa andare. Le cause tipiche: un cavo o una spina danneggiati, un vecchio cavo con solo due delle quattro coppie cablate (Cat 5 o piatto), una porta di switch o router più lenta o impostata a velocità fissa, oppure una tratta lunga con una giunzione difettosa. Prova un altro cavo e un'altra porta; se la velocità cambia, era quello.
half-duplex-help = Half duplex significa che il collegamento non può inviare e ricevere contemporaneamente, e le collisioni lo rallentano. Succede quando un lato è impostato a velocità fissa e l'altro negozia. Imposta sia l'adattatore sia la porta dello switch su automatico, o sostituisci il cavo.
wifi-errors-help = I frame Wi-Fi vanno persi: interferenze, distanza o un canale affollato. Di solito aiuta avvicinarsi al punto di accesso o spostarlo su un canale meno affollato.
wired-errors-help = I pacchetti arrivano danneggiati (checksum errati, frame corti). Su un collegamento cablato la causa è quasi sempre il cavo, una spina o la porta all'altro capo: prova prima un altro cavo, poi un'altra porta dello switch.
weak-wifi-help = Un segnale debole significa velocità più basse e distacchi. Avvicinati al punto di accesso o a un nodo mesh, o allontanati da metallo e muri spessi; per un computer che resta fermo, il collegamento via cavo è più stabile.
channel = canale { $channel }
adapter-capable = può fare { $speed }
issue-network = { $device }: collegamento a { $speed } ({ $capability })
issue-half-duplex = { $device }: funziona in half duplex
issue-link-errors = { $device }: { $errors } errori sul collegamento
issue-weak-wifi = { $device }: segnale Wi-Fi debole

## Speed notes

integrated-graphics = Integrata nella CPU. Il suo collegamento PCIe è quello interno della CPU: non occupa slot né le linee usate da scheda video e unità.
graphics-cards = Schede video
network-adapters = Adattatori Wi-Fi e di rete
some-devices = Alcuni dispositivi
wifi-lanes-note = Usa { $running } delle { $capable } linee PCIe che supporta. Gli attacchi M.2 per Wi-Fi hanno di solito una linea e, con PCIe 3.0 o successivo, una linea porta circa 7.9 Gbps, più di quanto il Wi-Fi offra in pratica. Nulla da correggere.
network-lanes-note = Funziona a { $running }, sotto i { $capable } che supporta. Trasporta comunque circa { $carries } Gbps, abbastanza per una porta di rete da { $needs }. Nulla da correggere, a meno che la scheda abbia più porte attive insieme.
laptop-link-note = Funziona a { $running }; il dispositivo supporta fino a { $capable }. In un portatile è il produttore a stabilire come è cablato questo collegamento, quindi non c'è un altro slot dove spostarlo. Nulla da correggere.
older-slot-note = Funziona a { $running }; supporta fino a { $capable }. È normale quando lo slot è PCIe { $slot }.0. Se la scheda madre ha anche uno slot PCIe { $best }.0, il manuale dice quale.
idle-note = Ora funziona a PCIe { $running }.0 e può arrivare a { $capable }.0. { $devices } riducono la velocità del collegamento quando c'è poco da fare, per risparmiare energia, e la rialzano sotto carico. Nulla da correggere.
idle-lanes-note = Ora funziona a { $running } e può arrivare a { $capable }. Le schede grafiche possono ridurre la velocità del collegamento e usare meno linee quando c'è poco da fare, e risalgono sotto carico. Per verificare, premi F5 mentre è in esecuzione un gioco o un'app 3D: se resta a x{ $lanes }, lo slot le dà meno linee di quante ne possa usare.
memory-rated-note = Funziona a { $running } MT/s, la velocità base di { $generation }, ma il numero di parte ({ $part }) indica { $rated } MT/s. Attiva il profilo di memoria nel BIOS (XMP, o EXPO sulle schede AMD) per usarla alla velocità nominale.
memory-base-note = Funziona a { $running } MT/s, la velocità base di { $generation }. Molti kit sono garantiti per velocità superiori: lo dice l'etichetta, per esempio { $generation }-{ $example }. Se è il tuo caso, attiva il profilo di memoria nel BIOS (XMP, o EXPO sulle schede AMD). I portatili e alcune schede madri non lo offrono.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s per linea
memory-clock = clock memoria { $clock } MHz
refresh-rate =
    { $count ->
        [one] 1 aggiornamento al secondo
       *[other] { $count } aggiornamenti al secondo
    }

## System

motherboard = Scheda madre
count-cores =
    { $count ->
        [one] 1 core
       *[other] { $count } core
    }
count-threads =
    { $count ->
        [one] 1 thread
       *[other] { $count } thread
    }
cpu-socket = Socket CPU · { $socket }
cpu-processor = Processore · { $socket }
count-slots =
    { $count ->
        [one] 1 slot
       *[other] { $count } slot
    }
memory-unreported = Moduli di memoria: non riportati dal firmware.
unnamed-slot = slot
onboard-audio = Audio integrato · USB
onboard-audio-tip = Il chip audio della scheda madre, collegato a una porta USB interna
built-in-cpu = Integrata nella CPU
internal-no-lanes = Collegamento interno · non usa linee di slot
memory-spec = { $kind } · { $used } slot su { $total } · { $size } GB
memory-channels = { $count ->
        [one] 1 canale
       *[other] { $count } canali
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = Hub USB
internal-usb = USB interna
usb2-hub = Hub USB 2.0
serial-part = la sua porta seriale
hid-part = la sua interfaccia HID
audio-part = la sua parte audio
usb-part = la sua interfaccia USB
sata-controller = Controller SATA
display-outputs = Uscite video
controller-number = controller { $number }
port-name = { $bus } · porta { $number }
radio-on = Radio Bluetooth · su { $transport }
device-part = la sua parte { $class }
via = { $speed } · tramite { $receiver }
gpu-outputs = Uscite di { $gpu }
hub = hub
internal-display = Schermo integrato
internal = Integrato
radio = Radio Bluetooth
bus-number = bus { $number }
unnamed-usb = Dispositivo USB { $id }
unnamed-pci = Dispositivo PCI { $id }
memory-gb = { $size } GB di memoria
graphics = Grafica
network-adapter = Scheda di rete
internal-drive = Unità integrata
drive = Unità
internal-ssd = SSD integrato
external-display = Schermo esterno
system-firmware = Firmware di sistema
unified-memory = Memoria unificata
usb-bus-number = Bus USB { $number }
drive-on = Unità { $bus }
usb-storage = { $speed } · archiviazione USB
radio-chip = Radio Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = Il dispositivo non è più collegato
eject-in-use = Windows non è riuscito a rimuoverlo: qualcosa lo sta ancora usando. Chiudi file e finestre aperti su di esso e riprova.
eject-in-use-by = Windows non è riuscito a rimuoverlo: è in uso ({ $app }). Chiudi file e finestre aperti su di esso e riprova.
eject-windows = Windows non è riuscito a rimuoverlo (errore { $code })
eject-mac = macOS non è riuscito a espellerlo: { $error }
eject-linux = Impossibile espellerlo: { $error }
health-admin = Temperatura, usura e ore di utilizzo: Windows le mostra solo agli amministratori
packages-read = Impossibile leggere l'elenco dei pacchetti dell'archivio driver
unsupported-system = Plugged legge i dispositivi su Windows, macOS e Linux; questo sistema non è supportato.
not-ejectable-disk = Non è un disco che Plugged può espellere
diskutil-missing = diskutil non è disponibile
eject-unsupported = La rimozione sicura non è disponibile su questo sistema
not-ejectable-drive = Non è un'unità che Plugged può espellere
udisks-missing = La rimozione sicura richiede udisks (udisksctl), che non è installato
bluez-note = I dispositivi Bluetooth associati non sono elencati: il servizio Bluetooth (BlueZ) non risponde.
memory-root = Per leggerlo serve root (sudo plugged list)
usb-root = Le velocità massime dei dispositivi USB sono stimate dalla versione USB: per leggerle esattamente serve root (sudo plugged).
health-root = Il report di salute dell'unità richiede root: sudo smartctl -a
mac-no-bluetooth = Dispositivi Bluetooth: Informazioni di Sistema non ha fornito alcun report Bluetooth.
mac-unreported = Non riportato da macOS

faster-port-help = { $here } lo fa funzionare a { $running }. { $free } è libera e arriva a { $speed }: spostalo lì. Se è un'unità, prima rimuovila in sicurezza.
issue-hub-power = { $device }: i suoi dispositivi possono chiedere { $asks } mA, ma ne riceve { $gets }
hub-power-help = Questo hub non ha un alimentatore proprio, quindi tutto ciò che è collegato condivide la corrente di una sola porta. I dispositivi possono scollegarsi quando assorbono tutti insieme. Usa un hub alimentato o collega un'unità o un caricatore direttamente al computer.
rear-usb = USB posteriore
front-usb = USB anteriore
port-name-c = { $bus } · porta USB-C { $number }
port-short = Porta { $number }
port-short-c = Porta USB-C { $number }
startup = Avvio
settings-startup = Impostazioni: Avvio
start-at-login = Apri all'accesso
start-at-login-help = Si apre nell'area di notifica, senza finestra: fai clic sull'icona per vederla. Chiudendo la finestra si esce da Plugged.
start-at-login-error = Impossibile modificare: { $error }
startup-store = Questa copia non può aggiungersi alle app di avvio. Attivala nelle impostazioni di avvio del sistema.
live-stats = Dati in tempo reale
settings-live-stats = Impostazioni: Dati in tempo reale
stats-show = Mostra i dati nella barra delle applicazioni
stats-help = Si nasconde dietro le app a schermo intero e intanto non legge nulla. Finché è attivo, chiudendo la finestra Plugged resta nell'area di notifica.
stats-items-help = Fai clic su un valore per modificarlo, trascinalo per spostarlo. I valori grafici richiedono una scheda NVIDIA.
stats-upload = Upload
stats-download = Download
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = Temperatura GPU
stats-layout = Disposizione
stats-two-rows = Due righe
stats-one-row = Una riga
stats-colours = Colori
stats-plain = Semplici
stats-text = Dimensione testo
stats-small = Piccolo
stats-medium = Medio
stats-large = Grande
stats-every = Aggiorna ogni
stats-task-manager = Il doppio clic apre Gestione attività
sensor-update = Aggiorna il sensore…
sensor-silent = Il sensore di Plugged c'è, ma non dà alcuna temperatura. Riavvia Windows e controlla se un anti-cheat blocca il suo driver, PawnIO.
sensor-store = Ancora nessuna temperatura della CPU: su Windows serve un driver, che la versione del Microsoft Store non aggiunge. La mostra quando è in esecuzione Argus, HWiNFO o Core Temp.
sensor-add = Aggiungi il sensore di Plugged…
sensor-remove = Rimuovi il sensore
sensor-confirm = Aggiunge un piccolo servizio di Windows che legge solo la temperatura della CPU e, se manca, il driver PawnIO, firmato da Microsoft e scaricato dal suo autore. Windows chiede una volta i diritti di amministratore. Alcuni anti-cheat, come quello di FACEIT, possono bloccarlo.
sensor-yes = Aggiungi
sensor-no = Non ora
sensor-working = In corso… Windows potrebbe chiedere il permesso.
sensor-unsupported = Il sensore non può leggere questo processore, quindi non è stato aggiunto nulla.
sensor-download = Impossibile scaricare il driver. Controlla la connessione e riprova.
sensor-restart = Il driver è installato. Riavvia Windows, poi aggiungi di nuovo il sensore.
sensor-failed = Non ha funzionato. Riprova, oppure prima riavvia Windows.
stats-network = Velocità di rete
stats-cpu-temp = Temperatura CPU
stats-vram = Memoria grafica
stats-disk = Attività del disco
stats-bluetooth = Dispositivi Bluetooth
stats-drive-temp = Temperatura unità
stats-free = Spazio libero
stats-arrived = Appena collegato
stats-ping = Ping
preset-classic = Classico
preset-quiet = Discreto
preset-meters = Indicatori
preset-network = Rete
preset-classic-plus = Classico Plus
preset-classic-mono = Classico monocromatico
preset-colour-values = Valori a colori
preset-classic-mini = Classico Mini
preset-columns = Colonne
preset-colour-columns = Colonne a colori
preset-just-bars = Solo barre
preset-history-bars = Barre cronologia
preset-cpu-gpu = CPU + GPU
preset-up-down = Upload + download
preset-two-columns = Due colonne
preset-gpu-care = Cura della GPU
preset-temperatures = Temperature
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Classico + Bluetooth
preset-batteries = Batterie
stats-all-presets = Mostra tutti i preset
stats-customise = Personalizza…
stats-running = Esecuzione
stats-only = Solo le statistiche in tempo reale
stats-only-help = All'accesso o alla chiusura della finestra resta solo la parte nella barra delle applicazioni: niente icona, avvisi sui dispositivi o cronologia finché non apri Plugged. Usa meno memoria.
stats-remove = Rimuovi
stats-sooner = Sposta prima
stats-later = Sposta dopo
stats-order = Ordine
stats-label = Etichetta
stats-colour = Colore
stats-own-colour = Colore predefinito
stats-show-as = Mostra come
show-text = Testo
show-meter = Indicatore
show-column = Colonna
show-bar = Barra
show-line = Grafico
show-history = Cronologia
stats-look = Aspetto
stats-values = Valori
stats-tint-labels = Etichette
stats-tint-values = Valori
stats-font = Carattere
stats-font-fixed = Larghezza fissa
stats-spacing = Spaziatura
stats-tight = Stretta
stats-normal = Normale
stats-wide = Ampia
stats-align = Allinea valori
stats-left = Sinistra
stats-right = Destra
stats-units = Mostra unità e segni %
stats-names = Mostra i nomi dei dispositivi Bluetooth
stats-place = Posizione e clic
stats-side = Lato della barra delle applicazioni
stats-side-help = A sinistra serve Windows 11 con le icone al centro. Disattiva i widget per fare spazio.
stats-hover = Mostra i dettagli quando ci passo sopra
stats-hide = Nascondi statistiche in tempo reale
stats-preset = Preset
stats-settings = Impostazioni statistiche in tempo reale
stats-task-manager-name = Gestione attività
stats-source = Le temperature arrivano da { $app }.
stats-no-source = Ancora nessuna temperatura della CPU: su Windows serve un driver per leggerla. Aggiungi il sensore di Plugged, oppure avvia Argus, HWiNFO o Core Temp.
ping-router = Router
ping-lost = Persi
ping-server = Server
ping-every = Ping ogni
ping-help = Invia una piccola richiesta alla volta, solo mentre le statistiche sono visibili. Il server vede il tuo indirizzo IP, come ogni sito web.
ping-internet = Internet
ping-games = Giochi
ping-cloud = Regioni cloud
ping-own = Personale
ping-custom = Il mio indirizzo
ping-valorant-region = Valorant, per regione (stima)
ping-valorant-entry = Valorant, punto di ingresso più vicino
ping-valorant-region-help = Il tempo fino a un data center Amazon in quella città, non fino a un server di gioco. Il ping in partita può essere diverso.
ping-valorant-entry-help = Il tempo fino a dove il traffico di Valorant entra nella rete Amazon, vicino a te: più basso del ping in partita.
ping-cloud-help = Il tempo fino al data center Amazon in quella città: un'indicazione per giochi e app ospitati lì.
ping-valve-help = Il relay di Valve per questo gioco. L'indirizzo viene dall'elenco pubblico di Valve, che Plugged legge ogni volta che parte il ping.
ping-loading = Misuro i più vicini…
ping-no-list = Impossibile ottenere l'elenco di Valve
ping-address = Indirizzo
ping-address-help = Un nome come play.example.com o un indirizzo IP. Niente link o numeri di porta. Premi Invio quando è giusto.
ping-confirm = Eseguire il ping di { $host }? Vedrà il tuo indirizzo IP. Usa solo un server tuo o di cui ti fidi.
ping-confirm-yes = Usa questo server
ping-confirm-no = Non usarlo
ping-refused-name = Non è un nome di server completo né un indirizzo IP.
ping-refused-plain = Solo il nome o il numero: niente link, porta, percorso o spazi.
ping-refused-reserved = Impossibile eseguire il ping di questo indirizzo: è di questo computer o è riservato.
startup-blocked = è disattivato in Windows. Attivalo in Impostazioni › App › Avvio.
on = Sì
density = Densità
density-dense = Densa
density-compact = Compatta
density-standard = Standard
density-help = L'altezza di righe e schede.
group-ports = Raggruppa le porte per posizione
group-ports-help = Le schede delle porte USB stanno sotto titoli come «USB posteriore». Disattiva per un unico elenco con i nomi completi, come prima della 1.0.
group-ports-tip = Raggruppa le porte per posizione
ungroup-ports-tip = Mostra le porte in un unico elenco
animations = Animazioni
animations-help = Sistema segue l'impostazione di riduzione del movimento del computer.
quiet-hours = Ore di silenzio
quiet-times = Dalle e alle
quiet-help = Nessuna notifica in queste ore, secondo l'orologio di questo computer. I problemi restano visibili in Plugged.
keep-history = Conserva una cronologia dei dispositivi
menu-show = Mostra dettagli
menu-board = Mostra sulla scheda madre
menu-search = Cerca online
copy-details = Copia dettagli
copy-details-tip = Copia tutto ciò che è mostrato qui, senza numeri di serie  Ctrl+C
copy-selected-details = Copia i dettagli del dispositivo selezionato
unplug-title = Ora puoi scollegarlo
done = Fatto
ejected-event = Rimosso in sicurezza
history-title = Cronologia, ultimi 30 giorni
history-note = Conservata solo su questo computer. Disattivala o cancellala nelle Impostazioni.
other-ports = Altri collegamenti
sort-tip = Ordina per questa colonna. Fai clic di nuovo per invertire, una terza volta per l'ordine abituale.
find-or-run = Trova o esegui un comando
shortcuts = Scorciatoie da tastiera
shortcuts-short = Scorciatoie
shortcuts-tip = Scorciatoie da tastiera  ?
sc-palette = Comandi e dispositivi
sc-find = Trova
sc-scan = Nuova scansione
sc-views = Schede, tabella, scheda madre, albero
sc-step = Dispositivo precedente o successivo
sc-controls = Spostarsi tra i controlli
sc-panel = Pannello dei dettagli
sc-copy-details = Copia dettagli
sc-copy-id = Copia ID
sc-search = Cerca online
sc-settings = Impostazioni
sc-close = Chiudere un menu o una finestra
sc-list = Mostrare questo elenco
