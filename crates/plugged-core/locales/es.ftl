# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Acerca de Plugged
menu-settings = Configuración…
quit = Salir de Plugged
menu-view = Ver
cards = Tarjetas
table = Tabla
board = Placa base
tree = Árbol
command-palette = Paleta de comandos
menu-scan = Buscar cambios de hardware
find = Buscar
menu-details = Panel de detalles
menu-theme = Oscuro o claro
no-vulkan = Plugged no pudo abrir su ventana: este sistema no tiene un controlador gráfico Vulkan que funcione. Instale el controlador Vulkan de su distribución (Debian y Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel o nvidia-utils). El comando funciona sin él: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: no se pudo iniciar la instalación de la actualización: { $error }

## Settings

appearance = Apariencia
devices = Dispositivos
notifications = Notificaciones
log-and-data = Registro y datos
fleet = Flota
agents = Agentes de IA
updates = Actualizaciones
no-home = sin carpeta personal
settings = Configuración
close-esc = Cerrar  Esc
settings-apply = Los cambios se aplican al instante. Esc cierra.
system = Sistema
dark = Oscuro
light = Claro
theme = Tema
theme-system-help = Sistema sigue el ajuste claro u oscuro del equipo.
accent = Color de acento
accent-help = Selección, enlaces y botones activados. Los colores de estado conservan su significado.
scale = Escala
scale-help = El texto, las filas y los iconos crecen o se reducen a la vez.
settings-panel = Mostrar el panel de detalles (Ctrl+D)
settings-show-hidden = Mostrar dispositivos virtuales y de software
show-hidden-help = Dispositivos de software, adaptadores virtuales y componentes internos del sistema. Se ocultan de forma predeterminada porque no están conectados a nada.
update-check-help = Consulta a plugged.t21.dev y GitHub cuál es la última versión. No envía nada sobre usted ni sus dispositivos.
notify-problems = Avisarme de desconexiones y problemas nuevos
notify-help = Solo cuando la ventana de Plugged no está en primer plano: una unidad que se desconecta, un enlace lento o con errores, un aviso de estado de una unidad, un controlador que falta.
settings-data-help = El registro de eventos de 30 días y las desconexiones se guardan en events.json; la configuración, los nombres y las ubicaciones, en settings.json. Nada sale de este equipo.
clear-history = Borrar historial
open-folder = Abrir la carpeta
settings-fleet-help = Muchos equipos en una sola vista: cada uno deja su informe en una carpeta accesible para todos. La pestaña Flota los muestra.
no-folder = Ninguna carpeta elegida
open-fleet = Abrir la pestaña Flota
copied = Copiado
copy = Copiar
mcp-off = El servidor MCP está apagado
mcp-waiting = El servidor MCP está activo, esperando una app de IA
mcp-switch-off = Desactivar el servidor MCP
mcp-switch-on = Activar el servidor MCP
mcp-restart = Reiniciar servidor MCP
mcp-help = Permite que las apps de IA (Claude Desktop, Claude Code, Cursor, VS Code…) pregunten a Plugged qué está conectado, qué va lento y por qué. Solo lectura: no pueden cambiar nada y Plugged no envía nada por la red. Los ID de dispositivo, que pueden contener números de serie, no se incluyen salvo que la app los pida. Al desactivarlo, todas las sesiones terminan al instante.
mcp-connect = Conectar una app de IA
mcp-connect-help = Active el servidor y añádalo a la app una vez.
mcp-claude-terminal = Claude Code, en un terminal:
mcp-other-apps = Otras apps, en sus ajustes de MCP:
skill-command = O use el comando (skill de agente)
skill-help = Los agentes que ejecutan comandos en el terminal pueden usar el comando plugged en su lugar, con el servidor activo o no. Su archivo de skill explica cómo: Claude Code lo lee de ~/.claude/skills/plugged/SKILL.md; otros agentes, de donde guarden sus skills o instrucciones.
skill-copy = Copiar SKILL.md
skill-added = Añadida a Claude Code
skill-add = Añadir a Claude Code
skill-save = Guarda la skill como ~/.claude/skills/plugged/SKILL.md
mcp-running = El servidor MCP está en marcha, en uso por { $apps }
blue = Azul
violet = Violeta
emerald = Esmeralda
orange = Naranja
pink = Rosa
graphite = Grafito
language-name = Español
language = Idioma
language-help = Sistema usa el idioma de pantalla del equipo cuando está disponible.

## Command palette

problem = Problema
slow = Lento
actions = Acciones
scan-hardware = Buscar cambios de hardware
show-cards = Mostrar tarjetas
show-table = Mostrar tabla
show-board = Mostrar placa base
show-tree = Mostrar árbol
go-issues = Ir a Problemas
go-log = Ir al Registro
go-fleet = Ir a Flota
dark-or-light = Oscuro o claro
show-details = Mostrar u ocultar el panel de detalles
search-selected = Buscar en línea el dispositivo seleccionado
copy-selected-id = Copiar el ID del dispositivo seleccionado
export-markdown = Exportar un informe Markdown
export-json = Exportar un informe JSON
export-csv = Exportar un informe CSV
check-updates = Buscar actualizaciones
go-leftovers = Ir a Restos
settings-appearance = Configuración: Apariencia (tema)
settings-devices = Configuración: Dispositivos (virtuales)
settings-updates = Configuración: Actualizaciones
settings-notifications = Configuración: Notificaciones
settings-data = Configuración: Registro y datos
settings-fleet = Configuración: Flota
settings-agents = Configuración: Agentes de IA (MCP)
palette-find = Buscar un dispositivo, una acción o un ajuste
no-match = No hay coincidencias.
palette-choose = Arriba y Abajo para elegir
palette-run = Enter para ejecutar
eject-device = Expulsar con seguridad: { $name }

## Event log

today = Hoy
yesterday = Ayer
log-help = Conexiones, desconexiones, caídas, cambios de velocidad y búsquedas. Se conservan 30 días en este equipo.
forget-events = Borra todos los eventos y caídas
log-empty = Todavía nada. Aquí aparecerá cuando conecte o desconecte algo, haya una caída, un cambio de velocidad o una búsqueda.
log-no-match = Ningún evento coincide con la búsqueda.
log-date = { $day } { $month ->
        [1] ene
        [2] feb
        [3] mar
        [4] abr
        [5] may
        [6] jun
        [7] jul
        [8] ago
        [9] sept
        [10] oct
        [11] nov
       *[12] dic
    } { $year }
connected = Conectado
disconnected = Desconectado
speed-changed = Velocidad cambiada
scan-event = Búsqueda
scan-event-name = Buscar cambios de hardware
dropout-event = Desapareció { $seconds } s y volvió solo

## Tray menu

