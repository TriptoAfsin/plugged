# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Sobre o Plugged
menu-settings = Configurações…
quit = Sair do Plugged
menu-view = Exibir
cards = Cartões
table = Tabela
board = Placa-mãe
tree = Árvore
command-palette = Paleta de comandos
menu-scan = Verificar se há alterações de hardware
find = Localizar
menu-details = Painel de detalhes
menu-theme = Alternar entre claro e escuro
no-vulkan = O Plugged não conseguiu abrir a janela porque o driver gráfico do Vulkan está ausente ou não funciona. Instale o driver do Vulkan da sua distribuição (Debian, Ubuntu e Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel ou nvidia-utils). Você pode usar estes comandos sem o driver: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: não foi possível iniciar a instalação da atualização: { $error }

## Settings

appearance = Aparência
devices = Dispositivos
notifications = Notificações
log-and-data = Eventos e dados
fleet = Frota
agents = Agentes de IA
updates = Atualizações
no-home = sem pasta pessoal
settings = Configurações
close-esc = Fechar  Esc
settings-apply = As alterações são imediatas. Esc para fechar.
system = Sistema
dark = Escuro
light = Claro
theme = Tema
theme-system-help = A opção Sistema segue o tema claro ou escuro do computador.
accent = Cor de destaque
accent-help = Destaca seleções, links e botões ativos. As cores de status não mudam.
scale = Escala
scale-help = Ajusta o tamanho do texto, das linhas e dos ícones.
settings-panel = Mostrar o painel de detalhes (Ctrl+D)
settings-show-hidden = Mostrar dispositivos virtuais e de software
show-hidden-help = Inclui dispositivos de software, adaptadores virtuais e componentes internos do sistema. Por padrão, eles ficam ocultos porque não têm conexão física.
update-check-help = Consulta o site plugged.t21.dev e o GitHub para saber qual é a versão mais recente. Não envia dados sobre você nem sobre seus dispositivos.
notify-problems = Avisar sobre quedas de conexão e novos problemas
notify-help = Só quando o Plugged estiver em segundo plano. Você recebe avisos se uma unidade perder a conexão ou apresentar sinais de falha, se uma conexão estiver lenta ou com erros ou se faltar um driver.
settings-data-help = O Plugged guarda os eventos e as quedas de conexão dos últimos 30 dias em events.json e salva as configurações, os nomes e as posições em settings.json. Esses dados não saem deste computador.
clear-history = Limpar histórico
open-folder = Abrir pasta
settings-fleet-help = Veja vários computadores na aba Frota. Cada um salva um relatório em uma pasta compartilhada.
no-folder = Nenhuma pasta selecionada
open-fleet = Abrir a aba Frota
copied = Copiado
copy = Copiar
mcp-off = Servidor MCP desativado
mcp-waiting = Servidor MCP ativo, aguardando um aplicativo de IA
mcp-switch-off = Desativar servidor MCP
mcp-switch-on = Ativar servidor MCP
mcp-restart = Reiniciar servidor MCP
mcp-help = Permite que aplicativos de IA (Claude Desktop, Claude Code, Cursor, VS Code…) consultem o Plugged para saber o que está conectado, o que está lento e por quê. O acesso é somente para leitura. Os aplicativos não podem alterar nada e o Plugged não envia dados pela rede. Os IDs dos dispositivos podem conter números de série e só aparecem se o aplicativo os solicitar. Desativar o servidor encerra as sessões na hora.
mcp-connect = Conectar um aplicativo de IA
mcp-connect-help = Ative o servidor e adicione-o ao aplicativo. Só é preciso fazer isso uma vez.
mcp-claude-terminal = Claude Code, no terminal:
mcp-other-apps = Outros aplicativos, nas configurações de MCP:
skill-command = Ou use a linha de comando (skill do agente)
skill-help = Agentes que executam comandos no terminal podem usar o comando plugged mesmo com o servidor desativado. O arquivo da skill explica como. O Claude Code procura esse arquivo em ~/.claude/skills/plugged/SKILL.md. Para outros agentes, use a pasta de skills ou de instruções.
skill-copy = Copiar SKILL.md
skill-added = Skill adicionada ao Claude Code
skill-add = Adicionar ao Claude Code
skill-save = Salva a skill em ~/.claude/skills/plugged/SKILL.md
mcp-running = Servidor MCP em uso por { $apps }
blue = Azul
violet = Violeta
emerald = Verde-esmeralda
orange = Laranja
pink = Rosa
graphite = Grafite
language-name = Português (Brasil)
language = Idioma
language-help = A opção Sistema usa o idioma do computador, se disponível.

## Command palette

problem = Problema
slow = Lento
actions = Ações
scan-hardware = Verificar se há alterações de hardware
show-cards = Mostrar cartões
show-table = Mostrar tabela
show-board = Mostrar placa-mãe
show-tree = Mostrar árvore
go-issues = Ir para Alertas
go-log = Ir para Eventos
go-fleet = Ir para Frota
dark-or-light = Alternar entre os temas claro e escuro
show-details = Mostrar ou ocultar o painel de detalhes
search-selected = Pesquisar o dispositivo selecionado na internet
copy-selected-id = Copiar o ID do dispositivo selecionado
export-markdown = Exportar relatório em Markdown
export-json = Exportar relatório em JSON
export-csv = Exportar relatório em CSV
check-updates = Verificar se há atualizações
go-leftovers = Ir para Itens inativos
settings-appearance = Configurações: Aparência (tema)
settings-devices = Configurações: Dispositivos (dispositivos virtuais)
settings-updates = Configurações: Atualizações
settings-notifications = Configurações: Notificações
settings-data = Configurações: Eventos e dados
settings-fleet = Configurações: Frota
settings-agents = Configurações: Agentes de IA (MCP)
palette-find = Buscar dispositivo, ação ou configuração
no-match = Nenhum resultado.
palette-choose = Use ↑ e ↓ para escolher
palette-run = Enter para executar
eject-device = Ejetar com segurança: { $name }

## Event log

today = Hoje
yesterday = Ontem
log-help = Conexões, desconexões, quedas, mudanças de velocidade e verificações. O histórico fica neste computador por 30 dias.
forget-events = Apaga todos os eventos e registros de quedas de conexão
log-empty = Ainda não há eventos. Conexões, desconexões, quedas, mudanças de velocidade e verificações vão aparecer aqui.
log-no-match = Nenhum evento corresponde à busca.
log-date = { $day } de { $month ->
        [1] jan.
        [2] fev.
        [3] mar.
        [4] abr.
        [5] mai.
        [6] jun.
        [7] jul.
        [8] ago.
        [9] set.
        [10] out.
        [11] nov.
       *[12] dez.
    } de { $year }
connected = Conectado
disconnected = Desconectado
speed-changed = Vel. alterada
scan-event = Verificação
scan-event-name = Busca por alterações de hardware
dropout-event = Perdeu a conexão por { $seconds } s e voltou a se conectar automaticamente

