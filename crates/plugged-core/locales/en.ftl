# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = About Plugged
menu-settings = Settings...
quit = Quit Plugged
menu-view = View
cards = Cards
table = Table
board = Board
tree = Tree
command-palette = Command Palette
menu-scan = Scan for Hardware Changes
find = Find
menu-details = Details Panel
menu-theme = Dark or Light
no-vulkan = Plugged couldn't open its window: this system has no working Vulkan graphics driver. Install your distribution's Vulkan driver (Debian and Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel or nvidia-utils). The command works without it: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: could not start installing the update: { $error }

## Settings

appearance = Appearance
devices = Devices
notifications = Notifications
log-and-data = Log and data
fleet = Fleet
agents = AI agents
updates = Updates
no-home = no home folder
settings = Settings
close-esc = Close  Esc
settings-apply = Changes apply at once. Esc closes.
system = System
dark = Dark
light = Light
theme = Theme
theme-system-help = System follows your computer's light or dark setting.
accent = Accent
accent-help = Selection, links and toggled buttons. Status colours keep their meaning.
scale = UI scale
scale-help = Text, rows and icons grow or shrink together.
settings-panel = Show the detail panel (Ctrl+D)
settings-show-hidden = Show virtual and software devices
show-hidden-help = Software devices, virtual adapters and system plumbing. Hidden by default because they aren't plugged into anything.
update-check-help = Asks plugged.t21.dev and GitHub for the latest version. Sends nothing about you or your devices.
notify-problems = Notify me about dropouts and new problems
notify-help = Only while Plugged's window isn't the one in front: a drive dropping out, a slow or erroring link, a drive's health warning, a missing driver.
settings-data-help = The 30-day event log and dropouts are kept in events.json; settings, names and placements in settings.json. Nothing leaves this computer.
clear-history = Clear history
open-folder = Open the folder
settings-fleet-help = Many computers in one view: each puts its report in a folder they all reach. The Fleet tab lists them.
no-folder = No folder chosen
open-fleet = Open the Fleet tab
copied = Copied
copy = Copy
mcp-off = MCP server is off
mcp-waiting = MCP server is on, waiting for an AI app
mcp-switch-off = Turn off the MCP server
mcp-switch-on = Turn on the MCP server
mcp-restart = Restart MCP server
mcp-help = Lets AI apps (Claude Desktop, Claude Code, Cursor, VS Code…) ask Plugged what's connected, what's slow and why. Read-only: they can't change anything, and Plugged sends nothing over the network. Device IDs, which can hold serial numbers, stay out unless the app asks for them. Turning it off ends any session at once.
mcp-connect = Connect an AI app
mcp-connect-help = Switch the server on, then add it to the app once.
mcp-claude-terminal = Claude Code, in a terminal:
mcp-other-apps = Other apps, in their MCP settings:
skill-command = Or use the command (agent skill)
skill-help = Agents that run terminal commands can use the plugged command instead, on or off. Its skill file tells them how: Claude Code reads it from ~/.claude/skills/plugged/SKILL.md; other agents, wherever they keep skills or instructions.
skill-copy = Copy SKILL.md
skill-added = Added to Claude Code
skill-add = Add to Claude Code
skill-save = Saves the skill as ~/.claude/skills/plugged/SKILL.md
mcp-running = MCP server is running, used by { $apps }
blue = Blue
violet = Violet
emerald = Emerald
orange = Orange
pink = Pink
graphite = Graphite
language-name = English
language = Language
language-help = System uses your computer's display language when available.

## Command palette

problem = Problem
slow = Slow
actions = Actions
scan-hardware = Scan for hardware changes
show-cards = Show cards
show-table = Show table
show-board = Show board
show-tree = Show tree
go-issues = Go to Issues
go-log = Go to Log
go-fleet = Go to Fleet
dark-or-light = Dark or light
show-details = Show or hide the detail panel
search-selected = Search online for the selected device
copy-selected-id = Copy the selected device's ID
export-markdown = Export a Markdown report
export-json = Export a JSON report
export-csv = Export a CSV report
check-updates = Check for updates
go-leftovers = Go to Leftovers
settings-appearance = Settings: Appearance (theme)
settings-devices = Settings: Devices (virtual devices)
settings-updates = Settings: Updates
settings-notifications = Settings: Notifications
settings-data = Settings: Log and data
settings-fleet = Settings: Fleet
settings-agents = Settings: AI agents (MCP)
palette-find = Find a device, an action or a setting
no-match = Nothing matches.
palette-choose = Up and Down to choose
palette-run = Enter to run
eject-device = Safe eject: { $name }

## Event log

today = Today
yesterday = Yesterday
log-help = Connects, disconnects, dropouts, speed changes and scans. Kept for 30 days on this computer.
forget-events = Forgets every event and dropout
log-empty = Nothing yet. Plugging something in or out, a dropout, a speed change or a scan shows up here.
log-no-match = No events match the find box.
log-date = { $day } { $month ->
        [1] Jan
        [2] Feb
        [3] Mar
        [4] Apr
        [5] May
        [6] Jun
        [7] Jul
        [8] Aug
        [9] Sep
        [10] Oct
        [11] Nov
       *[12] Dec
    } { $year }
connected = Connected
disconnected = Disconnected
speed-changed = Speed changed
scan-event = Scan
scan-event-name = Scan for hardware changes
dropout-event = Gone for { $seconds } s, then came back by itself

## Tray menu

