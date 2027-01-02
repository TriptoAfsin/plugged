# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = 關於 Plugged
menu-settings = 設定…
quit = 結束 Plugged
menu-view = 檢視
cards = 卡片
table = 表格
board = 主機板
tree = 樹狀
command-palette = 命令選擇區
menu-scan = 掃描硬體變更
find = 尋找
menu-details = 詳細資料面板
menu-theme = 深色或淺色
no-vulkan = Plugged 無法開啟視窗：此系統沒有可用的 Vulkan 顯示卡驅動程式。請安裝你所用發行版的 Vulkan 驅動程式（Debian 與 Ubuntu：mesa-vulkan-drivers；Fedora：mesa-vulkan-drivers；Arch：vulkan-radeon、vulkan-intel 或 nvidia-utils）。命令列不需要它也能使用：plugged summary、plugged list、plugged report --json。
update-start-error = Plugged：無法開始安裝更新：{ $error }

## Settings

appearance = 外觀
devices = 裝置
notifications = 通知
log-and-data = 記錄與資料
fleet = 機群
agents = AI 代理
updates = 更新
no-home = 沒有家目錄
settings = 設定
close-esc = 關閉  Esc
settings-apply = 變更立即生效。按 Esc 關閉。
system = 系統
dark = 深色
light = 淺色
theme = 主題
theme-system-help = 「系統」會跟隨電腦的淺色或深色設定。
accent = 強調色
accent-help = 用於選取項目、連結和已開啟的按鈕。狀態顏色的意義不變。
scale = 介面縮放
scale-help = 文字、列與圖示一起放大或縮小。
settings-panel = 顯示詳細資料面板 (Ctrl+D)
settings-show-hidden = 顯示虛擬與軟體裝置
show-hidden-help = 軟體裝置、虛擬介面卡和系統內部元件。它們並沒有插在任何地方，因此預設隱藏。
update-check-help = 向 plugged.t21.dev 和 GitHub 查詢最新版本。不會傳送任何關於你或你裝置的資訊。
notify-problems = 斷線或出現新問題時通知我
notify-help = 僅在 Plugged 視窗不在最前面時通知：磁碟機斷線、連結過慢或出錯、磁碟機健康警告、缺少驅動程式。
settings-data-help = 30 天事件記錄與斷線紀錄存放在 events.json；設定、名稱和擺放位置存放在 settings.json。任何資料都不會離開這台電腦。
clear-history = 清除歷史記錄
open-folder = 開啟資料夾
settings-fleet-help = 在同一畫面檢視多台電腦：每台電腦把報告放到它們都能存取的資料夾，「機群」分頁會列出它們。
no-folder = 尚未選擇資料夾
open-fleet = 開啟「機群」分頁
copied = 已複製
copy = 複製
mcp-off = MCP 伺服器已關閉
mcp-waiting = MCP 伺服器已開啟，正在等待 AI 應用程式
mcp-switch-off = 關閉 MCP 伺服器
mcp-switch-on = 開啟 MCP 伺服器
mcp-restart = 重新啟動 MCP 伺服器
mcp-help = 讓 AI 應用程式（Claude Desktop、Claude Code、Cursor、VS Code…）向 Plugged 查詢連接了什麼、哪裡慢以及原因。唯讀：它們無法變更任何東西，Plugged 也不會透過網路傳送任何資料。裝置 ID 可能含有序號，除非應用程式要求，否則不會提供。關閉後，所有工作階段立即結束。
mcp-connect = 連接 AI 應用程式
mcp-connect-help = 開啟伺服器，再到應用程式中新增一次即可。
mcp-claude-terminal = Claude Code，在終端機中執行：
mcp-other-apps = 其他應用程式，填入其 MCP 設定：
skill-command = 或使用指令（代理技能）
skill-help = 能執行終端機指令的代理可以改用 plugged 指令，不論伺服器是否開啟。技能檔案會告訴它們用法：Claude Code 從 ~/.claude/skills/plugged/SKILL.md 讀取；其他代理則放在各自存放技能或指示的位置。
skill-copy = 複製 SKILL.md
skill-added = 已加入 Claude Code
skill-add = 加入 Claude Code
skill-save = 將技能儲存為 ~/.claude/skills/plugged/SKILL.md
mcp-running = MCP 伺服器執行中，使用者：{ $apps }
blue = 藍色
violet = 紫色
emerald = 翠綠色
orange = 橘色
pink = 粉紅色
graphite = 石墨色
language-name = 繁體中文
language = 語言
language-help = 「系統」會在支援時使用電腦的顯示語言。

## Command palette

problem = 故障
slow = 慢速
actions = 動作
scan-hardware = 掃描硬體變更
show-cards = 顯示卡片檢視
show-table = 顯示表格檢視
show-board = 顯示主機板檢視
show-tree = 顯示樹狀檢視
go-issues = 前往「問題」
go-log = 前往「記錄」
go-fleet = 前往「機群」
dark-or-light = 深色或淺色
show-details = 顯示或隱藏詳細資料面板
search-selected = 上網搜尋所選裝置
copy-selected-id = 複製所選裝置的 ID
export-markdown = 匯出 Markdown 報告
export-json = 匯出 JSON 報告
export-csv = 匯出 CSV 報告
check-updates = 檢查更新
go-leftovers = 前往「殘留項目」
settings-appearance = 設定：外觀（主題）
settings-devices = 設定：裝置（虛擬裝置）
settings-updates = 設定：更新
settings-notifications = 設定：通知
settings-data = 設定：記錄與資料
settings-fleet = 設定：機群
settings-agents = 設定：AI 代理 (MCP)
palette-find = 尋找裝置、動作或設定
no-match = 找不到相符項目。
palette-choose = 上下鍵選擇
palette-run = Enter 執行
eject-device = 安全退出：{ $name }

## Event log

today = 今天
yesterday = 昨天
log-help = 連接、中斷、斷線、速度變更和掃描。在這台電腦上保留 30 天。
forget-events = 刪除所有事件與斷線紀錄
log-empty = 尚無紀錄。插拔裝置、斷線、速度變更或掃描都會顯示在這裡。
log-no-match = 沒有符合尋找欄位的事件。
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
connected = 已連接
disconnected = 已中斷連接
speed-changed = 速度變更
scan-event = 掃描
scan-event-name = 掃描硬體變更
dropout-event = 消失 { $seconds } 秒後自行恢復