## Tray menu

no-issues = Nenhum alerta
recently-connected = Conectados recentemente
tray-mcp-running = Servidor MCP · em execução
tray-mcp-waiting = Servidor MCP · ativo, sem aplicativos de IA conectados
tray-mcp-off = Desativar servidor MCP
tray-mcp-on = Ativar servidor MCP
open-plugged = Abrir o Plugged
tray-settings = Configurações…
an-ai-app = um aplicativo de IA
tray-devices = Plugged · { $count ->
        [1] 1 dispositivo
       *[other] { $count } dispositivos
    }
tray-issues = Alertas · { $count }
tray-all-issues = Ver todos os alertas ({ $count })…
tray-used-by = Em uso por { $app }
tray-has-issues = Plugged: há alertas

## About and updates

open-store = Abrir a Microsoft Store
open-store-tip = Abre a página Downloads da Microsoft Store, onde ficam as atualizações
update-daily = Verifica uma vez por dia se há uma nova versão.
update-off = A verificação automática está desativada.
checking-busy = Verificando…
latest-version = Esta é a versão mais recente.
checking = Verificando
check-now = Verificar agora
check-daily = Verificar se há atualizações uma vez por dia
restart-now = Reiniciar agora
restart-tip = Fecha o Plugged, instala a atualização e abre o aplicativo de novo
downloading = Baixando
downloading-tip = Baixando e verificando a atualização
install = Instalar
install-tip = Baixa e verifica a atualização. A instalação começa quando você sai do Plugged
update-copied = Comando copiado. Saia do Plugged e execute o comando
download = Baixar
release-page-tip = Abre a página da versão no navegador
whats-new = Novidades
changelog-tip = Abre o histórico de alterações no GitHub
skip = Ignorar
skip-tip = Ignora esta versão e oculta o botão Atualizar da barra de título até sair uma nova versão
auto-install = Instalar atualizações automaticamente
about-summary = Veja quais dispositivos estão conectados, como se conectam e se atingem a velocidade máxima.
source = Código-fonte
licence = Licença
licence-name = AGPL-3.0-or-later, livre e de código aberto
privacy = Privacidade
privacy-summary = Sem telemetria nem contas
safety = Segurança
safety-summary = Somente leitura de drivers e hardware
report-issue = Relatar um problema
releases = Versões
privacy-policy = Política de privacidade
terms = Termos de uso
update-available = A versão { $version } está disponível.
update-downloading = Baixando a versão { $version }…
update-ready = A versão { $version } está pronta. A instalação começa quando você sai do Plugged.
copy-cmd = Copiar { $command }
copy-cmd-tip = Copia { $command } para usar no terminal
open-url = Abre { $url } no navegador
version = Versão { $version }
store-hint = A Microsoft Store instala as novas versões automaticamente.
flatpak-hint = A central de aplicativos instala as novas versões. Se preferir, execute: flatpak update
github-response = O GitHub enviou uma resposta inesperada
github-empty = Ainda não há versões no GitHub
website-response = O site enviou uma resposta inesperada
update-check-failed = Não foi possível verificar se há atualizações. Confira a conexão e tente novamente.
update-no-curl = Não foi possível verificar se há atualizações porque o curl não está disponível
github-busy = O GitHub está ocupado e pediu ao Plugged que aguarde. Tente de novo em uma hora.
setup-hint = Baixa e verifica a nova versão. Quando você sai do Plugged, o Windows pede permissão de administrador para instalá-la.
portable-hint = Baixa e verifica a nova versão. Quando você sai do Plugged, ele salva a nova versão nesta pasta.
install-hint = Baixa e verifica a nova versão. A instalação começa quando você sai do Plugged.
bad-version = O número da versão parece incorreto
download-folder = Não foi possível criar uma pasta para o download
checksum-read = Não foi possível ler as somas de verificação desta versão
checksum-failed = A soma de verificação do arquivo baixado não confere. A atualização não foi instalada
download-no-curl = Não foi possível baixar a atualização porque o curl não está disponível
download-failed = Falha no download. Confira a conexão e tente novamente.
download-read = Não foi possível ler o arquivo baixado
update-folder = Não foi possível criar uma pasta para a atualização
update-no-tar = Não foi possível extrair a atualização porque o tar não está disponível
unpack-failed = Não foi possível extrair a atualização
make-runnable = Não foi possível dar permissão de execução ao arquivo da atualização
dmg-open = Não foi possível abrir a imagem de disco
dmg-copy = Não foi possível copiar a nova versão da imagem de disco
checksum-missing = Esta versão não inclui a soma de verificação de { $name }

## Fleet

use-folder = Usar esta pasta
unknown-time = horário desconhecido
just-now = agora mesmo
fleet-title = Todos os seus computadores em um só lugar
fleet-help = Escolha uma pasta acessível a todos os computadores: uma pasta de rede, uma montagem NFS ou uma pasta do Syncthing. Cada computador salva o relatório ali por meio desta aba ou de uma tarefa agendada com o comando plugged report --json --to <folder>. A lista mostra primeiro os casos mais graves. Não é preciso ter servidor nem conta. Cada computador só compartilha dados se você ativar o recurso nele.
choose-folder = Escolher pasta
reading = Lendo…
refresh = Recarregar
change-folder = Trocar pasta
fleet-share = Salvar o relatório deste computador aqui e atualizar a cada conexão ou desconexão
fleet-empty = Esta pasta ainda não tem relatórios. Marque a opção acima neste e nos outros computadores ou execute plugged report --json --to <folder> em cada um.
ok = OK
fleet-no-issues = Nenhum alerta.
minutes-ago = há { $count } min
hours-ago = há { $count } h
days-ago =
    { $count ->
        [1] há 1 dia
       *[other] há { $count } dias
    }
count-problems =
    { $count ->
        [1] 1 problema
       *[other] { $count } problemas
    }
count-warnings =
    { $count ->
        [1] 1 aviso
       *[other] { $count } avisos
    }
count-devices =
    { $count ->
        [1] 1 dispositivo
       *[other] { $count } dispositivos
    }
