# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = 关于 Plugged
menu-settings = 设置…
quit = 退出 Plugged
menu-view = 显示
cards = 卡片
table = 表格
board = 主板
tree = 树形
command-palette = 命令面板
menu-scan = 扫描检测硬件改动
find = 查找
menu-details = 详情面板
menu-theme = 深色或浅色
no-vulkan = Plugged 无法打开窗口：此系统没有可用的 Vulkan 图形驱动程序。请安装你所用发行版的 Vulkan 驱动（Debian 和 Ubuntu：mesa-vulkan-drivers；Fedora：mesa-vulkan-drivers；Arch：vulkan-radeon、vulkan-intel 或 nvidia-utils）。命令行不依赖它也能使用：plugged summary、plugged list、plugged report --json。
update-start-error = Plugged：无法开始安装更新：{ $error }

## Settings

appearance = 外观
devices = 设备
notifications = 通知
log-and-data = 日志与数据
fleet = 机群
agents = AI 代理
updates = 更新
no-home = 没有主目录
settings = 设置
close-esc = 关闭  Esc
settings-apply = 更改立即生效。按 Esc 关闭。
system = 系统
dark = 深色
light = 浅色
theme = 主题
theme-system-help = “系统”跟随电脑的浅色或深色设置。
accent = 强调色
accent-help = 用于选中项、链接和已开启的按钮。状态颜色的含义不变。
scale = 界面缩放
scale-help = 文字、行和图标一起放大或缩小。
settings-panel = 显示详情面板 (Ctrl+D)
settings-show-hidden = 显示虚拟设备和软件设备
show-hidden-help = 软件设备、虚拟适配器和系统内部组件。它们并没有插在任何接口上，因此默认隐藏。
update-check-help = 向 plugged.t21.dev 和 GitHub 查询最新版本。不会发送任何关于你或你设备的信息。
notify-problems = 掉线或出现新问题时通知我
notify-help = 仅当 Plugged 窗口不在最前面时通知：磁盘掉线、链路偏慢或出错、磁盘健康警告、缺少驱动程序。
settings-data-help = 30 天事件日志和掉线记录保存在 events.json；设置、名称和摆放位置保存在 settings.json。任何数据都不会离开这台电脑。
clear-history = 清除历史记录
open-folder = 打开文件夹
settings-fleet-help = 在一个视图中查看多台电脑：每台电脑把报告放进它们都能访问的文件夹，“机群”标签页会列出它们。
no-folder = 未选择文件夹
open-fleet = 打开“机群”标签页
copied = 已复制
copy = 复制
mcp-off = MCP 服务器已关闭
mcp-waiting = MCP 服务器已开启，正在等待 AI 应用
mcp-switch-off = 关闭 MCP 服务器
mcp-switch-on = 开启 MCP 服务器
mcp-restart = 重启 MCP 服务器
mcp-help = 让 AI 应用（Claude Desktop、Claude Code、Cursor、VS Code…）向 Plugged 查询连接了什么、哪里慢以及原因。只读：它们无法更改任何内容，Plugged 也不会通过网络发送任何数据。设备 ID 可能包含序列号，除非应用主动请求，否则不提供。关闭后，所有会话立即结束。
mcp-connect = 连接 AI 应用
mcp-connect-help = 开启服务器，然后在应用中添加一次即可。
mcp-claude-terminal = Claude Code，在终端中运行：
mcp-other-apps = 其他应用，在其 MCP 设置中填写：
skill-command = 或使用命令（代理技能）
skill-help = 能运行终端命令的代理可以改用 plugged 命令，无论服务器开启与否。技能文件会告诉它们用法：Claude Code 从 ~/.claude/skills/plugged/SKILL.md 读取；其他代理则放在各自存放技能或指令的位置。
skill-copy = 复制 SKILL.md
skill-added = 已添加到 Claude Code
skill-add = 添加到 Claude Code
skill-save = 将技能保存为 ~/.claude/skills/plugged/SKILL.md
mcp-running = MCP 服务器正在运行，使用者：{ $apps }
blue = 蓝色
violet = 紫色
emerald = 翠绿色
orange = 橙色
pink = 粉色
graphite = 石墨色
language-name = 简体中文
language = 语言
language-help = “系统”会在支持时使用电脑的显示语言。

## Command palette

problem = 故障
slow = 慢速
actions = 操作
scan-hardware = 扫描检测硬件改动
show-cards = 显示卡片视图
show-table = 显示表格视图
show-board = 显示主板视图
show-tree = 显示树形视图
go-issues = 转到“问题”
go-log = 转到“日志”
go-fleet = 转到“机群”
dark-or-light = 深色或浅色
show-details = 显示或隐藏详情面板
search-selected = 在线搜索所选设备
copy-selected-id = 复制所选设备的 ID
export-markdown = 导出 Markdown 报告
export-json = 导出 JSON 报告
export-csv = 导出 CSV 报告
check-updates = 检查更新
go-leftovers = 转到“残留项”
settings-appearance = 设置：外观（主题）
settings-devices = 设置：设备（虚拟设备）
settings-updates = 设置：更新
settings-notifications = 设置：通知
settings-data = 设置：日志与数据
settings-fleet = 设置：机群
settings-agents = 设置：AI 代理 (MCP)
palette-find = 查找设备、操作或设置
no-match = 没有匹配项。
palette-choose = 上下键选择
palette-run = Enter 执行
eject-device = 安全弹出：{ $name }

## Event log

today = 今天
yesterday = 昨天
log-help = 连接、断开、掉线、速度变化和扫描。在这台电脑上保留 30 天。
forget-events = 删除所有事件和掉线记录
log-empty = 暂无记录。插入或拔出设备、掉线、速度变化或扫描都会显示在这里。
log-no-match = 没有与查找框匹配的事件。
log-date = { $year }年{ $month ->
        [1] 1月
        [2] 2月
        [3] 3月
        [4] 4月
        [5] 5月
        [6] 6月
        [7] 7月
        [8] 8月
        [9] 9月
        [10] 10月
        [11] 11月
       *[12] 12月
    }{ $day }日
