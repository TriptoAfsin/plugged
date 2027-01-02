# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = À propos
menu-settings = Paramètres…
quit = Quitter Plugged
menu-view = Affichage
cards = Cartes
table = Tableau
board = Carte mère
tree = Arbre
command-palette = Palette de commandes
menu-scan = Rechercher les changements de matériel
find = Rechercher
menu-details = Panneau de détails
menu-theme = Sombre ou clair
no-vulkan = Plugged n’a pas pu ouvrir sa fenêtre : ce système n’a aucun pilote graphique Vulkan fonctionnel. Installez le pilote Vulkan de votre distribution (Debian et Ubuntu : mesa-vulkan-drivers ; Fedora : mesa-vulkan-drivers ; Arch : vulkan-radeon, vulkan-intel ou nvidia-utils). La commande fonctionne sans lui : plugged summary, plugged list, plugged report --json.
update-start-error = Plugged : impossible de lancer l’installation de la mise à jour : { $error }

## Settings

appearance = Apparence
devices = Appareils
notifications = Notifications
log-and-data = Journal et données
fleet = Parc
agents = Agents IA
updates = Mises à jour
no-home = aucun dossier personnel
settings = Paramètres
close-esc = Fermer  Esc
settings-apply = Changements immédiats. Esc pour fermer.
system = Système
dark = Sombre
light = Clair
theme = Thème
theme-system-help = Système suit le réglage clair ou sombre de votre ordinateur.
accent = Couleur d’accent
accent-help = Sélection, liens et boutons activés. Les couleurs d’état gardent leur sens.
scale = Échelle
scale-help = Le texte, les lignes et les icônes grandissent ou rétrécissent ensemble.
settings-panel = Afficher le panneau de détails (Ctrl+D)
settings-show-hidden = Afficher les appareils virtuels et logiciels
show-hidden-help = Appareils logiciels, adaptateurs virtuels et composants internes du système. Masqués par défaut, car ils ne sont branchés nulle part.
update-check-help = Demande la dernière version à plugged.t21.dev et à GitHub. N’envoie rien sur vous ni sur vos appareils.
notify-problems = M’avertir des coupures et des nouveaux problèmes
notify-help = Seulement quand la fenêtre de Plugged n’est pas au premier plan : un lecteur qui se coupe, une liaison lente ou avec des erreurs, une alerte d’état d’un lecteur, un pilote manquant.
settings-data-help = Le journal des 30 derniers jours et les coupures sont conservés dans events.json ; les paramètres, noms et emplacements dans settings.json. Rien ne quitte cet ordinateur.
clear-history = Effacer l’historique
open-folder = Ouvrir le dossier
settings-fleet-help = Plusieurs ordinateurs en une vue : chacun dépose son rapport dans un dossier accessible à tous. L’onglet Parc les liste.
no-folder = Aucun dossier choisi
open-fleet = Ouvrir l’onglet Parc
copied = Copié
copy = Copier
mcp-off = Le serveur MCP est désactivé
mcp-waiting = Serveur MCP activé, en attente d’une application IA
mcp-switch-off = Désactiver le serveur MCP
mcp-switch-on = Activer le serveur MCP
mcp-restart = Redémarrer le serveur MCP
mcp-help = Permet aux applications IA (Claude Desktop, Claude Code, Cursor, VS Code…) de demander à Plugged ce qui est connecté, ce qui est lent et pourquoi. Lecture seule : elles ne peuvent rien modifier, et Plugged n’envoie rien sur le réseau. Les identifiants des appareils, qui peuvent contenir des numéros de série, ne sont transmis que si l’application les demande. La désactivation met fin aussitôt à toute session.
mcp-connect = Connecter une application IA
mcp-connect-help = Activez le serveur, puis ajoutez-le une fois à l’application.
mcp-claude-terminal = Claude Code, dans un terminal :
mcp-other-apps = Autres applications, dans leurs réglages MCP :
skill-command = Ou utiliser la commande (skill d’agent)
skill-help = Les agents qui exécutent des commandes dans un terminal peuvent utiliser la commande plugged à la place, serveur activé ou non. Son fichier de skill explique comment : Claude Code le lit dans ~/.claude/skills/plugged/SKILL.md ; les autres agents, là où ils gardent leurs skills ou instructions.
skill-copy = Copier SKILL.md
skill-added = Ajoutée à Claude Code
skill-add = Ajouter à Claude Code
skill-save = Enregistre la skill sous ~/.claude/skills/plugged/SKILL.md
mcp-running = Serveur MCP en marche, utilisé par { $apps }
blue = Bleu
violet = Violet
emerald = Émeraude
orange = Orange
pink = Rose
graphite = Graphite
language-name = Français
language = Langue
language-help = Système utilise la langue d’affichage de votre ordinateur quand elle est disponible.

## Command palette

problem = Problème
slow = Lent
actions = Actions
scan-hardware = Rechercher les changements de matériel
show-cards = Afficher les cartes
show-table = Afficher le tableau
show-board = Afficher la carte mère
show-tree = Afficher l’arbre
go-issues = Aller aux Problèmes
go-log = Aller au Journal
go-fleet = Aller au Parc
dark-or-light = Sombre ou clair
show-details = Afficher ou masquer le panneau de détails
search-selected = Chercher l’appareil sélectionné en ligne
copy-selected-id = Copier l’identifiant de l’appareil sélectionné
export-markdown = Exporter un rapport Markdown
export-json = Exporter un rapport JSON
export-csv = Exporter un rapport CSV
check-updates = Rechercher des mises à jour
go-leftovers = Aller aux Résidus
settings-appearance = Paramètres : Apparence (thème)
settings-devices = Paramètres : Appareils (virtuels)
settings-updates = Paramètres : Mises à jour
settings-notifications = Paramètres : Notifications
settings-data = Paramètres : Journal et données
settings-fleet = Paramètres : Parc
settings-agents = Paramètres : Agents IA (MCP)
palette-find = Trouver un appareil, une action ou un réglage
no-match = Aucun résultat.
palette-choose = Haut et Bas pour choisir
palette-run = Enter pour exécuter
eject-device = Éjecter en sécurité : { $name }

## Event log

today = Aujourd’hui
yesterday = Hier
log-help = Connexions, déconnexions, coupures, changements de vitesse et analyses. Conservés 30 jours sur cet ordinateur.
forget-events = Oublie tous les événements et coupures
log-empty = Rien pour l’instant. Un branchement, un débranchement, une coupure, un changement de vitesse ou une analyse s’affiche ici.
log-no-match = Aucun événement ne correspond à la recherche.
log-date = { $day } { $month ->
        [1] janv.
        [2] févr.
        [3] mars
        [4] avr.
        [5] mai
        [6] juin
        [7] juil.
        [8] août
        [9] sept.
        [10] oct.
        [11] nov.
       *[12] déc.
    } { $year }
connected = Connecté
disconnected = Déconnecté
speed-changed = Vitesse modifiée
scan-event = Analyse
scan-event-name = Rechercher les changements de matériel
dropout-event = Disparu { $seconds } s, puis revenu tout seul