reported-by = Relatório do Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Configurações de Bluetooth
no-pairings = Nenhum. Todos os dispositivos emparelhados estão conectados ou não há dispositivos emparelhados.
pairings-tip = O Windows mantém o emparelhamento até você removê-lo. Em Configurações › Bluetooth e dispositivos › Dispositivos, abra o menu ⋯ do dispositivo e escolha Remover dispositivo. Para usá-lo de novo, repita o emparelhamento.
pairings-caution = Atenção a teclados e mouses: o que você usa pode estar apenas em repouso. Se você remover o emparelhamento, vai precisar de outra forma de digitar ou clicar para emparelhar o dispositivo de novo.
never-connected = nunca conectado
leftovers-help = Itens que o Windows mantém mesmo sem uso no momento. O Plugged não remove nada. Para remover um dispositivo, copie o comando e execute-o no Terminal como administrador ou, no Gerenciador de Dispositivos, escolha Exibir › Mostrar dispositivos ocultos, clique com o botão direito no dispositivo e escolha Desinstalar dispositivo. Para remover emparelhamentos Bluetooth, use as Configurações.
device-manager = Gerenciador de Dispositivos
reading-short = Lendo
reading-busy = Lendo…
ghosts-safe = Pendrives, celulares, mouses, headsets e similares. O Windows volta a configurá-los se você os reconectar.
ghosts-careful = A remoção pode apagar configurações como o IP fixo de um adaptador de rede, a letra de uma unidade, o número de uma porta COM ou os ajustes de uma impressora.
ghosts-leave = Fazem parte do computador ou do Windows. Não remova esses itens.
copy-all-commands = Copiar todos os comandos deste grupo
copy-command = Copiar comando
packages-safe = Nenhum dispositivo usa estes pacotes. Se você conectar um dispositivo que precise de um deles, o Windows Update ou o instalador do fabricante pode reinstalá-lo.
packages-careful = Só dispositivos desconectados usam estes pacotes. Remova os dispositivos primeiro ou mantenha o pacote se for reconectá-los.
packages-leave = Pacotes em uso ou com vínculos que o Plugged não consegue detectar, como extensões, efeitos de áudio e componentes do sistema. O pnputil recusa a remoção de pacotes em uso.
unknown-maker = Fabricante desconhecido
offline-pairings = Dispositivos Bluetooth emparelhados e desconectados ({ $count })
last-connected = última conexão: { $date }
offline-devices = Dispositivos desconectados ({ $count })
last-seen = última detecção: { $date }
driver-packages = Pacotes de drivers ({ $count })
care-safe = Remoção segura
care-caution = Remova com cuidado
care-leave = Não remova
package-unused = Nenhum dispositivo usa este pacote
package-offline =
    { $count ->
        [1] Usado só por 1 dispositivo desconectado
       *[other] Usado só por { $count } dispositivos desconectados
    }
package-used =
    { $count ->
        [1] Em uso por 1 dispositivo conectado
       *[other] Em uso por { $count } dispositivos conectados
    }

## Devices

running-at = Vel. atual
capable-of = Vel. máxima
status = Status
no-driver = Sem driver
device = Dispositivo
problem-code = Código { $code }

## Filters

display = Vídeo
memory = Memória
problems = Problemas
free-ports = Portas livres
filter-usb = Dispositivos USB
filter-usbc = Dispositivos conectados a uma porta USB-C
filter-pcie = Dispositivos e slots PCIe: placas de vídeo, unidades NVMe e placas de rede
filter-nvme = Unidades NVMe
filter-sata = Unidades SATA
filter-bluetooth = Dispositivos e rádios Bluetooth
filter-display = Monitores e placas de vídeo
filter-memory = Módulos de memória RAM
filter-system = CPU e BIOS ou firmware do sistema
filter-slow = Só conexões abaixo da velocidade máxima do dispositivo
filter-problems = Só dispositivos sem driver, com código de erro ou com queda de conexão
filter-free = Portas USB e SATA e slots PCIe e M.2 sem dispositivos conectados
find-help = Digite palavras ou filtre por campo: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Para excluir resultados, use um hífen antes do filtro: -bus:bluetooth
find-placeholder = Dispositivo, porta ou alerta
clear-esc = Limpar  Esc
show-panel = Mostrar painel de detalhes  Ctrl+D
hide-panel = Ocultar painel de detalhes  Ctrl+D
details = Detalhes
back-to-devices = Voltar aos dispositivos  Esc
more-views = Mais visualizações
filter-tip = Filtrar por conexão ou status
filter = Filtrar
connection-filter = Conexão: qualquer uma destas
state-filter = Status: mostrar apenas dispositivos nestas condições
instead-of-devices = Em vez de dispositivos
clear-filters = Limpar filtros
range-count = { $shown } de { $total }
show-view = Mostrar { $view } aqui
remove-filter = Remover filtro: { $filter }

## Main window

disconnected-tip = desconectado
click-details = clique para ver os detalhes
kpi-slow = Dispositivos abaixo da velocidade máxima · clique para ver o primeiro
kpi-dropout = Unidades que perderam a conexão hoje · clique para ver uma delas
kpi-driver = Dispositivos sem driver ou com problemas detectados pelo sistema · clique para ver o primeiro
kpi-no-drivers = Nenhum dispositivo sem driver ou com problemas detectados pelo sistema
reading-devices = Lendo dispositivos…
nothing-here = Ainda não há nada para mostrar neste sistema
more = Mais
more-connections = Mais conexões
cards-tip = Cartões  Ctrl+1
table-tip = Tabela  Ctrl+2
board-tip = Placa-mãe: pistas, slots e conexões dos dispositivos  Ctrl+3
tree-tip = Árvore: controlador, porta e dispositivo  Ctrl+4
scan-tip = Verificar se há alterações de hardware  F5
scanning = Verificando
scan = Verificar
restart-update = Reiniciar para atualizar
update = Atualizar
settings-tip = Configurações  Ctrl+,
theme-system-tip = Alternar entre claro e escuro (agora segue o sistema)  Ctrl+Shift+L
theme-tip = Alternar entre claro e escuro  Ctrl+Shift+L
no-speeds = sem dados
none = nenhuma
today-short = hoje
all-fine = tudo certo
nothing-connected = Nenhum dispositivo conectado
nothing-matches = Nenhum resultado para estes filtros.
off-short = offline
bus = Barramento
port = Porta
off = Desconectado
everything-ok = Nenhum alerta. Todos os dispositivos estão na velocidade máxima.
no-matching-issues = Nenhum alerta corresponde à busca ou aos filtros.
copy-message = Copiar mensagem
copy-advice = Copiar com orientação
new-issues = { $count } novos alertas
safe-to-unplug = Já é seguro desconectar { $name }.
running-of = velocidade: { $running } (máx. { $capable })
running = velocidade: { $speed }
reachable-ports = { $port } · portas livres e acessíveis externamente
click-issue = { $title } · clique para ver
full-speed = Velocidade máxima
slow-links = Conexões lentas
dropouts = Quedas
drivers = Drivers
kpi-devices = Dispositivos conectados agora e as portas que usam
kpi-full = Conexões na velocidade máxima do dispositivo
kpi-no-slow = Nenhum dispositivo abaixo da velocidade máxima no momento
kpi-no-dropouts = Nenhuma unidade perdeu a conexão hoje
update-ready-tip = A versão { $version } do Plugged está pronta. Reinicie o aplicativo para instalar agora ou aguarde a instalação automática ao sair do Plugged
update-out-tip = A versão { $version } do Plugged já está disponível. Veja as novidades
count-ports =
    { $count ->
        [1] 1 porta
       *[other] { $count } portas
    }
nothing-found = Nenhum resultado para “{ $query }”.

## Device details