no-issues = Sin problemas
recently-connected = Conectados recientemente
tray-mcp-running = Servidor MCP · en marcha
tray-mcp-waiting = Servidor MCP · activo, sin app de IA
tray-mcp-off = Desactivar servidor MCP
tray-mcp-on = Activar servidor MCP
open-plugged = Abrir Plugged
tray-settings = Configuración…
an-ai-app = una app de IA
tray-devices = Plugged · { $count ->
        [one] 1 dispositivo
       *[other] { $count } dispositivos
    }
tray-issues = Problemas · { $count }
tray-all-issues = Los { $count } problemas…
tray-used-by = En uso por { $app }
tray-has-issues = Plugged: hay problemas

## About and updates

open-store = Abrir Microsoft Store
open-store-tip = Abre la página Descargas de la Store, donde están sus actualizaciones
update-daily = Busca una versión nueva una vez al día.
update-off = La búsqueda automática está desactivada.
checking-busy = Buscando…
latest-version = Esta es la versión más reciente.
checking = Buscando
check-now = Buscar ahora
check-daily = Buscar actualizaciones una vez al día
restart-now = Reiniciar ahora
restart-tip = Cierra Plugged, instala la actualización y lo vuelve a abrir
downloading = Descargando
downloading-tip = Descargando la actualización y verificándola
install = Instalar
install-tip = Descarga la actualización y la verifica; se instala al salir de Plugged
update-copied = Copiado. Salga de Plugged y ejecútelo
download = Descargar
release-page-tip = Abre la página de la versión en el navegador
whats-new = Novedades
changelog-tip = Abre el registro de cambios en GitHub
skip = Omitir
skip-tip = Omitir esta versión: oculta el botón Actualizar de la barra de título hasta que haya otra más nueva
auto-install = Instalar actualizaciones automáticamente
about-summary = Vea qué está conectado, cómo está conectado y si funciona tan rápido como puede.
source = Código fuente
licence = Licencia
licence-name = AGPL-3.0-or-later, libre y de código abierto
privacy = Privacidad
privacy-summary = Sin telemetría ni cuentas
safety = Seguridad
safety-summary = Solo lectura: nunca cambia controladores ni hardware
report-issue = Informar de un problema
releases = Versiones
privacy-policy = Política de privacidad
terms = Condiciones de uso
update-available = Ya está disponible la versión { $version }.
update-downloading = Descargando la versión { $version }…
update-ready = La versión { $version } está lista. Se instala al salir de Plugged.
copy-cmd = Copiar { $command }
copy-cmd-tip = Copia { $command } para un terminal
open-url = Abre { $url } en el navegador
version = Versión { $version }
store-hint = Microsoft Store instala las versiones nuevas automáticamente.
flatpak-hint = Su centro de software instala las versiones nuevas, o ejecute: flatpak update
github-response = GitHub envió algo inesperado
github-empty = GitHub aún no tiene ninguna versión publicada
website-response = El sitio web envió algo inesperado
update-check-failed = No se pudieron buscar actualizaciones. Compruebe la conexión e inténtelo de nuevo.
update-no-curl = No se pudieron buscar actualizaciones: curl no está disponible
github-busy = GitHub está ocupado y pidió a Plugged que espere. Inténtelo de nuevo en una hora.
setup-hint = Descarga una versión nueva, la verifica y la instala al salir de Plugged. Entonces Windows pide permiso de administrador.
portable-hint = Descarga una versión nueva, la verifica y la pone en esta carpeta al salir de Plugged.
install-hint = Descarga una versión nueva, la verifica y la instala al salir de Plugged.
bad-version = El número de versión publicado parece incorrecto
download-folder = No se pudo crear una carpeta para la descarga
checksum-read = No se pudieron leer las sumas de verificación de la versión
checksum-failed = La descarga no coincidía con su suma de verificación, así que no se instaló
download-no-curl = No se pudo descargar (curl no está disponible)
download-failed = La descarga falló. Compruebe la conexión e inténtelo de nuevo.
download-read = No se pudo leer la descarga
update-folder = No se pudo crear una carpeta para la actualización
update-no-tar = No se pudo descomprimir la actualización (tar no está disponible)
unpack-failed = No se pudo descomprimir la actualización
make-runnable = No se pudo hacer ejecutable la actualización
dmg-open = No se pudo abrir la imagen de disco
dmg-copy = No se pudo copiar la versión nueva desde la imagen de disco
checksum-missing = La versión no tiene suma de verificación para { $name }

## Fleet

use-folder = Usar esta carpeta
unknown-time = hora desconocida
just-now = ahora mismo
fleet-title = Todos sus equipos en un solo lugar
fleet-help = Elija una carpeta accesible para todos los equipos: un recurso de red, un montaje NFS o una carpeta de Syncthing. Cada equipo deja allí su informe, desde esta pestaña o con plugged report --json --to <folder> en una tarea programada, y esta pestaña los muestra todos, los peores primero. No hay servidor ni cuenta; nada sale de un equipo si no lo activa en él.
choose-folder = Elegir una carpeta
reading = Leyendo…
refresh = Actualizar
change-folder = Cambiar carpeta
fleet-share = Guardar aquí el informe de este equipo (se actualiza al conectar o desconectar algo)
fleet-empty = Aún no hay informes en esta carpeta. Marque la casilla de arriba aquí y en cada equipo, o ejecute allí plugged report --json --to <folder>.
ok = OK
fleet-no-issues = Sin problemas.
minutes-ago = hace { $count } min
hours-ago = hace { $count } h
days-ago =
    { $count ->
        [one] hace 1 día
       *[other] hace { $count } días
    }
count-problems =
    { $count ->
        [one] 1 problema
       *[other] { $count } problemas
    }
count-warnings =
    { $count ->
        [one] 1 aviso
       *[other] { $count } avisos
    }
count-devices =
    { $count ->
        [one] 1 dispositivo
       *[other] { $count } dispositivos
    }