## Tray menu

no-issues = Aucun problème
recently-connected = Connectés récemment
tray-mcp-running = Serveur MCP · en marche
tray-mcp-waiting = Serveur MCP · activé, sans application IA
tray-mcp-off = Désactiver le serveur MCP
tray-mcp-on = Activer le serveur MCP
open-plugged = Ouvrir Plugged
tray-settings = Paramètres…
an-ai-app = une application IA
tray-devices = Plugged · { $count ->
        [one] { $count } appareil
       *[other] { $count } appareils
    }
tray-issues = Problèmes · { $count }
tray-all-issues = Les { $count } problèmes…
tray-used-by = Utilisé par { $app }
tray-has-issues = Plugged : il y a des problèmes

## About and updates

open-store = Ouvrir Microsoft Store
open-store-tip = Ouvre la page Téléchargements du Store, où se trouvent ses mises à jour
update-daily = Recherche une nouvelle version une fois par jour.
update-off = La recherche automatique est désactivée.
checking-busy = Recherche…
latest-version = C’est la dernière version.
checking = Recherche
check-now = Vérifier
check-daily = Rechercher des mises à jour une fois par jour
restart-now = Redémarrer
restart-tip = Quitte Plugged, installe la mise à jour et le rouvre
downloading = Téléchargement
downloading-tip = Téléchargement et vérification de la mise à jour
install = Installer
install-tip = Télécharge et vérifie la mise à jour ; elle s’installe quand vous quittez Plugged
update-copied = Copié. Quittez Plugged, puis lancez-la
download = Télécharger
release-page-tip = Ouvre la page de la version dans votre navigateur
whats-new = Nouveautés
changelog-tip = Ouvre le journal des modifications sur GitHub
skip = Ignorer
skip-tip = Ignorer cette version : masque le bouton de mise à jour de la barre de titre jusqu’à une plus récente
auto-install = Installer les mises à jour automatiquement
about-summary = Voyez ce qui est branché, comment c’est connecté et si tout fonctionne aussi vite que possible.
source = Code source
licence = Licence
licence-name = AGPL-3.0-or-later, libre et open source
privacy = Confidentialité
privacy-summary = Ni télémétrie ni comptes
safety = Sécurité
safety-summary = Lecture seule : ne modifie jamais pilotes ni matériel
report-issue = Signaler un problème
releases = Versions
privacy-policy = Politique de confidentialité
terms = Conditions d’utilisation
update-available = La version { $version } est disponible.
update-downloading = Téléchargement de la version { $version }…
update-ready = La version { $version } est prête. Elle s’installe quand vous quittez Plugged.
copy-cmd = Copier { $command }
copy-cmd-tip = Copie { $command } pour un terminal
open-url = Ouvre { $url } dans votre navigateur
version = Version { $version }
store-hint = Le Microsoft Store installe lui-même les nouvelles versions.
flatpak-hint = Votre logithèque installe les nouvelles versions, ou exécutez : flatpak update
github-response = GitHub a envoyé une réponse inattendue
github-empty = GitHub n’a pas encore de version publiée
website-response = Le site web a envoyé une réponse inattendue
update-check-failed = Impossible de rechercher des mises à jour. Vérifiez la connexion et réessayez.
update-no-curl = Impossible de rechercher des mises à jour : curl n’est pas disponible
github-busy = GitHub est occupé et a demandé à Plugged de patienter. Réessayez dans une heure.
setup-hint = Télécharge une nouvelle version, la vérifie et l’installe quand vous quittez Plugged. Windows demande alors l’autorisation d’administrateur.
portable-hint = Télécharge une nouvelle version, la vérifie et la place dans ce dossier quand vous quittez Plugged.
install-hint = Télécharge une nouvelle version, la vérifie et l’installe quand vous quittez Plugged.
bad-version = Le numéro de la version publiée semble erroné
download-folder = Impossible de créer un dossier pour le téléchargement
checksum-read = Impossible de lire les sommes de contrôle de la version
checksum-failed = Le téléchargement ne correspondait pas à sa somme de contrôle : il n’a pas été installé
download-no-curl = Téléchargement impossible (curl n’est pas disponible)
download-failed = Le téléchargement a échoué. Vérifiez la connexion et réessayez.
download-read = Impossible de lire le téléchargement
update-folder = Impossible de créer un dossier pour la mise à jour
update-no-tar = Impossible de décompresser la mise à jour (tar n’est pas disponible)
unpack-failed = Impossible de décompresser la mise à jour
make-runnable = Impossible de rendre la mise à jour exécutable
dmg-open = Impossible d’ouvrir l’image disque
dmg-copy = Impossible de copier la nouvelle version depuis l’image disque
checksum-missing = La version n’a pas de somme de contrôle pour { $name }

## Fleet

use-folder = Utiliser ce dossier
unknown-time = heure inconnue
just-now = à l’instant
fleet-title = Tous vos ordinateurs au même endroit
fleet-help = Choisissez un dossier accessible à tous les ordinateurs : un partage réseau, un montage NFS ou un dossier Syncthing. Chaque ordinateur y dépose son rapport, depuis cet onglet ou avec plugged report --json --to <folder> dans une tâche planifiée, et cet onglet les liste tous, les pires en premier. Il n’y a ni serveur ni compte ; rien ne quitte un ordinateur sans que vous l’y activiez.
choose-folder = Choisir un dossier
reading = Lecture…
refresh = Actualiser
change-folder = Changer de dossier
fleet-share = Déposer ici le rapport de cet ordinateur (mis à jour à chaque branchement ou débranchement)
fleet-empty = Aucun rapport dans ce dossier pour l’instant. Cochez la case ci-dessus ici et sur chaque ordinateur, ou exécutez-y plugged report --json --to <folder>.
ok = OK
fleet-no-issues = Aucun problème.
minutes-ago = il y a { $count } min
hours-ago = il y a { $count } h
days-ago =
    { $count ->
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
    }
count-problems =
    { $count ->
        [one] { $count } problème
       *[other] { $count } problèmes
    }
count-warnings =
    { $count ->
        [one] { $count } alerte
       *[other] { $count } alertes
    }
count-devices =
    { $count ->
        [one] { $count } appareil
       *[other] { $count } appareils
    }