## Tray menu

no-issues = 沒有問題
recently-connected = 最近連接
tray-mcp-running = MCP 伺服器 · 執行中
tray-mcp-waiting = MCP 伺服器 · 已開啟，無 AI 應用程式連接
tray-mcp-off = 關閉 MCP 伺服器
tray-mcp-on = 開啟 MCP 伺服器
open-plugged = 開啟 Plugged
tray-settings = 設定…
an-ai-app = 某個 AI 應用程式
tray-devices = Plugged · { $count ->
       *[other] { $count } 個裝置
    }
tray-issues = 問題 · { $count }
tray-all-issues = 全部 { $count } 個問題…
tray-used-by = { $app } 使用中
tray-has-issues = Plugged：有問題

## About and updates

open-store = 開啟 Microsoft Store
open-store-tip = 開啟 Store 的「下載」頁面，更新就在那裡
update-daily = 每天檢查一次新版本。
update-off = 自動檢查已關閉。
checking-busy = 正在檢查…
latest-version = 已是最新版本。
checking = 檢查中
check-now = 立即檢查
check-daily = 每天檢查一次更新
restart-now = 立即重新啟動
restart-tip = 結束 Plugged、安裝更新後重新開啟
downloading = 下載中
downloading-tip = 正在下載並驗證更新
install = 安裝
install-tip = 下載並驗證更新；結束 Plugged 時安裝
update-copied = 已複製。結束 Plugged 後執行
download = 下載
release-page-tip = 在瀏覽器中開啟版本發佈頁面
whats-new = 新功能
changelog-tip = 在 GitHub 上開啟變更記錄
skip = 略過
skip-tip = 略過此版本：在更新版本推出前隱藏標題列的「更新」按鈕
auto-install = 自動安裝更新
about-summary = 查看插了什麼、如何連接，以及是否以應有的最快速度運作。
source = 原始碼
licence = 授權條款
licence-name = AGPL-3.0-or-later，自由且開放原始碼
privacy = 隱私權
privacy-summary = 無遙測、無帳號
safety = 安全性
safety-summary = 唯讀：絕不變更驅動程式或硬體
report-issue = 回報問題
releases = 版本發佈
privacy-policy = 隱私權政策
terms = 使用條款
update-available = 版本 { $version } 已推出。
update-downloading = 正在下載版本 { $version }…
update-ready = 版本 { $version } 已就緒，結束 Plugged 時安裝。
copy-cmd = 複製 { $command }
copy-cmd-tip = 複製 { $command }，供終端機使用
open-url = 在瀏覽器中開啟 { $url }
version = 版本 { $version }
store-hint = Microsoft Store 會自行安裝新版本。
flatpak-hint = 軟體中心會安裝新版本，也可執行：flatpak update
github-response = GitHub 傳回了非預期的內容
github-empty = GitHub 上尚無發佈版本
website-response = 網站傳回了非預期的內容
update-check-failed = 無法檢查更新。請檢查網路連線後再試一次。
update-no-curl = 無法檢查更新：無法使用 curl
github-busy = GitHub 忙碌中，要求 Plugged 稍候。請一小時後再試。
setup-hint = 下載並驗證新版本，結束 Plugged 時安裝。屆時 Windows 會要求系統管理員權限。
portable-hint = 下載並驗證新版本，結束 Plugged 時放入此資料夾。
install-hint = 下載並驗證新版本，結束 Plugged 時安裝。
bad-version = 發佈版本的版本號碼似乎有誤
download-folder = 無法建立下載用的資料夾
checksum-read = 無法讀取發佈版本的總和檢查碼
checksum-failed = 下載的檔案與總和檢查碼不符，因此未安裝
download-no-curl = 無法下載（無法使用 curl）
download-failed = 下載失敗。請檢查網路連線後再試一次。
download-read = 無法讀取下載的檔案
update-folder = 無法建立更新用的資料夾
update-no-tar = 無法解壓縮更新（無法使用 tar）
unpack-failed = 無法解壓縮更新
make-runnable = 無法將更新設為可執行
dmg-open = 無法開啟磁碟映像檔
dmg-copy = 無法從磁碟映像檔複製出新版本
checksum-missing = 發佈版本中沒有 { $name } 的總和檢查碼

## Fleet

use-folder = 使用此資料夾
unknown-time = 時間不明
just-now = 剛剛
fleet-title = 所有電腦集中在一處
fleet-help = 選擇每台電腦都能存取的資料夾：網路共用、NFS 掛接或 Syncthing 資料夾。每台電腦透過此分頁，或在排程工作中執行 plugged report --json --to <folder>，把報告放到那裡，此分頁會依嚴重程度列出全部。沒有伺服器，也不需帳號；除非你在某台電腦上開啟，否則任何資料都不會離開它。
choose-folder = 選擇資料夾
reading = 讀取中…
refresh = 重新整理
change-folder = 變更資料夾
fleet-share = 將這台電腦的報告放在這裡（每次插拔裝置時更新）
fleet-empty = 此資料夾中尚無報告。請在這裡和每台電腦上勾選上方選項，或在那些電腦上執行 plugged report --json --to <folder>。
ok = 正常
fleet-no-issues = 沒有問題。
minutes-ago = { $count } 分鐘前
hours-ago = { $count } 小時前
days-ago =
    { $count ->
       *[other] { $count } 天前
    }
count-problems =
    { $count ->
       *[other] { $count } 個故障
    }
count-warnings =
    { $count ->
       *[other] { $count } 個警告
    }
count-devices =
    { $count ->
       *[other] { $count } 個裝置
    }
reported-by = 由 Plugged { $version } 回報

## Leftovers (Windows)