no-issues = No issues
recently-connected = Recently connected
tray-mcp-running = MCP server · running
tray-mcp-waiting = MCP server · on, no AI app connected
tray-mcp-off = Turn off MCP server
tray-mcp-on = Turn on MCP server
open-plugged = Open Plugged
tray-settings = Settings…
an-ai-app = an AI app
tray-devices = Plugged · { $count ->
        [one] 1 device
       *[other] { $count } devices
    }
tray-issues = Issues · { $count }
tray-all-issues = All { $count } issues…
tray-used-by = Used by { $app }
tray-has-issues = Plugged: there are issues

## About and updates

open-store = Open Microsoft Store
open-store-tip = Opens the Store's Downloads page, where its updates are
update-daily = Checks for a new version once a day.
update-off = Automatic checks are off.
checking-busy = Checking…
latest-version = This is the latest version.
checking = Checking
check-now = Check now
check-daily = Check for updates once a day
restart-now = Restart now
restart-tip = Quits Plugged, installs the update and opens it again
downloading = Downloading
downloading-tip = Downloading the update and checking it
install = Install
install-tip = Downloads the update and checks it; it goes in when Plugged quits
update-copied = Copied. Quit Plugged, then run it
download = Download
release-page-tip = Opens the release page in your browser
whats-new = What's new
changelog-tip = Opens the changelog on GitHub
skip = Skip
skip-tip = Skip this version: hides the title bar's Update button until a newer one
auto-install = Install updates automatically
about-summary = See what's plugged in, how it's connected, and whether it runs as fast as it can.
source = Source
licence = Licence
licence-name = AGPL-3.0-or-later, free and open source
privacy = Privacy
privacy-summary = No telemetry, no accounts
safety = Safety
safety-summary = Read-only: never changes drivers or hardware
report-issue = Report an issue
releases = Releases
privacy-policy = Privacy Policy
terms = Terms of Use
update-available = Version { $version } is out.
update-downloading = Downloading version { $version }…
update-ready = Version { $version } is ready. It installs when Plugged quits.
copy-cmd = Copy { $command }
copy-cmd-tip = Copies { $command } for a terminal
open-url = Opens { $url } in your browser
version = Version { $version }
store-hint = The Microsoft Store installs new versions by itself.
flatpak-hint = Your software centre installs new versions, or run: flatpak update
github-response = GitHub sent something unexpected
github-empty = GitHub has no release yet
website-response = The website sent something unexpected
update-check-failed = Couldn't check for updates. Check the connection and try again.
update-no-curl = Couldn't check for updates: curl isn't available
github-busy = GitHub is busy and asked Plugged to wait. Try again in an hour.
setup-hint = Downloads a new version, checks it and installs it when Plugged quits. Windows asks for administrator permission then.
portable-hint = Downloads a new version, checks it and puts it in this folder when Plugged quits.
install-hint = Downloads a new version, checks it and installs it when Plugged quits.
bad-version = The release's version number looks wrong
download-folder = Couldn't make a folder for the download
checksum-read = The release's checksums couldn't be read
checksum-failed = The download didn't match its checksum, so it wasn't installed
download-no-curl = Couldn't download (curl isn't available)
download-failed = The download failed. Check the connection and try again.
download-read = The download couldn't be read
update-folder = Couldn't make a folder for the update
update-no-tar = Couldn't unpack the update (tar isn't available)
unpack-failed = The update couldn't be unpacked
make-runnable = The update couldn't be made runnable
dmg-open = The disk image couldn't be opened
dmg-copy = The new version couldn't be copied out of the disk image
checksum-missing = The release has no checksum for { $name }

## Fleet

use-folder = Use this folder
unknown-time = time unknown
just-now = just now
fleet-title = All your computers in one place
fleet-help = Pick a folder every computer can reach: a network share, an NFS mount or a Syncthing folder. Each computer puts its report there, from this tab or with plugged report --json --to <folder> in a scheduled task, and this tab lists them all, worst first. There's no server and no account; nothing leaves a computer unless you turn it on there.
choose-folder = Choose a folder
reading = Reading...
refresh = Refresh
change-folder = Change folder
fleet-share = Put this computer's report here (updated whenever something is plugged in or out)
fleet-empty = No reports in this folder yet. Turn on the box above here and on each computer, or run plugged report --json --to <folder> there.
ok = OK
fleet-no-issues = No issues.
minutes-ago = { $count } min ago
hours-ago = { $count } h ago
days-ago =
    { $count ->
        [one] 1 day ago
       *[other] { $count } days ago
    }
count-problems =
    { $count ->
        [one] 1 problem
       *[other] { $count } problems
    }
count-warnings =
    { $count ->
        [one] 1 warning
       *[other] { $count } warnings
    }
count-devices =
    { $count ->
        [one] 1 device
       *[other] { $count } devices
    }