reported-by = Signalé par Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Paramètres Bluetooth
no-pairings = Aucun. Tous les appareils associés sont connectés, ou aucun n’est associé.
pairings-tip = Windows garde une association jusqu’à ce que vous la supprimiez. Dans Paramètres › Bluetooth et appareils › Appareils, ouvrez le menu ⋯ de l’appareil › Supprimer l’appareil. Pour le réutiliser, associez-le à nouveau.
pairings-caution = Claviers et souris. Celui qui est seulement en veille est peut-être celui que vous utilisez, et le réassocier demande un autre moyen de taper ou de cliquer.
never-connected = jamais connecté
leftovers-help = Ce que Windows retient mais n’utilise pas actuellement. Plugged ne supprime jamais rien : copiez une commande et exécutez-la dans Terminal (administrateur), ou dans le Gestionnaire de périphériques choisissez Affichage › Afficher les périphériques cachés, puis clic droit › Désinstaller l’appareil. Les associations Bluetooth se suppriment dans Paramètres.
device-manager = Gestionnaire de périphériques
reading-short = Lecture
reading-busy = Lecture…
ghosts-safe = Clés USB, téléphones, souris, casques, etc. Si l’un revient, Windows le reconfigure.
ghosts-careful = Les supprimer peut faire perdre un réglage : l’IP fixe d’une carte réseau, la lettre d’un lecteur, un numéro de port COM, la configuration d’une imprimante.
ghosts-leave = Partie de l’ordinateur ou de Windows. N’y touchez pas.
copy-all-commands = Copier les commandes pour tous ceux-ci
copy-command = Copier la commande
packages-safe = Aucun appareil ne les utilise. Si vous branchez plus tard un appareil qui en a besoin, Windows Update ou l’installateur du fabricant le remet.
packages-careful = Seuls des appareils non connectés les utilisent. Supprimez d’abord ces appareils, ou gardez le paquet s’ils doivent revenir.
packages-leave = Utilisés, ou rattachés d’une façon que Plugged ne voit pas (extensions, effets audio, éléments système). pnputil refuse de toute façon ceux qui sont utilisés.
unknown-maker = Fabricant inconnu
offline-pairings = Appareils Bluetooth associés non connectés ({ $count })
last-connected = dernière connexion { $date }
offline-devices = Appareils non connectés ({ $count })
last-seen = vu pour la dernière fois { $date }
driver-packages = Paquets de pilotes ({ $count })
care-safe = Sans risque
care-caution = Avec prudence
care-leave = Ne pas toucher
package-unused = Aucun appareil ne l’utilise
package-offline =
    { $count ->
        [one] Seulement { $count } appareil non connecté
       *[other] Seulement { $count } appareils non connectés
    }
package-used =
    { $count ->
        [one] Utilisé par { $count } appareil connecté
       *[other] Utilisé par { $count } appareils connectés
    }

## Devices

running-at = Fonctionne à
capable-of = Capable de
status = État
no-driver = Sans pilote
device = Appareil
problem-code = Code { $code }

## Filters

display = Écran
memory = Mémoire
problems = Problèmes
free-ports = Ports libres
filter-usb = Appareils en USB
filter-usbc = Appareils branchés sur un port USB-C
filter-pcie = Appareils et emplacements PCIe : cartes graphiques, SSD NVMe, cartes réseau
filter-nvme = Lecteurs NVMe
filter-sata = Lecteurs SATA
filter-bluetooth = Appareils et radios Bluetooth
filter-display = Moniteurs et cartes graphiques
filter-memory = Barrettes de RAM
filter-system = Le processeur et le BIOS ou micrologiciel système
filter-slow = Uniquement les liaisons plus lentes que ce que peut l’appareil
filter-problems = Uniquement les appareils sans pilote, avec un code d’erreur ou une coupure
filter-free = Ports USB, emplacements PCIe et M.2 et ports SATA sans rien de branché
find-help = Tapez des mots ou ciblez un champ : bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Un - devant les exclut : -bus:bluetooth
find-placeholder = Appareil, port ou problème
clear-esc = Effacer  Esc
show-panel = Afficher le panneau de détails  Ctrl+D
hide-panel = Masquer le panneau de détails  Ctrl+D
details = Détails
back-to-devices = Retour aux appareils  Esc
more-views = Autres vues
filter-tip = N’afficher que certaines connexions ou certains états
filter = Filtrer
connection-filter = Connexion : afficher l’une de celles-ci
state-filter = État : uniquement les appareils
instead-of-devices = À la place des appareils
clear-filters = Effacer les filtres
range-count = { $shown } sur { $total }
show-view = Afficher { $view } ici
remove-filter = Retirer le filtre { $filter }

## Main window

disconnected-tip = non connecté
click-details = cliquer pour les détails
kpi-slow = Appareils plus lents qu’ils ne le peuvent · cliquez pour voir le premier
kpi-dropout = Lecteurs déconnectés d’eux-mêmes aujourd’hui · cliquez pour en voir un
kpi-driver = Pilotes manquants et appareils pour lesquels le système signale un problème · cliquez pour voir le premier
kpi-no-drivers = Pilotes manquants et appareils pour lesquels le système signale un problème · aucun
reading-devices = Lecture des appareils…
nothing-here = Rien à afficher sur ce système pour l’instant
more = Plus
more-connections = Autres connexions
cards-tip = Cartes  Ctrl+1
table-tip = Tableau  Ctrl+2
board-tip = Carte mère : lignes, emplacements et points de branchement  Ctrl+3
tree-tip = Arbre : contrôleur, port, appareil  Ctrl+4
scan-tip = Rechercher les changements de matériel  F5
scanning = Analyse
scan = Analyser
restart-update = Relancer et mettre à jour
update = Mettre à jour
settings-tip = Paramètres  Ctrl+,
theme-system-tip = Sombre ou clair (suit actuellement le système)  Ctrl+Shift+L
theme-tip = Sombre ou clair  Ctrl+Shift+L
no-speeds = aucune vitesse de liaison signalée
none = aucun
today-short = auj.
all-fine = tout va bien
nothing-connected = Rien de branché
nothing-matches = Rien ne correspond à ces filtres.
off-short = non
bus = Bus
port = Port
off = Désactivé
everything-ok = Aucun problème. Tout fonctionne à la vitesse possible.
no-matching-issues = Aucun problème ne correspond à la recherche ou aux filtres.
copy-message = Copier le message
copy-advice = Copier message et conseil
new-issues = { $count } nouveaux problèmes
safe-to-unplug = Vous pouvez débrancher { $name }.
running-of = fonctionne à { $running } sur { $capable }
running = fonctionne à { $speed }
reachable-ports = { $port } · ports libres accessibles à la main
click-issue = { $title } · cliquez pour voir
full-speed = Pleine vitesse
slow-links = Liaisons lentes
dropouts = Coupures
drivers = Pilotes
kpi-devices = Appareils connectés maintenant et les ports qu’ils occupent
kpi-full = Liaisons à la meilleure vitesse que permet l’appareil
kpi-no-slow = Appareils plus lents qu’ils ne le peuvent · aucun actuellement
kpi-no-dropouts = Lecteurs déconnectés d’eux-mêmes aujourd’hui · aucun
update-ready-tip = Plugged { $version } est prêt : redémarrez maintenant, sinon il s’installe quand vous quittez Plugged
update-out-tip = Plugged { $version } est disponible : voir les nouveautés
count-ports =
    { $count ->
        [one] { $count } port
       *[other] { $count } ports
    }
nothing-found = Aucun résultat pour « { $query } ».

## Device details