bluetooth-settings = 藍牙設定
no-pairings = 無。所有已配對的裝置都已連接，或沒有任何配對。
pairings-tip = Windows 會一直保留配對，直到你移除為止。在「設定 › 藍牙與裝置 › 裝置」中，開啟該裝置的 ⋯ 功能表 › 移除裝置。要再次使用，請重新配對。
pairings-caution = 鍵盤與滑鼠。只是在休眠的那個可能正是你在用的，重新配對需要另一種打字或點按的方式。
never-connected = 從未連接
leftovers-help = Windows 記得但目前沒在使用的項目。Plugged 絕不移除任何東西：複製指令後在「終端機 (系統管理員)」中執行，或在裝置管理員中選擇「檢視 › 顯示隱藏裝置」，再按右鍵 › 解除安裝裝置。藍牙配對請在「設定」中移除。
device-manager = 裝置管理員
reading-short = 讀取中
reading-busy = 讀取中…
ghosts-safe = 隨身碟、手機、滑鼠、耳麥等。如果再次接上，Windows 會重新設定。
ghosts-careful = 移除這些可能會遺失設定：網路介面卡的固定 IP、磁碟機代號、COM 連接埠編號、印表機的設定。
ghosts-leave = 屬於電腦或 Windows 的一部分。請勿更動。
copy-all-commands = 複製以上全部項目的指令
copy-command = 複製指令
packages-safe = 沒有裝置使用這些套件。日後插上需要它們的裝置時，Windows Update 或製造商的安裝程式會再裝回。
packages-careful = 只有未連接的裝置使用這些套件。請先移除那些裝置；若它們還會接回，請保留套件。
packages-leave = 使用中，或以 Plugged 看不到的方式掛載（延伸模組、音訊效果、系統元件）。使用中的套件，pnputil 本來就會拒絕刪除。
unknown-maker = 製造商不明
offline-pairings = 未連接的已配對藍牙裝置（{ $count }）
last-connected = 上次連接：{ $date }
offline-devices = 未連接的裝置（{ $count }）
last-seen = 上次出現：{ $date }
driver-packages = 驅動程式套件（{ $count }）
care-safe = 可安全移除
care-caution = 小心移除
care-leave = 請勿更動
package-unused = 沒有裝置使用
package-offline =
    { $count ->
       *[other] 僅 { $count } 個未連接的裝置使用
    }
package-used =
    { $count ->
       *[other] { $count } 個已連接裝置使用中
    }

## Devices

running-at = 目前速度
capable-of = 最高支援
status = 狀態
no-driver = 無驅動程式
device = 裝置
problem-code = 代碼 { $code }

## Filters

display = 顯示器
memory = 記憶體
problems = 故障
free-ports = 閒置連接埠
filter-usb = USB 上的裝置
filter-usbc = 插在 USB-C 連接埠上的裝置
filter-pcie = PCIe 裝置與插槽：顯示卡、NVMe 磁碟機、網路卡
filter-nvme = NVMe 磁碟機
filter-sata = SATA 磁碟機
filter-bluetooth = 藍牙裝置與無線電
filter-display = 螢幕與顯示卡
filter-memory = 記憶體模組
filter-system = CPU 與 BIOS 或系統韌體
filter-slow = 僅顯示速度低於裝置能力的連結
filter-problems = 僅顯示缺少驅動程式、有問題代碼或曾斷線的裝置
filter-free = 沒插任何東西的 USB 連接埠、PCIe 與 M.2 插槽及 SATA 連接埠
find-help = 輸入文字，或依欄位縮小範圍：bus:usb、kind:storage、is:slow、is:problem、is:removable、speed:<5g。前面加 - 表示排除：-bus:bluetooth
find-placeholder = 尋找裝置、連接埠或問題
clear-esc = 清除  Esc
show-panel = 顯示詳細資料面板  Ctrl+D
hide-panel = 隱藏詳細資料面板  Ctrl+D
details = 詳細資料
back-to-devices = 返回裝置清單  Esc
more-views = 更多檢視
filter-tip = 只顯示部分連接類型或狀態
filter = 篩選
connection-filter = 連接：顯示以下任一類型
state-filter = 狀態：僅顯示符合的裝置
instead-of-devices = 取代裝置清單
clear-filters = 清除篩選
range-count = { $shown } / { $total }
show-view = 在此顯示{ $view }
remove-filter = 移除「{ $filter }」篩選

## Main window

disconnected-tip = 未連接
click-details = 點按查看詳細資料
kpi-slow = 速度低於自身能力的裝置 · 點按查看第一個
kpi-dropout = 今天自行中斷的磁碟機 · 點按查看
kpi-driver = 缺少驅動程式及系統回報有問題的裝置 · 點按查看第一個
kpi-no-drivers = 缺少驅動程式及系統回報有問題的裝置 · 無
reading-devices = 正在讀取裝置…
nothing-here = 此系統上目前沒有可顯示的內容
more = 更多
more-connections = 更多連接類型
cards-tip = 卡片  Ctrl+1
table-tip = 表格  Ctrl+2
board-tip = 主機板：通道、插槽和裝置插在哪裡  Ctrl+3
tree-tip = 樹狀：控制器、連接埠、裝置  Ctrl+4
scan-tip = 掃描硬體變更  F5
scanning = 掃描中
scan = 掃描
restart-update = 重新啟動以更新
update = 更新
settings-tip = 設定  Ctrl+,
theme-system-tip = 深色或淺色（目前跟隨系統）  Ctrl+Shift+L
theme-tip = 深色或淺色  Ctrl+Shift+L
no-speeds = 未回報連結速度
none = 無
today-short = 今天
all-fine = 一切正常
nothing-connected = 未插任何裝置
nothing-matches = 沒有符合這些篩選條件的項目。
off-short = 關
bus = 匯流排
port = 連接埠
off = 關閉
everything-ok = 沒有問題。一切都以應有的速度運作。
no-matching-issues = 沒有符合尋找欄位或篩選條件的問題。
copy-message = 複製訊息
copy-advice = 複製訊息與建議
new-issues = { $count } 個新問題
safe-to-unplug = 現在可以拔除 { $name } 了。
running-of = 速度 { $running }，最高 { $capable }
running = 速度 { $speed }
reachable-ports = { $port } · 伸手可及的閒置連接埠
click-issue = { $title } · 點按查看
full-speed = 全速
slow-links = 慢速連結
dropouts = 斷線
drivers = 驅動程式
kpi-devices = 目前連接的裝置及其所在連接埠
kpi-full = 以裝置最高速度運作的連結
kpi-no-slow = 速度低於自身能力的裝置 · 目前沒有
kpi-no-dropouts = 今天自行中斷的磁碟機 · 無
update-ready-tip = Plugged { $version } 已就緒：立即重新啟動，或在結束 Plugged 時安裝
update-out-tip = Plugged { $version } 已推出：查看新功能
count-ports =
    { $count ->
       *[other] { $count } 個連接埠
    }
nothing-found = 找不到符合「{ $query }」的項目。

## Device details