reported-by = Reported by Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Bluetooth settings
no-pairings = None. Every paired device is connected, or nothing is paired.
pairings-tip = Windows keeps a pairing until you remove it. In Settings › Bluetooth & devices › Devices, open the device's ⋯ menu › Remove device. To use it again, pair it again.
pairings-caution = Keyboards and mice. One that's only asleep may be the one you use, and pairing it again needs another way to type or click.
never-connected = never connected
leftovers-help = What Windows remembers but doesn't use now. Plugged never removes anything: copy a command and run it in Terminal (Admin), or in Device Manager choose View › Show hidden devices, then right-click › Uninstall device. Bluetooth pairings are removed in Settings.
device-manager = Device Manager
reading-short = Reading
reading-busy = Reading…
ghosts-safe = USB sticks, phones, mice, headsets and the like. If one comes back, Windows sets it up again.
ghosts-careful = Removing these can lose a setting: a network adapter's fixed IP, a drive's letter, a COM port number, a printer's setup.
ghosts-leave = Part of the computer or of Windows. Leave these alone.
copy-all-commands = Copy commands for all of these
copy-command = Copy command
packages-safe = No device uses these. If you plug in a device that needs one later, Windows Update or the maker's installer brings it back.
packages-careful = Only devices that aren't connected use these. Remove those devices first, or keep the package if they'll come back.
packages-leave = In use, or attached in ways Plugged can't see (extensions, audio effects, system parts). pnputil refuses ones in use anyway.
unknown-maker = Unknown maker
offline-pairings = Paired Bluetooth devices that aren't connected ({ $count })
last-connected = last connected { $date }
offline-devices = Devices that aren't connected ({ $count })
last-seen = last seen { $date }
driver-packages = Driver packages ({ $count })
care-safe = Safe to remove
care-caution = Remove with care
care-leave = Leave alone
package-unused = No device uses it
package-offline =
    { $count ->
        [one] Only 1 device that isn't connected
       *[other] Only { $count } devices that aren't connected
    }
package-used =
    { $count ->
        [one] In use by 1 connected device
       *[other] In use by { $count } connected devices
    }

## Devices

running-at = Running at
capable-of = Capable of
status = Status
no-driver = No driver
device = Device
problem-code = Code { $code }

## Filters

display = Display
memory = Memory
problems = Problems
free-ports = Free ports
filter-usb = Devices on USB
filter-usbc = Devices plugged into a USB-C port
filter-pcie = PCIe devices and slots: graphics cards, NVMe drives, network cards
filter-nvme = NVMe drives
filter-sata = SATA drives
filter-bluetooth = Bluetooth devices and radios
filter-display = Monitors and graphics
filter-memory = RAM modules
filter-system = The CPU and the BIOS or system firmware
filter-slow = Only links running slower than the device can go
filter-problems = Only devices with a missing driver, a problem code or a dropout
filter-free = USB ports, PCIe and M.2 slots and SATA ports with nothing plugged in
find-help = Type words, or narrow by field: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. A - in front leaves them out: -bus:bluetooth
find-placeholder = Find a device, port or issue
clear-esc = Clear  Esc
show-panel = Show the details panel  Ctrl+D
hide-panel = Hide the details panel  Ctrl+D
details = Details
back-to-devices = Back to the devices  Esc
more-views = More views
filter-tip = Show only some connections or states
filter = Filter
connection-filter = Connection: show any of these
state-filter = State: only devices that are
instead-of-devices = Instead of devices
clear-filters = Clear filters
range-count = { $shown } of { $total }
show-view = Show { $view } here
remove-filter = Remove the { $filter } filter

## Main window

disconnected-tip = not connected
click-details = click for details
kpi-slow = Devices running slower than they can · click to see the first one
kpi-dropout = Drives that disconnected on their own today · click to see one
kpi-driver = Missing drivers and devices the system reports a problem with · click to see the first one
kpi-no-drivers = Missing drivers and devices the system reports a problem with · none
reading-devices = Reading devices…
nothing-here = Nothing to show on this system yet
more = More
more-connections = More connections
cards-tip = Cards  Ctrl+1
table-tip = Table  Ctrl+2
board-tip = Board: lanes, slots and where things are plugged in  Ctrl+3
tree-tip = Tree: controller, port, device  Ctrl+4
scan-tip = Scan for hardware changes  F5
scanning = Scanning
scan = Scan
restart-update = Restart to update
update = Update
settings-tip = Settings  Ctrl+,
theme-system-tip = Dark or light (now following the system)  Ctrl+Shift+L
theme-tip = Dark or light  Ctrl+Shift+L
no-speeds = no link speeds reported
none = none
today-short = today
all-fine = all fine
nothing-connected = Nothing plugged in
nothing-matches = Nothing matches these filters.
off-short = off
bus = Bus
port = Port
off = Off
everything-ok = No issues. Everything runs at the speed it can.
no-matching-issues = No issues match the find box or filters.
copy-message = Copy message
copy-advice = Copy message and advice
new-issues = { $count } new issues
safe-to-unplug = { $name } can be unplugged now.
running-of = running at { $running } of { $capable }
running = running at { $speed }
reachable-ports = { $port } · free ports a person can reach
click-issue = { $title } · click to see it
full-speed = Full speed
slow-links = Slow links
dropouts = Dropouts
drivers = Drivers
kpi-devices = Devices connected now, and the ports they're on
kpi-full = Links running at the best speed the device can do
kpi-no-slow = Devices running slower than they can · none right now
kpi-no-dropouts = Drives that disconnected on their own today · none
update-ready-tip = Plugged { $version } is ready: restart now, or it installs when Plugged quits
update-out-tip = Plugged { $version } is out: see what's new
count-ports =
    { $count ->
        [one] 1 port
       *[other] { $count } ports
    }
nothing-found = Nothing matches “{ $query }”.

## Device details