select-device = Selecione um dispositivo para ver como ele está conectado.
rename-help = Enter salva e Esc cancela. Deixe em branco para voltar ao nome do modelo.
rename-tip = Renomear só no Plugged deste computador
paired-not-connected = Emparelhado, mas desconectado no momento.
lanes-from = Pistas via
slot = Slot
health = Integridade
type = Tipo
temperature = Temperatura
used-for = Horas de uso
link = Conexão
interface = Interface
signal = Sinal
errors = Erros
standard = Padrão
polling = Polling
removable = Removível
yes = Sim
vendor = VID : PID
maker = Fabricante
driver = Driver
version-label = Versão
date = Data
provider = Fornecedor
none-installed = Nenhum instalado
battery = Bateria
last-known = última leitura
search-online-tip = Pesquisar na internet  Ctrl+Shift+G
choose-engine = Escolher mecanismo de busca
eject-tip = Pede ao sistema que conclua as gravações e libere a unidade, como a opção Remover Hardware com Segurança
ejecting = Ejetando…
safe-eject = Ejetar com segurança
copy-id = Copiar ID
system-information = Informações do Sistema
windows-system-tip = Abre as Informações do Sistema do Windows, com dados da placa-mãe, do processador e da BIOS
properties = Propriedades
device-properties-tip = Abre as propriedades do dispositivo no Gerenciador de Dispositivos: drivers, eventos e configurações
mac-system-tip = Abre as Informações do Sistema, o relatório de hardware do macOS
copy-all = Copiar tudo
wear = Desgaste
wear-percent = { $wear }% da vida útil estimada
link-errors = { $received } na recepção, { $sent } na transmissão
power = Corrente
power-request = solicita { $current } mA
kind = Categoria
search-online = Pesquisar · { $engine }
searches-for = Pesquisa por “{ $query }”.
copy-version-tip = Copiar versão  Ctrl+Shift+C
copy-name-tip = Copiar nome  Ctrl+Shift+C
copy-hardware-id-tip = Copiar ID de hardware  Ctrl+Shift+C
copy-part-tip = Copiar número da peça  Ctrl+Shift+C
copy-device-id-tip = Copiar ID do dispositivo  Ctrl+Shift+C
copy-id-tip = Copiar ID  Ctrl+Shift+C
raw-properties = Propriedades brutas ({ $count })

## Export and status bar

export-md-note = para ler ou colar
export-json-note = todos os detalhes
export-csv-note = para planilhas
export-tip = Salvar um relatório com todos os dispositivos e alertas
export-ids = Incluir números de série
export-ids-tip = Somente JSON: adiciona os IDs do sistema e as propriedades brutas, que podem conter números de série
export = Exportar
scanning-busy = Verificando…
live-tip = Em tempo real: o sistema avisa o Plugged quando você conecta ou desconecta um dispositivo
manual-tip = Manual: o sistema não permitiu que o Plugged monitorasse as alterações. Depois de conectar um dispositivo, clique em Verificar (F5)
live = Em tempo real
manual = Manual
saved = Salvo em { $path }
save-error = Não foi possível salvar em { $path }: { $error }
scanned = Verificação às { $time } · { $count ->
        [1] 1 alteração
       *[other] { $count } alterações
    }
last-scan = Última verificação: { $time }
not-reported-count =
    { $count ->
        [1] 1 item não informado
       *[other] { $count } itens não informados
    }
report-title = Relatório do Plugged

## Connections

all = Todos
issues = Alertas
log = Eventos
leftovers = Itens inativos
not-connected = Desconectado
built-in-audio = Áudio integrado
built-in = { $bus } · conexão interna
count-connected =
    { $count ->
        [1] 1 conectado
       *[other] { $count } conectados
    }
count-displays =
    { $count ->
        [1] 1 tela
       *[other] { $count } telas
    }
free-usb =
    { $count ->
        [1] 1 porta { $port } livre
       *[other] { $count } portas { $port } livres
    }
free-slot = Segundo o firmware, o slot { $slot } está livre
free-slot-source = Segundo o firmware, o slot { $slot } está livre · { $source }
free-sata = Portas SATA de { $chip }: { $ports }. { $used ->
        [1] 1 unidade conectada.
       *[other] { $used } unidades conectadas.
    } A placa-mãe pode ter menos portas físicas do que o chip oferece.

## Snapshot field names and device classes

storage = Armazenamento
audio = Áudio
network = Rede
other = Outros
input = Entrada
video-capture = Captura de vídeo
unknown = Desconhecido
hardware-id = ID de hardware
model = Modelo
part-number = Nº da peça
size = Tamanho
bank = Banco
socket = Soquete
cores = Núcleos
performance-cores = Núcleos P
efficiency-cores = Núcleos E
threads = Threads
base-clock = Freq. base
max-clock = Freq. máx.
clock-speed = Frequência
cache-l1 = Cache L1
cache-l2 = Cache L2
cache-l3 = Cache L3
firmware = Firmware
release-date = Data de lançamento
revision = Revisão
chipset = Chipset
chipset-link = Conexão do chipset
expansion-slots = Slots de expansão
mode = Modo
modules = Módulos
internal-link = Conexão interna
slot-link = Conexão com o slot
slot-link-unknown = O Windows não informa para esta placa
built-in-label = Integrado
left-battery = Bat. esq.
right-battery = Bat. dir.
case-battery = Bat. estojo
computer = Computador
phone = Telefone
access-point = Ponto de acesso
headset = Headset
speaker = Alto-falante
headphones = Fones de ouvido
car-audio = Som automotivo
portable-audio = Áudio portátil
video-device = Dispositivo de vídeo
audio-device = Dispositivo de áudio
keyboard = Teclado
mouse = Mouse
keyboard-mouse = Teclado e mouse
game-controller = Controle de jogos
tablet = Mesa digitalizadora
remote-control = Controle remoto
input-device = Dispositivo de entrada
printer-camera = Impressora ou câmera
wearable = Dispositivo vestível
toy = Brinquedo
health-device = Dispositivo de saúde
instance-id = ID da instância
class = Classe
enumerator = Enumerador
service = Serviço
location = Localização
pcie-link = Conexão PCIe
interfaces = Interfaces
bluetooth-classic = Bluetooth clássico

## Board