select-device = 選取裝置即可查看其連接方式。
rename-help = Enter 儲存，Esc 取消。留空則恢復型號名稱。
rename-tip = 重新命名（僅在這台電腦的 Plugged 中生效）
paired-not-connected = 已配對，但目前未連接。
lanes-from = 通道來源
slot = 插槽
health = 健康狀態
type = 類型
temperature = 溫度
used-for = 用途
link = 連結
interface = 介面
signal = 訊號
errors = 錯誤
standard = 標準
polling = 輪詢
removable = 卸除式
yes = 是
vendor = 廠商
maker = 製造商
driver = 驅動程式
version-label = 版本
date = 日期
provider = 提供者
none-installed = 未安裝
battery = 電池
last-known = 上次讀數
search-online-tip = 上網搜尋  Ctrl+Shift+G
choose-engine = 選擇搜尋引擎
eject-tip = 要求系統完成寫入並放開磁碟機，與「安全地移除硬體」相同
ejecting = 正在退出…
safe-eject = 安全退出
copy-id = 複製 ID
system-information = 系統資訊
windows-system-tip = 開啟「系統資訊」，即 Windows 內建的主機板、處理器和 BIOS 報告
properties = 內容
device-properties-tip = 開啟裝置管理員中此裝置的「內容」：驅動程式、事件和設定
mac-system-tip = 開啟「系統資訊」，即 macOS 內建的硬體報告
copy-all = 全部複製
wear = 耗損
wear-percent = 額定壽命的 { $wear }%
link-errors = 接收 { $received }，傳送 { $sent }
power = 電源
power-request = 要求 { $current } mA
kind = 種類
search-online = 上網搜尋 · { $engine }
searches-for = 搜尋「{ $query }」。
copy-version-tip = 複製版本  Ctrl+Shift+C
copy-name-tip = 複製名稱  Ctrl+Shift+C
copy-hardware-id-tip = 複製硬體 ID  Ctrl+Shift+C
copy-part-tip = 複製料號  Ctrl+Shift+C
copy-device-id-tip = 複製裝置 ID  Ctrl+Shift+C
copy-id-tip = 複製 ID  Ctrl+Shift+C
raw-properties = 原始屬性（{ $count }）

## Export and status bar

export-md-note = 供閱讀或貼上
export-json-note = 包含所有細節
export-csv-note = 供試算表使用
export-tip = 儲存包含所有裝置與問題的報告
export-ids = 包含序號
export-ids-tip = 僅限 JSON：加入系統的裝置 ID 和原始屬性，其中可能包含序號
export = 匯出
scanning-busy = 正在掃描…
live-tip = 即時：插拔裝置時系統會通知 Plugged
manual-tip = 手動：此系統不讓 Plugged 監看變更，插上裝置後請按「掃描」(F5)
live = 即時
manual = 手動
saved = 已儲存 { $path }
save-error = 無法儲存 { $path }：{ $error }
scanned = 掃描於 { $time } · { $count ->
       *[other] { $count } 項變更
    }
last-scan = 上次掃描 { $time }
not-reported-count =
    { $count ->
       *[other] { $count } 項未回報
    }
report-title = Plugged 報告

## Connections

all = 全部
issues = 問題
log = 記錄
leftovers = 殘留項目
not-connected = 未連接
built-in-audio = 內建音訊
built-in = { $bus } · 內建
count-connected = 已連接 { $count } 個
count-displays =
    { $count ->
       *[other] { $count } 台顯示器
    }
free-usb =
    { $count ->
       *[other] { $count } 個閒置的 { $port } 連接埠
    }
free-slot = 韌體將 { $slot } 列為空插槽
free-slot-source = 韌體將 { $slot } 列為空插槽 · { $source }
free-sata = { $chip } 有 { $ports } 個 SATA 連接埠，{ $used ->
       *[other] 已有 { $used } 台磁碟機使用
    }。主機板實際接出的連接埠可能少於晶片支援的數量。

## Snapshot field names and device classes

storage = 儲存裝置
audio = 音訊
network = 網路
other = 其他
input = 輸入
video-capture = 影像擷取
unknown = 不明
hardware-id = 硬體 ID
model = 型號
part-number = 料號
size = 容量
bank = 記憶體組
socket = 腳座
cores = 核心
performance-cores = 效能核心
efficiency-cores = 效率核心
threads = 執行緒
base-clock = 基本時脈
max-clock = 最高時脈
clock-speed = 時脈速度
cache-l1 = L1 快取
cache-l2 = L2 快取
cache-l3 = L3 快取
firmware = 韌體
release-date = 發行日期
revision = 修訂版本
chipset = 晶片組
chipset-link = 晶片組連結
expansion-slots = 擴充插槽
mode = 模式
modules = 模組
internal-link = 內部連結
slot-link = 到插槽的連結
slot-link-unknown = Windows 未回報此擴充卡的這項資訊
built-in-label = 內建
left-battery = 左耳電量
right-battery = 右耳電量
case-battery = 充電盒電量
computer = 電腦
phone = 手機
access-point = 網路存取點
headset = 耳麥
speaker = 喇叭
headphones = 耳機
car-audio = 車用音響
portable-audio = 可攜式音訊
video-device = 視訊裝置
audio-device = 音訊裝置
keyboard = 鍵盤
mouse = 滑鼠
keyboard-mouse = 鍵盤與滑鼠
game-controller = 遊戲控制器
tablet = 繪圖板
remote-control = 遙控器
input-device = 輸入裝置
printer-camera = 印表機或相機
wearable = 穿戴式裝置
toy = 玩具
health-device = 健康裝置
instance-id = 執行個體 ID
class = 類別
enumerator = 列舉值
service = 服務
location = 位置
pcie-link = PCIe 連結
interfaces = 介面
bluetooth-classic = 傳統藍牙

## Board