select-device = Select a device to see how it's connected.
rename-help = Enter saves, Esc cancels. Empty goes back to the model's name.
rename-tip = Rename it (only in Plugged, on this computer)
paired-not-connected = Paired, but not connected right now.
lanes-from = Lanes from
slot = Slot
health = Health
type = Type
temperature = Temperature
used-for = Used for
link = Link
interface = Interface
signal = Signal
errors = Errors
standard = Standard
polling = Polling
removable = Removable
yes = Yes
vendor = Vendor
maker = Maker
driver = Driver
version-label = Version
date = Date
provider = Provider
none-installed = None installed
battery = Battery
last-known = last known
search-online-tip = Search online  Ctrl+Shift+G
choose-engine = Choose a search engine
eject-tip = Asks the system to finish writing and let go of the drive, as Safely Remove Hardware does
ejecting = Ejecting…
safe-eject = Safe eject
copy-id = Copy ID
system-information = System Information
windows-system-tip = Opens System Information, Windows' own report of the board, processor and BIOS
properties = Properties
device-properties-tip = Opens this device's Properties from Device Manager: drivers, events and settings
mac-system-tip = Opens System Information, macOS's own hardware report
copy-all = Copy all
wear = Wear
wear-percent = { $wear } % of rated life
link-errors = { $received } in, { $sent } out
power = Power
power-request = asks for { $current } mA
kind = Kind
search-online = Search online · { $engine }
searches-for = Searches for “{ $query }”.
copy-version-tip = Copy the version  Ctrl+Shift+C
copy-name-tip = Copy the name  Ctrl+Shift+C
copy-hardware-id-tip = Copy the hardware ID  Ctrl+Shift+C
copy-part-tip = Copy the part number  Ctrl+Shift+C
copy-device-id-tip = Copy the device ID  Ctrl+Shift+C
copy-id-tip = Copy the ID  Ctrl+Shift+C
raw-properties = Raw properties ({ $count })

## Export and status bar

export-md-note = to read or paste
export-json-note = every detail
export-csv-note = for a spreadsheet
export-tip = Save a report of every device and issue
export-ids = Include serial numbers
export-ids-tip = JSON only: adds the system's device IDs and raw properties, which can contain serial numbers
export = Export
scanning-busy = Scanning…
live-tip = Live: the system tells Plugged when something is plugged in or out
manual-tip = Manual: this system didn't let Plugged watch for changes, so press Scan (F5) after plugging something in
live = Live
manual = Manual
saved = Saved { $path }
save-error = Could not save { $path }: { $error }
scanned = Scanned { $time } · { $count ->
        [one] 1 change
       *[other] { $count } changes
    }
last-scan = Last scan { $time }
not-reported-count =
    { $count ->
        [one] 1 thing not reported
       *[other] { $count } things not reported
    }
report-title = Plugged report

## Connections

all = All
issues = Issues
log = Log
leftovers = Leftovers
not-connected = Not connected
built-in-audio = Built-in audio
built-in = { $bus } · built in
count-connected = { $count } connected
count-displays =
    { $count ->
        [one] 1 display
       *[other] { $count } displays
    }
free-usb =
    { $count ->
        [one] 1 free { $port } port
       *[other] { $count } free { $port } ports
    }
free-slot = The firmware lists { $slot } as empty
free-slot-source = The firmware lists { $slot } as empty · { $source }
free-sata = The { $chip } has { $ports } SATA ports and { $used ->
        [one] 1 drive uses
       *[other] { $used } drives use
    } them. A board can wire fewer ports than the chip has.

## Snapshot field names and device classes

storage = Storage
audio = Audio
network = Network
other = Other
input = Input
video-capture = Video capture
unknown = Unknown
hardware-id = Hardware ID
model = Model
part-number = Part number
size = Size
bank = Bank
socket = Socket
cores = Cores
performance-cores = Performance cores
efficiency-cores = Efficiency cores
threads = Threads
base-clock = Base clock
max-clock = Max clock
clock-speed = Clock speed
cache-l1 = L1 cache
cache-l2 = L2 cache
cache-l3 = L3 cache
firmware = Firmware
release-date = Release date
revision = Revision
chipset = Chipset
chipset-link = Chipset link
expansion-slots = Expansion slots
mode = Mode
modules = Modules
internal-link = Internal link
slot-link = Link to the slot
slot-link-unknown = Not reported by Windows for this card
built-in-label = Built in
left-battery = Left battery
right-battery = Right battery
case-battery = Case battery
computer = Computer
phone = Phone
access-point = Network access point
headset = Headset
speaker = Speaker
headphones = Headphones
car-audio = Car audio
portable-audio = Portable audio
video-device = Video device
audio-device = Audio device
keyboard = Keyboard
mouse = Mouse
keyboard-mouse = Keyboard and mouse
game-controller = Game controller
tablet = Drawing tablet
remote-control = Remote control
input-device = Input device
printer-camera = Printer or camera
wearable = Wearable
toy = Toy
health-device = Health device
instance-id = Instance ID
class = Class
enumerator = Enumerator
service = Service
location = Location
pcie-link = PCIe link
interfaces = Interfaces
bluetooth-classic = Bluetooth Classic

## Board