this-computer = Este computador
lane-map = Mapa de pistas
lane-map-tip = Veja quais dispositivos usam pistas da CPU e quais compartilham a conexão do chipset
placement = Posição
placement-tip = Painel traseiro, painel frontal ou placa-mãe
drawing = Diagrama
drawing-tip = Diagrama de uma placa-mãe típica com os slots e dispositivos do seu computador
no-lane-info = O sistema não informa a origem das pistas PCIe. Você ainda pode ver a posição dos dispositivos.
cpu-lanes = Pistas da CPU
no-chipset-link = O sistema não informa a conexão entre o chipset e a CPU.
processor = Processador
via-chipset = via chipset
memory-direct = A memória se comunica diretamente com a CPU, sem usar pistas PCIe
lanes = Pistas
back-empty = Nenhum dispositivo no painel traseiro.
back-guess = Posição estimada pelo tipo de dispositivo. Selecione o dispositivo para corrigi-la.
front-empty = Nenhum dispositivo marcado como frontal. Selecione um dispositivo e escolha Frontal.
placement-saved = Posição definida por você e salva neste computador.
placement-board = Slots, conectores M.2, memória e conectores internos.
where-connected = Onde está conectado?
placement-windows = Posição estimada. O Windows identifica a maioria das portas como traseiras, até as internas.
placement-guess = Posição estimada com base nos dados do sistema. Se estiver incorreta, escolha outra.
no-board = Não é possível gerar o diagrama porque o firmware não descreve a placa-mãe.
back-panel = Painel traseiro
memory-unknown = Memória: sem dados
used-chipset = Em uso nas pistas do chipset
in-use = Em uso
free = Livre
no-sata-drives = SATA: sem unidades
unknown-link = conexão não informada
front-tip = Dispositivos que você marcou como conectados ao painel frontal. Para mover outro para cá, selecione o dispositivo e escolha Frontal.
lanes-cpu = Pistas da CPU
lanes-chipset = Pistas do chipset
below-best = Abaixo da velocidade máxima
drawing-note = Os dados de slots, portas e pistas vêm do firmware e da árvore PCI. O diagrama usa uma placa ATX típica como referência. As posições podem variar na sua placa.
front-panel = Painel frontal
on-board = Na placa-mãe
back = Traseiro
front = Frontal
lanes-of = x{ $used } de { $total }
details-sentence = Clique para ver os detalhes.
chipset-name = Chipset { $name }
chipset-lanes = x{ $width } para o chipset
lanes-used = { $count } em uso
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }e mais { $other } nas portas USB e SATA do chipset
    } · uma única conexão { $link } com a CPU, cerca de { $speed } GB/s no total.
chipset-limit = Juntos, os dispositivos ligados ao chipset poderiam usar x{ $requested }, mas a conexão com a CPU é x{ $width }. Quando vários estão em uso ao mesmo tempo, a velocidade de cada um cai.
lane-demand = Demanda de x{ $requested } em uma conexão x{ $width }
lane-capacity = x{ $requested } de x{ $width }
cpu-lanes-used =
    { $count ->
        [1] 1 pista em uso
       *[other] { $count } pistas em uso
    }
cpu-link = Conexão x{ $width } com a CPU
usb-cpu = { count-devices } nos controladores USB da CPU
usb-chipset = { count-devices } nos controladores USB do chipset
count-drives =
    { $count ->
        [1] 1 unidade
       *[other] { $count } unidades
    }
chipset-shared-lanes = x{ $width } para o chipset · { count-devices } com demanda total de x{ $requested }
chipset-overview = chipset x{ $width }, compartilhado por { $count }
wireless-count =
    { $count ->
        [1] 1 dispositivo conectado por Bluetooth, sem cabo.
       *[other] { $count } dispositivos conectados por Bluetooth, sem cabo.
    }
plugged-back = Conectado ao painel traseiro
plugged-front = Conectado ao painel frontal
plugged-board = Conectado à placa-mãe
more-devices = mais { $count }
count-free-ports =
    { $count ->
        [1] 1 porta livre
       *[other] { $count } portas livres
    }
cpu-targets = { $cpu } · pistas para { count-devices } e o chipset
memory-usage = Slots de memória em uso: { $used } de { $total } · { $modules }
slot-tip = { $name } · slot { $kind } x{ $width } · { $description }
chipset-devices = Chipset { $name } · { $link } até a CPU · { $count ->
        [1] 1 dispositivo PCIe conectado ao chipset
       *[other] { $count } dispositivos PCIe conectados ao chipset
    }
front-count = Painel frontal: { $count }

## Issues

dropout = Queda
speed = Velocidade
missing-driver-help = Nenhum driver instalado. Pesquise o ID de hardware para encontrar um.
slow-memory-help = A memória está abaixo da velocidade nominal. Algumas placas-mãe reduzem a velocidade quando há mais módulos instalados. Se não for o caso, confira o perfil de memória na BIOS (XMP ou EXPO).
slow-chipset-help = Este slot oferece menos pistas do que o dispositivo pode usar e está ligado ao chipset. Todos os dispositivos do chipset dividem uma única conexão com a CPU. Consulte o manual da placa-mãe para encontrar um slot ligado diretamente à CPU que ofereça todas as pistas.
slow-pcie-help = O slot oferece menos pistas do que o dispositivo pode usar. Em muitas placas-mãe, alguns slots M.2 e PCIe operam em x1 ou x2, ou compartilham pistas. Consulte o manual da placa-mãe para encontrar um slot que ofereça a velocidade máxima.
slow-generation-help = O dispositivo usa todas as pistas, mas em uma geração PCIe mais antiga ({ $running } em vez de { $capable }). Ou o slot é de um tipo mais antigo, o que é comum em slots ligados ao chipset, ou a conexão foi estabelecida mais lenta do que deveria. Consulte o manual da placa-mãe para encontrar um slot mais rápido. Se este deveria ser mais rápido, encaixe o dispositivo novamente e verifique a velocidade PCIe do slot na BIOS.
slow-port-help = A porta ou o slot limita a velocidade. Tente usar uma porta ou um slot mais rápido.
slow-hub-help = Há um hub mais lento entre a porta e o dispositivo. Conecte o dispositivo diretamente ao computador.
slow-cable-help = A porta suporta velocidades maiores. É provável que o cabo ou um adaptador esteja limitando a velocidade.
slow-other-help = Algo entre o computador e o dispositivo impede a conexão de atingir a velocidade máxima.
issue-hardware-id = ID de hardware: { $id }
issue-device = Dispositivo: { $model }
ratio-gbps = a { $running } Gbps em vez de { $capable } Gbps
ratio-pcie = em { $running } em vez de { $capable }
ratio = a { $running } em vez de { $capable }
dropout-times =
    { $count ->
        [1] uma vez
       *[other] { $count } vezes
    }
issue-dropout = { $device } perdeu a conexão { dropout-times } hoje
dropout-help = A conexão caiu { dropout-times } hoje. Na última vez, voltou após { $gap } s. As causas mais comuns são cabo solto, porta desgastada ou alimentação insuficiente pela porta.
issue-driver = { $device } está sem driver
issue-problem = { $device } apresenta um problema (código { $code })
problem-part-help = O Windows informou o código de erro { $code }. Parte afetada: { $part }. O restante do dispositivo pode funcionar normalmente. Veja os detalhes no Gerenciador de Dispositivos.
problem-help = O Windows informou o código de erro { $code }. Veja os detalhes no Gerenciador de Dispositivos.
issue-speed = { $device } opera { $ratio }
slow-refresh-help = Nesta resolução, a tela suporta { $maximum } atualizações por segundo, mas está configurada para { $running }. Selecione { $capable } nos ajustes de tela (Windows: Configurações › Sistema › Tela › Exibição avançada; macOS: Ajustes do Sistema › Telas). Notebooks podem reduzir a taxa para economizar bateria. Se a taxa mais alta não estiver disponível, o limite está no cabo ou na porta.