this-computer = 這台電腦
lane-map = 通道配置
lane-map-tip = 哪些裝置使用 CPU 的通道，哪些共用晶片組的連結
placement = 位置
placement-tip = 後方面板、前方面板或主機板上
drawing = 示意圖
drawing-tip = 標示你的插槽與裝置的典型主機板示意圖
no-lane-info = 此系統未回報 PCIe 通道的來源。「位置」仍可使用。
cpu-lanes = CPU 通道
no-chipset-link = 此系統未回報晶片組到 CPU 的連結。
processor = 處理器
via-chipset = 經晶片組
memory-direct = 記憶體直接與 CPU 通訊，不經 PCIe 通道
lanes = 通道
back-empty = 後方面板上沒有裝置。
back-guess = 依裝置類型推測。選取裝置即可更正。
front-empty = 尚未有標示為前方的裝置。選取裝置後選擇「前方」。
placement-saved = 由你設定。儲存在這台電腦上。
placement-board = 插槽、M.2、記憶體和機內排針。
where-connected = 它插在哪裡？
placement-windows = 推測結果：Windows 將大多數連接埠回報為後方，即使是機內連接埠。
placement-guess = 依系統回報推測。如有錯誤，請選擇正確位置。
no-board = 韌體未描述這張主機板，因此沒有可繪製的內容。
back-panel = 後方面板
memory-unknown = 記憶體：未回報
used-chipset = 使用中，走晶片組通道
in-use = 使用中
free = 閒置
no-sata-drives = SATA：無磁碟機
unknown-link = 未回報連結
front-tip = 你標示為前方面板的裝置。選取裝置後選擇「前方」即可移到這裡。
lanes-cpu = 來自 CPU 的通道
lanes-chipset = 來自晶片組的通道
below-best = 低於最佳速度
drawing-note = 插槽、連接埠與通道資訊來自韌體與 PCI 樹狀結構；位置依典型 ATX 配置繪製，並非你主機板的實際配置。
front-panel = 前方面板
on-board = 主機板上
back = 後方
front = 前方
lanes-of = x{ $used } / { $total }
details-sentence = 點按查看詳細資料。
chipset-name = { $name } 晶片組
chipset-lanes = x{ $width } 連到晶片組
lanes-used = 已用 { $count }
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] ，另有 { $other } 個在晶片組的 USB 與 SATA 上
    } · 共用一條到 CPU 的 { $link } 連結，總頻寬約 { $speed } GB/s。
chipset-limit = 晶片組下的裝置合計可用 x{ $requested }，但它到 CPU 的連結只有 x{ $width }。多個裝置同時忙碌時會互相拖慢。
lane-demand = x{ $width } 連結上要求了 x{ $requested }
lane-capacity = x{ $requested } / x{ $width }
cpu-lanes-used =
    { $count ->
       *[other] 已用 { $count } 條通道
    }
cpu-link = 到 CPU 為 x{ $width } 連結
usb-cpu = CPU 的 USB 控制器上有 { count-devices }
usb-chipset = 晶片組的 USB 控制器上有 { count-devices }
count-drives =
    { $count ->
       *[other] { $count } 台磁碟機
    }
chipset-shared-lanes = x{ $width } 連到晶片組，由 { count-devices }共用，合計要求 x{ $requested }
chipset-overview = 晶片組 x{ $width }，{ $count } 個裝置共用
wireless-count =
    { $count ->
       *[other] { $count } 個藍牙裝置以無線方式連接。
    }
plugged-back = 插在後方面板上
plugged-front = 插在前方面板上
plugged-board = 插在主機板上
more-devices = 另有 { $count } 個
count-free-ports =
    { $count ->
       *[other] { $count } 個閒置連接埠
    }
cpu-targets = { $cpu } · 通道連接 { count-devices }和晶片組
memory-usage = 記憶體插槽已用 { $used } / { $total }：{ $modules }
slot-tip = { $name } · { $kind } x{ $width } 插槽 · { $description }
chipset-devices = { $name } 晶片組 · 到 CPU { $link } · { $count ->
       *[other] 下接 { $count } 個 PCIe 裝置
    }
front-count = 前方面板：{ $count }

## Issues

dropout = 斷線
speed = 速度
missing-driver-help = 未安裝驅動程式。搜尋硬體 ID 即可找到。
slow-memory-help = 記憶體的速度低於額定值。有些主機板在安裝較多模組時會降速；否則請檢查 BIOS 中的記憶體設定（XMP 或 EXPO）。
slow-chipset-help = 插槽提供的通道少於裝置可用的數量，而且它位在晶片組之後，還要與那裡的所有裝置共用晶片組到 CPU 的唯一連結。直連 CPU 的插槽可提供全部通道：請查閱主機板手冊確認是哪些插槽。
slow-pcie-help = 插槽提供的通道少於裝置可用的數量。許多主機板將部分 M.2 和 PCIe 插槽接成 x1 或 x2，或讓插槽之間共用通道：請查閱主機板手冊，找一個全速插槽。
slow-generation-help = 通道數已滿，但使用較舊的 PCIe 世代（{ $running } 而非 { $capable }）。可能是插槽本身較舊（晶片組後方的插槽常是如此），也可能是連結建立的速度低於應有值。請查閱主機板手冊找更快的插槽；若此插槽應該更快，請重新插好裝置，並查看 BIOS 中該插槽的 PCIe 速度。
slow-port-help = 瓶頸在連接埠或插槽。換一個更快的試試。
slow-hub-help = 連接埠與裝置之間有個較慢的集線器。請將裝置直接插到電腦上。
slow-cable-help = 連接埠支援更高速度，因此瓶頸很可能是傳輸線或轉接器。
slow-other-help = 電腦與裝置之間的某個環節讓連結低於裝置能達到的速度。
issue-hardware-id = 硬體 ID：{ $id }
issue-device = 裝置：{ $model }
ratio-gbps = { $running } Gbps（最高 { $capable } Gbps）
ratio-pcie = { $running }（而非 { $capable }）
ratio = { $running }（最高 { $capable }）
dropout-times =
    { $count ->
       *[other] { $count } 次
    }
issue-dropout = { $device } 今天斷線 { dropout-times }
dropout-help = 今天斷線 { dropout-times }，最近一次在 { $gap } 秒後恢復。常見原因是傳輸線鬆脫、連接埠磨損，或連接埠供電不足。
issue-driver = { $device } 沒有驅動程式
issue-problem = { $device } 回報問題（代碼 { $code }）
problem-part-help = Windows 回報 { $part }（此裝置的其中一部分）有問題代碼 { $code }；其餘部分可能運作正常。請開啟裝置管理員查看詳細資料。
problem-help = Windows 回報問題代碼 { $code }。請開啟裝置管理員查看詳細資料。
issue-speed = { $device } 的運作速度為 { $ratio }
slow-refresh-help = 顯示器在此解析度下每秒可更新 { $maximum } 次，但目前設為 { $running }。請在顯示器設定中選擇 { $capable }（Windows：設定 › 系統 › 顯示器 › 進階顯示器；macOS：系統設定 › 顯示器）。筆記型電腦使用電池時可能會調低以省電。若沒有更高的選項，瓶頸就在傳輸線或連接埠。