reported-by = Informado por Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Ajustes de Bluetooth
no-pairings = Ninguno. Todos los dispositivos emparejados están conectados, o no hay ninguno.
pairings-tip = Windows conserva un emparejamiento hasta que lo quite. En Configuración › Bluetooth y dispositivos › Dispositivos, abra el menú ⋯ del dispositivo › Quitar dispositivo. Para volver a usarlo, emparéjelo de nuevo.
pairings-caution = Teclados y ratones. Uno que solo esté en reposo puede ser el que usa, y para emparejarlo de nuevo necesitará otra forma de escribir o hacer clic.
never-connected = nunca conectado
leftovers-help = Lo que Windows recuerda pero no usa ahora. Plugged nunca quita nada: copie un comando y ejecútelo en Terminal (Administrador), o en el Administrador de dispositivos elija Ver › Mostrar dispositivos ocultos y haga clic derecho › Desinstalar el dispositivo. Los emparejamientos Bluetooth se quitan en Configuración.
device-manager = Administrador de dispositivos
reading-short = Leyendo
reading-busy = Leyendo…
ghosts-safe = Memorias USB, teléfonos, ratones, auriculares y similares. Si alguno vuelve, Windows lo configura otra vez.
ghosts-careful = Al quitarlos se puede perder un ajuste: la IP fija de un adaptador de red, la letra de una unidad, un número de puerto COM, la configuración de una impresora.
ghosts-leave = Parte del equipo o de Windows. No los toque.
copy-all-commands = Copiar los comandos de todos estos
copy-command = Copiar comando
packages-safe = Ningún dispositivo los usa. Si después conecta uno que necesite alguno, Windows Update o el instalador del fabricante lo recupera.
packages-careful = Solo los usan dispositivos no conectados. Quite antes esos dispositivos, o conserve el paquete si van a volver.
packages-leave = En uso, o vinculados de formas que Plugged no ve (extensiones, efectos de audio, partes del sistema). pnputil rechaza de todos modos los que están en uso.
unknown-maker = Fabricante desconocido
offline-pairings = Dispositivos Bluetooth emparejados y no conectados ({ $count })
last-connected = última conexión { $date }
offline-devices = Dispositivos no conectados ({ $count })
last-seen = visto por última vez { $date }
driver-packages = Paquetes de controladores ({ $count })
care-safe = Se puede quitar
care-caution = Quitar con cuidado
care-leave = No tocar
package-unused = Ningún dispositivo lo usa
package-offline =
    { $count ->
        [one] Solo 1 dispositivo no conectado
       *[other] Solo { $count } dispositivos no conectados
    }
package-used =
    { $count ->
        [one] En uso por 1 dispositivo conectado
       *[other] En uso por { $count } dispositivos conectados
    }

## Devices

running-at = Funciona a
capable-of = Capaz de
status = Estado
no-driver = Sin controlador
device = Dispositivo
problem-code = Código { $code }

## Filters

display = Pantalla
memory = Memoria
problems = Problemas
free-ports = Puertos libres
filter-usb = Dispositivos en USB
filter-usbc = Dispositivos conectados a un puerto USB-C
filter-pcie = Dispositivos y ranuras PCIe: tarjetas gráficas, unidades NVMe, tarjetas de red
filter-nvme = Unidades NVMe
filter-sata = Unidades SATA
filter-bluetooth = Dispositivos y radios Bluetooth
filter-display = Monitores y gráficos
filter-memory = Módulos de RAM
filter-system = La CPU y la BIOS o el firmware del sistema
filter-slow = Solo enlaces que van más lentos de lo que puede el dispositivo
filter-problems = Solo dispositivos sin controlador, con código de problema o con una caída
filter-free = Puertos USB, ranuras PCIe y M.2 y puertos SATA sin nada conectado
find-help = Escriba palabras o acote por campo: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Un - delante los excluye: -bus:bluetooth
find-placeholder = Dispositivo, puerto o problema
clear-esc = Borrar  Esc
show-panel = Mostrar el panel de detalles  Ctrl+D
hide-panel = Ocultar el panel de detalles  Ctrl+D
details = Detalles
back-to-devices = Volver a los dispositivos  Esc
more-views = Más vistas
filter-tip = Mostrar solo algunas conexiones o estados
filter = Filtrar
connection-filter = Conexión: mostrar cualquiera de estas
state-filter = Estado: solo dispositivos que estén
instead-of-devices = En lugar de los dispositivos
clear-filters = Quitar filtros
range-count = { $shown } de { $total }
show-view = Mostrar { $view } aquí
remove-filter = Quitar el filtro { $filter }

## Main window

disconnected-tip = no conectado
click-details = clic para ver detalles
kpi-slow = Dispositivos más lentos de lo que pueden · clic para ver el primero
kpi-dropout = Unidades que hoy se desconectaron solas · clic para ver una
kpi-driver = Controladores que faltan y dispositivos en los que el sistema indica un problema · clic para ver el primero
kpi-no-drivers = Controladores que faltan y dispositivos en los que el sistema indica un problema · ninguno
reading-devices = Leyendo dispositivos…
nothing-here = Aún no hay nada que mostrar en este sistema
more = Más
more-connections = Más conexiones
cards-tip = Tarjetas  Ctrl+1
table-tip = Tabla  Ctrl+2
board-tip = Placa base: líneas, ranuras y dónde está conectado cada cosa  Ctrl+3
tree-tip = Árbol: controladora, puerto, dispositivo  Ctrl+4
scan-tip = Buscar cambios de hardware  F5
scanning = Buscando
scan = Explorar
restart-update = Reiniciar y actualizar
update = Actualizar
settings-tip = Configuración  Ctrl+,
theme-system-tip = Oscuro o claro (ahora sigue al sistema)  Ctrl+Shift+L
theme-tip = Oscuro o claro  Ctrl+Shift+L
no-speeds = sin velocidades de enlace
none = ninguno
today-short = hoy
all-fine = todo bien
nothing-connected = Nada conectado
nothing-matches = Nada coincide con estos filtros.
off-short = no
bus = Bus
port = Puerto
off = Desactivado
everything-ok = Sin problemas. Todo funciona a la velocidad que puede.
no-matching-issues = Ningún problema coincide con la búsqueda o los filtros.
copy-message = Copiar mensaje
copy-advice = Copiar mensaje y consejo
new-issues = { $count } problemas nuevos
safe-to-unplug = Ya puede desconectar { $name }.
running-of = funciona a { $running } de { $capable }
running = funciona a { $speed }
reachable-ports = { $port } · puertos libres al alcance de una persona
click-issue = { $title } · clic para verlo
full-speed = Velocidad plena
slow-links = Enlaces lentos
dropouts = Caídas
drivers = Controladores
kpi-devices = Dispositivos conectados ahora y los puertos en que están
kpi-full = Enlaces a la mejor velocidad que admite el dispositivo
kpi-no-slow = Dispositivos más lentos de lo que pueden · ninguno ahora
kpi-no-dropouts = Unidades que hoy se desconectaron solas · ninguna
update-ready-tip = Plugged { $version } está listo: reinicie ahora, o se instala al salir de Plugged
update-out-tip = Ya está Plugged { $version }: vea las novedades
count-ports =
    { $count ->
        [one] 1 puerto
       *[other] { $count } puertos
    }
nothing-found = Nada coincide con «{ $query }».

## Device details