## Drive health

healthy = Saudável
warning = Atenção
failing = Em falha
not-reported = Não informado
failing-help = A unidade indica que está falhando. Copie agora os dados que precisa preservar e substitua a unidade.
health-help = A unidade detectou um problema de desgaste, falta de blocos de reserva ou erros. Confira se o backup está em dia e planeje a troca da unidade.
worn-help = A vida útil estimada de um SSD leva em conta o volume de dados gravados. Muitos continuam funcionando após 100% de desgaste, mas é importante manter o backup em dia.
hot-help = Unidades muito quentes reduzem a velocidade. Melhore a circulação de ar ou, se for uma unidade M.2, use um dissipador de calor.
issue-failing = { $device } indica que está falhando
issue-health = { $device } emitiu um alerta de integridade
issue-wear = { $device } já consumiu { $percent }% da vida útil estimada
issue-hot = { $device } está com temperatura alta ({ $temperature } °C)

## Network links

no-link = Sem cabo ou sem conexão
full-duplex = full duplex
half-duplex = half duplex
ethernet-min = adaptadores de rede com fio suportam pelo menos 1 Gbps
gigabit-help = Se o roteador ou switch só suporta 1 Gbps, a velocidade está dentro do esperado. A ponta mais lenta determina a velocidade da conexão. Se a outra ponta também suporta velocidades maiores, confira o cabo (Cat 5e ou superior para 2,5 Gbps, Cat 6 para 5 e 10 Gbps) e a configuração de velocidade da porta.
network-speed-help = A conexão ficou abaixo da velocidade máxima do adaptador. As causas mais comuns são cabo ou conector danificado, cabo antigo com apenas dois dos quatro pares conectados (Cat 5 ou cabo plano), porta do switch ou roteador mais lenta ou com velocidade fixa, ou cabo longo com emenda ruim. Teste outro cabo e outra porta. Se a velocidade mudar, você encontrou a causa.
half-duplex-help = No modo half duplex, a conexão não envia e recebe dados ao mesmo tempo. As colisões reduzem a velocidade. Isso acontece quando uma ponta usa velocidade fixa e a outra usa negociação automática. Ative a negociação automática no adaptador e na porta do switch ou troque o cabo.
wifi-errors-help = Há falhas na transmissão de quadros Wi-Fi por interferência, distância ou congestionamento do canal. Tente se aproximar do ponto de acesso ou configurar um canal menos congestionado.
wired-errors-help = Os pacotes chegam com erros, como somas de verificação inválidas ou quadros incompletos. Em redes cabeadas, a causa costuma ser o cabo, um conector ou a porta na outra ponta. Teste outro cabo e depois outra porta do switch.
weak-wifi-help = O sinal fraco reduz a velocidade e causa quedas de conexão. Aproxime-se do ponto de acesso ou de um nó da rede mesh e evite barreiras de metal e paredes grossas. Se o computador fica sempre no mesmo lugar, a conexão por cabo é mais estável.
channel = canal { $channel }
adapter-capable = suporta { $speed }
issue-network = { $device } opera a { $speed } ({ $capability })
issue-half-duplex = { $device } opera em half duplex
issue-link-errors = { $device } registrou { $errors } erros na conexão
issue-weak-wifi = { $device } está com sinal de Wi-Fi fraco

## Speed notes

integrated-graphics = Vídeo integrado à CPU. A conexão PCIe é interna e não ocupa nenhum slot nem usa as pistas da placa de vídeo ou das unidades de armazenamento.
graphics-cards = Placas de vídeo
network-adapters = Adaptadores Wi-Fi e de rede
some-devices = Alguns dispositivos
wifi-lanes-note = Usa { $running } das { $capable } pistas PCIe que suporta. Em geral, os soquetes M.2 para Wi-Fi têm uma pista. A partir do PCIe 3.0, uma pista oferece cerca de 7,9 Gbps, mais do que o Wi-Fi costuma atingir. Não é preciso fazer nada.
network-lanes-note = Funciona em { $running }, abaixo de { $capable }, que é o máximo compatível. Isso ainda transporta cerca de { $carries } Gbps, o suficiente para uma porta de rede de { $needs }. Não há nada para corrigir, a menos que a placa use várias portas intensamente ao mesmo tempo.
laptop-link-note = Funciona em { $running }; o dispositivo é compatível com até { $capable }. Em um notebook, o fabricante define como essa conexão é feita, então não há outro slot para onde movê-lo. Não há nada para corrigir.
older-slot-note = Funciona em { $running }; é compatível com até { $capable }. Isso é normal quando o slot é PCIe { $slot }.0. Se a placa-mãe também tiver um slot PCIe { $best }.0, o manual indica qual é.
idle-note = No momento, opera em PCIe { $running }.0, mas suporta até PCIe { $capable }.0. { $devices } reduzem a velocidade da conexão para economizar energia quando há pouca atividade e voltam a aumentá-la sob carga. Não é preciso fazer nada.
idle-lanes-note = No momento, opera em { $running }, mas suporta até { $capable }. Placas de vídeo podem reduzir a velocidade da conexão e usar menos pistas quando há pouca atividade, e voltam a aumentá-las sob carga. Para verificar, pressione F5 com um jogo ou aplicativo 3D aberto: se continuar em x{ $lanes }, o slot oferece menos pistas do que a placa pode usar.
memory-rated-note = Opera a { $running } MT/s, a velocidade base de { $generation }, mas o número da peça ({ $part }) indica uma velocidade nominal de { $rated } MT/s. Para atingir essa velocidade, ative o perfil de memória na BIOS (XMP ou, em placas AMD, EXPO).
memory-base-note = Opera a { $running } MT/s, a velocidade base de { $generation }. Muitos kits suportam velocidades maiores. Veja o valor na etiqueta, por exemplo, { $generation }-{ $example }. Se for maior, ative o perfil de memória na BIOS (XMP ou, em placas AMD, EXPO). Essa opção pode não estar disponível em notebooks e algumas placas-mãe.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s por pista
memory-clock = { $clock } MHz (frequência da memória)
refresh-rate =
    { $count ->
        [1] 1 atualização por segundo
       *[other] { $count } atualizações por segundo
    }

## System

motherboard = Placa-mãe
count-cores =
    { $count ->
        [1] 1 núcleo
       *[other] { $count } núcleos
    }
count-threads =
    { $count ->
        [1] 1 thread
       *[other] { $count } threads
    }
cpu-socket = Soquete da CPU · { $socket }
cpu-processor = Processador · { $socket }
count-slots =
    { $count ->
        [1] 1 slot
       *[other] { $count } slots
    }