select-device = Sélectionnez un appareil pour voir comment il est connecté.
rename-help = Enter enregistre, Esc annule. Vide : retour au nom du modèle.
rename-tip = Renommer (dans Plugged seulement, sur cet ordinateur)
paired-not-connected = Associé, mais non connecté pour le moment.
lanes-from = Lignes depuis
slot = Emplacement
health = Santé
type = Type
temperature = Température
used-for = Usage
link = Liaison
interface = Interface
signal = Signal
errors = Erreurs
standard = Norme
polling = Interrogation
removable = Amovible
yes = Oui
vendor = Vendeur
maker = Fabricant
driver = Pilote
version-label = Version
date = Date
provider = Fournisseur
none-installed = Aucun installé
battery = Batterie
last-known = dernière valeur
search-online-tip = Rechercher en ligne  Ctrl+Shift+G
choose-engine = Choisir un moteur de recherche
eject-tip = Demande au système de terminer d’écrire et de libérer le lecteur, comme Retirer le périphérique en toute sécurité
ejecting = Éjection…
safe-eject = Éjection sûre
copy-id = Copier l’ID
system-information = Informations système
windows-system-tip = Ouvre Informations système, le rapport de Windows sur la carte mère, le processeur et le BIOS
properties = Propriétés
device-properties-tip = Ouvre les Propriétés de cet appareil depuis le Gestionnaire de périphériques : pilotes, événements et paramètres
mac-system-tip = Ouvre Informations système, le rapport matériel de macOS
copy-all = Tout copier
wear = Usure
wear-percent = { $wear } % de la durée de vie prévue
link-errors = { $received } en réception, { $sent } en émission
power = Alimentation
power-request = demande { $current } mA
kind = Genre
search-online = Rechercher en ligne · { $engine }
searches-for = Recherche « { $query } ».
copy-version-tip = Copier la version  Ctrl+Shift+C
copy-name-tip = Copier le nom  Ctrl+Shift+C
copy-hardware-id-tip = Copier l’ID matériel  Ctrl+Shift+C
copy-part-tip = Copier la référence  Ctrl+Shift+C
copy-device-id-tip = Copier l’ID de l’appareil  Ctrl+Shift+C
copy-id-tip = Copier l’ID  Ctrl+Shift+C
raw-properties = Propriétés brutes ({ $count })

## Export and status bar

export-md-note = à lire ou à coller
export-json-note = tous les détails
export-csv-note = pour un tableur
export-tip = Enregistrer un rapport de tous les appareils et problèmes
export-ids = Inclure les numéros de série
export-ids-tip = JSON uniquement : ajoute les identifiants système et les propriétés brutes, qui peuvent contenir des numéros de série
export = Exporter
scanning-busy = Analyse…
live-tip = En direct : le système prévient Plugged à chaque branchement ou débranchement
manual-tip = Manuel : ce système n’a pas laissé Plugged surveiller les changements ; appuyez sur Analyser (F5) après un branchement
live = En direct
manual = Manuel
saved = Enregistré : { $path }
save-error = Impossible d’enregistrer { $path } : { $error }
scanned = Analysé { $time } · { $count ->
        [one] { $count } changement
       *[other] { $count } changements
    }
last-scan = Dernière analyse { $time }
not-reported-count =
    { $count ->
        [one] { $count } donnée non signalée
       *[other] { $count } données non signalées
    }
report-title = Rapport Plugged

## Connections

all = Tout
issues = Problèmes
log = Journal
leftovers = Résidus
not-connected = Non connecté
built-in-audio = Audio intégré
built-in = { $bus } · intégré
count-connected = Connectés : { $count }
count-displays =
    { $count ->
        [one] { $count } écran
       *[other] { $count } écrans
    }
free-usb =
    { $count ->
        [one] { $count } port { $port } libre
       *[other] { $count } ports { $port } libres
    }
free-slot = Le micrologiciel indique que { $slot } est vide
free-slot-source = Le micrologiciel indique que { $slot } est vide · { $source }
free-sata = Le { $chip } a { $ports } ports SATA et { $used ->
        [one] { $used } lecteur les utilise
       *[other] { $used } lecteurs les utilisent
    }. Une carte mère peut câbler moins de ports que la puce n’en a.

## Snapshot field names and device classes

storage = Stockage
audio = Audio
network = Réseau
other = Autre
input = Saisie
video-capture = Capture vidéo
unknown = Inconnu
hardware-id = ID matériel
model = Modèle
part-number = Référence
size = Taille
bank = Banque
socket = Socket
cores = Cœurs
performance-cores = Cœurs performants
efficiency-cores = Cœurs efficaces
threads = Threads
base-clock = Fréquence de base
max-clock = Fréquence maximale
clock-speed = Fréquence
cache-l1 = Cache L1
cache-l2 = Cache L2
cache-l3 = Cache L3
firmware = Micrologiciel
release-date = Date de sortie
revision = Révision
chipset = Chipset
chipset-link = Liaison du chipset
expansion-slots = Emplacements d’extension
mode = Mode
modules = Modules
internal-link = Liaison interne
slot-link = Liaison avec l’emplacement
slot-link-unknown = Non signalée par Windows pour cette carte
built-in-label = Intégré
left-battery = Batterie gauche
right-battery = Batterie droite
case-battery = Batterie du boîtier
computer = Ordinateur
phone = Téléphone
access-point = Point d’accès réseau
headset = Micro-casque
speaker = Enceinte
headphones = Casque
car-audio = Autoradio
portable-audio = Audio portable
video-device = Appareil vidéo
audio-device = Appareil audio
keyboard = Clavier
mouse = Souris
keyboard-mouse = Clavier et souris
game-controller = Manette de jeu
tablet = Tablette graphique
remote-control = Télécommande
input-device = Appareil de saisie
printer-camera = Imprimante ou appareil photo
wearable = Objet connecté porté
toy = Jouet
health-device = Appareil de santé
instance-id = ID d’instance
class = Classe
enumerator = Énumérateur
service = Service
location = Emplacement
pcie-link = Liaison PCIe
interfaces = Interfaces
bluetooth-classic = Bluetooth Classic

## Board