select-device = Seleccione un dispositivo para ver cómo está conectado.
rename-help = Enter guarda, Esc cancela. Si lo deja vacío, vuelve el nombre del modelo.
rename-tip = Cambiar nombre (solo en Plugged, en este equipo)
paired-not-connected = Emparejado, pero no conectado ahora.
lanes-from = Líneas de
slot = Ranura
health = Estado
type = Tipo
temperature = Temperatura
used-for = Uso
link = Enlace
interface = Interfaz
signal = Señal
errors = Errores
standard = Estándar
polling = Sondeo
removable = Extraíble
yes = Sí
vendor = Proveedor
maker = Fabricante
driver = Controlador
version-label = Versión
date = Fecha
provider = Proveedor
none-installed = Ninguno instalado
battery = Batería
last-known = último dato
search-online-tip = Buscar en línea  Ctrl+Shift+G
choose-engine = Elegir un buscador
eject-tip = Pide al sistema que termine de escribir y suelte la unidad, como Quitar hardware de forma segura
ejecting = Expulsando…
safe-eject = Expulsión segura
copy-id = Copiar ID
system-information = Información del sistema
windows-system-tip = Abre Información del sistema, el informe propio de Windows sobre placa, procesador y BIOS
properties = Propiedades
device-properties-tip = Abre las Propiedades de este dispositivo del Administrador de dispositivos: controladores, eventos y ajustes
mac-system-tip = Abre Información del Sistema, el informe de hardware propio de macOS
copy-all = Copiar todo
wear = Desgaste
wear-percent = { $wear } % de la vida nominal
link-errors = { $received } de entrada, { $sent } de salida
power = Energía
power-request = pide { $current } mA
kind = Clase
search-online = Buscar en línea · { $engine }
searches-for = Busca «{ $query }».
copy-version-tip = Copiar la versión  Ctrl+Shift+C
copy-name-tip = Copiar el nombre  Ctrl+Shift+C
copy-hardware-id-tip = Copiar el ID de hardware  Ctrl+Shift+C
copy-part-tip = Copiar el número de pieza  Ctrl+Shift+C
copy-device-id-tip = Copiar el ID del dispositivo  Ctrl+Shift+C
copy-id-tip = Copiar el ID  Ctrl+Shift+C
raw-properties = Propiedades sin procesar ({ $count })

## Export and status bar

export-md-note = para leer o pegar
export-json-note = todos los detalles
export-csv-note = para una hoja de cálculo
export-tip = Guardar un informe de todos los dispositivos y problemas
export-ids = Incluir números de serie
export-ids-tip = Solo JSON: añade los identificadores del sistema y las propiedades sin procesar, que pueden contener números de serie
export = Exportar
scanning-busy = Buscando…
live-tip = En vivo: el sistema avisa a Plugged cuando se conecta o desconecta algo
manual-tip = Manual: este sistema no dejó que Plugged vigilara los cambios; pulse Explorar (F5) después de conectar algo
live = En vivo
manual = Manual
saved = Guardado en { $path }
save-error = No se pudo guardar { $path }: { $error }
scanned = Explorado { $time } · { $count ->
        [one] 1 cambio
       *[other] { $count } cambios
    }
last-scan = Última búsqueda { $time }
not-reported-count =
    { $count ->
        [one] 1 dato no comunicado
       *[other] { $count } datos no comunicados
    }
report-title = Informe de Plugged

## Connections

all = Todo
issues = Problemas
log = Registro
leftovers = Restos
not-connected = No conectado
built-in-audio = Audio integrado
built-in = { $bus } · integrado
count-connected = { $count } conectados
count-displays =
    { $count ->
        [one] 1 pantalla
       *[other] { $count } pantallas
    }
free-usb =
    { $count ->
        [one] 1 puerto { $port } libre
       *[other] { $count } puertos { $port } libres
    }
free-slot = El firmware indica que { $slot } está vacía
free-slot-source = El firmware indica que { $slot } está vacía · { $source }
free-sata = El { $chip } tiene { $ports } puertos SATA y { $used ->
        [one] 1 unidad usa
       *[other] { $used } unidades usan
    } esos puertos. Una placa puede cablear menos puertos de los que tiene el chip.

## Snapshot field names and device classes

storage = Almacenamiento
audio = Audio
network = Red
other = Otros
input = Entrada
video-capture = Captura de vídeo
unknown = Desconocido
hardware-id = ID de hardware
model = Modelo
part-number = Número de pieza
size = Tamaño
bank = Banco
socket = Zócalo
cores = Núcleos
performance-cores = Núcleos de rendimiento
efficiency-cores = Núcleos de eficiencia
threads = Hilos
base-clock = Frecuencia base
max-clock = Frecuencia máxima
clock-speed = Frecuencia
cache-l1 = Caché L1
cache-l2 = Caché L2
cache-l3 = Caché L3
firmware = Firmware
release-date = Fecha de lanzamiento
revision = Revisión
chipset = Chipset
chipset-link = Enlace del chipset
expansion-slots = Ranuras de expansión
mode = Modo
modules = Módulos
internal-link = Enlace interno
slot-link = Enlace con la ranura
slot-link-unknown = Windows no lo indica para esta tarjeta
built-in-label = Integrado
left-battery = Batería izquierda
right-battery = Batería derecha
case-battery = Batería del estuche
computer = Equipo
phone = Teléfono
access-point = Punto de acceso de red
headset = Auriculares con micro
speaker = Altavoz
headphones = Auriculares
car-audio = Audio de coche
portable-audio = Audio portátil
video-device = Dispositivo de vídeo
audio-device = Dispositivo de audio
keyboard = Teclado
mouse = Ratón
keyboard-mouse = Teclado y ratón
game-controller = Mando de juego
tablet = Tableta gráfica
remote-control = Mando a distancia
input-device = Dispositivo de entrada
printer-camera = Impresora o cámara
wearable = Dispositivo ponible
toy = Juguete
health-device = Dispositivo de salud
instance-id = ID de instancia
class = Clase
enumerator = Enumerador
service = Servicio
location = Ubicación
pcie-link = Enlace PCIe
interfaces = Interfaces
bluetooth-classic = Bluetooth Classic

## Board