connected = 已连接
disconnected = 已断开
speed-changed = 速度变化
scan-event = 扫描
scan-event-name = 扫描检测硬件改动
dropout-event = 消失 { $seconds } 秒后自行恢复

## Tray menu

no-issues = 没有问题
recently-connected = 最近连接
tray-mcp-running = MCP 服务器 · 运行中
tray-mcp-waiting = MCP 服务器 · 已开启，无 AI 应用连接
tray-mcp-off = 关闭 MCP 服务器
tray-mcp-on = 开启 MCP 服务器
open-plugged = 打开 Plugged
tray-settings = 设置…
an-ai-app = 某个 AI 应用
tray-devices = Plugged · { $count ->
       *[other] { $count } 个设备
    }
tray-issues = 问题 · { $count }
tray-all-issues = 全部 { $count } 个问题…
tray-used-by = { $app } 正在使用
tray-has-issues = Plugged：存在问题

## About and updates

open-store = 打开 Microsoft Store
open-store-tip = 打开 Store 的“下载”页面，其更新在那里
update-daily = 每天检查一次新版本。
update-off = 自动检查已关闭。
checking-busy = 正在检查…
latest-version = 已是最新版本。
checking = 正在检查
check-now = 立即检查
check-daily = 每天检查一次更新
restart-now = 立即重启
restart-tip = 退出 Plugged，安装更新后重新打开
downloading = 正在下载
downloading-tip = 正在下载并校验更新
install = 安装
install-tip = 下载并校验更新；退出 Plugged 时安装
update-copied = 已复制。退出 Plugged 后运行
download = 下载
release-page-tip = 在浏览器中打开发布页面
whats-new = 新增内容
changelog-tip = 在 GitHub 上打开更新日志
skip = 跳过
skip-tip = 跳过此版本：在出现更新的版本前隐藏标题栏的“更新”按钮
auto-install = 自动安装更新
about-summary = 查看插了什么、如何连接，以及是否以应有的最快速度运行。
source = 源代码
licence = 许可证
licence-name = AGPL-3.0-or-later，自由开源
privacy = 隐私
privacy-summary = 无遥测，无账户
safety = 安全性
safety-summary = 只读：从不更改驱动程序或硬件
report-issue = 报告问题
releases = 版本发布
privacy-policy = 隐私政策
terms = 使用条款
update-available = 版本 { $version } 已发布。
update-downloading = 正在下载版本 { $version }…
update-ready = 版本 { $version } 已就绪，将在退出 Plugged 时安装。
copy-cmd = 复制 { $command }
copy-cmd-tip = 复制 { $command }，以便在终端中运行
open-url = 在浏览器中打开 { $url }
version = 版本 { $version }
store-hint = Microsoft Store 会自动安装新版本。
flatpak-hint = 软件中心会安装新版本，也可运行：flatpak update
github-response = GitHub 返回了异常内容
github-empty = GitHub 上还没有发布版本
website-response = 网站返回了异常内容
update-check-failed = 无法检查更新。请检查网络连接后重试。
update-no-curl = 无法检查更新：curl 不可用
github-busy = GitHub 繁忙，要求 Plugged 稍候。请一小时后重试。
setup-hint = 下载并校验新版本，退出 Plugged 时安装。届时 Windows 会请求管理员权限。
portable-hint = 下载并校验新版本，退出 Plugged 时放入此文件夹。
install-hint = 下载并校验新版本，退出 Plugged 时安装。
bad-version = 发布版本的版本号似乎有误
download-folder = 无法创建下载文件夹
checksum-read = 无法读取发布版本的校验和
checksum-failed = 下载的文件与校验和不符，因此未安装
download-no-curl = 无法下载（curl 不可用）
download-failed = 下载失败。请检查网络连接后重试。
download-read = 无法读取下载的文件
update-folder = 无法创建更新文件夹
update-no-tar = 无法解压更新（tar 不可用）
unpack-failed = 无法解压更新
make-runnable = 无法将更新设为可执行
dmg-open = 无法打开磁盘映像
dmg-copy = 无法从磁盘映像中复制出新版本
checksum-missing = 发布版本中没有 { $name } 的校验和

## Fleet

use-folder = 使用此文件夹
unknown-time = 时间未知
just-now = 刚刚
fleet-title = 所有电脑尽在一处
fleet-help = 选择一个每台电脑都能访问的文件夹：网络共享、NFS 挂载或 Syncthing 文件夹。每台电脑通过此标签页或在计划任务中运行 plugged report --json --to <folder> 把报告放进去，此标签页会按严重程度列出全部。没有服务器，也没有账户；除非你在某台电脑上开启，否则任何数据都不会离开它。
choose-folder = 选择文件夹
reading = 正在读取…
refresh = 刷新
change-folder = 更换文件夹
fleet-share = 将这台电脑的报告放到这里（每次插拔设备时更新）
fleet-empty = 此文件夹中还没有报告。请在这里和每台电脑上勾选上方选项，或在那些电脑上运行 plugged report --json --to <folder>。
ok = 正常
fleet-no-issues = 没有问题。
minutes-ago = { $count } 分钟前
hours-ago = { $count } 小时前
days-ago =
    { $count ->
       *[other] { $count } 天前
    }
count-problems =
    { $count ->
       *[other] { $count } 个故障
    }
count-warnings =
    { $count ->
       *[other] { $count } 个警告
    }
count-devices =
    { $count ->
       *[other] { $count } 个设备
    }
reported-by = 由 Plugged { $version } 报告

## Leftovers (Windows)