this-computer = This computer
lane-map = Lane map
lane-map-tip = Which devices get lanes from the CPU and which share the chipset's link
placement = Placement
placement-tip = Back panel, front panel or on the board
drawing = Drawing
drawing-tip = A drawing of a typical board with your slots and devices
no-lane-info = This system doesn't report where PCIe lanes come from. Placement still works.
cpu-lanes = CPU lanes
no-chipset-link = The chipset's link to the CPU isn't reported on this system.
processor = Processor
via-chipset = via chipset
memory-direct = Memory talks to the CPU directly, not over PCIe lanes
lanes = Lanes
back-empty = Nothing on the back panel.
back-guess = A guess from the device type. Select a device to correct it.
front-empty = Nothing marked as front yet. Select a device and choose Front.
placement-saved = Set by you. Saved on this computer.
placement-board = Slots, M.2, memory and internal headers.
where-connected = Where is it plugged in?
placement-windows = A guess: Windows reports most ports as rear, even internal ones.
placement-guess = A guess from what the system reports. Pick the right one if it's wrong.
no-board = The firmware doesn't describe this board, so there's nothing to draw.
back-panel = Back panel
memory-unknown = Memory: not reported
used-chipset = In use, on chipset lanes
in-use = In use
free = Free
no-sata-drives = SATA: no drives
unknown-link = link not reported
front-tip = Devices you marked as front panel. Select a device and choose Front to move it here.
lanes-cpu = Lanes from the CPU
lanes-chipset = Lanes from the chipset
below-best = Running below its best
drawing-note = Slots, ports and lanes come from the firmware and the PCI tree; positions follow a typical ATX layout, not your exact board.
front-panel = Front panel
on-board = On the board
back = Back
front = Front
lanes-of = x{ $used } of { $total }
details-sentence = Click for details.
chipset-name = { $name } chipset
chipset-lanes = x{ $width } to the chipset
lanes-used = { $count } in use
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }and { $other } on the chipset's USB and SATA
    } · one { $link } link to the CPU, about { $speed } GB/s in total.
chipset-limit = Devices behind the chipset could use x{ $requested } between them, but its link to the CPU is x{ $width }. When several are busy at once, they slow each other down.
lane-demand = x{ $requested } asked of an x{ $width } link
lane-capacity = x{ $requested } of x{ $width }
cpu-lanes-used =
    { $count ->
        [one] 1 lane in use
       *[other] { $count } lanes in use
    }
cpu-link = x{ $width } link to CPU
usb-cpu = { count-devices } on the CPU's USB controllers
usb-chipset = { count-devices } on the chipset's USB controllers
count-drives =
    { $count ->
        [one] 1 drive
       *[other] { $count } drives
    }
chipset-shared-lanes = x{ $width } to the chipset, shared by { count-devices } requesting x{ $requested }
chipset-overview = chipset x{ $width }, shared by { $count }
wireless-count =
    { $count ->
        [one] 1 Bluetooth device is connected without a cable.
       *[other] { $count } Bluetooth devices are connected without a cable.
    }
plugged-back = Plugged in on the back panel
plugged-front = Plugged in on the front panel
plugged-board = Plugged in on the board
more-devices = { $count } more
count-free-ports =
    { $count ->
        [one] 1 port free
       *[other] { $count } ports free
    }
cpu-targets = { $cpu } · lanes to { count-devices } and the chipset
memory-usage = { $used } of { $total } memory slots in use: { $modules }
slot-tip = { $name } · { $kind } x{ $width } slot · { $description }
chipset-devices = { $name } chipset · { $link } to the CPU · { $count ->
        [one] 1 PCIe device
       *[other] { $count } PCIe devices
    } behind it
front-count = Front panel: { $count }

## Issues

dropout = Dropout
faster-port-help = { $here } runs it at { $running }. { $free } is free and does { $speed }: move it there. If it's a drive, eject it first.
issue-hub-power = { $device }: its devices may ask for { $asks } mA, but it gets { $gets } mA
hub-power-help = This hub has no power supply of its own, so everything on it shares what one port gives. Devices can drop out when they all draw power at once. Use a hub with its own power supply, or move a drive or charger to the computer.
speed = Speed
missing-driver-help = No driver installed. Search the hardware ID to find one.
slow-memory-help = The memory runs below its rated speed. Some boards lower it with more modules installed; otherwise check the memory settings in the BIOS (XMP or EXPO).
slow-chipset-help = The slot gives it fewer lanes than the device can use, and it sits behind the chipset, so it also shares the chipset's one link to the CPU with every other device there. A slot wired to the CPU would give it all its lanes: check the motherboard manual for which ones are.
slow-pcie-help = The slot gives it fewer lanes than the device can use. Many boards wire some M.2 and PCIe slots for x1 or x2, or share lanes between slots: check the motherboard manual for a full-speed slot.
slow-generation-help = It has all its lanes, but at an older PCIe generation ({ $running } instead of { $capable }). Either the slot is an older type, which is common for slots behind the chipset, or the link came up slower than it should. Check the motherboard manual for a faster slot; if this one should be faster, reseat the device and look at the slot's PCIe speed in the BIOS.
slow-port-help = The port or slot is the limit. Try a faster one.
slow-hub-help = A slower hub sits between the port and the device. Plug it straight into the computer.
slow-cable-help = The port supports more, so the cable or an adapter is the likely limit.
slow-other-help = Something between the computer and the device keeps the link slower than the device can go.
issue-hardware-id = Hardware ID: { $id }
issue-device = Device: { $model }
ratio-gbps = { $running } of { $capable } Gbps
ratio-pcie = { $running } instead of { $capable }
ratio = { $running } of { $capable }
dropout-times =
    { $count ->
        [one] once
       *[other] { $count } times
    }
issue-dropout = { $device } dropped out { dropout-times } today
dropout-help = Dropped out { dropout-times } today, last back after { $gap } s. Often a loose cable, a worn port or a port that can't supply enough power.
issue-driver = { $device } has no driver
issue-problem = { $device } reports a problem (code { $code })
problem-part-help = Windows reports problem code { $code } on { $part }, one part of this device; the rest may work normally. Open Device Manager for details.
problem-help = Windows reports problem code { $code }. Open Device Manager for details.
issue-speed = { $device } runs at { $ratio }
slow-refresh-help = The display can refresh { $maximum } times a second at this resolution but is set to { $running }. Choose { $capable } in the display settings (Windows: Settings › System › Display › Advanced display; macOS: System Settings › Displays). Laptops may lower it on battery to save power. If the higher rate isn't offered, the cable or port is the limit.