this-computer = Este equipo
lane-map = Mapa de líneas
lane-map-tip = Qué dispositivos reciben líneas de la CPU y cuáles comparten el enlace del chipset
placement = Ubicación
placement-tip = Panel trasero, panel frontal o en la placa
drawing = Dibujo
drawing-tip = Dibujo de una placa típica con sus ranuras y dispositivos
no-lane-info = Este sistema no indica de dónde vienen las líneas PCIe. Ubicación funciona igualmente.
cpu-lanes = Líneas de CPU
no-chipset-link = En este sistema no se informa del enlace del chipset con la CPU.
processor = Procesador
via-chipset = a través del chipset
memory-direct = La memoria habla directamente con la CPU, no por líneas PCIe
lanes = Líneas
back-empty = Nada en el panel trasero.
back-guess = Suposición según el tipo de dispositivo. Seleccione uno para corregirla.
front-empty = Nada marcado como frontal. Seleccione un dispositivo y elija Delante.
placement-saved = Definido por usted. Guardado en este equipo.
placement-board = Ranuras, M.2, memoria y conectores internos.
where-connected = ¿Dónde está conectado?
placement-windows = Es una suposición: Windows indica como traseros la mayoría de los puertos, incluso los internos.
placement-guess = Suposición a partir de lo que indica el sistema. Elija la correcta si no lo es.
no-board = El firmware no describe esta placa, así que no hay nada que dibujar.
back-panel = Panel trasero
memory-unknown = Memoria: no comunicada
used-chipset = En uso, en líneas del chipset
in-use = En uso
free = Libre
no-sata-drives = SATA: sin unidades
unknown-link = enlace no comunicado
front-tip = Dispositivos marcados como del panel frontal. Seleccione uno y elija Delante para moverlo aquí.
lanes-cpu = Líneas de la CPU
lanes-chipset = Líneas del chipset
below-best = Por debajo de su máximo
drawing-note = Las ranuras, puertos y líneas salen del firmware y del árbol PCI; las posiciones siguen un diseño ATX típico, no el de su placa exacta.
front-panel = Panel frontal
on-board = En la placa
back = Detrás
front = Delante
lanes-of = x{ $used } de { $total }
details-sentence = Haga clic para ver detalles.
chipset-name = Chipset { $name }
chipset-lanes = x{ $width } al chipset
lanes-used = { $count } en uso
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }y { $other } en el USB y SATA del chipset
    } · un enlace { $link } con la CPU, unos { $speed } GB/s en total.
chipset-limit = Los dispositivos tras el chipset podrían usar x{ $requested } entre todos, pero su enlace con la CPU es x{ $width }. Cuando varios trabajan a la vez, se frenan entre sí.
lane-demand = x{ $requested } pedidas en un enlace x{ $width }
lane-capacity = x{ $requested } de x{ $width }
cpu-lanes-used =
    { $count ->
        [one] 1 línea en uso
       *[other] { $count } líneas en uso
    }
cpu-link = enlace x{ $width } a la CPU
usb-cpu = { count-devices } en las controladoras USB de la CPU
usb-chipset = { count-devices } en las controladoras USB del chipset
count-drives =
    { $count ->
        [one] 1 unidad
       *[other] { $count } unidades
    }
chipset-shared-lanes = x{ $width } al chipset, compartidas por { count-devices } que piden x{ $requested }
chipset-overview = chipset x{ $width }, compartido por { $count }
wireless-count =
    { $count ->
        [one] 1 dispositivo Bluetooth está conectado sin cable.
       *[other] { $count } dispositivos Bluetooth están conectados sin cable.
    }
plugged-back = Conectado al panel trasero
plugged-front = Conectado al panel frontal
plugged-board = Conectado en la placa
more-devices = { $count } más
count-free-ports =
    { $count ->
        [one] 1 puerto libre
       *[other] { $count } puertos libres
    }
cpu-targets = { $cpu } · líneas a { count-devices } y al chipset
memory-usage = { $used } de { $total } ranuras de memoria en uso: { $modules }
slot-tip = { $name } · ranura { $kind } x{ $width } · { $description }
chipset-devices = Chipset { $name } · { $link } a la CPU · { $count ->
        [one] 1 dispositivo PCIe
       *[other] { $count } dispositivos PCIe
    } detrás
front-count = Panel frontal: { $count }

## Issues

dropout = Caída
speed = Velocidad
missing-driver-help = No hay controlador instalado. Busque el ID de hardware para encontrar uno.
slow-memory-help = La memoria funciona por debajo de su velocidad nominal. Algunas placas la reducen al instalar más módulos; si no, revise los ajustes de memoria en la BIOS (XMP o EXPO).
slow-chipset-help = La ranura le da menos líneas de las que el dispositivo puede usar y está tras el chipset, así que además comparte el único enlace del chipset con la CPU con todos los demás dispositivos. Una ranura conectada a la CPU le daría todas sus líneas: consulte el manual de la placa base para saber cuáles son.
slow-pcie-help = La ranura le da menos líneas de las que el dispositivo puede usar. Muchas placas cablean algunas ranuras M.2 y PCIe como x1 o x2, o comparten líneas entre ranuras: busque en el manual de la placa una ranura de velocidad plena.
slow-generation-help = Tiene todas sus líneas, pero con una generación PCIe más antigua ({ $running } en lugar de { $capable }). O la ranura es de un tipo más antiguo, algo habitual en las ranuras tras el chipset, o el enlace arrancó más lento de lo debido. Consulte en el manual de la placa si hay una ranura más rápida; si esta debería serlo, vuelva a insertar el dispositivo y revise la velocidad PCIe de la ranura en la BIOS.
slow-port-help = El límite es el puerto o la ranura. Pruebe uno más rápido.
slow-hub-help = Hay un hub más lento entre el puerto y el dispositivo. Conéctelo directamente al equipo.
slow-cable-help = El puerto admite más, así que el límite probable es el cable o un adaptador.
slow-other-help = Algo entre el equipo y el dispositivo mantiene el enlace más lento de lo que puede el dispositivo.
issue-hardware-id = ID de hardware: { $id }
issue-device = Dispositivo: { $model }
ratio-gbps = { $running } de { $capable } Gbps
ratio-pcie = { $running } en lugar de { $capable }
ratio = { $running } de { $capable }
dropout-times =
    { $count ->
        [one] una vez
       *[other] { $count } veces
    }
issue-dropout = { $device } se ha desconectado { dropout-times } hoy
dropout-help = Se desconectó { dropout-times } hoy; la última volvió tras { $gap } s. Suele ser un cable flojo, un puerto desgastado o un puerto que no da suficiente alimentación.
issue-driver = { $device } no tiene controlador
issue-problem = { $device } indica un problema (código { $code })
problem-part-help = Windows indica el código de problema { $code } en { $part }, una parte de este dispositivo; el resto puede funcionar con normalidad. Abra el Administrador de dispositivos para ver los detalles.
problem-help = Windows indica el código de problema { $code }. Abra el Administrador de dispositivos para ver los detalles.
issue-speed = { $device } funciona a { $ratio }
slow-refresh-help = La pantalla puede actualizarse { $maximum } veces por segundo con esta resolución, pero está configurada a { $running }. Elija { $capable } en la configuración de pantalla (Windows: Configuración › Sistema › Pantalla › Pantalla avanzada; macOS: Ajustes del Sistema › Pantallas). Los portátiles pueden reducirla con batería para ahorrar energía. Si no se ofrece la frecuencia más alta, el límite es el cable o el puerto.

## Drive health