this-computer = Cet ordinateur
lane-map = Plan des lignes
lane-map-tip = Quels appareils reçoivent des lignes du processeur et lesquels partagent la liaison du chipset
placement = Position
placement-tip = Panneau arrière, façade ou sur la carte mère
drawing = Schéma
drawing-tip = Schéma d’une carte mère type avec vos emplacements et appareils
no-lane-info = Ce système n’indique pas d’où viennent les lignes PCIe. Position fonctionne quand même.
cpu-lanes = Lignes CPU
no-chipset-link = La liaison du chipset avec le processeur n’est pas signalée sur ce système.
processor = Processeur
via-chipset = via le chipset
memory-direct = La mémoire communique directement avec le processeur, pas par des lignes PCIe
lanes = Lignes
back-empty = Rien sur le panneau arrière.
back-guess = Supposition d’après le type d’appareil. Sélectionnez-en un pour corriger.
front-empty = Rien n’est marqué en façade. Sélectionnez un appareil et choisissez Avant.
placement-saved = Défini par vous. Enregistré sur cet ordinateur.
placement-board = Emplacements, M.2, mémoire et connecteurs internes.
where-connected = Où est-il branché ?
placement-windows = Une supposition : Windows signale la plupart des ports comme arrière, même les internes.
placement-guess = Une supposition d’après ce que signale le système. Choisissez la bonne si elle est fausse.
no-board = Le micrologiciel ne décrit pas cette carte mère : il n’y a rien à dessiner.
back-panel = Panneau arrière
memory-unknown = Mémoire : non signalée
used-chipset = Occupé, sur les lignes du chipset
in-use = Occupé
free = Libre
no-sata-drives = SATA : aucun lecteur
unknown-link = liaison non signalée
front-tip = Appareils marqués en façade. Sélectionnez un appareil et choisissez Avant pour le déplacer ici.
lanes-cpu = Lignes du processeur
lanes-chipset = Lignes du chipset
below-best = Sous son maximum
drawing-note = Emplacements, ports et lignes viennent du micrologiciel et de l’arbre PCI ; les positions suivent une disposition ATX type, pas celle exacte de votre carte.
front-panel = Façade
on-board = Sur la carte mère
back = Arrière
front = Avant
lanes-of = x{ $used } sur { $total }
details-sentence = Cliquez pour les détails.
chipset-name = Chipset { $name }
chipset-lanes = x{ $width } vers le chipset
lanes-used = { $count } en usage
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }et { $other } sur l’USB et le SATA du chipset
    } · une liaison { $link } vers le processeur, environ { $speed } GB/s au total.
chipset-limit = Les appareils derrière le chipset pourraient utiliser x{ $requested } à eux tous, mais sa liaison avec le processeur est x{ $width }. Quand plusieurs sont actifs en même temps, ils se ralentissent.
lane-demand = x{ $requested } demandées sur une liaison x{ $width }
lane-capacity = x{ $requested } sur x{ $width }
cpu-lanes-used =
    { $count ->
        [one] { $count } ligne occupée
       *[other] { $count } lignes occupées
    }
cpu-link = liaison x{ $width } vers le CPU
usb-cpu = { count-devices } sur les contrôleurs USB du processeur
usb-chipset = { count-devices } sur les contrôleurs USB du chipset
count-drives =
    { $count ->
        [one] { $count } lecteur
       *[other] { $count } lecteurs
    }
chipset-shared-lanes = x{ $width } vers le chipset, partagées par { count-devices } demandant x{ $requested }
chipset-overview = chipset x{ $width }, partagé par { $count }
wireless-count =
    { $count ->
        [one] { $count } appareil Bluetooth est connecté sans câble.
       *[other] { $count } appareils Bluetooth sont connectés sans câble.
    }
plugged-back = Branché sur le panneau arrière
plugged-front = Branché en façade
plugged-board = Branché sur la carte mère
more-devices = { $count } de plus
count-free-ports =
    { $count ->
        [one] { $count } port libre
       *[other] { $count } ports libres
    }
cpu-targets = { $cpu } · lignes vers { count-devices } et le chipset
memory-usage = { $used } emplacements mémoire occupés sur { $total } : { $modules }
slot-tip = { $name } · emplacement { $kind } x{ $width } · { $description }
chipset-devices = Chipset { $name } · { $link } vers le CPU · { $count ->
        [one] { $count } appareil PCIe
       *[other] { $count } appareils PCIe
    } derrière
front-count = Façade : { $count }

## Issues

dropout = Coupure
speed = Vitesse
missing-driver-help = Aucun pilote installé. Recherchez l’ID matériel pour en trouver un.
slow-memory-help = La mémoire fonctionne sous sa vitesse nominale. Certaines cartes mères la réduisent avec davantage de barrettes ; sinon, vérifiez les réglages mémoire dans le BIOS (XMP ou EXPO).
slow-chipset-help = L’emplacement lui donne moins de lignes que l’appareil ne peut en utiliser, et il est derrière le chipset : il partage donc aussi l’unique liaison du chipset avec le processeur avec tous les autres appareils. Un emplacement câblé au processeur lui donnerait toutes ses lignes : consultez le manuel de la carte mère pour savoir lesquels le sont.
slow-pcie-help = L’emplacement lui donne moins de lignes que l’appareil ne peut en utiliser. Beaucoup de cartes mères câblent certains emplacements M.2 et PCIe en x1 ou x2, ou partagent des lignes entre emplacements : cherchez dans le manuel un emplacement à pleine vitesse.
slow-generation-help = Il a toutes ses lignes, mais avec une génération PCIe plus ancienne ({ $running } au lieu de { $capable }). Soit l’emplacement est d’un type plus ancien, ce qui est courant derrière le chipset, soit la liaison s’est établie plus lentement que prévu. Consultez le manuel de la carte mère pour un emplacement plus rapide ; si celui-ci devrait l’être, réinsérez l’appareil et vérifiez la vitesse PCIe de l’emplacement dans le BIOS.
slow-port-help = La limite vient du port ou de l’emplacement. Essayez-en un plus rapide.
slow-hub-help = Un hub plus lent se trouve entre le port et l’appareil. Branchez-le directement sur l’ordinateur.
slow-cable-help = Le port permet davantage : la limite vient probablement du câble ou d’un adaptateur.
slow-other-help = Un élément entre l’ordinateur et l’appareil garde la liaison plus lente que ce que peut l’appareil.
issue-hardware-id = ID matériel : { $id }
issue-device = Appareil : { $model }
ratio-gbps = { $running } sur { $capable } Gbps
ratio-pcie = { $running } au lieu de { $capable }
ratio = { $running } sur { $capable }
dropout-times =
    { $count ->
        [one] { $count } fois
       *[other] { $count } fois
    }
issue-dropout = { $device } : coupé { dropout-times } aujourd’hui
dropout-help = Coupé { dropout-times } aujourd’hui, revenu la dernière fois après { $gap } s. Souvent un câble mal enfoncé, un port usé ou un port qui ne fournit pas assez de courant.
issue-driver = { $device } n’a pas de pilote
issue-problem = { $device } signale un problème (code { $code })
problem-part-help = Windows signale le code d’erreur { $code } sur { $part }, une partie de cet appareil ; le reste peut fonctionner normalement. Ouvrez le Gestionnaire de périphériques pour les détails.
problem-help = Windows signale le code d’erreur { $code }. Ouvrez le Gestionnaire de périphériques pour les détails.
issue-speed = { $device } fonctionne à { $ratio }
slow-refresh-help = L’écran peut s’actualiser { $maximum } fois par seconde à cette résolution, mais il est réglé sur { $running }. Choisissez { $capable } dans les réglages d’affichage (Windows : Paramètres › Système › Affichage › Affichage avancé ; macOS : Réglages Système › Moniteurs). Les portables peuvent la réduire sur batterie pour économiser l’énergie. Si la fréquence supérieure n’est pas proposée, la limite vient du câble ou du port.

## Drive health