bluetooth-settings = 蓝牙设置
no-pairings = 无。所有已配对的设备都已连接，或没有任何配对。
pairings-tip = Windows 会一直保留配对，直到你删除它。在“设置 › 蓝牙和其他设备 › 设备”中，打开该设备的 ⋯ 菜单 › 删除设备。要再次使用，需重新配对。
pairings-caution = 键盘和鼠标。仅处于休眠的那个可能正是你在用的，重新配对需要另一种打字或点击的方式。
never-connected = 从未连接
leftovers-help = Windows 记得但目前未使用的项目。Plugged 从不删除任何内容：复制命令后在“终端管理员”中运行，或在设备管理器中选择“查看 › 显示隐藏的设备”，然后右键单击 › 卸载设备。蓝牙配对请在“设置”中删除。
device-manager = 设备管理器
reading-short = 正在读取
reading-busy = 正在读取…
ghosts-safe = U 盘、手机、鼠标、耳机等。如果再次接入，Windows 会重新配置。
ghosts-careful = 删除这些可能丢失设置：网络适配器的固定 IP、磁盘的盘符、COM 端口号、打印机的配置。
ghosts-leave = 属于电脑或 Windows 的一部分。请勿改动。
copy-all-commands = 复制以上全部项目的命令
copy-command = 复制命令
packages-safe = 没有设备使用这些包。以后插入需要它们的设备时，Windows 更新或厂商的安装程序会重新装上。
packages-careful = 只有未连接的设备使用这些包。请先删除那些设备；如果它们还会接回，请保留驱动包。
packages-leave = 正在使用，或以 Plugged 看不到的方式关联（扩展、音频效果、系统组件）。对于正在使用的包，pnputil 本来就会拒绝删除。
unknown-maker = 未知厂商
offline-pairings = 未连接的已配对蓝牙设备（{ $count }）
last-connected = 上次连接：{ $date }
offline-devices = 未连接的设备（{ $count }）
last-seen = 上次出现：{ $date }
driver-packages = 驱动程序包（{ $count }）
care-safe = 可安全删除
care-caution = 谨慎删除
care-leave = 请勿改动
package-unused = 没有设备使用
package-offline =
    { $count ->
       *[other] 仅 { $count } 个未连接的设备使用
    }
package-used =
    { $count ->
       *[other] { $count } 个已连接设备正在使用
    }

## Devices

running-at = 当前速度
capable-of = 最高支持
status = 状态
no-driver = 无驱动
device = 设备
problem-code = 代码 { $code }

## Filters

display = 显示
memory = 内存
problems = 故障
free-ports = 空闲端口
filter-usb = USB 上的设备
filter-usbc = 插在 USB-C 端口上的设备
filter-pcie = PCIe 设备和插槽：显卡、NVMe 磁盘、网卡
filter-nvme = NVMe 磁盘
filter-sata = SATA 磁盘
filter-bluetooth = 蓝牙设备和无线电
filter-display = 显示器和显卡
filter-memory = 内存条
filter-system = CPU 以及 BIOS 或系统固件
filter-slow = 仅显示运行速度低于设备能力的链路
filter-problems = 仅显示缺少驱动、有问题代码或掉线过的设备
filter-free = 未插任何东西的 USB 端口、PCIe 和 M.2 插槽及 SATA 接口
find-help = 输入关键词，或按字段缩小范围：bus:usb、kind:storage、is:slow、is:problem、is:removable、speed:<5g。前面加 - 表示排除：-bus:bluetooth
find-placeholder = 查找设备、端口或问题
clear-esc = 清除  Esc
show-panel = 显示详情面板  Ctrl+D
hide-panel = 隐藏详情面板  Ctrl+D
details = 详情
back-to-devices = 返回设备列表  Esc
more-views = 更多视图
filter-tip = 只显示部分连接类型或状态
filter = 筛选
connection-filter = 连接：显示以下任一类型
state-filter = 状态：仅显示符合的设备
instead-of-devices = 替代设备列表
clear-filters = 清除筛选
range-count = { $shown } / { $total }
show-view = 在此显示{ $view }
remove-filter = 移除“{ $filter }”筛选

## Main window

disconnected-tip = 未连接
click-details = 点击查看详情
kpi-slow = 运行速度低于自身能力的设备 · 点击查看第一个
kpi-dropout = 今天自行断开的磁盘 · 点击查看
kpi-driver = 缺少驱动程序及系统报告有问题的设备 · 点击查看第一个
kpi-no-drivers = 缺少驱动程序及系统报告有问题的设备 · 无
reading-devices = 正在读取设备…
nothing-here = 此系统上暂无可显示的内容
more = 更多
more-connections = 更多连接类型
cards-tip = 卡片  Ctrl+1
table-tip = 表格  Ctrl+2
board-tip = 主板：通道、插槽和设备插在哪里  Ctrl+3
tree-tip = 树形：控制器、端口、设备  Ctrl+4
scan-tip = 扫描检测硬件改动  F5
scanning = 扫描中
scan = 扫描
restart-update = 重启以更新
update = 更新
settings-tip = 设置  Ctrl+,
theme-system-tip = 深色或浅色（当前跟随系统）  Ctrl+Shift+L
theme-tip = 深色或浅色  Ctrl+Shift+L
no-speeds = 未报告链路速度
none = 无
today-short = 今天
all-fine = 一切正常
nothing-connected = 未插任何设备
nothing-matches = 没有符合这些筛选条件的内容。
off-short = 关
bus = 总线
port = 端口
off = 关闭
everything-ok = 没有问题。一切都以应有的速度运行。
no-matching-issues = 没有与查找框或筛选条件匹配的问题。
copy-message = 复制消息
copy-advice = 复制消息和建议
new-issues = { $count } 个新问题
safe-to-unplug = 现在可以拔出 { $name } 了。
running-of = 运行于 { $running }，最高 { $capable }
running = 运行于 { $speed }
reachable-ports = { $port } · 伸手可插的空闲端口
click-issue = { $title } · 点击查看
full-speed = 全速
slow-links = 慢速链路
dropouts = 掉线
drivers = 驱动
kpi-devices = 当前连接的设备及其所在端口
kpi-full = 以设备最高速度运行的链路
kpi-no-slow = 运行速度低于自身能力的设备 · 目前没有
kpi-no-dropouts = 今天自行断开的磁盘 · 无
update-ready-tip = Plugged { $version } 已就绪：立即重启，或在退出 Plugged 时安装
update-out-tip = Plugged { $version } 已发布：查看新增内容
count-ports =
    { $count ->
       *[other] { $count } 个端口
    }
nothing-found = 没有与“{ $query }”匹配的内容。

## Device details