healthy = Correcto
warning = Aviso
failing = Fallando
not-reported = No comunicado
failing-help = La propia unidad dice que está fallando. Copie ya lo que necesite de ella y después sustitúyala.
health-help = La unidad informa de un problema propio (desgaste, bloques de reserva o errores). Asegúrese de tener copia de seguridad y prevea sustituirla.
worn-help = Las SSD están diseñadas para una cantidad determinada de escritura. Pasado el 100 %, muchas siguen funcionando, pero asegúrese de tener copia de seguridad.
hot-help = Las unidades calientes reducen su velocidad. Ayuda un disipador en la unidad M.2 o más flujo de aire sobre ella.
issue-failing = { $device } indica que está fallando
issue-health = { $device } tiene un aviso de estado
issue-wear = { $device } ha usado el { $percent } % de su vida nominal
issue-hot = { $device } se calienta mucho ({ $temperature } °C)

## Network links

no-link = Sin cable o sin enlace
full-duplex = dúplex completo
half-duplex = semidúplex
ethernet-min = los adaptadores con cable dan al menos 1 Gbps
gigabit-help = Si su router o switch solo admite 1 Gbps, es lo esperado: el enlace va a la velocidad del extremo más lento. Si el otro extremo también es más rápido, revise el cable (Cat 5e o superior para 2.5 Gbps, Cat 6 para 5 y 10 Gbps) y el ajuste de velocidad del puerto.
network-speed-help = El enlace arrancó más lento de lo que puede el adaptador. Causas habituales: un cable o conector dañado, un cable antiguo con solo dos de sus cuatro pares conectados (Cat 5 o un cable plano), un puerto de switch o router más lento o fijado a una velocidad, o un tendido largo con un mal empalme. Pruebe otro cable y otro puerto; si la velocidad cambia, era eso.
half-duplex-help = Semidúplex significa que el enlace no puede enviar y recibir a la vez, y las colisiones lo frenan. Ocurre cuando un extremo tiene una velocidad fija y el otro negocia. Ponga en automático el adaptador y el puerto del switch, o cambie el cable.
wifi-errors-help = Fallan tramas Wi-Fi: interferencias, distancia o un canal saturado. Suele ayudar acercarse al punto de acceso o ponerlo en un canal menos saturado.
wired-errors-help = Llegan paquetes dañados (sumas de verificación erróneas, tramas cortas). En un enlace por cable casi siempre es el cable, un conector o el puerto del otro extremo: pruebe primero otro cable y luego otro puerto del switch.
weak-wifi-help = Una señal débil implica menos velocidad y cortes. Acérquese al punto de acceso o a un nodo mesh, o aléjese de metal y paredes gruesas; para un equipo que no se mueve, la conexión por cable es más estable.
channel = canal { $channel }
adapter-capable = puede llegar a { $speed }
issue-network = { $device } enlaza a { $speed } ({ $capability })
issue-half-duplex = { $device } funciona en semidúplex
issue-link-errors = { $device } tiene { $errors } errores en su enlace
issue-weak-wifi = { $device } tiene una señal Wi-Fi débil

## Speed notes

integrated-graphics = Integrados en la CPU. Su enlace PCIe es una conexión interna de la propia CPU: no ocupa ranura ni ninguna de las líneas que usan la tarjeta gráfica y las unidades.
graphics-cards = Las tarjetas gráficas
network-adapters = Los adaptadores Wi-Fi y de red
some-devices = Algunos dispositivos
wifi-lanes-note = Usa { $running } de las { $capable } líneas PCIe que admite. Los zócalos M.2 para Wi-Fi suelen tener una línea, y desde PCIe 3.0 una línea lleva unos 7.9 Gbps, más de lo que el Wi-Fi entrega en la práctica. No hay nada que arreglar.
network-lanes-note = Funciona a { $running }, por debajo de los { $capable } que admite. Aun así transporta unos { $carries } Gbps, suficiente para un puerto de red de { $needs }. No hay nada que arreglar, salvo que la tarjeta tenga varios puertos ocupados a la vez.
laptop-link-note = Funciona a { $running }; el dispositivo admite hasta { $capable }. En un portátil, el fabricante decide cómo se cablea este enlace, así que no hay otra ranura donde moverlo. No hay nada que arreglar.
older-slot-note = Funciona a { $running }; admite hasta { $capable }. Es normal si la ranura es PCIe { $slot }.0. Si la placa base también tiene una ranura PCIe { $best }.0, su manual indica cuál es.
idle-note = Ahora funciona a PCIe { $running }.0 y puede llegar a { $capable }.0. { $devices } reducen la velocidad del enlace cuando hay poco que hacer, para ahorrar energía, y la vuelven a subir con carga. No hay nada que arreglar.
idle-lanes-note = Ahora funciona a { $running } y puede llegar a { $capable }. Las tarjetas gráficas pueden reducir la velocidad del enlace y usar menos líneas cuando hay poco que hacer, y vuelven a subir con carga. Para comprobarlo, pulse F5 con un juego o una aplicación 3D en marcha: si sigue en x{ $lanes }, la ranura le da menos líneas de las que puede usar.
memory-rated-note = Funciona a { $running } MT/s, la velocidad base de { $generation }, pero su número de pieza ({ $part }) indica que admite { $rated } MT/s. Active el perfil de memoria en la BIOS (XMP, o EXPO en placas AMD) para que funcione a su velocidad nominal.
memory-base-note = Funciona a { $running } MT/s, la velocidad base de { $generation }. Muchos kits admiten más: lo indica la etiqueta, como en { $generation }-{ $example }. Si el suyo es así, active el perfil de memoria en la BIOS (XMP, o EXPO en placas AMD). Los portátiles y algunas placas no ofrecen ninguno.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s por línea
memory-clock = Reloj de memoria de { $clock } MHz
refresh-rate =
    { $count ->
        [one] 1 actualización por segundo
       *[other] { $count } actualizaciones por segundo
    }

## System

motherboard = Placa base
count-cores =
    { $count ->
        [one] 1 núcleo
       *[other] { $count } núcleos
    }
count-threads =
    { $count ->
        [one] 1 hilo
       *[other] { $count } hilos
    }
cpu-socket = Zócalo de CPU · { $socket }
cpu-processor = Procesador · { $socket }
count-slots =
    { $count ->
        [one] 1 ranura
       *[other] { $count } ranuras
    }