## Drive health

healthy = 良好
warning = 警告
failing = 即將故障
not-reported = 未回報
failing-help = 磁碟機本身回報即將故障。請立即複製出需要的資料，然後更換它。
health-help = 磁碟機回報自身有問題（耗損、備用區塊或錯誤）。請確認已備份，並規劃更換。
worn-help = SSD 有額定寫入量。超過 100% 後許多仍可繼續使用，但請確認已備份。
hot-help = 磁碟機過熱會自行降速。為 M.2 磁碟機加裝散熱片或加強其上方氣流會有幫助。
issue-failing = { $device } 回報即將故障
issue-health = { $device } 回報健康警告
issue-wear = { $device } 已用掉額定壽命的 { $percent }%
issue-hot = { $device } 溫度過高（{ $temperature } °C）

## Network links

no-link = 未接網路線或沒有連結
full-duplex = 全雙工
half-duplex = 半雙工
ethernet-min = 有線網路卡至少支援 1 Gbps
gigabit-help = 如果路由器或交換器只支援 1 Gbps，這是正常的：連結以較慢一端的速度運作。若另一端也更快，請檢查網路線（2.5 Gbps 需 Cat 5e 以上，5 與 10 Gbps 需 Cat 6）以及連接埠的速度設定。
network-speed-help = 連結速度低於網路卡的能力。常見原因：網路線或接頭損壞；舊網路線四對線只接了兩對（Cat 5 或扁線）；交換器或路由器的連接埠較慢或設為固定速度；長距離佈線中某處接點不良。換一條網路線、換一個連接埠試試；若速度改變，原因就在那裡。
half-duplex-help = 半雙工表示連結無法同時收送，碰撞會拖慢速度。通常是一端設為固定速度、另一端自動協商所致。請將網路卡與交換器連接埠都設為自動，或更換網路線。
wifi-errors-help = Wi-Fi 訊框傳送失敗：干擾、距離或頻道壅塞所致。靠近存取點，或讓存取點改用較不壅塞的頻道，通常會改善。
wired-errors-help = 封包送達時已損壞（總和檢查碼錯誤、訊框過短）。有線連結上幾乎都是網路線、接頭或另一端連接埠的問題：先換網路線，再換交換器連接埠。
weak-wifi-help = 訊號弱會使速度變慢並斷線。靠近存取點或 Mesh 節點，或遠離金屬與厚牆；對固定不動的電腦，有線連接較穩定。
channel = 頻道 { $channel }
adapter-capable = 可達 { $speed }
issue-network = { $device } 的連結速度為 { $speed }（{ $capability }）
issue-half-duplex = { $device } 以半雙工運作
issue-link-errors = { $device } 的連結上有 { $errors } 個錯誤
issue-weak-wifi = { $device } 的 Wi-Fi 訊號弱

## Speed notes

integrated-graphics = 內建於 CPU。其 PCIe 連結是 CPU 自身的內部連接：不占插槽，也不占用顯示卡和磁碟機使用的通道。
graphics-cards = 顯示卡
network-adapters = Wi-Fi 與網路介面卡
some-devices = 部分裝置
wifi-lanes-note = 使用了它支援的 { $capable } 條 PCIe 通道中的 { $running } 條。M.2 的 Wi-Fi 插槽通常只有一條通道，PCIe 3.0 以上的單一通道約 7.9 Gbps，超過 Wi-Fi 實際能達到的速度。無需處理。
network-lanes-note = 速度為 { $running }，低於它支援的 { $capable }。這仍可承載約 { $carries } Gbps，足夠 { $needs } 網路埠使用。無需處理，除非此網路卡有多個連接埠同時忙碌。
laptop-link-note = 速度為 { $running }；裝置本身最高支援 { $capable }。筆記型電腦中這條連結的接法由製造商決定，沒有其他插槽可換。無需處理。
older-slot-note = 速度為 { $running }；最高支援 { $capable }。插槽為 PCIe { $slot }.0 時這是正常的。如果主機板也有 PCIe { $best }.0 插槽，手冊會說明是哪一個。
idle-note = 目前以 PCIe { $running }.0 運作，最高可達 { $capable }.0。{ $devices }在工作量少時會調低連結速度以省電，負載增加時再提高。無需處理。
idle-lanes-note = 目前以 { $running } 運作，最高可達 { $capable }。顯示卡在工作量少時可能會調低連結速度並減少使用的通道，負載增加時再恢復。若要確認，請在執行遊戲或 3D 應用程式時按 F5：如果仍是 x{ $lanes }，表示插槽提供的通道少於顯示卡可用的通道。
memory-rated-note = 速度為 { $running } MT/s，即 { $generation } 的基本速度，但料號（{ $part }）顯示其額定速度為 { $rated } MT/s。在 BIOS 中開啟記憶體設定檔（XMP，AMD 主機板為 EXPO）即可以額定速度運作。
memory-base-note = 速度為 { $running } MT/s，即 { $generation } 的基本速度。許多套裝的額定速度更高：標籤上會註明，例如 { $generation }-{ $example }。如果你的是這樣，請在 BIOS 中開啟記憶體設定檔（XMP，AMD 主機板為 EXPO）。筆記型電腦和部分主機板沒有此選項。
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = 每通道 { $speed } GT/s
memory-clock = 記憶體時脈 { $clock } MHz
refresh-rate =
    { $count ->
       *[other] 每秒更新 { $count } 次
    }

## System

motherboard = 主機板
count-cores =
    { $count ->
       *[other] { $count } 核心
    }
count-threads =
    { $count ->
       *[other] { $count } 執行緒
    }
cpu-socket = CPU 腳座 · { $socket }
cpu-processor = 處理器 · { $socket }
count-slots =
    { $count ->
       *[other] { $count } 個插槽
    }