healthy = Bon état
warning = Alerte
failing = Défaillant
not-reported = Non signalé
failing-help = Le lecteur indique lui-même qu’il est en train de tomber en panne. Copiez maintenant tout ce dont vous avez besoin, puis remplacez-le.
health-help = Le lecteur signale un problème le concernant (usure, blocs de réserve ou erreurs). Assurez-vous qu’il est sauvegardé et prévoyez de le remplacer.
worn-help = Les SSD sont prévus pour une quantité d’écriture définie. Au-delà de 100 %, beaucoup continuent de fonctionner, mais assurez-vous qu’il est sauvegardé.
hot-help = Les lecteurs chauds se ralentissent d’eux-mêmes. Un dissipateur sur un SSD M.2 ou plus de circulation d’air aide.
issue-failing = { $device } signale qu’il tombe en panne
issue-health = { $device } signale une alerte de santé
issue-wear = { $device } a consommé { $percent } % de sa durée de vie prévue
issue-hot = { $device } chauffe ({ $temperature } °C)

## Network links

no-link = Pas de câble ou pas de liaison
full-duplex = duplex intégral
half-duplex = semi-duplex
ethernet-min = les cartes filaires font au moins 1 Gbps
gigabit-help = Si votre routeur ou switch ne fait que 1 Gbps, c’est normal : la liaison fonctionne à la vitesse de l’extrémité la plus lente. Si l’autre extrémité est aussi plus rapide, vérifiez le câble (Cat 5e ou mieux pour 2.5 Gbps, Cat 6 pour 5 et 10 Gbps) et le réglage de vitesse du port.
network-speed-help = La liaison s’est établie plus lentement que ce que peut la carte. Causes habituelles : un câble ou une fiche abîmés, un vieux câble avec seulement deux de ses quatre paires câblées (Cat 5 ou câble plat), un port de switch ou de routeur plus lent ou réglé sur une vitesse fixe, ou une longue longueur avec un mauvais raccord. Essayez un autre câble et un autre port ; si la vitesse change, c’était ça.
half-duplex-help = En semi-duplex, la liaison ne peut pas émettre et recevoir en même temps, et les collisions la ralentissent. Cela arrive quand une extrémité est réglée sur une vitesse fixe et que l’autre négocie. Réglez la carte et le port du switch sur automatique, ou remplacez le câble.
wifi-errors-help = Des trames Wi-Fi échouent : interférences, distance ou canal encombré. Se rapprocher du point d’accès, ou le placer sur un canal moins encombré, aide généralement.
wired-errors-help = Des paquets arrivent abîmés (sommes de contrôle erronées, trames trop courtes). Sur une liaison filaire, c’est presque toujours le câble, une fiche ou le port à l’autre extrémité : essayez d’abord un autre câble, puis un autre port du switch.
weak-wifi-help = Un signal faible signifie des vitesses réduites et des coupures. Rapprochez-vous du point d’accès ou d’un nœud mesh, ou éloignez-vous du métal et des murs épais ; une connexion filaire est plus stable pour un ordinateur fixe.
channel = canal { $channel }
adapter-capable = capable de { $speed }
issue-network = { $device } se connecte à { $speed } ({ $capability })
issue-half-duplex = { $device } fonctionne en semi-duplex
issue-link-errors = { $device } : { $errors } erreurs sur sa liaison
issue-weak-wifi = { $device } a un signal Wi-Fi faible

## Speed notes

integrated-graphics = Intégré au processeur. Sa liaison PCIe est une connexion interne du processeur : elle n’occupe aucun emplacement ni aucune des lignes utilisées par votre carte graphique et vos lecteurs.
graphics-cards = Les cartes graphiques
network-adapters = Les cartes Wi-Fi et réseau
some-devices = Certains appareils
wifi-lanes-note = Utilise { $running } des { $capable } lignes PCIe prises en charge. Les connecteurs M.2 Wi-Fi ont généralement une ligne, et à partir de PCIe 3.0 une ligne transporte environ 7.9 Gbps, plus que ce que le Wi-Fi fournit en pratique. Rien à corriger.
network-lanes-note = Fonctionne à { $running }, sous les { $capable } pris en charge. Cela transporte encore environ { $carries } Gbps, assez pour un port réseau de { $needs }. Rien à corriger, sauf si la carte a plusieurs ports occupés en même temps.
laptop-link-note = Fonctionne à { $running } ; l’appareil lui-même prend en charge jusqu’à { $capable }. Sur un portable, le fabricant fixe le câblage de cette liaison : il n’y a pas d’autre emplacement où le déplacer. Rien à corriger.
older-slot-note = Fonctionne à { $running } ; prend en charge jusqu’à { $capable }. C’est normal quand l’emplacement est en PCIe { $slot }.0. Si la carte mère a aussi un emplacement PCIe { $best }.0, son manuel indique lequel.
idle-note = Fonctionne actuellement en PCIe { $running }.0 et peut monter jusqu’à { $capable }.0. { $devices } réduisent la vitesse de leur liaison quand il y a peu à faire, pour économiser l’énergie, et la relèvent sous charge. Rien à corriger.
idle-lanes-note = Fonctionne actuellement en { $running } et peut monter jusqu’à { $capable }. Les cartes graphiques peuvent réduire la vitesse de leur liaison et utiliser moins de lignes quand il y a peu à faire, puis remontent sous charge. Pour vérifier, appuyez sur F5 pendant qu’un jeu ou une application 3D tourne : si elle reste en x{ $lanes }, l’emplacement lui donne moins de lignes qu’elle ne peut en utiliser.
memory-rated-note = Fonctionne à { $running } MT/s, la vitesse de base de la { $generation }, mais sa référence ({ $part }) indique qu’elle est prévue pour { $rated } MT/s. Activez le profil mémoire dans le BIOS (XMP, ou EXPO sur les cartes AMD) pour atteindre sa vitesse nominale.
memory-base-note = Fonctionne à { $running } MT/s, la vitesse de base de la { $generation }. Beaucoup de kits sont prévus pour plus : l’étiquette l’indique, par exemple { $generation }-{ $example }. Si c’est le cas du vôtre, activez le profil mémoire dans le BIOS (XMP, ou EXPO sur les cartes AMD). Les portables et certaines cartes mères n’en proposent pas.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s par ligne
memory-clock = Horloge mémoire { $clock } MHz
refresh-rate =
    { $count ->
        [one] { $count } image par seconde
       *[other] { $count } images par seconde
    }

## System

motherboard = Carte mère
count-cores =
    { $count ->
        [one] { $count } cœur
       *[other] { $count } cœurs
    }
count-threads =
    { $count ->
        [one] { $count } thread
       *[other] { $count } threads
    }
cpu-socket = Socket CPU · { $socket }
cpu-processor = Processeur · { $socket }
count-slots =
    { $count ->
        [one] { $count } emplacement
       *[other] { $count } emplacements
    }