memory-unreported = Módulos de memoria: el firmware no los comunica.
unnamed-slot = ranura
onboard-audio = Audio de la placa · USB
onboard-audio-tip = El chip de sonido de la placa base, conectado a un puerto USB interno
built-in-cpu = Integrado en la CPU
internal-no-lanes = Enlace interno · no usa líneas de ranura
memory-spec = { $kind } · { $used } de { $total } ranuras · { $size } GB
memory-channels = { $count ->
        [one] 1 canal
       *[other] { $count } canales
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = Hub USB
internal-usb = USB interno
usb2-hub = Hub USB 2.0
serial-part = su puerto serie
hid-part = su interfaz HID
audio-part = su parte de audio
usb-part = su interfaz USB
sata-controller = Controladora SATA
display-outputs = Salidas de vídeo
controller-number = controladora { $number }
port-name = { $bus } · puerto { $number }
radio-on = Radio Bluetooth · en { $transport }
device-part = su parte { $class }
via = { $speed } · vía { $receiver }
gpu-outputs = Salidas de { $gpu }
hub = hub
internal-display = Pantalla integrada
internal = Integrado
radio = Radio Bluetooth
bus-number = bus { $number }
unnamed-usb = Dispositivo USB { $id }
unnamed-pci = Dispositivo PCI { $id }
memory-gb = { $size } GB de memoria
graphics = Gráficos
network-adapter = Adaptador de red
internal-drive = Unidad integrada
drive = Unidad
internal-ssd = SSD integrada
external-display = Pantalla externa
system-firmware = Firmware del sistema
unified-memory = Memoria unificada
usb-bus-number = Bus USB { $number }
drive-on = Unidad { $bus }
usb-storage = { $speed } · almacenamiento USB
radio-chip = Radio Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = El dispositivo ya no está conectado
eject-in-use = Windows no pudo expulsarlo: algo aún lo está usando. Cierre los archivos o ventanas que tenga abiertos en él e inténtelo de nuevo.
eject-in-use-by = Windows no pudo expulsarlo: está en uso ({ $app }). Cierre los archivos o ventanas que tenga abiertos en él e inténtelo de nuevo.
eject-windows = Windows no pudo expulsarlo (error { $code })
eject-mac = macOS no pudo expulsarlo: { $error }
eject-linux = No se pudo expulsar: { $error }
health-admin = Temperatura, desgaste y horas de uso: Windows solo los muestra a administradores
packages-read = No se pudo leer la lista de paquetes del almacén de controladores
unsupported-system = Plugged lee dispositivos en Windows, macOS y Linux; este sistema no es compatible.
not-ejectable-disk = No es un disco que Plugged pueda expulsar
diskutil-missing = diskutil no está disponible
eject-unsupported = La expulsión segura no está disponible en este sistema
not-ejectable-drive = No es una unidad que Plugged pueda expulsar
udisks-missing = La expulsión segura necesita udisks (udisksctl), que no está instalado
bluez-note = No se muestran los dispositivos Bluetooth emparejados: el servicio Bluetooth (BlueZ) no responde.
memory-root = Se necesita root para leerlo (sudo plugged list)
usb-root = La velocidad máxima de los dispositivos USB se estima por su versión USB: leerla con exactitud requiere root (sudo plugged).
health-root = El informe de estado de la unidad requiere root: sudo smartctl -a
mac-no-bluetooth = Dispositivos Bluetooth: Información del Sistema no dio ningún informe de Bluetooth.
mac-unreported = macOS no lo comunica

faster-port-help = { $here } lo hace funcionar a { $running }. { $free } está libre y alcanza { $speed }: conéctalo ahí. Si es una unidad, expúlsala antes.
issue-hub-power = { $device }: sus dispositivos pueden pedir { $asks } mA, pero recibe { $gets } mA
hub-power-help = Este hub no tiene alimentación propia, así que todo lo conectado comparte lo que da un solo puerto. Los dispositivos pueden caerse cuando todos consumen a la vez. Usa un hub con alimentación propia o conecta una unidad o un cargador directamente al equipo.
rear-usb = USB trasero
front-usb = USB frontal
port-name-c = { $bus } · puerto USB-C { $number }
port-short = Puerto { $number }
port-short-c = Puerto USB-C { $number }
startup = Inicio
settings-startup = Configuración: Inicio
start-at-login = Abrir al iniciar sesión
start-at-login-help = Se abre en la bandeja, sin ventana: haz clic en su icono para verla. Al cerrar la ventana se sale de Plugged.
start-at-login-error = No se pudo cambiar: { $error }
startup-store = Esta copia no puede añadirse a las aplicaciones de inicio. Actívala en la configuración de inicio del sistema.
live-stats = Datos en vivo
settings-live-stats = Ajustes: Datos en vivo
stats-show = Mostrar datos en vivo en la barra de tareas
stats-help = Se oculta tras las apps a pantalla completa y deja de leer mientras tanto. Mientras está activado, al cerrar la ventana Plugged sigue en la bandeja.
stats-items-help = Haz clic en un valor para cambiarlo o arrástralo para moverlo. Los valores gráficos necesitan una tarjeta NVIDIA.
stats-upload = Subida
stats-download = Bajada
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = Temperatura de la GPU
stats-layout = Disposición
stats-two-rows = Dos filas
stats-one-row = Una fila
stats-colours = Colores
stats-plain = Sencillos
stats-text = Tamaño del texto
stats-small = Pequeño
stats-medium = Mediano
stats-large = Grande
stats-every = Actualizar cada
stats-task-manager = Doble clic abre el Administrador de tareas
sensor-update = Actualizar el sensor…
sensor-silent = El sensor de Plugged está, pero no da ninguna temperatura. Reinicia Windows y comprueba si un antitrampas bloquea su controlador, PawnIO.
sensor-store = Aún no hay temperatura de la CPU: en Windows, leerla requiere un controlador, que la versión de Microsoft Store no añade. La muestra cuando Argus, HWiNFO o Core Temp está en marcha.
sensor-add = Añadir el sensor de Plugged…
sensor-remove = Quitar el sensor
sensor-confirm = Añade un pequeño servicio de Windows que solo lee la temperatura de la CPU y, si falta, el controlador PawnIO, firmado por Microsoft y descargado de su autor. Windows pide permisos de administrador una vez. Algunos antitrampas, como el de FACEIT, pueden bloquearlo.
sensor-yes = Añadir
sensor-no = Ahora no
sensor-working = En curso… Windows puede pedir permiso.
sensor-unsupported = El sensor no puede leer este procesador, así que no se añadió nada.
sensor-download = No se pudo descargar el controlador. Revisa tu conexión e inténtalo de nuevo.
sensor-restart = El controlador está instalado. Reinicia Windows y vuelve a añadir el sensor.
sensor-failed = No funcionó. Inténtalo de nuevo o reinicia Windows antes.
stats-network = Velocidad de red
stats-cpu-temp = Temperatura de la CPU
stats-vram = Memoria gráfica
stats-disk = Actividad del disco
stats-bluetooth = Dispositivos Bluetooth
stats-drive-temp = Temperatura de la unidad
stats-free = Espacio libre
stats-arrived = Recién conectado
stats-ping = Ping
preset-classic = Clásico
preset-quiet = Discreto
preset-meters = Medidores
preset-network = Red
preset-classic-plus = Clásico Plus
preset-classic-mono = Clásico monocromo
preset-colour-values = Valores en color
preset-classic-mini = Clásico Mini
preset-columns = Columnas
preset-colour-columns = Columnas en color
preset-just-bars = Solo barras
preset-history-bars = Barras de historial
preset-cpu-gpu = CPU + GPU
preset-up-down = Subida + bajada
preset-two-columns = Dos columnas
preset-gpu-care = Cuidado de la GPU
preset-temperatures = Temperaturas
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Clásico + Bluetooth
preset-batteries = Baterías
stats-all-presets = Ver todos los preajustes
stats-customise = Personalizar…
stats-running = Ejecución
stats-only = Solo las estadísticas en vivo
stats-only-help = Al iniciar sesión o cerrar la ventana solo queda la parte de la barra de tareas: sin icono en la bandeja, avisos de dispositivos ni historial hasta que abras Plugged. Usa menos memoria.
stats-remove = Quitar
stats-sooner = Mover antes
stats-later = Mover después
stats-order = Orden
stats-label = Etiqueta
stats-colour = Color
stats-own-colour = Color predeterminado
stats-show-as = Mostrar como
show-text = Texto
show-meter = Medidor
show-column = Columna
show-bar = Barra
show-line = Gráfico
show-history = Historial
stats-look = Aspecto
stats-values = Valores
stats-tint-labels = Etiquetas
stats-tint-values = Valores
stats-font = Fuente
stats-font-fixed = Ancho fijo
stats-spacing = Espaciado
stats-tight = Estrecho
stats-normal = Normal
stats-wide = Amplio
stats-align = Alinear valores
stats-left = Izquierda
stats-right = Derecha
stats-units = Mostrar unidades y signos %
stats-names = Mostrar los nombres de los dispositivos Bluetooth
stats-place = Lugar y clics
stats-side = Lado de la barra de tareas
stats-side-help = La izquierda requiere Windows 11 con los iconos centrados. Desactiva Widgets para hacer sitio.
stats-hover = Mostrar detalles al pasar el puntero
stats-hide = Ocultar estadísticas en vivo
stats-preset = Preajuste
stats-settings = Ajustes de estadísticas en vivo
stats-task-manager-name = Administrador de tareas
stats-source = Las temperaturas vienen de { $app }.
stats-no-source = Aún no hay temperatura de la CPU: en Windows, leerla requiere un controlador. Añade el sensor de Plugged o abre Argus, HWiNFO o Core Temp.
ping-router = Router
ping-lost = Perdidos
ping-server = Servidor
ping-every = Ping cada
ping-help = Envía una pequeña petición cada vez, solo mientras se ven las estadísticas. El servidor ve tu dirección IP, como cualquier sitio web.
ping-internet = Internet
ping-games = Juegos
ping-cloud = Regiones de la nube
ping-own = Propio
ping-custom = Mi propia dirección
ping-valorant-region = Valorant, por región (estimación)
ping-valorant-entry = Valorant, punto de entrada más cercano
ping-valorant-region-help = El tiempo hasta un centro de datos de Amazon en esa ciudad, no hasta un servidor de partida. Tu ping en la partida puede ser distinto.
ping-valorant-entry-help = El tiempo hasta donde el tráfico de Valorant entra en la red de Amazon, cerca de ti: menor que tu ping en la partida.
ping-cloud-help = El tiempo hasta el centro de datos de Amazon en esa ciudad: una guía aproximada para juegos y apps alojados allí.
ping-valve-help = El propio relé de Valve para este juego. Su dirección viene de la lista pública de Valve, que Plugged lee cada vez que empieza el ping.
ping-loading = Midiendo los más cercanos…
ping-no-list = No se pudo obtener la lista de Valve
ping-address = Dirección
ping-address-help = Un nombre como play.example.com o una dirección IP. Sin enlaces ni números de puerto. Pulsa Intro cuando esté bien.
ping-confirm = ¿Hacer ping a { $host }? Verá tu dirección IP. Usa solo un servidor tuyo o en el que confíes.
ping-confirm-yes = Usar este servidor
ping-confirm-no = No usarlo
ping-refused-name = Eso no es un nombre de servidor completo ni una dirección IP.
ping-refused-plain = Solo el nombre o el número: sin enlace, puerto, ruta ni espacios.
ping-refused-reserved = No se puede hacer ping a esa dirección: es de este equipo o está reservada.
startup-blocked = está desactivado en Windows. Actívalo en Configuración › Aplicaciones › Inicio.
on = Activado
density = Densidad
density-dense = Densa
density-compact = Compacta
density-standard = Estándar
density-help = La altura de las filas y las tarjetas.
group-ports = Agrupar puertos por ubicación
group-ports-help = Las tarjetas de los puertos USB van bajo títulos como «USB trasero». Desactívalo para ver una sola lista con nombres completos, como antes de la 1.0.
group-ports-tip = Agrupar puertos por ubicación
ungroup-ports-tip = Mostrar los puertos en una sola lista
animations = Animaciones
animations-help = Sistema sigue el ajuste de movimiento reducido de tu equipo.
quiet-hours = Horas de silencio
quiet-times = Desde y hasta
quiet-help = Sin notificaciones durante estas horas, según el reloj de este equipo. Los problemas siguen apareciendo en Plugged.
keep-history = Guardar un historial de dispositivos
menu-show = Mostrar detalles
menu-board = Mostrar en la placa base
menu-search = Buscar en línea
copy-details = Copiar detalles
copy-details-tip = Copiar todo lo que se muestra aquí, sin números de serie  Ctrl+C
copy-selected-details = Copiar los detalles del dispositivo seleccionado
unplug-title = Ya puedes desconectarlo
done = Listo
ejected-event = Expulsado de forma segura
history-title = Historial, últimos 30 días
history-note = Solo se guarda en este equipo. Desactívalo o bórralo en Configuración.
other-ports = Otras conexiones
sort-tip = Ordenar por esta columna. Haz clic otra vez para invertir y una tercera para volver al orden habitual.
find-or-run = Buscar o ejecutar un comando
shortcuts = Atajos de teclado
shortcuts-short = Atajos
shortcuts-tip = Atajos de teclado  ?
sc-palette = Comandos y dispositivos
sc-find = Buscar
sc-scan = Volver a escanear
sc-views = Tarjetas, tabla, placa base, árbol
sc-step = Dispositivo anterior o siguiente
sc-controls = Moverse entre controles
sc-panel = Panel de detalles
sc-copy-details = Copiar detalles
sc-copy-id = Copiar ID
sc-search = Buscar en línea
sc-settings = Configuración
sc-close = Cerrar un menú o una ventana
sc-list = Mostrar esta lista