## Drive health

healthy = Healthy
warning = Warning
failing = Failing
not-reported = Not reported
failing-help = The drive itself says it's failing. Copy anything you need from it now, then replace it.
health-help = The drive reports a problem with itself (wear, spare blocks or errors). Make sure it's backed up and plan to replace it.
worn-help = SSDs are rated for a set amount of writing. Past 100 % many keep working, but make sure it's backed up.
hot-help = Hot drives slow themselves down. A heatsink on an M.2 drive or more airflow over it helps.
issue-failing = { $device } reports that it's failing
issue-health = { $device } reports a health warning
issue-wear = { $device } has used { $percent } % of its rated life
issue-hot = { $device } runs hot ({ $temperature } °C)

## Network links

no-link = No cable or no link
full-duplex = full duplex
half-duplex = half duplex
ethernet-min = wired adapters do at least 1 Gbps
gigabit-help = If your router or switch only does 1 Gbps, this is expected: the link runs at the slower end's speed. If the other end is faster too, check the cable (Cat 5e or better for 2.5 Gbps, Cat 6 for 5 and 10 Gbps) and the port's speed setting.
network-speed-help = The link came up slower than the adapter can go. The usual causes: a damaged cable or plug, an old cable with only two of its four pairs wired (Cat 5 or a flat cable), a switch or router port that's slower or set to a fixed speed, or a long run with a bad joint. Try another cable and another port; if the speed changes, that was it.
half-duplex-help = Half duplex means the link can't send and receive at the same time, and collisions slow it down. It happens when one end is set to a fixed speed and the other negotiates. Set both the adapter and the switch port to automatic, or replace the cable.
wifi-errors-help = Wi-Fi frames are failing: interference, distance or a crowded channel. Moving closer to the access point, or putting the access point on a less crowded channel, usually helps.
wired-errors-help = Packets arrive damaged (bad checksums, short frames). On a wired link that's nearly always the cable, a plug, or the port at the other end: try another cable first, then another switch port.
weak-wifi-help = A weak signal means lower speeds and dropouts. Move closer to the access point or a mesh node, or away from metal and thick walls; a wired connection is steadier for a computer that stays put.
channel = channel { $channel }
adapter-capable = it can do { $speed }
issue-network = { $device } links at { $speed } ({ $capability })
issue-half-duplex = { $device } runs at half duplex
issue-link-errors = { $device } has { $errors } errors on its link
issue-weak-wifi = { $device } has a weak Wi-Fi signal

## Speed notes

integrated-graphics = Built into the CPU. Its PCIe link is the CPU's own internal connection: it takes no slot and none of the lanes your graphics card and drives use.
graphics-cards = Graphics cards
network-adapters = Wi-Fi and network adapters
some-devices = Some devices
wifi-lanes-note = Runs on { $running } of the { $capable } PCIe lanes it supports. M.2 Wi-Fi sockets usually have one lane, and at PCIe 3.0 or newer one lane carries about 7.9 Gbps, more than Wi-Fi delivers in practice. Nothing to fix.
network-lanes-note = Runs at { $running }, below the { $capable } it supports. That still carries about { $carries } Gbps, enough for a { $needs } network port. Nothing to fix, unless the card has several ports busy at once.
laptop-link-note = Runs at { $running }; the device itself supports up to { $capable }. In a laptop the maker sets how this link is wired, so there's no other slot to move it to. Nothing to fix.
older-slot-note = Runs at { $running }; it supports up to { $capable }. That's normal when the slot is PCIe { $slot }.0. If the motherboard also has a PCIe { $best }.0 slot, its manual says which one.
idle-note = Runs at PCIe { $running }.0 now and can go up to { $capable }.0. { $devices } lower their link speed when there's little to do, to save power, and raise it again under load. Nothing to fix.
idle-lanes-note = Runs at { $running } now and can go up to { $capable }. Graphics cards can lower their link speed and use fewer lanes when there's little to do, and go back up under load. To check, press F5 while a game or 3D app is running: if it's still x{ $lanes }, the slot gives it fewer lanes than it can use.
memory-rated-note = Runs at { $running } MT/s, the base speed of { $generation }, but its part number ({ $part }) says it's rated for { $rated } MT/s. Turn on the memory profile in the BIOS (XMP, or EXPO on AMD boards) to run it at its rated speed.
memory-base-note = Runs at { $running } MT/s, the base speed of { $generation }. Many kits are rated faster: the label says, as in { $generation }-{ $example }. If yours is, turn on the memory profile in the BIOS (XMP, or EXPO on AMD boards). Laptops and some boards don't offer one.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s per lane
memory-clock = { $clock } MHz memory clock
refresh-rate =
    { $count ->
        [one] 1 refresh a second
       *[other] { $count } refreshes a second
    }

## System

motherboard = Motherboard
count-cores =
    { $count ->
        [one] 1 core
       *[other] { $count } cores
    }
count-threads =
    { $count ->
        [one] 1 thread
       *[other] { $count } threads
    }
cpu-socket = CPU socket · { $socket }
cpu-processor = Processor · { $socket }
count-slots =
    { $count ->
        [one] 1 slot
       *[other] { $count } slots
    }