memory-unreported = 記憶體模組：韌體未回報。
unnamed-slot = 插槽
onboard-audio = 內建音訊 · USB
onboard-audio-tip = 主機板的音效晶片，接在內部 USB 連接埠上
built-in-cpu = 內建於 CPU
internal-no-lanes = 內部連結 · 不占插槽通道
memory-spec = { $kind } · 插槽 { $used } / { $total } · { $size } GB
memory-channels = { $count ->
       *[other] { $count } 通道
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB 集線器
internal-usb = 內部 USB
usb2-hub = USB 2.0 集線器
serial-part = 其序列埠
hid-part = 其 HID 介面
audio-part = 其音訊部分
usb-part = 其 USB 介面
sata-controller = SATA 控制器
display-outputs = 顯示輸出
controller-number = 控制器 { $number }
port-name = { $bus } · 連接埠 { $number }
radio-on = 藍牙無線電 · 經 { $transport }
device-part = 其{ $class }部分
via = { $speed } · 經 { $receiver }
gpu-outputs = { $gpu } 的輸出
hub = 集線器
internal-display = 內建顯示器
internal = 內建
radio = 藍牙無線電
bus-number = 匯流排 { $number }
unnamed-usb = USB 裝置 { $id }
unnamed-pci = PCI 裝置 { $id }
memory-gb = { $size } GB 記憶體
graphics = 顯示卡
network-adapter = 網路介面卡
internal-drive = 內建磁碟機
drive = 磁碟機
internal-ssd = 內建 SSD
external-display = 外接顯示器
system-firmware = 系統韌體
unified-memory = 統一記憶體
usb-bus-number = USB 匯流排 { $number }
drive-on = { $bus } 磁碟機
usb-storage = { $speed } · USB 儲存裝置
radio-chip = 藍牙無線電 · { $chip }

## Safe eject and probe errors

eject-disconnected = 裝置已不再連接
eject-in-use = Windows 無法退出它：仍有程式在使用。請關閉其中的檔案或視窗後再試一次。
eject-in-use-by = Windows 無法退出它：正在使用中（{ $app }）。請關閉其中的檔案或視窗後再試一次。
eject-windows = Windows 無法退出它（錯誤 { $code }）
eject-mac = macOS 無法退出它：{ $error }
eject-linux = 無法退出：{ $error }
health-admin = 溫度、耗損和使用時數：Windows 只向系統管理員顯示
packages-read = 無法讀取驅動程式存放區的套件清單
unsupported-system = Plugged 可在 Windows、macOS 和 Linux 上讀取裝置；不支援此系統。
not-ejectable-disk = Plugged 無法退出此磁碟
diskutil-missing = 無法使用 diskutil
eject-unsupported = 此系統無法使用安全退出
not-ejectable-drive = Plugged 無法退出此磁碟機
udisks-missing = 安全退出需要 udisks (udisksctl)，但尚未安裝
bluez-note = 無法列出已配對的藍牙裝置：藍牙服務 (BlueZ) 沒有回應。
memory-root = 需要 root 權限才能讀取 (sudo plugged list)
usb-root = USB 裝置的最高速度是依 USB 版本推估：要準確讀取需要 root 權限 (sudo plugged)。
health-root = 磁碟機健康報告需要 root 權限：sudo smartctl -a
mac-no-bluetooth = 藍牙裝置：「系統資訊」未提供藍牙報告。
mac-unreported = macOS 未回報

faster-port-help = { $here } 讓它以 { $running } 運作。{ $free } 目前空著，支援 { $speed }：請改插到那裡。如果是磁碟機，請先退出。
issue-hub-power = { $device }：所接裝置最多可能需要 { $asks } mA，但它只得到 { $gets } mA
hub-power-help = 這個集線器沒有獨立電源，所接裝置共用一個連接埠的供電。同時用電時裝置可能斷線。請使用有獨立電源的集線器，或把磁碟機、充電裝置直接接到電腦上。
rear-usb = 後方 USB
front-usb = 前方 USB
port-name-c = { $bus } · USB-C 連接埠 { $number }
port-short = 連接埠 { $number }
port-short-c = USB-C 連接埠 { $number }
startup = 啟動
settings-startup = 設定：啟動
start-at-login = 登入時啟動
start-at-login-help = 在系統匣中開啟，不顯示視窗：點一下圖示即可查看視窗。關閉視窗會結束 Plugged。
start-at-login-error = 無法變更：{ $error }
startup-store = 此版本無法將自己加入登入啟動項目。請在系統的啟動設定中開啟。
live-stats = 即時數據
settings-live-stats = 設定：即時數據
stats-show = 在工作列顯示即時數據
stats-help = 全螢幕應用程式會蓋住它，隱藏時停止讀取。開啟後，關閉視窗時 Plugged 會留在系統匣中。
stats-items-help = 按一下數值可變更，拖曳可移動。顯示卡數值需要 NVIDIA 顯示卡。
stats-upload = 上傳
stats-download = 下載
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU 溫度
stats-layout = 版面
stats-two-rows = 兩列
stats-one-row = 一列
stats-colours = 顏色
stats-plain = 素色
stats-text = 文字大小
stats-small = 小
stats-medium = 中
stats-large = 大
stats-every = 更新間隔
stats-task-manager = 按兩下開啟工作管理員
sensor-update = 更新感測器…
sensor-silent = Plugged 的感測器已安裝，但沒有提供溫度。請重新啟動 Windows，並檢查反作弊是否封鎖了它的驅動程式 PawnIO。
sensor-store = 尚無 CPU 溫度：在 Windows 上讀取它需要驅動程式，而 Microsoft Store 版本不會新增。執行 Argus、HWiNFO 或 Core Temp 時會顯示溫度。
sensor-add = 新增 Plugged 的感測器…
sensor-remove = 移除感測器
sensor-confirm = 這會新增一個只讀取 CPU 溫度的小型 Windows 服務；若尚未安裝，也會新增由 Microsoft 簽署、從作者處下載的 PawnIO 驅動程式。Windows 會要求一次系統管理員權限。某些反作弊（如 FACEIT）可能會封鎖該驅動程式。
sensor-yes = 新增
sensor-no = 暫時不要
sensor-working = 處理中… Windows 可能會要求許可。
sensor-unsupported = 感測器無法讀取此處理器，因此未新增任何項目。
sensor-download = 無法下載驅動程式。請檢查連線後再試一次。
sensor-restart = 驅動程式已安裝。請重新啟動 Windows，然後再次新增感測器。
sensor-failed = 未成功。請再試一次，或先重新啟動 Windows。
stats-network = 網路速度
stats-cpu-temp = CPU 溫度
stats-vram = 顯示記憶體
stats-disk = 磁碟活動
stats-bluetooth = 藍牙裝置
stats-drive-temp = 磁碟機溫度
stats-free = 可用空間
stats-arrived = 剛剛連接
stats-ping = 延遲
preset-classic = 經典
preset-quiet = 安靜
preset-meters = 橫條
preset-network = 網路
preset-classic-plus = 經典加強
preset-classic-mono = 經典單色
preset-colour-values = 彩色數值
preset-classic-mini = 經典迷你
preset-columns = 直條
preset-colour-columns = 彩色直條
preset-just-bars = 僅長條
preset-history-bars = 歷史長條
preset-cpu-gpu = CPU + GPU
preset-up-down = 上傳 + 下載
preset-two-columns = 兩個直條
preset-gpu-care = 顯示卡照護
preset-temperatures = 溫度
preset-bluetooth = 藍牙
preset-classic-bluetooth = 經典 + 藍牙
preset-batteries = 電池
stats-all-presets = 顯示所有預設
stats-customise = 自訂…
stats-running = 執行
stats-only = 僅即時數據
stats-only-help = 登入或關閉視窗後只保留工作列部分：開啟 Plugged 之前沒有系統匣圖示、裝置提醒或歷程記錄。使用較少記憶體。
stats-remove = 移除
stats-sooner = 往前移
stats-later = 往後移
stats-order = 順序
stats-label = 標籤
stats-colour = 顏色
stats-own-colour = 預設顏色
stats-show-as = 顯示為
show-text = 文字
show-meter = 橫條
show-column = 直條
show-bar = 長條
show-line = 曲線
show-history = 歷史
stats-look = 外觀
stats-values = 數值
stats-tint-labels = 標籤
stats-tint-values = 數值
stats-font = 字型
stats-font-fixed = 等寬
stats-spacing = 間距
stats-tight = 緊湊
stats-normal = 一般
stats-wide = 寬鬆
stats-align = 數值對齊
stats-left = 左
stats-right = 右
stats-units = 顯示單位和 % 符號
stats-names = 顯示藍牙裝置名稱
stats-place = 位置與點按
stats-side = 工作列位置
stats-side-help = 左側需要 Windows 11 且圖示置中。請關閉小工具以騰出空間。
stats-hover = 指向時顯示詳細資料
stats-hide = 隱藏即時數據
stats-preset = 預設集
stats-settings = 即時數據設定
stats-task-manager-name = 工作管理員
stats-source = 溫度來自 { $app }。
stats-no-source = 尚無 CPU 溫度：在 Windows 上讀取它需要驅動程式。請新增 Plugged 自己的感測器，或執行 Argus、HWiNFO 或 Core Temp。
ping-router = 路由器
ping-lost = 遺失
ping-server = 伺服器
ping-every = 檢測間隔
ping-help = 每次只傳送一個小要求，且僅在即時數據可見時傳送。與任何網站一樣，伺服器會看到你的 IP 位址。
ping-internet = 網際網路
ping-games = 遊戲
ping-cloud = 雲端區域
ping-own = 自己的
ping-custom = 自訂位址
ping-valorant-region = Valorant，依地區（估計）
ping-valorant-entry = Valorant，最近的接入點
ping-valorant-region-help = 這是到該城市 Amazon 資料中心的時間，而非對戰伺服器。對戰中的延遲可能不同。
ping-valorant-entry-help = 到你附近 Valorant 流量進入 Amazon 網路處的時間：低於對戰中的延遲。
ping-cloud-help = 到該城市 Amazon 資料中心的時間：可作為託管在那裡的遊戲與應用程式的粗略參考。
ping-valve-help = Valve 為此遊戲提供的中繼。位址來自 Valve 的公開清單，每次開始檢測時 Plugged 都會讀取。
ping-loading = 正在測量最近的…
ping-no-list = 無法取得 Valve 的清單
ping-address = 位址
ping-address-help = 例如 play.example.com 的名稱，或 IP 位址。不能是連結或連接埠號碼。確認無誤後按 Enter。
ping-confirm = 要檢測 { $host } 嗎？對方會看到你的 IP 位址。請只使用自己的或信任的伺服器。
ping-confirm-yes = 使用此伺服器
ping-confirm-no = 不使用
ping-refused-name = 這不是完整的伺服器名稱或 IP 位址。
ping-refused-plain = 只能是名稱或數字：不含連結、連接埠、路徑或空格。
ping-refused-reserved = 無法檢測該位址：它屬於本機或為保留位址。
startup-blocked = 已在 Windows 中關閉。請在「設定 › 應用程式 › 啟動」中開啟。
on = 開啟
density = 密度
density-dense = 密集
density-compact = 緊湊
density-standard = 標準
density-help = 列與卡片的高度。
group-ports = 依位置分組連接埠
group-ports-help = USB 連接埠的卡片會排在「後方 USB」等標題下。關閉後會以完整名稱顯示為一個清單，與 1.0 之前相同。
group-ports-tip = 依位置分組連接埠
ungroup-ports-tip = 將連接埠顯示為一個清單
animations = 動畫
animations-help = 「系統」會依照電腦的減少動態效果設定。
quiet-hours = 勿擾時段
quiet-times = 開始與結束
quiet-help = 依這台電腦的時鐘，在此時段內不傳送通知。問題仍會顯示在 Plugged 中。
keep-history = 保留裝置歷史記錄
menu-show = 顯示詳細資料
menu-board = 在主機板上顯示
menu-search = 上網搜尋
copy-details = 複製詳細資料
copy-details-tip = 複製此處顯示的所有內容，不含序號  Ctrl+C
copy-selected-details = 複製所選裝置的詳細資料
unplug-title = 可以安全拔除
done = 完成
ejected-event = 已安全退出
history-title = 歷史記錄，最近 30 天
history-note = 只保存在這台電腦上。可在設定中關閉或清除。
other-ports = 其他連線
sort-tip = 依此欄排序。再按一次可反向，第三次恢復一般順序。
find-or-run = 尋找或執行指令
shortcuts = 鍵盤快速鍵
shortcuts-short = 快速鍵
shortcuts-tip = 鍵盤快速鍵  ?
sc-palette = 指令與裝置
sc-find = 尋找
sc-scan = 重新掃描
sc-views = 卡片、表格、主機板、樹狀
sc-step = 上一個或下一個裝置
sc-controls = 在控制項之間移動
sc-panel = 詳細資料面板
sc-copy-details = 複製詳細資料
sc-copy-id = 複製 ID
sc-search = 上網搜尋
sc-settings = 設定
sc-close = 關閉選單或視窗
sc-list = 顯示此清單