memory-unreported = O firmware não informa os módulos de memória.
unnamed-slot = slot
onboard-audio = Áudio integrado · USB
onboard-audio-tip = Chip de áudio da placa-mãe conectado a uma porta USB interna
built-in-cpu = Integrado à CPU
internal-no-lanes = Conexão interna · não usa pistas dos slots
memory-spec = { $kind } · { $used } de { $total } slots · { $size } GB
memory-channels = { $count ->
        [1] 1 canal
       *[other] { $count } canais
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = Hub USB
internal-usb = USB interno
usb2-hub = Hub USB 2.0
serial-part = porta serial
hid-part = interface HID
audio-part = componente de áudio
usb-part = interface USB
sata-controller = Controlador SATA
display-outputs = Saídas de vídeo
controller-number = controlador { $number }
port-name = { $bus } · porta { $number }
radio-on = Rádio Bluetooth · via { $transport }
device-part = componente da classe { $class }
via = { $speed } · via { $receiver }
gpu-outputs = { $gpu } · saídas de vídeo
hub = hub
internal-display = Tela integrada
internal = Integrado
radio = Rádio Bluetooth
bus-number = barramento { $number }
unnamed-usb = Dispositivo USB { $id }
unnamed-pci = Dispositivo PCI { $id }
memory-gb = { $size } GB de memória
graphics = Vídeo
network-adapter = Adaptador de rede
internal-drive = Unidade interna
drive = Unidade
internal-ssd = SSD interno
external-display = Tela externa
system-firmware = Firmware do sistema
unified-memory = Memória unificada
usb-bus-number = Barramento USB { $number }
drive-on = Unidade { $bus }
usb-storage = { $speed } · armazenamento USB
radio-chip = Rádio Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = O dispositivo não está mais conectado
eject-in-use = O Windows não conseguiu ejetar a unidade porque ela ainda está em uso. Feche os arquivos e as janelas da unidade e tente novamente.
eject-in-use-by = O Windows não conseguiu ejetar a unidade porque ela está em uso ({ $app }). Feche os arquivos e as janelas da unidade e tente novamente.
eject-windows = O Windows não conseguiu ejetar a unidade (erro { $code })
eject-mac = O macOS não conseguiu ejetar a unidade: { $error }
eject-linux = Não foi possível ejetar a unidade: { $error }
health-admin = O Windows só mostra a temperatura, o desgaste e as horas de uso para administradores
packages-read = Não foi possível ler a lista de pacotes do repositório de drivers
unsupported-system = O Plugged só reconhece dispositivos no Windows, no macOS e no Linux. Este sistema não é compatível.
not-ejectable-disk = O Plugged não pode ejetar este disco
diskutil-missing = O diskutil não está disponível
eject-unsupported = A ejeção segura não está disponível neste sistema
not-ejectable-drive = O Plugged não pode ejetar esta unidade
udisks-missing = A ejeção segura requer o udisks (udisksctl), que não está instalado
bluez-note = Os dispositivos Bluetooth pareados não são listados: o serviço Bluetooth (BlueZ) não está respondendo.
memory-root = Requer root (sudo plugged list)
usb-root = O Plugged estima a velocidade máxima dos dispositivos pela versão do USB. Para ler os valores exatos, é preciso ter acesso root (sudo plugged).
health-root = O relatório de integridade da unidade requer acesso root: sudo smartctl -a
mac-no-bluetooth = O app Informações do Sistema não forneceu um relatório de Bluetooth.
mac-unreported = Não informado pelo macOS

faster-port-help = { $here } o faz funcionar a { $running }. { $free } está livre e chega a { $speed }: conecte-o lá. Se for uma unidade, ejete-a antes.
issue-hub-power = { $device }: os dispositivos dele podem pedir { $asks } mA, mas ele recebe { $gets } mA
hub-power-help = Este hub não tem fonte própria, então tudo nele divide o que uma única porta fornece. Os dispositivos podem cair quando todos consomem ao mesmo tempo. Use um hub com fonte própria ou conecte uma unidade ou um carregador direto no computador.
rear-usb = USB traseiro
front-usb = USB frontal
port-name-c = { $bus } · porta USB-C { $number }
port-short = Porta { $number }
port-short-c = Porta USB-C { $number }
startup = Inicialização
settings-startup = Configurações: Inicialização
start-at-login = Abrir quando eu entrar
start-at-login-help = Abre na bandeja, sem janela: clique no ícone para vê-la. Fechar a janela encerra o Plugged.
start-at-login-error = Não foi possível alterar: { $error }
startup-store = Esta cópia não consegue se adicionar aos aplicativos de inicialização. Ative-a nas configurações de inicialização do sistema.
live-stats = Dados ao vivo
settings-live-stats = Configurações: Dados ao vivo
stats-show = Mostrar dados ao vivo na barra de tarefas
stats-help = Some atrás de apps em tela cheia e para de ler enquanto isso. Enquanto estiver ativado, fechar a janela mantém o Plugged na bandeja.
stats-items-help = Clique em um valor para alterá-lo ou arraste-o para movê-lo. Os valores gráficos precisam de uma placa NVIDIA.
stats-upload = Upload
stats-download = Download
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = Temperatura da GPU
stats-layout = Disposição
stats-two-rows = Duas linhas
stats-one-row = Uma linha
stats-colours = Cores
stats-plain = Simples
stats-text = Tamanho do texto
stats-small = Pequeno
stats-medium = Médio
stats-large = Grande
stats-every = Atualizar a cada
stats-task-manager = Clique duplo abre o Gerenciador de Tarefas
sensor-update = Atualizar o sensor…
sensor-silent = O sensor do Plugged está instalado, mas não informa a temperatura. Reinicie o Windows e veja se um anti-cheat bloqueia o driver dele, PawnIO.
sensor-store = Ainda sem temperatura da CPU: no Windows, a leitura exige um driver, que a versão da Microsoft Store não adiciona. Ela aparece quando o Argus, HWiNFO ou Core Temp está aberto.
sensor-add = Adicionar o sensor do Plugged…
sensor-remove = Remover o sensor
sensor-confirm = Isto adiciona um pequeno serviço do Windows que só lê a temperatura da CPU e, se faltar, o driver PawnIO, assinado pela Microsoft e baixado do autor. O Windows pede direitos de administrador uma vez. Alguns anti-cheats, como o da FACEIT, podem bloquear esse driver.
sensor-yes = Adicionar
sensor-no = Agora não
sensor-working = Em andamento… O Windows pode pedir permissão.
sensor-unsupported = O sensor não lê este processador, então nada foi adicionado.
sensor-download = Não foi possível baixar o driver. Verifique a conexão e tente de novo.
sensor-restart = O driver foi instalado. Reinicie o Windows e adicione o sensor de novo.
sensor-failed = Não funcionou. Tente de novo ou reinicie o Windows antes.
stats-network = Velocidade da rede
stats-cpu-temp = Temperatura da CPU
stats-vram = Memória gráfica
stats-disk = Atividade do disco
stats-bluetooth = Dispositivos Bluetooth
stats-drive-temp = Temperatura da unidade
stats-free = Espaço livre
stats-arrived = Recém-conectado
stats-ping = Ping
preset-classic = Clássico
preset-quiet = Discreto
preset-meters = Medidores
preset-network = Rede
preset-classic-plus = Clássico Plus
preset-classic-mono = Clássico monocromático
preset-colour-values = Valores coloridos
preset-classic-mini = Clássico Mini
preset-columns = Colunas
preset-colour-columns = Colunas coloridas
preset-just-bars = Só barras
preset-history-bars = Barras de histórico
preset-cpu-gpu = CPU + GPU
preset-up-down = Upload + download
preset-two-columns = Duas colunas
preset-gpu-care = Cuidado da GPU
preset-temperatures = Temperaturas
preset-bluetooth = Bluetooth
preset-classic-bluetooth = Clássico + Bluetooth
preset-batteries = Baterias
stats-all-presets = Mostrar todas as predefinições
stats-customise = Personalizar…
stats-running = Execução
stats-only = Só as estatísticas ao vivo
stats-only-help = Ao entrar ou fechar a janela, fica só a parte da barra de tarefas: sem ícone na bandeja, alertas de dispositivos ou histórico até você abrir o Plugged. Usa menos memória.
stats-remove = Remover
stats-sooner = Mover para antes
stats-later = Mover para depois
stats-order = Ordem
stats-label = Rótulo
stats-colour = Cor
stats-own-colour = Cor padrão
stats-show-as = Mostrar como
show-text = Texto
show-meter = Medidor
show-column = Coluna
show-bar = Barra
show-line = Gráfico
show-history = Histórico
stats-look = Aparência
stats-values = Valores
stats-tint-labels = Rótulos
stats-tint-values = Valores
stats-font = Fonte
stats-font-fixed = Largura fixa
stats-spacing = Espaçamento
stats-tight = Justo
stats-normal = Normal
stats-wide = Amplo
stats-align = Alinhar valores
stats-left = Esquerda
stats-right = Direita
stats-units = Mostrar unidades e sinais de %
stats-names = Mostrar os nomes dos dispositivos Bluetooth
stats-place = Lugar e cliques
stats-side = Lado da barra de tarefas
stats-side-help = A esquerda precisa do Windows 11 com os ícones no centro. Desative os Widgets para abrir espaço.
stats-hover = Mostrar detalhes ao passar o ponteiro
stats-hide = Ocultar estatísticas ao vivo
stats-preset = Predefinição
stats-settings = Configurações das estatísticas ao vivo
stats-task-manager-name = Gerenciador de Tarefas
stats-source = As temperaturas vêm do { $app }.
stats-no-source = Ainda sem temperatura da CPU: no Windows, a leitura exige um driver. Adicione o sensor do Plugged ou abra o Argus, HWiNFO ou Core Temp.
ping-router = Roteador
ping-lost = Perdidos
ping-server = Servidor
ping-every = Ping a cada
ping-help = Envia uma pequena solicitação por vez, só enquanto as estatísticas estão visíveis. O servidor vê seu endereço IP, como qualquer site.
ping-internet = Internet
ping-games = Jogos
ping-cloud = Regiões de nuvem
ping-own = Seu próprio
ping-custom = Meu próprio endereço
ping-valorant-region = Valorant, por região (estimativa)
ping-valorant-entry = Valorant, ponto de entrada mais próximo
ping-valorant-region-help = O tempo até um data center da Amazon nessa cidade, não até um servidor de partida. Seu ping na partida pode ser diferente.
ping-valorant-entry-help = O tempo até onde o tráfego do Valorant entra na rede da Amazon, perto de você: menor que o ping na partida.
ping-cloud-help = O tempo até o data center da Amazon nessa cidade: uma referência para jogos e apps hospedados lá.
ping-valve-help = O relay da própria Valve para este jogo. O endereço vem da lista pública da Valve, que o Plugged lê sempre que o ping começa.
ping-loading = Medindo os mais próximos…
ping-no-list = Não foi possível obter a lista da Valve
ping-address = Endereço
ping-address-help = Um nome como play.example.com ou um endereço IP. Sem links nem números de porta. Pressione Enter quando estiver certo.
ping-confirm = Fazer ping em { $host }? Ele verá seu endereço IP. Use só um servidor seu ou em que você confia.
ping-confirm-yes = Usar este servidor
ping-confirm-no = Não usar
ping-refused-name = Isso não é um nome de servidor completo nem um endereço IP.
ping-refused-plain = Só o nome ou o número: sem link, porta, caminho ou espaços.
ping-refused-reserved = Não é possível fazer ping nesse endereço: é deste computador ou é reservado.
startup-blocked = está desativado no Windows. Ative em Configurações › Aplicativos › Inicialização.
on = Ligado
density = Densidade
density-dense = Densa
density-compact = Compacta
density-standard = Padrão
density-help = A altura das linhas e dos cartões.
group-ports = Agrupar portas por local
group-ports-help = Os cartões das portas USB ficam sob títulos como “USB traseiro”. Desative para ver uma lista única com nomes completos, como antes da 1.0.
group-ports-tip = Agrupar portas por local
ungroup-ports-tip = Mostrar as portas em uma lista única
animations = Animações
animations-help = Sistema segue o ajuste de movimento reduzido do seu computador.
quiet-hours = Horário de silêncio
quiet-times = De e até
quiet-help = Sem notificações nesse horário, pelo relógio deste computador. Os problemas continuam aparecendo no Plugged.
keep-history = Guardar um histórico de dispositivos
menu-show = Mostrar detalhes
menu-board = Mostrar na placa-mãe
menu-search = Pesquisar online
copy-details = Copiar detalhes
copy-details-tip = Copiar tudo o que aparece aqui, sem números de série  Ctrl+C
copy-selected-details = Copiar os detalhes do dispositivo selecionado
unplug-title = Já pode desconectar
done = Concluir
ejected-event = Ejetado com segurança
history-title = Histórico, últimos 30 dias
history-note = Guardado só neste computador. Desative ou limpe em Configurações.
other-ports = Outras conexões
sort-tip = Ordenar por esta coluna. Clique de novo para inverter e uma terceira vez para a ordem habitual.
find-or-run = Encontrar ou executar um comando
shortcuts = Atalhos de teclado
shortcuts-short = Atalhos
shortcuts-tip = Atalhos de teclado  ?
sc-palette = Comandos e dispositivos
sc-find = Encontrar
sc-scan = Verificar de novo
sc-views = Cartões, tabela, placa-mãe, árvore
sc-step = Dispositivo anterior ou próximo
sc-controls = Mover entre controles
sc-panel = Painel de detalhes
sc-copy-details = Copiar detalhes
sc-copy-id = Copiar ID
sc-search = Pesquisar online
sc-settings = Configurações
sc-close = Fechar um menu ou janela
sc-list = Mostrar esta lista