select-device = 选择一个设备以查看其连接方式。
rename-help = Enter 保存，Esc 取消。留空则恢复型号名称。
rename-tip = 重命名（仅在本机的 Plugged 中生效）
paired-not-connected = 已配对，但当前未连接。
lanes-from = 通道来源
slot = 插槽
health = 健康状况
type = 类型
temperature = 温度
used-for = 用途
link = 链路
interface = 接口
signal = 信号
errors = 错误
standard = 标准
polling = 轮询
removable = 可移动
yes = 是
vendor = 供应商
maker = 制造商
driver = 驱动程序
version-label = 版本
date = 日期
provider = 提供商
none-installed = 未安装
battery = 电池
last-known = 上次读数
search-online-tip = 在线搜索  Ctrl+Shift+G
choose-engine = 选择搜索引擎
eject-tip = 让系统完成写入并释放磁盘，与“安全删除硬件”相同
ejecting = 正在弹出…
safe-eject = 安全弹出
copy-id = 复制 ID
system-information = 系统信息
windows-system-tip = 打开“系统信息”，即 Windows 自带的主板、处理器和 BIOS 报告
properties = 属性
device-properties-tip = 打开设备管理器中此设备的“属性”：驱动程序、事件和设置
mac-system-tip = 打开“系统信息”，即 macOS 自带的硬件报告
copy-all = 全部复制
wear = 磨损
wear-percent = 额定寿命的 { $wear }%
link-errors = 接收 { $received }，发送 { $sent }
power = 供电
power-request = 请求 { $current } mA
kind = 种类
search-online = 在线搜索 · { $engine }
searches-for = 搜索“{ $query }”。
copy-version-tip = 复制版本号  Ctrl+Shift+C
copy-name-tip = 复制名称  Ctrl+Shift+C
copy-hardware-id-tip = 复制硬件 ID  Ctrl+Shift+C
copy-part-tip = 复制部件号  Ctrl+Shift+C
copy-device-id-tip = 复制设备 ID  Ctrl+Shift+C
copy-id-tip = 复制 ID  Ctrl+Shift+C
raw-properties = 原始属性（{ $count }）

## Export and status bar

export-md-note = 供阅读或粘贴
export-json-note = 包含所有细节
export-csv-note = 用于电子表格
export-tip = 保存包含所有设备和问题的报告
export-ids = 包含序列号
export-ids-tip = 仅限 JSON：加入系统的设备 ID 和原始属性，其中可能包含序列号
export = 导出
scanning-busy = 正在扫描…
live-tip = 实时：插拔设备时系统会通知 Plugged
manual-tip = 手动：此系统不允许 Plugged 监视变化，插入设备后请按“扫描”(F5)
live = 实时
manual = 手动
saved = 已保存 { $path }
save-error = 无法保存 { $path }：{ $error }
scanned = 扫描于 { $time } · { $count ->
       *[other] { $count } 处变化
    }
last-scan = 上次扫描 { $time }
not-reported-count =
    { $count ->
       *[other] { $count } 项未报告
    }
report-title = Plugged 报告

## Connections

all = 全部
issues = 问题
log = 日志
leftovers = 残留项
not-connected = 未连接
built-in-audio = 内置音频
built-in = { $bus } · 内置
count-connected = 已连接 { $count } 个
count-displays =
    { $count ->
       *[other] { $count } 台显示器
    }
free-usb =
    { $count ->
       *[other] { $count } 个空闲 { $port } 端口
    }
free-slot = 固件将 { $slot } 列为空闲
free-slot-source = 固件将 { $slot } 列为空闲 · { $source }
free-sata = { $chip } 有 { $ports } 个 SATA 接口，{ $used ->
       *[other] 已被 { $used } 个磁盘占用
    }。主板引出的接口可能少于芯片支持的数量。

## Snapshot field names and device classes

storage = 存储
audio = 音频
network = 网络
other = 其他
input = 输入
video-capture = 视频采集
unknown = 未知
hardware-id = 硬件 ID
model = 型号
part-number = 部件号
size = 容量
bank = 内存组
socket = 插座
cores = 核心
performance-cores = 性能核心
efficiency-cores = 能效核心
threads = 线程
base-clock = 基准频率
max-clock = 最高频率
clock-speed = 时钟频率
cache-l1 = L1 缓存
cache-l2 = L2 缓存
cache-l3 = L3 缓存
firmware = 固件
release-date = 发布日期
revision = 修订版本
chipset = 芯片组
chipset-link = 芯片组链路
expansion-slots = 扩展插槽
mode = 模式
modules = 模块
internal-link = 内部链路
slot-link = 到插槽的链路
slot-link-unknown = Windows 未报告此卡的该项信息
built-in-label = 内置
left-battery = 左耳电量
right-battery = 右耳电量
case-battery = 充电盒电量
computer = 电脑
phone = 手机
access-point = 网络接入点
headset = 耳麦
speaker = 扬声器
headphones = 耳机
car-audio = 车载音响
portable-audio = 便携音频
video-device = 视频设备
audio-device = 音频设备
keyboard = 键盘
mouse = 鼠标
keyboard-mouse = 键盘和鼠标
game-controller = 游戏手柄
tablet = 数位板
remote-control = 遥控器
input-device = 输入设备
printer-camera = 打印机或相机
wearable = 可穿戴设备
toy = 玩具
health-device = 健康设备
instance-id = 实例 ID
class = 类
enumerator = 枚举器
service = 服务
location = 位置
pcie-link = PCIe 链路
interfaces = 接口
bluetooth-classic = 经典蓝牙

## Board