memory-unreported = Memory modules: not reported by the firmware.
unnamed-slot = slot
onboard-audio = Onboard audio · USB
onboard-audio-tip = The motherboard's sound chip, wired to an internal USB port
built-in-cpu = Built into the CPU
internal-no-lanes = Internal link · takes no slot lanes
memory-spec = { $kind } · { $used } of { $total } slots · { $size } GB
memory-channels = { $count ->
        [one] 1 channel
       *[other] { $count } channels
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB hub
rear-usb = Rear USB
front-usb = Front USB
port-name-c = { $bus } · USB-C port { $number }
port-short = Port { $number }
port-short-c = USB-C port { $number }
internal-usb = Internal USB
usb2-hub = USB 2.0 hub
serial-part = its serial port
hid-part = its HID interface
audio-part = its audio part
usb-part = its USB interface
sata-controller = SATA controller
display-outputs = Display outputs
controller-number = controller { $number }
port-name = { $bus } · port { $number }
radio-on = Bluetooth radio · on { $transport }
device-part = its { $class } part
via = { $speed } · via { $receiver }
gpu-outputs = { $gpu } outputs
hub = hub
internal-display = Built-in display
internal = Built-in
radio = Bluetooth radio
bus-number = bus { $number }
unnamed-usb = USB device { $id }
unnamed-pci = PCI device { $id }
memory-gb = { $size } GB memory
graphics = Graphics
network-adapter = Network adapter
internal-drive = Built-in drive
drive = Drive
internal-ssd = Built-in SSD
external-display = External display
system-firmware = System firmware
unified-memory = Unified memory
usb-bus-number = USB bus { $number }
drive-on = { $bus } drive
usb-storage = { $speed } · USB storage
radio-chip = Bluetooth radio · { $chip }

## Safe eject and probe errors

eject-disconnected = The device isn't connected any more
eject-in-use = Windows couldn't eject it: something is still using it. Close any files or windows on it and try again.
eject-in-use-by = Windows couldn't eject it: it's in use ({ $app }). Close any files or windows on it and try again.
eject-windows = Windows couldn't eject it (error { $code })
eject-mac = macOS couldn't eject it: { $error }
eject-linux = Couldn't eject it: { $error }
health-admin = Temperature, wear and hours of use: Windows only shows them to administrators
packages-read = Couldn't read the driver store's list of packages
unsupported-system = Plugged reads devices on Windows, macOS and Linux; this system isn't supported.
not-ejectable-disk = Not a disk Plugged can eject
diskutil-missing = diskutil isn't available
eject-unsupported = Safe eject isn't available on this system
not-ejectable-drive = Not a drive Plugged can eject
udisks-missing = Safe eject needs udisks (udisksctl), which isn't installed
bluez-note = Paired Bluetooth devices aren't listed: the Bluetooth service (BlueZ) isn't answering.
memory-root = Needs root to read (sudo plugged list)
usb-root = USB devices' top speeds are estimated from their USB version: reading them exactly needs root (sudo plugged).
health-root = The drive's health report needs root: sudo smartctl -a
mac-no-bluetooth = Bluetooth devices: System Information gave no Bluetooth report.
mac-unreported = Not reported by macOS

## Settings: startup, density, animations, quiet hours, history

startup = Startup
settings-startup = Settings: Startup
start-at-login = Start when I sign in
start-at-login-help = Opens in the tray, without a window: click its icon to see the window. Closing the window quits Plugged.
start-at-login-error = Couldn't change this: { $error }
startup-store = This copy can't add itself to your sign-in apps. Turn it on in your system's startup settings instead.
live-stats = Live stats
settings-live-stats = Settings: Live stats
stats-show = Show live stats in the taskbar
stats-help = Hides behind full-screen apps and stops reading while hidden. While it's on, closing the window keeps Plugged in the tray.
stats-items-help = Click a value to change it, drag it to move it. Graphics values need an NVIDIA card.
stats-upload = Upload
stats-download = Download
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU temperature
stats-layout = Layout
stats-two-rows = Two rows
stats-one-row = One row
stats-colours = Colours
stats-plain = Plain
stats-text = Text size
stats-small = Small
stats-medium = Medium
stats-large = Large
stats-every = Update every
stats-task-manager = Double-click opens Task Manager
sensor-update = Update the sensor…
sensor-silent = Plugged's sensor is there, but no temperature comes from it. Restart Windows, and check whether an anti-cheat blocks its driver, PawnIO.
sensor-store = No CPU temperature yet: on Windows, reading it takes a driver, which the Microsoft Store version doesn't add. It shows the temperature when Argus, HWiNFO or Core Temp is running.
sensor-add = Add Plugged's sensor…
sensor-remove = Remove the sensor
sensor-confirm = This adds a small Windows service that only reads the CPU temperature, and the PawnIO driver, signed by Microsoft and downloaded from its author, if it isn't there yet. Windows asks for administrator rights once. Some anti-cheats, such as FACEIT's, may block that driver.
sensor-yes = Add it
sensor-no = Not now
sensor-working = Working… Windows may ask for permission.
sensor-unsupported = The sensor can't read this processor, so nothing was added.
sensor-download = The driver couldn't be downloaded. Check your connection and try again.
sensor-restart = The driver is installed. Restart Windows, then add the sensor again.
sensor-failed = That didn't work. Try again, or restart Windows first.
stats-network = Network speed
stats-cpu-temp = CPU temperature
stats-vram = Graphics memory
stats-disk = Disk activity
stats-bluetooth = Bluetooth devices
stats-drive-temp = Drive temperature
stats-free = Free space
stats-arrived = Just connected
stats-ping = Ping
preset-classic = Classic
preset-quiet = Quiet
preset-meters = Meters
preset-network = Network
preset-classic-plus = Classic Plus
preset-classic-mono = Classic Mono
preset-colour-values = Colour Values
preset-classic-mini = Classic Mini
preset-columns = Columns
preset-colour-columns = Colour Columns
preset-just-bars = Just Bars
preset-history-bars = History Bars
preset-cpu-gpu = CPU + GPU
preset-up-down = Upload + download
preset-two-columns = Two Columns
preset-gpu-care = GPU Care
preset-temperatures = Temperatures
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Classic + Bluetooth
preset-batteries = Batteries
stats-all-presets = Show all presets
stats-customise = Customise…
stats-running = Running
stats-only = Only the live stats
stats-only-help = When you sign in or close the window, only the taskbar part stays: no tray icon, device alerts or history until you open Plugged. Uses less memory.
stats-remove = Remove
stats-sooner = Move earlier
stats-later = Move later
stats-order = Order
stats-label = Label
stats-colour = Colour
stats-own-colour = Default colour
stats-show-as = Show as
show-text = Text
show-meter = Meter
show-column = Column
show-bar = Bar
show-line = Graph
show-history = History
stats-look = Look
stats-values = Values
stats-tint-labels = Labels
stats-tint-values = Values
stats-font = Font
stats-font-fixed = Fixed width
stats-spacing = Spacing
stats-tight = Tight
stats-normal = Normal
stats-wide = Wide
stats-align = Align values
stats-left = Left
stats-right = Right
stats-units = Show units and % signs
stats-names = Show the names of Bluetooth devices
stats-place = Place and clicks
stats-side = Side of the taskbar
stats-side-help = Left needs Windows 11 with its icons in the middle. Turn off Widgets there to make room.
stats-hover = Show details when I point at it
stats-hide = Hide live stats
stats-preset = Preset
stats-settings = Live stats settings
stats-task-manager-name = Task Manager
stats-source = Temperatures come from { $app }.
stats-no-source = No CPU temperature yet: on Windows, reading it takes a driver. Add Plugged's own sensor, or run Argus, HWiNFO or Core Temp.
ping-router = Router
ping-lost = Lost
ping-server = Server
ping-every = Ping every
ping-help = Sends one small request at a time, only while the live stats can be seen. The server sees your IP address, as with any website.
ping-internet = Internet
ping-games = Games
ping-cloud = Cloud regions
ping-own = Your own
ping-custom = My own address
ping-valorant-region = Valorant, by region (estimate)
ping-valorant-entry = Valorant, nearest entry point
ping-valorant-region-help = The time to an Amazon data centre in that city, not to a match server. Your ping in a match can differ.
ping-valorant-entry-help = The time to where Valorant's traffic enters Amazon's network, close to you: lower than your ping in a match.
ping-cloud-help = The time to Amazon's data centre in that city: a rough guide for games and apps hosted there.
ping-valve-help = Valve's own relay for this game. Its address comes from Valve's public list, which Plugged reads each time the ping starts.
ping-loading = Measuring the nearest…
ping-no-list = Couldn't get Valve's list
ping-address = Address
ping-address-help = A name such as play.example.com, or an IP address. No links or port numbers. Press Enter when it's right.
ping-confirm = Ping { $host }? It will see your IP address. Only use a server that's yours or that you trust.
ping-confirm-yes = Use this server
ping-confirm-no = Don't use it
ping-refused-name = That isn't a full server name or IP address.
ping-refused-plain = Only the name or number: no link, port, path or spaces.
ping-refused-reserved = That address can't be pinged: it's this computer's own or a reserved one.
startup-blocked = it's turned off in Windows. Turn it on in Settings › Apps › Startup.
on = On
density = Density
density-dense = Dense
density-compact = Compact
density-standard = Standard
density-help = How tall rows and cards are.
group-ports = Group ports by place
group-ports-help = Cards for USB ports sit under headings such as “Rear USB”. Turn it off for one list with full port names, as before 1.0.
group-ports-tip = Group ports by place
ungroup-ports-tip = Show ports as one list
animations = Animations
animations-help = System follows your computer's own reduced-motion setting.
quiet-hours = Quiet hours
quiet-times = From and until
quiet-help = No notifications during these hours, by this computer's clock. Issues still show in Plugged.
keep-history = Keep a history of devices

## Device menu, issues, history, safe to unplug

menu-show = Show details
menu-board = Show on the board
menu-search = Search online
copy-details = Copy details
copy-details-tip = Copy everything shown here, without serial numbers  Ctrl+C
copy-selected-details = Copy the selected device's details
unplug-title = Safe to unplug
done = Done
ejected-event = Ejected safely
history-title = History, last 30 days
history-note = Kept only on this computer. Turn it off or clear it in Settings.
other-ports = Other connections
sort-tip = Sort by this column. Click again to reverse, a third time for the usual order.
find-or-run = Find or run a command

## Keyboard shortcuts

shortcuts = Keyboard shortcuts
shortcuts-short = Shortcuts
shortcuts-tip = Keyboard shortcuts  ?
sc-palette = Commands and devices
sc-find = Find
sc-scan = Scan again
sc-views = Cards, table, board, tree
sc-step = Previous or next device
sc-controls = Move between controls
sc-panel = Details panel
sc-copy-details = Copy details
sc-copy-id = Copy ID
sc-search = Search online
sc-settings = Settings
sc-close = Close a menu or sheet
sc-list = Show this list