memory-unreported = Barrettes mémoire : non signalées par le micrologiciel.
unnamed-slot = emplacement
onboard-audio = Audio intégré · USB
onboard-audio-tip = La puce son de la carte mère, reliée à un port USB interne
built-in-cpu = Intégré au processeur
internal-no-lanes = Liaison interne · aucune ligne d’emplacement
memory-spec = { $kind } · { $used } sur { $total } emplacements · { $size } GB
memory-channels = { $count ->
        [one] { $count } canal
       *[other] { $count } canaux
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = Hub USB
internal-usb = USB interne
usb2-hub = Hub USB 2.0
serial-part = son port série
hid-part = son interface HID
audio-part = sa partie audio
usb-part = son interface USB
sata-controller = Contrôleur SATA
display-outputs = Sorties vidéo
controller-number = contrôleur { $number }
port-name = { $bus } · port { $number }
radio-on = Radio Bluetooth · sur { $transport }
device-part = sa partie { $class }
via = { $speed } · via { $receiver }
gpu-outputs = Sorties { $gpu }
hub = hub
internal-display = Écran intégré
internal = Intégré
radio = Radio Bluetooth
bus-number = bus { $number }
unnamed-usb = Appareil USB { $id }
unnamed-pci = Appareil PCI { $id }
memory-gb = { $size } GB de mémoire
graphics = Graphismes
network-adapter = Carte réseau
internal-drive = Lecteur intégré
drive = Lecteur
internal-ssd = SSD intégré
external-display = Écran externe
system-firmware = Micrologiciel système
unified-memory = Mémoire unifiée
usb-bus-number = Bus USB { $number }
drive-on = Lecteur { $bus }
usb-storage = { $speed } · stockage USB
radio-chip = Radio Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = L’appareil n’est plus connecté
eject-in-use = Windows n’a pas pu l’éjecter : quelque chose l’utilise encore. Fermez les fichiers ou fenêtres ouverts dessus et réessayez.
eject-in-use-by = Windows n’a pas pu l’éjecter : il est utilisé ({ $app }). Fermez les fichiers ou fenêtres ouverts dessus et réessayez.
eject-windows = Windows n’a pas pu l’éjecter (erreur { $code })
eject-mac = macOS n’a pas pu l’éjecter : { $error }
eject-linux = Éjection impossible : { $error }
health-admin = Température, usure et heures d’utilisation : Windows ne les montre qu’aux administrateurs
packages-read = Impossible de lire la liste des paquets du magasin de pilotes
unsupported-system = Plugged lit les appareils sous Windows, macOS et Linux ; ce système n’est pas pris en charge.
not-ejectable-disk = Ce n’est pas un disque que Plugged peut éjecter
diskutil-missing = diskutil n’est pas disponible
eject-unsupported = L’éjection sécurisée n’est pas disponible sur ce système
not-ejectable-drive = Ce n’est pas un lecteur que Plugged peut éjecter
udisks-missing = L’éjection sécurisée nécessite udisks (udisksctl), qui n’est pas installé
bluez-note = Les appareils Bluetooth jumelés ne sont pas listés : le service Bluetooth (BlueZ) ne répond pas.
memory-root = La lecture nécessite root (sudo plugged list)
usb-root = La vitesse maximale des appareils USB est estimée d’après leur version USB : la lire exactement nécessite root (sudo plugged).
health-root = Le rapport de santé du lecteur nécessite root : sudo smartctl -a
mac-no-bluetooth = Appareils Bluetooth : Informations système n’a fourni aucun rapport Bluetooth.
mac-unreported = Non signalé par macOS

faster-port-help = { $here } le fait fonctionner à { $running }. { $free } est libre et atteint { $speed } : branchez-le là. Si c’est un disque, éjectez-le d’abord.
issue-hub-power = { $device } : ses appareils peuvent demander { $asks } mA, mais il reçoit { $gets } mA
hub-power-help = Ce hub n’a pas d’alimentation propre : tout ce qui y est branché partage le courant d’un seul port. Des appareils peuvent se déconnecter quand tous consomment en même temps. Utilisez un hub alimenté, ou branchez un disque ou un chargeur sur l’ordinateur.
rear-usb = USB arrière
front-usb = USB avant
port-name-c = { $bus } · port USB-C { $number }
port-short = Port { $number }
port-short-c = Port USB-C { $number }
startup = Démarrage
settings-startup = Paramètres : Démarrage
start-at-login = Lancer à l’ouverture de session
start-at-login-help = S’ouvre dans la zone de notification, sans fenêtre : cliquez sur l’icône pour voir la fenêtre. Fermer la fenêtre quitte Plugged.
start-at-login-error = Modification impossible : { $error }
startup-store = Cette version ne peut pas s’ajouter aux applications de démarrage. Activez-la dans les paramètres de démarrage du système.
live-stats = Mesures en direct
settings-live-stats = Réglages : Mesures en direct
stats-show = Afficher les mesures dans la barre des tâches
stats-help = Se cache derrière les apps en plein écran et ne lit rien pendant ce temps. Tant que c'est activé, fermer la fenêtre laisse Plugged dans la zone de notification.
stats-items-help = Cliquez sur une valeur pour la modifier, faites-la glisser pour la déplacer. Les valeurs graphiques demandent une carte NVIDIA.
stats-upload = Envoi
stats-download = Réception
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = Température du GPU
stats-layout = Disposition
stats-two-rows = Deux lignes
stats-one-row = Une ligne
stats-colours = Couleurs
stats-plain = Sobres
stats-text = Taille du texte
stats-small = Petite
stats-medium = Moyenne
stats-large = Grande
stats-every = Actualiser toutes les
stats-task-manager = Un double-clic ouvre le Gestionnaire des tâches
sensor-update = Mettre à jour le capteur…
sensor-silent = Le capteur de Plugged est là, mais ne donne aucune température. Redémarrez Windows et vérifiez si un anti-triche bloque son pilote, PawnIO.
sensor-store = Pas encore de température du processeur : sous Windows, il faut un pilote, que la version du Microsoft Store n'ajoute pas. Elle l'affiche quand Argus, HWiNFO ou Core Temp est ouvert.
sensor-add = Ajouter le capteur de Plugged…
sensor-remove = Retirer le capteur
sensor-confirm = Ceci ajoute un petit service Windows qui lit seulement la température du processeur et, s'il manque, le pilote PawnIO, signé par Microsoft et téléchargé chez son auteur. Windows demande les droits d'administrateur une fois. Certains anti-triche, comme celui de FACEIT, peuvent bloquer ce pilote.
sensor-yes = Ajouter
sensor-no = Pas maintenant
sensor-working = En cours… Windows peut demander l'autorisation.
sensor-unsupported = Le capteur ne sait pas lire ce processeur : rien n'a été ajouté.
sensor-download = Impossible de télécharger le pilote. Vérifiez votre connexion et réessayez.
sensor-restart = Le pilote est installé. Redémarrez Windows, puis ajoutez de nouveau le capteur.
sensor-failed = Cela n'a pas fonctionné. Réessayez, ou redémarrez d'abord Windows.
stats-network = Débit réseau
stats-cpu-temp = Température du processeur
stats-vram = Mémoire graphique
stats-disk = Activité du disque
stats-bluetooth = Appareils Bluetooth
stats-drive-temp = Température du disque
stats-free = Espace libre
stats-arrived = Vient d'être connecté
stats-ping = Ping
preset-classic = Classique
preset-quiet = Discret
preset-meters = Jauges
preset-network = Réseau
preset-classic-plus = Classique Plus
preset-classic-mono = Classique monochrome
preset-colour-values = Valeurs en couleur
preset-classic-mini = Classique Mini
preset-columns = Colonnes
preset-colour-columns = Colonnes en couleur
preset-just-bars = Barres seules
preset-history-bars = Barres d'historique
preset-cpu-gpu = CPU + GPU
preset-up-down = Envoi + réception
preset-two-columns = Deux colonnes
preset-gpu-care = Suivi du GPU
preset-temperatures = Températures
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Classique + Bluetooth
preset-batteries = Batteries
stats-all-presets = Afficher tous les préréglages
stats-customise = Personnaliser…
stats-running = Exécution
stats-only = Uniquement les stats en direct
stats-only-help = À l'ouverture de session ou à la fermeture de la fenêtre, seule la partie dans la barre des tâches reste : pas d'icône de notification, d'alertes ni d'historique tant que vous n'ouvrez pas Plugged. Utilise moins de mémoire.
stats-remove = Retirer
stats-sooner = Avancer
stats-later = Reculer
stats-order = Ordre
stats-label = Libellé
stats-colour = Couleur
stats-own-colour = Couleur par défaut
stats-show-as = Afficher en
show-text = Texte
show-meter = Jauge
show-column = Colonne
show-bar = Barre
show-line = Courbe
show-history = Historique
stats-look = Apparence
stats-values = Valeurs
stats-tint-labels = Libellés
stats-tint-values = Valeurs
stats-font = Police
stats-font-fixed = Chasse fixe
stats-spacing = Espacement
stats-tight = Serré
stats-normal = Normal
stats-wide = Large
stats-align = Aligner les valeurs
stats-left = Gauche
stats-right = Droite
stats-units = Afficher les unités et les %
stats-names = Afficher le nom des appareils Bluetooth
stats-place = Emplacement et clics
stats-side = Côté de la barre des tâches
stats-side-help = À gauche, il faut Windows 11 avec les icônes au centre. Désactivez-y les widgets pour faire de la place.
stats-hover = Afficher les détails au survol
stats-hide = Masquer les stats en direct
stats-preset = Préréglage
stats-settings = Réglages des stats en direct
stats-task-manager-name = Gestionnaire des tâches
stats-source = Les températures viennent de { $app }.
stats-no-source = Pas encore de température du processeur : sous Windows, il faut un pilote pour la lire. Ajoutez le capteur de Plugged, ou lancez Argus, HWiNFO ou Core Temp.
ping-router = Routeur
ping-lost = Perdus
ping-server = Serveur
ping-every = Ping toutes les
ping-help = Envoie une petite requête à la fois, seulement quand les stats sont visibles. Le serveur voit votre adresse IP, comme tout site web.
ping-internet = Internet
ping-games = Jeux
ping-cloud = Régions cloud
ping-own = Le vôtre
ping-custom = Ma propre adresse
ping-valorant-region = Valorant, par région (estimation)
ping-valorant-entry = Valorant, point d'entrée le plus proche
ping-valorant-region-help = Le temps jusqu'à un centre de données Amazon dans cette ville, pas jusqu'à un serveur de match. Votre ping en match peut différer.
ping-valorant-entry-help = Le temps jusqu'à l'entrée du trafic de Valorant dans le réseau d'Amazon, près de chez vous : plus bas que votre ping en match.
ping-cloud-help = Le temps jusqu'au centre de données d'Amazon dans cette ville : un repère pour les jeux et applis hébergés là.
ping-valve-help = Le relais de Valve pour ce jeu. Son adresse vient de la liste publique de Valve, que Plugged lit à chaque démarrage du ping.
ping-loading = Mesure des plus proches…
ping-no-list = Impossible d'obtenir la liste de Valve
ping-address = Adresse
ping-address-help = Un nom comme play.example.com ou une adresse IP. Pas de lien ni de port. Appuyez sur Entrée quand c'est bon.
ping-confirm = Envoyer un ping à { $host } ? Il verra votre adresse IP. N'utilisez qu'un serveur à vous ou de confiance.
ping-confirm-yes = Utiliser ce serveur
ping-confirm-no = Ne pas l'utiliser
ping-refused-name = Ce n'est pas un nom de serveur complet ni une adresse IP.
ping-refused-plain = Seulement le nom ou le numéro : pas de lien, port, chemin ni espaces.
ping-refused-reserved = Impossible d'envoyer un ping à cette adresse : c'est celle de cet ordinateur ou elle est réservée.
startup-blocked = c'est désactivé dans Windows. Activez-le dans Paramètres › Applications › Démarrage.
on = Activé
density = Densité
density-dense = Dense
density-compact = Compacte
density-standard = Standard
density-help = La hauteur des lignes et des cartes.
group-ports = Regrouper les ports par emplacement
group-ports-help = Les cartes des ports USB sont placées sous des titres comme « USB arrière ». Désactivez pour une seule liste avec les noms complets, comme avant la 1.0.
group-ports-tip = Regrouper les ports par emplacement
ungroup-ports-tip = Afficher les ports en une seule liste
animations = Animations
animations-help = Système suit le réglage de réduction des animations de votre ordinateur.
quiet-hours = Heures calmes
quiet-times = De et à
quiet-help = Aucune notification pendant ces heures, selon l’horloge de cet ordinateur. Les problèmes s’affichent toujours dans Plugged.
keep-history = Conserver un historique des appareils
menu-show = Afficher les détails
menu-board = Afficher sur la carte mère
menu-search = Rechercher en ligne
copy-details = Copier les détails
copy-details-tip = Copier tout ce qui est affiché ici, sans numéros de série  Ctrl+C
copy-selected-details = Copier les détails de l’appareil sélectionné
unplug-title = Vous pouvez le débrancher
done = Terminé
ejected-event = Éjecté en toute sécurité
history-title = Historique, 30 derniers jours
history-note = Conservé uniquement sur cet ordinateur. Désactivez-le ou effacez-le dans les Paramètres.
other-ports = Autres connexions
sort-tip = Trier par cette colonne. Cliquez à nouveau pour inverser, une troisième fois pour l’ordre habituel.
find-or-run = Rechercher ou lancer une commande
shortcuts = Raccourcis clavier
shortcuts-short = Raccourcis
shortcuts-tip = Raccourcis clavier  ?
sc-palette = Commandes et appareils
sc-find = Rechercher
sc-scan = Analyser à nouveau
sc-views = Cartes, tableau, carte mère, arborescence
sc-step = Appareil précédent ou suivant
sc-controls = Passer d’une commande à l’autre
sc-panel = Panneau de détails
sc-copy-details = Copier les détails
sc-copy-id = Copier l’ID
sc-search = Rechercher en ligne
sc-settings = Paramètres
sc-close = Fermer un menu ou une fenêtre
sc-list = Afficher cette liste