this-computer = 这台电脑
lane-map = 通道分配
lane-map-tip = 哪些设备使用 CPU 的通道，哪些共享芯片组链路
placement = 位置
placement-tip = 后面板、前面板或主板上
drawing = 示意图
drawing-tip = 标有你的插槽和设备的典型主板示意图
no-lane-info = 此系统不报告 PCIe 通道来自哪里。“位置”仍然可用。
cpu-lanes = CPU 通道
no-chipset-link = 此系统未报告芯片组到 CPU 的链路。
processor = 处理器
via-chipset = 经芯片组
memory-direct = 内存直接与 CPU 通信，不经过 PCIe 通道
lanes = 通道
back-empty = 后面板上没有设备。
back-guess = 根据设备类型推测。选择设备即可更正。
front-empty = 还没有标记为前面板的设备。选择设备后点“前面板”。
placement-saved = 由你设置。保存在这台电脑上。
placement-board = 插槽、M.2、内存和机内接针。
where-connected = 它插在哪里？
placement-windows = 推测结果：Windows 把大多数端口报告为后置，即使是机内端口。
placement-guess = 根据系统报告推测。如有错误，请选择正确位置。
no-board = 固件未描述这块主板，因此没有可绘制的内容。
back-panel = 后面板
memory-unknown = 内存：未报告
used-chipset = 使用中，走芯片组通道
in-use = 使用中
free = 空闲
no-sata-drives = SATA：无磁盘
unknown-link = 链路未报告
front-tip = 你标记为前面板的设备。选择设备后点“前面板”即可移到这里。
lanes-cpu = 来自 CPU 的通道
lanes-chipset = 来自芯片组的通道
below-best = 低于最佳速度运行
drawing-note = 插槽、端口和通道信息来自固件和 PCI 树；位置按典型 ATX 布局绘制，并非你主板的实际布局。
front-panel = 前面板
on-board = 主板上
back = 后面板
front = 前面板
lanes-of = x{ $used } / { $total }
details-sentence = 点击查看详情。
chipset-name = { $name } 芯片组
chipset-lanes = x{ $width } 连到芯片组
lanes-used = 已用 { $count }
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] ，另有 { $other } 个在芯片组的 USB 和 SATA 上
    } · 共用一条到 CPU 的 { $link } 链路，总带宽约 { $speed } GB/s。
chipset-limit = 芯片组下的设备合计可用 x{ $requested }，但它到 CPU 的链路只有 x{ $width }。多个设备同时繁忙时会互相拖慢。
lane-demand = x{ $width } 链路上请求了 x{ $requested }
lane-capacity = x{ $requested } / x{ $width }
cpu-lanes-used =
    { $count ->
       *[other] 已用 { $count } 条通道
    }
cpu-link = 到 CPU 为 x{ $width } 链路
usb-cpu = CPU 的 USB 控制器上有 { count-devices }
usb-chipset = 芯片组的 USB 控制器上有 { count-devices }
count-drives =
    { $count ->
       *[other] { $count } 个磁盘
    }
chipset-shared-lanes = x{ $width } 连到芯片组，由 { count-devices }共享，合计请求 x{ $requested }
chipset-overview = 芯片组 x{ $width }，{ $count } 个设备共享
wireless-count =
    { $count ->
       *[other] { $count } 个蓝牙设备以无线方式连接。
    }
plugged-back = 插在后面板上
plugged-front = 插在前面板上
plugged-board = 插在主板上
more-devices = 另有 { $count } 个
count-free-ports =
    { $count ->
       *[other] { $count } 个空闲端口
    }
cpu-targets = { $cpu } · 通道连接 { count-devices }和芯片组
memory-usage = 内存插槽已用 { $used } / { $total }：{ $modules }
slot-tip = { $name } · { $kind } x{ $width } 插槽 · { $description }
chipset-devices = { $name } 芯片组 · 到 CPU { $link } · { $count ->
       *[other] 下挂 { $count } 个 PCIe 设备
    }
front-count = 前面板：{ $count }

## Issues

dropout = 掉线
speed = 速度
missing-driver-help = 未安装驱动程序。搜索硬件 ID 即可找到。
slow-memory-help = 内存运行速度低于额定值。有些主板在插的内存条较多时会降频；否则请检查 BIOS 中的内存设置（XMP 或 EXPO）。
slow-chipset-help = 插槽提供的通道少于设备可用的数量，而且它位于芯片组之后，还要与那里的所有设备共享芯片组到 CPU 的唯一链路。直连 CPU 的插槽能提供全部通道：请查阅主板手册确认是哪些插槽。
slow-pcie-help = 插槽提供的通道少于设备可用的数量。许多主板将部分 M.2 和 PCIe 插槽接为 x1 或 x2，或在插槽之间共享通道：请查阅主板手册，找一个全速插槽。
slow-generation-help = 通道数已满，但运行在较旧的 PCIe 代次（{ $running } 而非 { $capable }）。可能是插槽本身较旧（芯片组引出的插槽常见如此），也可能是链路协商出的速度低于应有值。请查阅主板手册找更快的插槽；如果此插槽本应更快，请重新插紧设备，并在 BIOS 中查看该插槽的 PCIe 速度设置。
slow-port-help = 瓶颈在端口或插槽。换一个更快的试试。
slow-hub-help = 端口与设备之间有一个较慢的集线器。请将设备直接插到电脑上。
slow-cable-help = 端口支持更高速度，因此瓶颈很可能是线缆或转接头。
slow-other-help = 电脑与设备之间的某个环节使链路低于设备能达到的速度。
issue-hardware-id = 硬件 ID：{ $id }
issue-device = 设备：{ $model }
ratio-gbps = { $running } Gbps（最高 { $capable } Gbps）
ratio-pcie = { $running }（而非 { $capable }）
ratio = { $running }（最高 { $capable }）
dropout-times =
    { $count ->
       *[other] { $count } 次
    }
issue-dropout = { $device } 今天掉线 { dropout-times }
dropout-help = 今天掉线 { dropout-times }，最近一次在 { $gap } 秒后恢复。常见原因是线缆松动、端口磨损或端口供电不足。
issue-driver = { $device } 没有驱动程序
issue-problem = { $device } 报告了问题（代码 { $code }）
problem-part-help = Windows 报告 { $part }（此设备的一个组成部分）出现问题代码 { $code }；其余部分可能工作正常。请打开设备管理器查看详情。
problem-help = Windows 报告问题代码 { $code }。请打开设备管理器查看详情。
issue-speed = { $device } 的运行速度为 { $ratio }
slow-refresh-help = 显示器在此分辨率下每秒可刷新 { $maximum } 次，但当前设为 { $running }。请在显示设置中选择 { $capable }（Windows：设置 › 系统 › 屏幕 › 高级显示器设置；macOS：系统设置 › 显示器）。笔记本电脑用电池时可能会降低刷新率以省电。如果没有更高的选项，则瓶颈在线缆或端口。

## Drive health

healthy = 良好
warning = 警告
failing = 即将损坏
not-reported = 未报告
failing-help = 磁盘自身报告正在发生故障。请立即复制出需要的数据，然后更换它。
health-help = 磁盘报告自身存在问题（磨损、备用块或错误）。请确保已备份，并计划更换。
worn-help = SSD 有额定写入量。超过 100% 后很多仍能继续工作，但请确保已备份。
hot-help = 磁盘过热会自行降速。给 M.2 磁盘加散热片或加强其上方的风流会有帮助。
issue-failing = { $device } 报告即将损坏
issue-health = { $device } 报告健康警告
issue-wear = { $device } 已使用额定寿命的 { $percent }%
issue-hot = { $device } 温度过高（{ $temperature } °C）

## Network links

no-link = 未插网线或无链路
full-duplex = 全双工
half-duplex = 半双工
ethernet-min = 有线网卡至少支持 1 Gbps
gigabit-help = 如果路由器或交换机只支持 1 Gbps，这属于正常现象：链路以较慢一端的速度运行。如果另一端也更快，请检查网线（2.5 Gbps 需 Cat 5e 或更好，5 和 10 Gbps 需 Cat 6）以及端口的速度设置。
network-speed-help = 链路速度低于网卡能力。常见原因：网线或水晶头损坏；旧网线四对线中只接了两对（Cat 5 或扁平线）；交换机或路由器端口较慢或被固定了速度；长距离布线中某处接头不良。换一根网线、换一个端口试试；如果速度变了，原因就在那里。
half-duplex-help = 半双工表示链路不能同时收发，冲突会拖慢速度。通常是一端固定了速度、另一端自动协商所致。请将网卡和交换机端口都设为自动，或更换网线。
wifi-errors-help = Wi-Fi 帧传输失败：干扰、距离或信道拥挤所致。靠近接入点，或让接入点改用较空闲的信道，通常会有改善。
wired-errors-help = 数据包到达时已损坏（校验和错误、短帧）。有线链路上几乎总是网线、水晶头或对端端口的问题：先换网线，再换交换机端口。
weak-wifi-help = 信号弱会导致速度降低和掉线。靠近接入点或 Mesh 节点，或远离金属和厚墙；对固定不动的电脑，有线连接更稳定。
channel = 信道 { $channel }
adapter-capable = 可达 { $speed }
issue-network = { $device } 的连接速度为 { $speed }（{ $capability }）
issue-half-duplex = { $device } 运行在半双工模式
issue-link-errors = { $device } 的链路上有 { $errors } 个错误
issue-weak-wifi = { $device } 的 Wi-Fi 信号弱

## Speed notes

integrated-graphics = 内置于 CPU。其 PCIe 链路是 CPU 自身的内部连接：不占插槽，也不占用显卡和磁盘使用的通道。
graphics-cards = 显卡
network-adapters = Wi-Fi 和网络适配器
some-devices = 部分设备
wifi-lanes-note = 使用了其支持的 { $capable } 条 PCIe 通道中的 { $running } 条。M.2 的 Wi-Fi 插槽通常只有一条通道，PCIe 3.0 及以上的单通道约为 7.9 Gbps，超过 Wi-Fi 实际能达到的速度。无需处理。
network-lanes-note = 运行于 { $running }，低于其支持的 { $capable }。这仍可承载约 { $carries } Gbps，足够 { $needs } 网口使用。无需处理，除非该网卡有多个端口同时繁忙。
laptop-link-note = 运行于 { $running }；设备本身最高支持 { $capable }。笔记本电脑中此链路的接法由厂商决定，没有其他插槽可换。无需处理。
older-slot-note = 运行于 { $running }；最高支持 { $capable }。插槽为 PCIe { $slot }.0 时这是正常的。如果主板还有 PCIe { $best }.0 插槽，手册会说明是哪一个。
idle-note = 当前运行于 PCIe { $running }.0，最高可达 { $capable }.0。{ $devices }在空闲时会降低链路速度以省电，负载升高时再提速。无需处理。
idle-lanes-note = 当前运行于 { $running }，最高可达 { $capable }。显卡在空闲时可能会降低链路速度并减少使用的通道，负载升高时再恢复。要确认，请在运行游戏或 3D 应用时按 F5：如果仍是 x{ $lanes }，说明插槽提供的通道少于显卡可用的通道。
memory-rated-note = 运行于 { $running } MT/s，即 { $generation } 的基准速度，但其部件号（{ $part }）表明额定速度为 { $rated } MT/s。在 BIOS 中开启内存配置文件（XMP，AMD 主板为 EXPO）即可按额定速度运行。
memory-base-note = 运行于 { $running } MT/s，即 { $generation } 的基准速度。很多套装的额定速度更高：标签上会注明，例如 { $generation }-{ $example }。如果你的是这样，请在 BIOS 中开启内存配置文件（XMP，AMD 主板为 EXPO）。笔记本电脑和部分主板没有此选项。
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = 每通道 { $speed } GT/s
memory-clock = 内存时钟 { $clock } MHz
refresh-rate =
    { $count ->
       *[other] 每秒刷新 { $count } 次
    }

## System

motherboard = 主板
count-cores =
    { $count ->
       *[other] { $count } 核
    }
count-threads =
    { $count ->
       *[other] { $count } 线程
    }
cpu-socket = CPU 插座 · { $socket }
cpu-processor = 处理器 · { $socket }
count-slots =
    { $count ->
       *[other] { $count } 个插槽
    }
memory-unreported = 内存条：固件未报告。
unnamed-slot = 插槽
onboard-audio = 板载音频 · USB
onboard-audio-tip = 主板的声卡芯片，接在内部 USB 端口上
built-in-cpu = 内置于 CPU
internal-no-lanes = 内部链路 · 不占插槽通道
memory-spec = { $kind } · 插槽 { $used } / { $total } · { $size } GB
memory-channels = { $count ->
       *[other] { $count } 通道
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB 集线器
internal-usb = 内部 USB
usb2-hub = USB 2.0 集线器
serial-part = 其串行端口
hid-part = 其 HID 接口
audio-part = 其音频部分
usb-part = 其 USB 接口
sata-controller = SATA 控制器
display-outputs = 显示输出
controller-number = 控制器 { $number }
port-name = { $bus } · 端口 { $number }
radio-on = 蓝牙无线电 · 经 { $transport }
device-part = 其{ $class }部分
via = { $speed } · 经 { $receiver }
gpu-outputs = { $gpu } 的输出
hub = 集线器
internal-display = 内置显示屏
internal = 内置
radio = 蓝牙无线电
bus-number = 总线 { $number }
unnamed-usb = USB 设备 { $id }
unnamed-pci = PCI 设备 { $id }
memory-gb = { $size } GB 内存
graphics = 图形
network-adapter = 网络适配器
internal-drive = 内置磁盘
drive = 磁盘
internal-ssd = 内置 SSD
external-display = 外接显示器
system-firmware = 系统固件
unified-memory = 统一内存
usb-bus-number = USB 总线 { $number }
drive-on = { $bus } 磁盘
usb-storage = { $speed } · USB 存储
radio-chip = 蓝牙无线电 · { $chip }

## Safe eject and probe errors

eject-disconnected = 设备已不再连接
eject-in-use = Windows 无法弹出它：仍有程序在使用。请关闭其中的文件或窗口后重试。
eject-in-use-by = Windows 无法弹出它：正在被使用（{ $app }）。请关闭其中的文件或窗口后重试。
eject-windows = Windows 无法弹出它（错误 { $code }）
eject-mac = macOS 无法弹出它：{ $error }
eject-linux = 无法弹出：{ $error }
health-admin = 温度、磨损和使用时长：Windows 只向管理员提供
packages-read = 无法读取驱动程序存储中的包列表
unsupported-system = Plugged 支持在 Windows、macOS 和 Linux 上读取设备；不支持此系统。
not-ejectable-disk = Plugged 无法弹出此磁盘
diskutil-missing = diskutil 不可用
eject-unsupported = 此系统不支持安全弹出
not-ejectable-drive = Plugged 无法弹出此驱动器
udisks-missing = 安全弹出需要 udisks (udisksctl)，但未安装
bluez-note = 无法列出已配对的蓝牙设备：蓝牙服务 (BlueZ) 没有响应。
memory-root = 读取需要 root 权限 (sudo plugged list)
usb-root = USB 设备的最高速度按 USB 版本估算：要精确读取需要 root 权限 (sudo plugged)。
health-root = 读取磁盘健康报告需要 root 权限：sudo smartctl -a
mac-no-bluetooth = 蓝牙设备：“系统信息”未提供蓝牙报告。
mac-unreported = macOS 未报告

faster-port-help = { $here } 让它以 { $running } 运行。{ $free } 空闲且支持 { $speed }：请换到那里。如果是硬盘，请先弹出。
issue-hub-power = { $device }：所接设备最多可能需要 { $asks } mA，但它只得到 { $gets } mA
hub-power-help = 这个集线器没有独立电源，所接设备共用一个端口的供电。同时用电时设备可能掉线。请使用带独立电源的集线器，或把硬盘、充电设备直接接到电脑上。
rear-usb = 后置 USB
front-usb = 前置 USB
port-name-c = { $bus } · USB-C 端口 { $number }
port-short = 端口 { $number }
port-short-c = USB-C 端口 { $number }
startup = 启动
settings-startup = 设置：启动
start-at-login = 登录时启动
start-at-login-help = 在托盘中打开，不显示窗口：点击图标即可查看窗口。关闭窗口会退出 Plugged。
start-at-login-error = 无法更改：{ $error }
startup-store = 此版本无法将自己加入登录启动项。请在系统的启动设置中开启。
live-stats = 实时数据
settings-live-stats = 设置：实时数据
stats-show = 在任务栏显示实时数据
stats-help = 全屏应用会盖住它，隐藏时停止读取。开启后，关闭窗口时 Plugged 会留在托盘中。
stats-items-help = 点击数值可更改，拖动可移动。显卡数值需要 NVIDIA 显卡。
stats-upload = 上传
stats-download = 下载
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU 温度
stats-layout = 布局
stats-two-rows = 两行
stats-one-row = 一行
stats-colours = 颜色
stats-plain = 素色
stats-text = 文字大小
stats-small = 小
stats-medium = 中
stats-large = 大
stats-every = 更新间隔
stats-task-manager = 双击打开任务管理器
sensor-update = 更新传感器…
sensor-silent = Plugged 的传感器已安装，但没有给出温度。请重启 Windows，并检查反作弊是否阻止了它的驱动程序 PawnIO。
sensor-store = 暂无 CPU 温度：在 Windows 上读取它需要驱动程序，而 Microsoft Store 版本不会添加。运行 Argus、HWiNFO 或 Core Temp 时会显示温度。
sensor-add = 添加 Plugged 的传感器…
sensor-remove = 移除传感器
sensor-confirm = 这会添加一个只读取 CPU 温度的小型 Windows 服务；如果尚未安装，还会添加由 Microsoft 签名、从作者处下载的 PawnIO 驱动程序。Windows 会请求一次管理员权限。某些反作弊（如 FACEIT）可能会阻止该驱动程序。
sensor-yes = 添加
sensor-no = 暂不
sensor-working = 正在处理… Windows 可能会请求许可。
sensor-unsupported = 传感器无法读取此处理器，因此未添加任何内容。
sensor-download = 无法下载驱动程序。请检查网络连接后重试。
sensor-restart = 驱动程序已安装。请重启 Windows，然后再次添加传感器。
sensor-failed = 未成功。请重试，或先重启 Windows。
stats-network = 网络速度
stats-cpu-temp = CPU 温度
stats-vram = 显存
stats-disk = 磁盘活动
stats-bluetooth = 蓝牙设备
stats-drive-temp = 硬盘温度
stats-free = 可用空间
stats-arrived = 刚刚连接
stats-ping = 延迟
preset-classic = 经典
preset-quiet = 安静
preset-meters = 横条
preset-network = 网络
preset-classic-plus = 经典增强
preset-classic-mono = 经典单色
preset-colour-values = 彩色数值
preset-classic-mini = 经典迷你
preset-columns = 竖条
preset-colour-columns = 彩色竖条
preset-just-bars = 仅柱条
preset-history-bars = 历史柱条
preset-cpu-gpu = CPU + GPU
preset-up-down = 上传 + 下载
preset-two-columns = 两个竖条
preset-gpu-care = 显卡看护
preset-temperatures = 温度
preset-bluetooth = 蓝牙
preset-classic-bluetooth = 经典 + 蓝牙
preset-batteries = 电池
stats-all-presets = 显示全部预设
stats-customise = 自定义…
stats-running = 运行
stats-only = 仅实时数据
stats-only-help = 登录或关闭窗口后只保留任务栏部分：在打开 Plugged 之前没有托盘图标、设备提醒或历史记录。占用内存更少。
stats-remove = 移除
stats-sooner = 前移
stats-later = 后移
stats-order = 顺序
stats-label = 标签
stats-colour = 颜色
stats-own-colour = 默认颜色
stats-show-as = 显示为
show-text = 文字
show-meter = 横条
show-column = 竖条
show-bar = 柱条
show-line = 曲线
show-history = 历史
stats-look = 外观
stats-values = 数值
stats-tint-labels = 标签
stats-tint-values = 数值
stats-font = 字体
stats-font-fixed = 等宽
stats-spacing = 间距
stats-tight = 紧凑
stats-normal = 正常
stats-wide = 宽松
stats-align = 数值对齐
stats-left = 左
stats-right = 右
stats-units = 显示单位和 % 符号
stats-names = 显示蓝牙设备名称
stats-place = 位置和点击
stats-side = 任务栏位置
stats-side-help = 左侧需要 Windows 11 且图标居中。请关闭小组件以腾出空间。
stats-hover = 指向时显示详情
stats-hide = 隐藏实时数据
stats-preset = 预设
stats-settings = 实时数据设置
stats-task-manager-name = 任务管理器
stats-source = 温度来自 { $app }。
stats-no-source = 暂无 CPU 温度：在 Windows 上读取它需要驱动程序。请添加 Plugged 自带的传感器，或运行 Argus、HWiNFO 或 Core Temp。
ping-router = 路由器
ping-lost = 丢包
ping-server = 服务器
ping-every = 检测间隔
ping-help = 每次只发送一个小请求，且仅在实时数据可见时发送。与任何网站一样，服务器会看到你的 IP 地址。
ping-internet = 互联网
ping-games = 游戏
ping-cloud = 云区域
ping-own = 自己的
ping-custom = 自定义地址
ping-valorant-region = Valorant，按地区（估算）
ping-valorant-entry = Valorant，最近的接入点
ping-valorant-region-help = 这是到该城市亚马逊数据中心的时间，而非对局服务器。对局中的延迟可能不同。
ping-valorant-entry-help = 到你附近 Valorant 流量进入亚马逊网络处的时间：低于对局中的延迟。
ping-cloud-help = 到该城市亚马逊数据中心的时间：可作为托管在那里的游戏和应用的粗略参考。
ping-valve-help = Valve 为此游戏提供的中继。地址来自 Valve 的公开列表，每次开始检测时 Plugged 都会读取。
ping-loading = 正在测量最近的…
ping-no-list = 无法获取 Valve 的列表
ping-address = 地址
ping-address-help = 例如 play.example.com 的名称，或 IP 地址。不能是链接或端口号。确认无误后按 Enter。
ping-confirm = 要检测 { $host } 吗？对方会看到你的 IP 地址。请仅使用自己的或信任的服务器。
ping-confirm-yes = 使用此服务器
ping-confirm-no = 不使用
ping-refused-name = 这不是完整的服务器名称或 IP 地址。
ping-refused-plain = 只能是名称或数字：不含链接、端口、路径或空格。
ping-refused-reserved = 无法检测该地址：它属于本机或为保留地址。
startup-blocked = 已在 Windows 中关闭。请在“设置 › 应用 › 启动”中打开。
on = 开启
density = 密度
density-dense = 密集
density-compact = 紧凑
density-standard = 标准
density-help = 行和卡片的高度。
group-ports = 按位置分组端口
group-ports-help = USB 端口的卡片会排在“后置 USB”等标题下。关闭后显示为一个列表并使用完整名称，与 1.0 之前相同。
group-ports-tip = 按位置分组端口
ungroup-ports-tip = 将端口显示为一个列表
animations = 动画
animations-help = “系统”会遵循电脑的减弱动态效果设置。
quiet-hours = 免打扰时段
quiet-times = 开始和结束
quiet-help = 按这台电脑的时钟，在此时段内不发通知。问题仍会显示在 Plugged 中。
keep-history = 保留设备历史记录
menu-show = 显示详情
menu-board = 在主板上显示
menu-search = 在线搜索
copy-details = 复制详情
copy-details-tip = 复制此处显示的全部内容，不含序列号  Ctrl+C
copy-selected-details = 复制所选设备的详情
unplug-title = 可以安全拔出
done = 完成
ejected-event = 已安全弹出
history-title = 历史记录，最近 30 天
history-note = 仅保存在这台电脑上。可在设置中关闭或清除。
other-ports = 其他连接
sort-tip = 按此列排序。再次点击可反向，第三次恢复默认顺序。
find-or-run = 查找或运行命令
shortcuts = 键盘快捷键
shortcuts-short = 快捷键
shortcuts-tip = 键盘快捷键  ?
sc-palette = 命令和设备
sc-find = 查找
sc-scan = 重新扫描
sc-views = 卡片、表格、主板、树
sc-step = 上一个或下一个设备
sc-controls = 在控件之间移动
sc-panel = 详情面板
sc-copy-details = 复制详情
sc-copy-id = 复制 ID
sc-search = 在线搜索
sc-settings = 设置
sc-close = 关闭菜单或弹窗
sc-list = 显示此列表
