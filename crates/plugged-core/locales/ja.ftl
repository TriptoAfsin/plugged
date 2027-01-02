# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Pluggedについて
menu-settings = 設定...
quit = Pluggedを終了
menu-view = 表示
cards = カード
table = 表
board = ボード
tree = ツリー
command-palette = コマンドパレット
menu-scan = ハードウェア変更をスキャン
find = 検索
menu-details = 詳細パネル
menu-theme = ダーク/ライト
no-vulkan = Pluggedのウィンドウを開けませんでした。このシステムには動作するVulkanグラフィックドライバーがありません。お使いのディストリビューションのVulkanドライバーをインストールしてください（DebianとUbuntu: mesa-vulkan-drivers、Fedora: mesa-vulkan-drivers、Arch: vulkan-radeon、vulkan-intel、またはnvidia-utils）。コマンドはドライバーがなくても使えます: plugged summary、plugged list、plugged report --json
update-start-error = Plugged: 更新のインストールを開始できませんでした: { $error }

## Settings

appearance = 外観
devices = デバイス
notifications = 通知
log-and-data = ログとデータ
fleet = 複数PC
agents = AIエージェント
updates = 更新
no-home = ホームフォルダーがありません
settings = 設定
close-esc = 閉じる  Esc
settings-apply = 変更はすぐに反映されます。Escで閉じます。
system = システム
dark = ダーク
light = ライト
theme = テーマ
theme-system-help = 「システム」はコンピューターのライト/ダーク設定に従います。
accent = アクセントカラー
accent-help = 選択、リンク、オンのボタンに使います。状態を示す色の意味は変わりません。
scale = 表示倍率
scale-help = テキスト、行、アイコンがまとめて拡大・縮小します。
settings-panel = 詳細パネルを表示 (Ctrl+D)
settings-show-hidden = 仮想・ソフトウェアデバイスを表示
show-hidden-help = ソフトウェアデバイス、仮想アダプター、システム内部の要素です。何かに接続されているわけではないため、既定では非表示です。
update-check-help = plugged.t21.devとGitHubに最新バージョンを問い合わせます。あなたやデバイスの情報は一切送信しません。
notify-problems = 切断や新しい問題を通知する
notify-help = Pluggedのウィンドウが前面にないときだけ通知します: ドライブの切断、遅いリンクやエラーのあるリンク、ドライブの健康状態の警告、ドライバーの不足。
settings-data-help = 30日分のイベントログと切断の記録はevents.jsonに、設定、名前、配置はsettings.jsonに保存します。このコンピューターの外には何も出ません。
clear-history = 履歴を消去
open-folder = フォルダーを開く
settings-fleet-help = 複数のコンピューターを1つの画面で確認できます。各コンピューターが、すべてからアクセスできるフォルダーにレポートを置きます。「複数PC」タブに一覧表示されます。
no-folder = フォルダーが未選択です
open-fleet = 複数PCタブを開く
copied = コピーしました
copy = コピー
mcp-off = MCPサーバーはオフです
mcp-waiting = MCPサーバーはオンで、AIアプリを待っています
mcp-switch-off = MCPサーバーをオフにする
mcp-switch-on = MCPサーバーをオンにする
mcp-restart = MCPサーバーを再起動
mcp-help = AIアプリ（Claude Desktop、Claude Code、Cursor、VS Codeなど）が、何が接続されているか、何が遅いか、その理由をPluggedに問い合わせられます。読み取り専用のため何も変更できず、Pluggedがネットワークに送信することもありません。シリアル番号を含むことがあるデバイスIDは、アプリが要求しない限り含まれません。オフにすると、すべてのセッションがすぐに終了します。
mcp-connect = AIアプリを接続
mcp-connect-help = サーバーをオンにしてから、アプリに一度追加します。
mcp-claude-terminal = Claude Code（ターミナルで実行）:
mcp-other-apps = その他のアプリ（MCP設定に追加）:
skill-command = またはコマンドを使う（エージェントスキル）
skill-help = ターミナルコマンドを実行できるエージェントは、サーバーのオン/オフに関係なくpluggedコマンドを使えます。使い方はスキルファイルに書かれています。Claude Codeは~/.claude/skills/plugged/SKILL.mdから読み込みます。他のエージェントは、それぞれのスキルや指示の保存場所に置いてください。
skill-copy = SKILL.mdをコピー
skill-added = Claude Codeに追加済み
skill-add = Claude Codeに追加
skill-save = スキルを~/.claude/skills/plugged/SKILL.mdに保存します
mcp-running = MCPサーバーは実行中です。使用中: { $apps }
blue = ブルー
violet = バイオレット
emerald = エメラルド
orange = オレンジ
pink = ピンク
graphite = グラファイト
language-name = 日本語
language = 言語
language-help = 「システム」は、対応していればコンピューターの表示言語を使います。

## Command palette

problem = 問題
slow = 低速
actions = 操作
scan-hardware = ハードウェア変更をスキャン
show-cards = カードを表示
show-table = 表を表示
show-board = ボードを表示
show-tree = ツリーを表示
go-issues = 「問題」へ移動
go-log = 「ログ」へ移動
go-fleet = 「複数PC」へ移動
dark-or-light = ダーク/ライト
show-details = 詳細パネルの表示/非表示
search-selected = 選択したデバイスをオンラインで検索
copy-selected-id = 選択したデバイスのIDをコピー
export-markdown = Markdownレポートをエクスポート
export-json = JSONレポートをエクスポート
export-csv = CSVレポートをエクスポート
check-updates = 更新を確認
go-leftovers = 「残存項目」へ移動
settings-appearance = 設定: 外観（テーマ）
settings-devices = 設定: デバイス（仮想デバイス）
settings-updates = 設定: 更新
settings-notifications = 設定: 通知
settings-data = 設定: ログとデータ
settings-fleet = 設定: 複数PC
settings-agents = 設定: AIエージェント (MCP)
palette-find = デバイス、操作、設定を検索
no-match = 一致するものがありません。
palette-choose = 上下キーで選択
palette-run = Enterで実行
eject-device = 安全な取り出し: { $name }

## Event log

today = 今日
yesterday = 昨日
log-help = 接続、切断、突然の切断、速度の変化、スキャンの記録です。このコンピューターに30日間保存します。
forget-events = すべてのイベントと切断の記録を消去します
log-empty = まだ何もありません。抜き差し、突然の切断、速度の変化、スキャンがここに表示されます。
log-no-match = 検索に一致するイベントがありません。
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
connected = 接続
disconnected = 切断
speed-changed = 速度の変化
scan-event = スキャン
scan-event-name = ハードウェア変更のスキャン
dropout-event = { $seconds }秒間切断され、自然に復帰しました

## Tray menu

no-issues = 問題なし
recently-connected = 最近の接続
tray-mcp-running = MCPサーバー · 実行中
tray-mcp-waiting = MCPサーバー · オン、AIアプリ未接続
tray-mcp-off = MCPサーバーをオフ
tray-mcp-on = MCPサーバーをオン
open-plugged = Pluggedを開く
tray-settings = 設定…
an-ai-app = AIアプリ
tray-devices = Plugged · { $count ->
       *[other] デバイス{ $count }台
    }
tray-issues = 問題 · { $count }
tray-all-issues = すべての問題（{ $count }件）…
tray-used-by = { $app }が使用中
tray-has-issues = Plugged: 問題があります

## About and updates

open-store = Microsoft Storeを開く
open-store-tip = 更新が表示されるStoreの「ダウンロード」ページを開きます
update-daily = 1日1回、新しいバージョンを確認します。
update-off = 自動確認はオフです。
checking-busy = 確認中…
latest-version = 最新バージョンです。
checking = 確認中
check-now = 今すぐ確認
check-daily = 1日1回更新を確認
restart-now = 今すぐ再起動
restart-tip = Pluggedを終了して更新をインストールし、もう一度開きます
downloading = ダウンロード中
downloading-tip = 更新をダウンロードして検証しています
install = インストール
install-tip = 更新をダウンロードして検証します。Plugged終了時にインストールされます
update-copied = コピーしました。Pluggedを終了してから実行してください
download = ダウンロード
release-page-tip = ブラウザーでリリースページを開きます
whats-new = 新機能
changelog-tip = GitHubで変更履歴を開きます
skip = スキップ
skip-tip = このバージョンをスキップ: 次の新しいバージョンまで、タイトルバーの更新ボタンを隠します
auto-install = 更新を自動でインストール
about-summary = 何が接続されているか、どうつながっているか、最大の速度で動いているかを確認できます。
source = ソース
licence = ライセンス
licence-name = AGPL-3.0-or-later、無料のオープンソース
privacy = プライバシー
privacy-summary = テレメトリーなし、アカウント不要
safety = 安全性
safety-summary = 読み取り専用: ドライバーやハードウェアを変更しません
report-issue = 問題を報告
releases = リリース
privacy-policy = プライバシーポリシー
terms = 利用規約
update-available = バージョン{ $version }が公開されています。
update-downloading = バージョン{ $version }をダウンロード中…
update-ready = バージョン{ $version }の準備ができました。Plugged終了時にインストールされます。
copy-cmd = { $command }をコピー
copy-cmd-tip = ターミナル用に{ $command }をコピーします
open-url = ブラウザーで{ $url }を開きます
version = バージョン{ $version }
store-hint = 新しいバージョンはMicrosoft Storeが自動でインストールします。
flatpak-hint = 新しいバージョンはソフトウェアセンターがインストールします。または次を実行してください: flatpak update
github-response = GitHubから想定外の応答がありました
github-empty = GitHubにはまだリリースがありません
website-response = Webサイトから想定外の応答がありました
update-check-failed = 更新を確認できませんでした。接続を確認して、もう一度お試しください。
update-no-curl = 更新を確認できませんでした: curlが使えません
github-busy = GitHubが混雑しており、Pluggedに待つよう求めています。1時間後にもう一度お試しください。
setup-hint = 新しいバージョンをダウンロードして検証し、Plugged終了時にインストールします。その際、Windowsが管理者の許可を求めます。
portable-hint = 新しいバージョンをダウンロードして検証し、Plugged終了時にこのフォルダーに配置します。
install-hint = 新しいバージョンをダウンロードして検証し、Plugged終了時にインストールします。
bad-version = リリースのバージョン番号が不正のようです
download-folder = ダウンロード用のフォルダーを作成できませんでした
checksum-read = リリースのチェックサムを読み取れませんでした
checksum-failed = ダウンロードしたファイルがチェックサムと一致しないため、インストールしませんでした
download-no-curl = ダウンロードできませんでした（curlが使えません）
download-failed = ダウンロードに失敗しました。接続を確認して、もう一度お試しください。
download-read = ダウンロードしたファイルを読み取れませんでした
update-folder = 更新用のフォルダーを作成できませんでした
update-no-tar = 更新を展開できませんでした（tarが使えません）
unpack-failed = 更新を展開できませんでした
make-runnable = 更新を実行可能にできませんでした
dmg-open = ディスクイメージを開けませんでした
dmg-copy = 新しいバージョンをディスクイメージからコピーできませんでした
checksum-missing = リリースに{ $name }のチェックサムがありません

## Fleet

use-folder = このフォルダーを使う
unknown-time = 時刻不明
just-now = たった今
fleet-title = すべてのコンピューターを1か所で
fleet-help = すべてのコンピューターからアクセスできるフォルダーを選びます: ネットワーク共有、NFSマウント、Syncthingフォルダーなど。各コンピューターは、このタブから、またはスケジュールしたタスクでplugged report --json --to <folder>を実行してレポートを置きます。このタブでは、状態の悪い順にすべて表示します。サーバーもアカウントもありません。そのコンピューターで有効にしない限り、何も外に出ません。
choose-folder = フォルダーを選択
reading = 読み取り中...
refresh = 再読み込み
change-folder = フォルダーを変更
fleet-share = このPCのレポートをここに置く（抜き差しのたびに更新）
fleet-empty = このフォルダーにはまだレポートがありません。このPCと各コンピューターで上のチェックボックスをオンにするか、各コンピューターでplugged report --json --to <folder>を実行してください。
ok = OK
fleet-no-issues = 問題はありません。
minutes-ago = { $count }分前
hours-ago = { $count }時間前
days-ago =
    { $count ->
       *[other] { $count }日前
    }
count-problems =
    { $count ->
       *[other] 問題{ $count }件
    }
count-warnings =
    { $count ->
       *[other] 警告{ $count }件
    }
count-devices =
    { $count ->
       *[other] デバイス{ $count }台
    }
reported-by = Plugged { $version }のレポート

## Leftovers (Windows)

bluetooth-settings = Bluetoothの設定
no-pairings = ありません。ペアリング済みのデバイスはすべて接続されているか、ペアリングがありません。
pairings-tip = Windowsは、削除するまでペアリングを保持します。設定 › Bluetooth とデバイス › デバイスで、デバイスの⋯メニュー › デバイスの削除を選びます。もう一度使うには、再びペアリングしてください。
pairings-caution = キーボードとマウスです。スリープ中なだけで普段使っているものかもしれません。再ペアリングには、別の入力やクリックの手段が必要です。
never-connected = 接続履歴なし
leftovers-help = Windowsが記憶しているものの、現在は使っていないものです。Pluggedは何も削除しません。コマンドをコピーしてターミナル (管理者)で実行するか、デバイス マネージャーで表示 › 非表示のデバイスの表示を選び、右クリック › デバイスのアンインストールを実行してください。Bluetoothのペアリングは設定で削除します。
device-manager = デバイス マネージャー
reading-short = 読み取り中
reading-busy = 読み取り中…
ghosts-safe = USBメモリー、スマートフォン、マウス、ヘッドセットなど。再び接続すれば、Windowsがもう一度セットアップします。
ghosts-careful = 削除すると設定が失われることがあります: ネットワークアダプターの固定IP、ドライブ文字、COMポート番号、プリンターの設定。
ghosts-leave = コンピューターまたはWindowsの一部です。そのままにしてください。
copy-all-commands = これらすべてのコマンドをコピー
copy-command = コマンドをコピー
packages-safe = 使っているデバイスはありません。後で必要なデバイスを接続すれば、Windows Updateかメーカーのインストーラーで再び導入されます。
packages-careful = 接続されていないデバイスだけが使っています。先にそのデバイスを削除するか、また使う予定ならパッケージを残してください。
packages-leave = 使用中か、Pluggedから見えない形で組み込まれています（拡張機能、オーディオ効果、システム部品）。使用中のものはpnputilも削除を拒否します。
unknown-maker = 不明なメーカー
offline-pairings = 接続されていないペアリング済みBluetoothデバイス（{ $count }）
last-connected = 最終接続 { $date }
offline-devices = 接続されていないデバイス（{ $count }）
last-seen = 最終検出 { $date }
driver-packages = ドライバーパッケージ（{ $count }）
care-safe = 削除しても安全
care-caution = 削除は慎重に
care-leave = 触らない
package-unused = 使っているデバイスなし
package-offline =
    { $count ->
       *[other] 未接続のデバイス{ $count }台のみ
    }
package-used =
    { $count ->
       *[other] 接続中のデバイス{ $count }台が使用中
    }

## Devices

running-at = 現在の速度
capable-of = 対応速度
status = 状態
no-driver = ドライバーなし
device = デバイス
problem-code = コード{ $code }

## Filters

display = ディスプレイ
memory = メモリ
problems = 問題
free-ports = 空きポート
filter-usb = USB接続のデバイス
filter-usbc = USB-Cポートに接続されたデバイス
filter-pcie = PCIeデバイスとスロット: グラフィックカード、NVMeドライブ、ネットワークカード
filter-nvme = NVMeドライブ
filter-sata = SATAドライブ
filter-bluetooth = Bluetoothデバイスと無線
filter-display = モニターとグラフィックス
filter-memory = RAMモジュール
filter-system = CPUと、BIOSまたはシステムファームウェア
filter-slow = デバイスの対応速度より遅いリンクのみ
filter-problems = ドライバー不足、問題コード、切断のあるデバイスのみ
filter-free = 何も接続されていないUSBポート、PCIe/M.2スロット、SATAポート
find-help = 単語を入力するか、項目で絞り込みます: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g。先頭に - を付けると除外します: -bus:bluetooth
find-placeholder = デバイス、ポート、問題を検索
clear-esc = クリア  Esc
show-panel = 詳細パネルを表示  Ctrl+D
hide-panel = 詳細パネルを隠す  Ctrl+D
details = 詳細
back-to-devices = デバイス一覧に戻る  Esc
more-views = その他の表示
filter-tip = 一部の接続や状態だけを表示
filter = 絞り込み
connection-filter = 接続: いずれかに該当するものを表示
state-filter = 状態: 次の状態のデバイスのみ
instead-of-devices = デバイス以外の表示
clear-filters = 絞り込みを解除
range-count = { $shown } / { $total }
show-view = ここに{ $view }を表示
remove-filter = 絞り込み「{ $filter }」を解除

## Main window

disconnected-tip = 未接続
click-details = クリックで詳細
kpi-slow = 本来より遅く動作しているデバイス · クリックで最初のものを表示
kpi-dropout = 今日、勝手に切断されたドライブ · クリックで表示
kpi-driver = ドライバー不足と、システムが問題を報告しているデバイス · クリックで最初のものを表示
kpi-no-drivers = ドライバー不足と、システムが問題を報告しているデバイス · なし
reading-devices = デバイスを読み取り中…
nothing-here = このシステムにはまだ表示するものがありません
more = その他
more-connections = その他の接続
cards-tip = カード  Ctrl+1
table-tip = 表  Ctrl+2
board-tip = ボード: レーン、スロット、接続先  Ctrl+3
tree-tip = ツリー: コントローラー、ポート、デバイス  Ctrl+4
scan-tip = ハードウェア変更をスキャン  F5
scanning = スキャン中
scan = スキャン
restart-update = 再起動して更新
update = 更新
settings-tip = 設定  Ctrl+,
theme-system-tip = ダーク/ライト（現在はシステムに従う）  Ctrl+Shift+L
theme-tip = ダーク/ライト  Ctrl+Shift+L
no-speeds = リンク速度の報告なし
none = なし
today-short = 今日
all-fine = 正常
nothing-connected = 何も接続されていません
nothing-matches = この絞り込みに一致するものはありません。
off-short = オフ
bus = バス
port = ポート
off = オフ
everything-ok = 問題はありません。すべて本来の速度で動作しています。
no-matching-issues = 検索や絞り込みに一致する問題はありません。
copy-message = メッセージをコピー
copy-advice = メッセージと対処法をコピー
new-issues = 新しい問題{ $count }件
safe-to-unplug = { $name }を取り外せます。
running-of = { $capable }中{ $running }で動作
running = { $speed }で動作
reachable-ports = { $port } · 手の届く空きポート
click-issue = { $title } · クリックで表示
full-speed = フルスピード
slow-links = 低速リンク
dropouts = 突然の切断
drivers = ドライバー
kpi-devices = 接続中のデバイスと使用ポート
kpi-full = デバイスの最高速度で動作しているリンク
kpi-no-slow = 本来より遅く動作しているデバイス · 現在なし
kpi-no-dropouts = 今日、勝手に切断されたドライブ · なし
update-ready-tip = Plugged { $version }の準備ができました: 今すぐ再起動するか、Plugged終了時にインストールされます
update-out-tip = Plugged { $version }が公開されました: 新機能を見る
count-ports =
    { $count ->
       *[other] { $count }ポート
    }
nothing-found = 「{ $query }」に一致するものはありません。

## Device details

select-device = デバイスを選ぶと接続状況が表示されます。
rename-help = Enterで保存、Escでキャンセル。空欄にするとモデル名に戻ります。
rename-tip = 名前を変更（このコンピューターのPlugged内のみ）
paired-not-connected = ペアリング済みですが、現在は接続されていません。
lanes-from = レーン元
slot = スロット
health = 健康状態
type = タイプ
temperature = 温度
used-for = 用途
link = リンク
interface = インターフェイス
signal = 信号
errors = エラー
standard = 規格
polling = ポーリング
removable = リムーバブル
yes = はい
vendor = ベンダー
maker = メーカー
driver = ドライバー
version-label = バージョン
date = 日付
provider = 提供元
none-installed = 未インストール
battery = バッテリー
last-known = 最後の値
search-online-tip = オンラインで検索  Ctrl+Shift+G
choose-engine = 検索エンジンを選択
eject-tip = 「ハードウェアを安全に取り外す」と同様に、書き込みを終えてドライブを解放するようシステムに要求します
ejecting = 取り出し中…
safe-eject = 安全な取り出し
copy-id = IDをコピー
system-information = システム情報
windows-system-tip = システム情報（ボード、プロセッサー、BIOSに関するWindowsのレポート）を開きます
properties = プロパティ
device-properties-tip = デバイス マネージャーのこのデバイスのプロパティを開きます: ドライバー、イベント、設定
mac-system-tip = システム情報（macOSのハードウェアレポート）を開きます
copy-all = すべてコピー
wear = 消耗度
wear-percent = 定格寿命の{ $wear } %
link-errors = 受信{ $received }、送信{ $sent }
power = 電力
power-request = { $current } mAを要求
kind = 種類
search-online = オンライン検索 · { $engine }
searches-for = 「{ $query }」を検索します。
copy-version-tip = バージョンをコピー  Ctrl+Shift+C
copy-name-tip = 名前をコピー  Ctrl+Shift+C
copy-hardware-id-tip = ハードウェアIDをコピー  Ctrl+Shift+C
copy-part-tip = 型番をコピー  Ctrl+Shift+C
copy-device-id-tip = デバイスIDをコピー  Ctrl+Shift+C
copy-id-tip = IDをコピー  Ctrl+Shift+C
raw-properties = 生のプロパティ（{ $count }）

## Export and status bar

export-md-note = 読む・貼り付ける用
export-json-note = すべての詳細
export-csv-note = 表計算ソフト用
export-tip = すべてのデバイスと問題のレポートを保存
export-ids = シリアル番号を含める
export-ids-tip = JSONのみ: システムのデバイスIDと生のプロパティを追加します。シリアル番号が含まれることがあります
export = エクスポート
scanning-busy = スキャン中…
live-tip = ライブ: 抜き差しがあると、システムがPluggedに通知します
manual-tip = 手動: このシステムではPluggedが変更を監視できません。抜き差しの後はスキャン (F5) を押してください
live = ライブ
manual = 手動
saved = 保存しました: { $path }
save-error = { $path }を保存できませんでした: { $error }
scanned = { $time }にスキャン · { $count ->
       *[other] 変更{ $count }件
    }
last-scan = 前回のスキャン { $time }
not-reported-count =
    { $count ->
       *[other] 未報告の項目{ $count }件
    }
report-title = Pluggedレポート

## Connections

all = すべて
issues = 問題
log = ログ
leftovers = 残存項目
not-connected = 未接続
built-in-audio = 内蔵オーディオ
built-in = { $bus } · 内蔵
count-connected = { $count }台接続中
count-displays =
    { $count ->
       *[other] ディスプレイ{ $count }台
    }
free-usb =
    { $count ->
       *[other] 空き{ $port }ポート{ $count }個
    }
free-slot = ファームウェアでは{ $slot }は空きです
free-slot-source = ファームウェアでは{ $slot }は空きです · { $source }
free-sata = { $chip }のSATAポートは{ $ports }個で、{ $used ->
       *[other] { $used }台のドライブが使用中
    }です。ボードに配線されるポートはチップより少ないことがあります。

## Snapshot field names and device classes

storage = ストレージ
audio = オーディオ
network = ネットワーク
other = その他
input = 入力
video-capture = ビデオキャプチャ
unknown = 不明
hardware-id = ハードウェアID
model = モデル
part-number = 型番
size = 容量
bank = バンク
socket = ソケット
cores = コア
performance-cores = 高性能コア
efficiency-cores = 高効率コア
threads = スレッド
base-clock = ベースクロック
max-clock = 最大クロック
clock-speed = クロック速度
cache-l1 = L1キャッシュ
cache-l2 = L2キャッシュ
cache-l3 = L3キャッシュ
firmware = ファームウェア
release-date = リリース日
revision = リビジョン
chipset = チップセット
chipset-link = チップセットリンク
expansion-slots = 拡張スロット
mode = モード
modules = モジュール
internal-link = 内部リンク
slot-link = スロットへのリンク
slot-link-unknown = このカードについてはWindowsが報告していません
built-in-label = 内蔵
left-battery = 左のバッテリー
right-battery = 右のバッテリー
case-battery = ケースのバッテリー
computer = コンピューター
phone = 電話
access-point = ネットワークアクセスポイント
headset = ヘッドセット
speaker = スピーカー
headphones = ヘッドホン
car-audio = カーオーディオ
portable-audio = ポータブルオーディオ
video-device = ビデオデバイス
audio-device = オーディオデバイス
keyboard = キーボード
mouse = マウス
keyboard-mouse = キーボードとマウス
game-controller = ゲームコントローラー
tablet = ペンタブレット
remote-control = リモコン
input-device = 入力デバイス
printer-camera = プリンターまたはカメラ
wearable = ウェアラブル
toy = 玩具
health-device = ヘルスケア機器
instance-id = インスタンスID
class = クラス
enumerator = 列挙子
service = サービス
location = 場所
pcie-link = PCIeリンク
interfaces = インターフェイス
bluetooth-classic = Bluetooth Classic

## Board

this-computer = このコンピューター
lane-map = レーンマップ
lane-map-tip = CPUからレーンを受けるデバイスと、チップセットのリンクを共有するデバイス
placement = 配置
placement-tip = 背面パネル、前面パネル、ボード上
drawing = 図
drawing-tip = お使いのスロットとデバイスを示した、一般的なボードの図
no-lane-info = このシステムはPCIeレーンの接続元を報告しません。配置の表示は利用できます。
cpu-lanes = CPUレーン
no-chipset-link = このシステムでは、チップセットとCPUの間のリンクは報告されません。
processor = プロセッサー
via-chipset = チップセット経由
memory-direct = メモリはPCIeレーンではなく、CPUと直接通信します
lanes = レーン
back-empty = 背面パネルには何もありません。
back-guess = デバイスの種類からの推定です。デバイスを選ぶと修正できます。
front-empty = 前面に指定されたものはまだありません。デバイスを選んで「前面」を選択してください。
placement-saved = あなたが設定しました。このコンピューターに保存されています。
placement-board = スロット、M.2、メモリ、内部ヘッダー。
where-connected = どこに接続されていますか？
placement-windows = 推定です: Windowsは内部のものも含め、ほとんどのポートを背面と報告します。
placement-guess = システムの報告からの推定です。違う場合は正しいものを選んでください。
no-board = ファームウェアにこのボードの情報がないため、描画できません。
back-panel = 背面パネル
memory-unknown = メモリ: 報告なし
used-chipset = 使用中（チップセットのレーン）
in-use = 使用中
free = 空き
no-sata-drives = SATA: ドライブなし
unknown-link = リンクの報告なし
front-tip = 前面パネルに指定したデバイスです。ここに移すには、デバイスを選んで「前面」を選択してください。
lanes-cpu = CPUからのレーン
lanes-chipset = チップセットからのレーン
below-best = 本来より低速で動作中
drawing-note = スロット、ポート、レーンはファームウェアとPCIツリーの情報です。位置は一般的なATXレイアウトで、実際のボードと同じとは限りません。
front-panel = 前面パネル
on-board = ボード上
back = 背面
front = 前面
lanes-of = x{ $used } / { $total }
details-sentence = クリックで詳細を表示。
chipset-name = { $name }チップセット
chipset-lanes = チップセットへx{ $width }
lanes-used = { $count }使用中
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] と、チップセットのUSB・SATA上の{ $other }台
    } · CPUへの{ $link }リンク1本を共有、合計約{ $speed } GB/sです。
chipset-limit = チップセット配下のデバイスは合わせてx{ $requested }を使えますが、CPUへのリンクはx{ $width }です。複数が同時に動くと、互いに遅くなります。
lane-demand = x{ $width }のリンクにx{ $requested }の要求
lane-capacity = x{ $requested } / x{ $width }
cpu-lanes-used =
    { $count ->
       *[other] { $count }レーン使用中
    }
cpu-link = CPUへx{ $width }リンク
usb-cpu = CPUのUSBコントローラーに{ count-devices }
usb-chipset = チップセットのUSBコントローラーに{ count-devices }
count-drives =
    { $count ->
       *[other] ドライブ{ $count }台
    }
chipset-shared-lanes = チップセットへx{ $width }、{ count-devices }で共有（要求x{ $requested }）
chipset-overview = チップセットx{ $width }、{ $count }台で共有
wireless-count =
    { $count ->
       *[other] Bluetoothデバイス{ $count }台がケーブルなしで接続されています。
    }
plugged-back = 背面パネルに接続
plugged-front = 前面パネルに接続
plugged-board = ボード上に接続
more-devices = ほか{ $count }件
count-free-ports =
    { $count ->
       *[other] 空きポート{ $count }個
    }
cpu-targets = { $cpu } · { count-devices }とチップセットへのレーン
memory-usage = メモリスロット{ $total }個中{ $used }個使用: { $modules }
slot-tip = { $name } · { $kind } x{ $width }スロット · { $description }
chipset-devices = { $name }チップセット · CPUへ{ $link } · 配下に{ $count ->
       *[other] PCIeデバイス{ $count }台
    }
front-count = 前面パネル: { $count }

## Issues

dropout = 突然の切断
speed = 速度
missing-driver-help = ドライバーがインストールされていません。ハードウェアIDを検索して探してください。
slow-memory-help = メモリが定格速度より低速で動作しています。モジュールの枚数が多いと速度を下げるボードもあります。そうでなければ、BIOSのメモリ設定（XMPまたはEXPO）を確認してください。
slow-chipset-help = このスロットはデバイスが使えるより少ないレーンしか提供せず、チップセット配下にあるため、CPUへの1本のリンクもそこの他のすべてのデバイスと共有します。CPUに直結したスロットならすべてのレーンを使えます。どれが該当するかはマザーボードのマニュアルを確認してください。
slow-pcie-help = このスロットはデバイスが使えるより少ないレーンしか提供していません。多くのボードでは一部のM.2やPCIeスロットがx1やx2で配線されているか、スロット間でレーンを共有しています。フルスピードのスロットはマザーボードのマニュアルで確認してください。
slow-generation-help = レーンはすべて使えていますが、PCIeの世代が古いままです（{ $capable }ではなく{ $running }）。スロットが古い規格である（チップセット配下のスロットではよくあります）か、リンクが本来より低速で確立されています。より速いスロットをマザーボードのマニュアルで確認してください。このスロットがもっと速いはずなら、デバイスを挿し直し、BIOSでスロットのPCIe速度を確認してください。
slow-port-help = ポートまたはスロットが上限です。より速いものを試してください。
slow-hub-help = ポートとデバイスの間に低速のハブがあります。コンピューターに直接接続してください。
slow-cable-help = ポートはより高速に対応しているため、ケーブルかアダプターが原因と考えられます。
slow-other-help = コンピューターとデバイスの間の何かが、リンクをデバイスの対応速度より遅くしています。
issue-hardware-id = ハードウェアID: { $id }
issue-device = デバイス: { $model }
ratio-gbps = { $running } Gbps（最大{ $capable } Gbps）
ratio-pcie = { $running }（最大{ $capable }）
ratio = { $running }（最大{ $capable }）
dropout-times =
    { $count ->
       *[other] { $count }回
    }
issue-dropout = { $device }: 今日{ dropout-times }切断されました
dropout-help = 今日{ dropout-times }切断され、直近は{ $gap }秒後に復帰しました。ケーブルの緩み、ポートの摩耗、ポートの電力不足がよくある原因です。
issue-driver = { $device }: ドライバーがありません
issue-problem = { $device }: 問題を報告しています（コード{ $code }）
problem-part-help = Windowsは、このデバイスの一部である{ $part }に問題コード{ $code }を報告しています。残りの部分は正常に動作する可能性があります。詳細はデバイス マネージャーを開いてください。
problem-help = Windowsが問題コード{ $code }を報告しています。詳細はデバイス マネージャーを開いてください。
issue-speed = { $device }: { $ratio }で動作しています
slow-refresh-help = このディスプレイはこの解像度で毎秒{ $maximum }回書き換えられますが、{ $running }に設定されています。ディスプレイの設定で{ $capable }を選んでください（Windows: 設定 › システム › ディスプレイ › ディスプレイの詳細設定、macOS: システム設定 › ディスプレイ）。ノートPCは省電力のためバッテリー駆動時に下げることがあります。高いレートが選べない場合は、ケーブルかポートが上限です。

## Drive health

healthy = 正常
warning = 警告
failing = 故障の兆候
not-reported = 報告なし
failing-help = ドライブ自体が故障しつつあると報告しています。必要なデータを今すぐコピーしてから、交換してください。
health-help = ドライブが自身の問題（消耗、予備ブロック、エラー）を報告しています。バックアップを確認し、交換を計画してください。
worn-help = SSDには定格の書き込み量があります。100 %を超えても多くは動き続けますが、バックアップを確認してください。
hot-help = ドライブは高温になると自ら速度を落とします。M.2ドライブにヒートシンクを付けるか、風通しを良くすると効果があります。
issue-failing = { $device }: 故障しつつあると報告しています
issue-health = { $device }: 健康状態の警告を報告しています
issue-wear = { $device }: 定格寿命の{ $percent } %を使用しました
issue-hot = { $device }: 高温です（{ $temperature } °C）

## Network links

no-link = ケーブル未接続またはリンクなし
full-duplex = 全二重
half-duplex = 半二重
ethernet-min = 有線アダプターは最低でも1 Gbpsです
gigabit-help = ルーターやスイッチが1 Gbpsまでなら正常です。リンクは遅い側の速度になります。相手側もより高速なら、ケーブル（2.5 GbpsはCat 5e以上、5と10 GbpsはCat 6）とポートの速度設定を確認してください。
network-speed-help = アダプターの対応速度より低速でリンクしています。よくある原因は、ケーブルやプラグの破損、4対のうち2対しか結線されていない古いケーブル（Cat 5やフラットケーブル）、低速または速度固定のスイッチ/ルーターのポート、長い配線の接続不良です。別のケーブルと別のポートを試し、速度が変わればそれが原因です。
half-duplex-help = 半二重では送信と受信を同時にできず、衝突により遅くなります。片側が速度固定で、もう片側がネゴシエーションすると起こります。アダプターとスイッチのポートの両方を自動に設定するか、ケーブルを交換してください。
wifi-errors-help = Wi-Fiのフレームが失敗しています。原因は干渉、距離、混雑したチャンネルです。アクセスポイントに近づくか、アクセスポイントを空いているチャンネルに変えると、たいてい改善します。
wired-errors-help = パケットが壊れて届いています（チェックサム不良、短いフレーム）。有線では、ほとんどの場合ケーブル、プラグ、相手側のポートが原因です。まず別のケーブル、次にスイッチの別のポートを試してください。
weak-wifi-help = 信号が弱いと速度が落ち、切断も起こります。アクセスポイントやメッシュノードに近づくか、金属や厚い壁から離れてください。動かさないコンピューターには有線接続が安定しています。
channel = チャンネル{ $channel }
adapter-capable = { $speed }まで対応
issue-network = { $device }: { $speed }でリンク（{ $capability }）
issue-half-duplex = { $device }: 半二重で動作しています
issue-link-errors = { $device }: リンクで{ $errors }件のエラー
issue-weak-wifi = { $device }: Wi-Fi信号が弱いです

## Speed notes

integrated-graphics = CPUに内蔵されています。このPCIeリンクはCPU内部の接続で、スロットも、グラフィックカードやドライブが使うレーンも消費しません。
graphics-cards = グラフィックカード
network-adapters = Wi-Fiとネットワークアダプター
some-devices = 一部のデバイス
wifi-lanes-note = 対応する{ $capable }本のPCIeレーンのうち{ $running }本で動作しています。Wi-Fi用のM.2ソケットはたいてい1レーンで、PCIe 3.0以降では1レーンで約7.9 Gbpsと、実際のWi-Fiより高速です。対処は不要です。
network-lanes-note = 対応する{ $capable }より低い{ $running }で動作しています。それでも約{ $carries } Gbpsを伝送でき、{ $needs }のネットワークポートには十分です。カードの複数のポートを同時に使わない限り、対処は不要です。
laptop-link-note = { $running }で動作しています。デバイス自体は{ $capable }まで対応しています。ノートPCではこのリンクの配線はメーカーが決めるため、移せる別のスロットはありません。対処は不要です。
older-slot-note = { $running }で動作しています。対応は{ $capable }までです。スロットがPCIe { $slot }.0なら正常です。マザーボードにPCIe { $best }.0のスロットもある場合は、マニュアルで確認できます。
idle-note = 現在はPCIe { $running }.0で動作しており、最大{ $capable }.0まで上がります。{ $devices }は処理が少ないときに省電力のためリンク速度を下げ、負荷がかかると再び上げます。対処は不要です。
idle-lanes-note = 現在は{ $running }で動作しており、最大{ $capable }まで上がります。グラフィックスカードは処理が少ないときにリンク速度を下げ、使うレーンを減らすことがあり、負荷がかかると元に戻ります。確認するには、ゲームや3Dアプリの実行中にF5を押してください。それでもx{ $lanes }のままなら、スロットのレーン数がカードの対応数より少ない状態です。
memory-rated-note = { $generation }の基本速度である{ $running } MT/sで動作していますが、型番（{ $part }）によると{ $rated } MT/sに対応しています。定格速度で動かすには、BIOSでメモリプロファイル（XMP、AMDのボードではEXPO）を有効にしてください。
memory-base-note = { $generation }の基本速度である{ $running } MT/sで動作しています。多くのキットはより高速に対応し、{ $generation }-{ $example }のようにラベルに記載されています。お使いのものが対応していれば、BIOSでメモリプロファイル（XMP、AMDのボードではEXPO）を有効にしてください。ノートPCや一部のボードにはありません。
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = レーンあたり{ $speed } GT/s
memory-clock = メモリクロック{ $clock } MHz
refresh-rate =
    { $count ->
       *[other] 毎秒{ $count }回の書き換え
    }

## System

motherboard = マザーボード
count-cores =
    { $count ->
       *[other] { $count }コア
    }
count-threads =
    { $count ->
       *[other] { $count }スレッド
    }
cpu-socket = CPUソケット · { $socket }
cpu-processor = プロセッサー · { $socket }
count-slots =
    { $count ->
       *[other] { $count }スロット
    }
memory-unreported = メモリモジュール: ファームウェアからの報告なし。
unnamed-slot = スロット
onboard-audio = オンボードオーディオ · USB
onboard-audio-tip = マザーボードのサウンドチップで、内部USBポートに配線されています
built-in-cpu = CPU内蔵
internal-no-lanes = 内部リンク · スロットのレーンを使いません
memory-spec = { $kind } · { $total }スロット中{ $used }使用 · { $size } GB
memory-channels = { $count ->
       *[other] { $count }チャンネル
    } · 約{ $bandwidth } GB/s

## Ports and devices

usb-hub = USBハブ
internal-usb = 内部USB
usb2-hub = USB 2.0ハブ
serial-part = シリアルポート部分
hid-part = HIDインターフェイス部分
audio-part = オーディオ部分
usb-part = USBインターフェイス部分
sata-controller = SATAコントローラー
display-outputs = ディスプレイ出力
controller-number = コントローラー{ $number }
port-name = { $bus } · ポート{ $number }
radio-on = Bluetooth無線 · { $transport }接続
device-part = { $class }部分
via = { $speed } · { $receiver }経由
gpu-outputs = { $gpu }の出力
hub = ハブ
internal-display = 内蔵ディスプレイ
internal = 内蔵
radio = Bluetooth無線
bus-number = バス{ $number }
unnamed-usb = USBデバイス { $id }
unnamed-pci = PCIデバイス { $id }
memory-gb = { $size } GBメモリ
graphics = グラフィックス
network-adapter = ネットワークアダプター
internal-drive = 内蔵ドライブ
drive = ドライブ
internal-ssd = 内蔵SSD
external-display = 外部ディスプレイ
system-firmware = システムファームウェア
unified-memory = ユニファイドメモリ
usb-bus-number = USBバス{ $number }
drive-on = { $bus }ドライブ
usb-storage = { $speed } · USBストレージ
radio-chip = Bluetooth無線 · { $chip }

## Safe eject and probe errors

eject-disconnected = デバイスはもう接続されていません
eject-in-use = Windowsが取り出せませんでした: まだ何かが使用しています。このドライブのファイルやウィンドウを閉じて、もう一度お試しください。
eject-in-use-by = Windowsが取り出せませんでした: 使用中です（{ $app }）。このドライブのファイルやウィンドウを閉じて、もう一度お試しください。
eject-windows = Windowsが取り出せませんでした（エラー{ $code }）
eject-mac = macOSが取り出せませんでした: { $error }
eject-linux = 取り出せませんでした: { $error }
health-admin = 温度、消耗度、使用時間: Windowsは管理者にのみ表示します
packages-read = ドライバーストアのパッケージ一覧を読み取れませんでした
unsupported-system = PluggedはWindows、macOS、Linuxのデバイスを読み取ります。このシステムには対応していません。
not-ejectable-disk = Pluggedで取り出せるディスクではありません
diskutil-missing = diskutilが使えません
eject-unsupported = このシステムでは安全な取り出しを使えません
not-ejectable-drive = Pluggedで取り出せるドライブではありません
udisks-missing = 安全な取り出しにはudisks（udisksctl）が必要ですが、インストールされていません
bluez-note = ペアリング済みのBluetoothデバイスを一覧表示できません。Bluetoothサービス（BlueZ）が応答していません。
memory-root = 読み取りにはrootが必要です (sudo plugged list)
usb-root = USBデバイスの最高速度はUSBバージョンからの推定です。正確に読み取るにはrootが必要です (sudo plugged)。
health-root = ドライブの健康状態レポートにはrootが必要です: sudo smartctl -a
mac-no-bluetooth = Bluetoothデバイス: システム情報からBluetoothのレポートが得られませんでした。
mac-unreported = macOSからの報告なし

faster-port-help = { $here }では{ $running }で動作しています。{ $free }が空いていて{ $speed }に対応しています。そちらに差し替えてください。ドライブの場合は先に取り出してください。
issue-hub-power = { $device }: 接続機器は最大{ $asks } mAを要求しますが、供給は{ $gets } mAです
hub-power-help = このハブには専用の電源がなく、接続機器すべてが1つのポートの電力を分け合います。同時に電力を使うと切断されることがあります。電源付きのハブを使うか、ドライブや充電器をコンピューターに直接つないでください。
rear-usb = 背面USB
front-usb = 前面USB
port-name-c = { $bus } · USB-Cポート{ $number }
port-short = ポート{ $number }
port-short-c = USB-Cポート{ $number }
startup = 起動
settings-startup = 設定: 起動
start-at-login = サインイン時に起動
start-at-login-help = ウィンドウを出さずにトレイで起動します。アイコンをクリックするとウィンドウが開きます。ウィンドウを閉じるとPluggedは終了します。
start-at-login-error = 変更できませんでした: { $error }
startup-store = この版は自分を起動アプリに追加できません。システムの起動設定でオンにしてください。
live-stats = ライブ表示
settings-live-stats = 設定: ライブ表示
stats-show = タスクバーにライブ表示を出す
stats-help = 全画面アプリの後ろに隠れ、その間は読み取りを止めます。オンの間は、ウィンドウを閉じても Plugged はトレイに残ります。
stats-items-help = 値をクリックすると変更、ドラッグすると移動できます。グラフィックスの値には NVIDIA カードが必要です。
stats-upload = アップロード
stats-download = ダウンロード
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU 温度
stats-layout = 配置
stats-two-rows = 2 行
stats-one-row = 1 行
stats-colours = 色
stats-plain = シンプル
stats-text = 文字の大きさ
stats-small = 小
stats-medium = 中
stats-large = 大
stats-every = 更新間隔
stats-task-manager = ダブルクリックでタスク マネージャーを開く
sensor-update = センサーを更新…
sensor-silent = Plugged のセンサーはありますが、温度が届きません。Windows を再起動し、アンチチートがドライバー PawnIO をブロックしていないか確認してください。
sensor-store = CPU 温度はまだありません。Windows で読み取るにはドライバーが必要で、Microsoft Store 版は追加しません。Argus、HWiNFO、Core Temp の起動中に表示されます。
sensor-add = Plugged のセンサーを追加…
sensor-remove = センサーを削除
sensor-confirm = CPU 温度だけを読み取る小さな Windows サービスと、未導入の場合は PawnIO ドライバー（Microsoft 署名済み、作者から入手）を追加します。Windows が管理者権限を一度求めます。FACEIT など一部のアンチチートはこのドライバーをブロックすることがあります。
sensor-yes = 追加
sensor-no = 今はしない
sensor-working = 処理中… Windows が許可を求めることがあります。
sensor-unsupported = センサーはこのプロセッサを読み取れないため、何も追加しませんでした。
sensor-download = ドライバーをダウンロードできませんでした。接続を確認して、もう一度お試しください。
sensor-restart = ドライバーをインストールしました。Windows を再起動してから、もう一度センサーを追加してください。
sensor-failed = うまくいきませんでした。もう一度試すか、先に Windows を再起動してください。
stats-network = ネットワーク速度
stats-cpu-temp = CPU 温度
stats-vram = グラフィックスメモリ
stats-disk = ディスクの使用率
stats-bluetooth = Bluetooth デバイス
stats-drive-temp = ドライブの温度
stats-free = 空き容量
stats-arrived = 接続したばかり
stats-ping = Ping
preset-classic = クラシック
preset-quiet = 控えめ
preset-meters = メーター
preset-network = ネットワーク
preset-classic-plus = クラシック プラス
preset-classic-mono = クラシック モノクロ
preset-colour-values = カラーの値
preset-classic-mini = クラシック ミニ
preset-columns = 縦バー
preset-colour-columns = カラー縦バー
preset-just-bars = バーのみ
preset-history-bars = 履歴バー
preset-cpu-gpu = CPU + GPU
preset-up-down = アップロード + ダウンロード
preset-two-columns = 縦バー 2 本
preset-gpu-care = GPU チェック
preset-temperatures = 温度
preset-bluetooth = Bluetooth
preset-classic-bluetooth = クラシック + Bluetooth
preset-batteries = バッテリー
stats-all-presets = すべてのプリセットを表示
stats-customise = カスタマイズ…
stats-running = 実行
stats-only = ライブ統計のみ
stats-only-help = サインイン時やウィンドウを閉じた後はタスクバーの部分だけが残ります。Plugged を開くまで、トレイアイコン、デバイス通知、履歴はありません。メモリの使用量が減ります。
stats-remove = 削除
stats-sooner = 前へ
stats-later = 後ろへ
stats-order = 順序
stats-label = ラベル
stats-colour = 色
stats-own-colour = 既定の色
stats-show-as = 表示形式
show-text = 文字
show-meter = メーター
show-column = 縦バー
show-bar = バー
show-line = グラフ
show-history = 履歴
stats-look = 外観
stats-values = 値
stats-tint-labels = ラベル
stats-tint-values = 値
stats-font = フォント
stats-font-fixed = 等幅
stats-spacing = 間隔
stats-tight = 狭い
stats-normal = 標準
stats-wide = 広い
stats-align = 値の配置
stats-left = 左
stats-right = 右
stats-units = 単位と % を表示
stats-names = Bluetooth デバイスの名前を表示
stats-place = 位置とクリック
stats-side = タスクバーの側
stats-side-help = 左側は、アイコンを中央に置いた Windows 11 で使えます。場所を空けるにはウィジェットをオフにします。
stats-hover = ポイントしたときに詳細を表示
stats-hide = ライブ統計を隠す
stats-preset = プリセット
stats-settings = ライブ統計の設定
stats-task-manager-name = タスク マネージャー
stats-source = 温度は { $app } から取得しています。
stats-no-source = CPU 温度はまだありません。Windows で読み取るにはドライバーが必要です。Plugged のセンサーを追加するか、Argus、HWiNFO、Core Temp を起動してください。
ping-router = ルーター
ping-lost = 損失
ping-server = サーバー
ping-every = Ping の間隔
ping-help = ライブ統計が見えている間だけ、小さな要求を 1 つずつ送ります。ほかのウェブサイトと同じく、サーバーには IP アドレスが見えます。
ping-internet = インターネット
ping-games = ゲーム
ping-cloud = クラウドのリージョン
ping-own = 自分のサーバー
ping-custom = 自分のアドレス
ping-valorant-region = Valorant、地域別（推定）
ping-valorant-entry = Valorant、最寄りの入口
ping-valorant-region-help = その都市の Amazon データセンターまでの時間で、試合サーバーまでではありません。試合中の Ping とは異なる場合があります。
ping-valorant-entry-help = Valorant の通信が近くで Amazon のネットワークに入る地点までの時間です。試合中の Ping より短くなります。
ping-cloud-help = その都市の Amazon データセンターまでの時間です。そこで動くゲームやアプリの目安になります。
ping-valve-help = このゲーム用の Valve のリレーです。アドレスは Valve の公開リストから、Ping の開始ごとに Plugged が読み取ります。
ping-loading = 近い順に測定中…
ping-no-list = Valve のリストを取得できませんでした
ping-address = アドレス
ping-address-help = play.example.com のような名前か IP アドレス。リンクやポート番号は使えません。入力したら Enter を押します。
ping-confirm = { $host } に Ping しますか？ 相手に IP アドレスが見えます。自分のサーバーか、信頼できるサーバーだけを使ってください。
ping-confirm-yes = このサーバーを使う
ping-confirm-no = 使わない
ping-refused-name = 完全なサーバー名または IP アドレスではありません。
ping-refused-plain = 名前か番号だけを入力してください。リンク、ポート、パス、空白は使えません。
ping-refused-reserved = このアドレスには Ping できません。このコンピューター自身か、予約済みのアドレスです。
startup-blocked = Windows でオフになっています。設定 › アプリ › スタートアップでオンにしてください。
on = オン
density = 表示密度
density-dense = 高密度
density-compact = コンパクト
density-standard = 標準
density-help = 行とカードの高さです。
group-ports = ポートを場所ごとにまとめる
group-ports-help = USBポートのカードを「背面USB」などの見出しの下に並べます。オフにすると、1.0より前と同じく、完全な名前の1つの一覧になります。
group-ports-tip = ポートを場所ごとにまとめる
ungroup-ports-tip = ポートを1つの一覧で表示
animations = アニメーション
animations-help = 「システム」はコンピューターの動きを減らす設定に従います。
quiet-hours = 通知しない時間
quiet-times = 開始と終了
quiet-help = この時間帯はコンピューターの時計に合わせて通知を止めます。問題はPluggedに表示されます。
keep-history = デバイスの履歴を残す
menu-show = 詳細を表示
menu-board = ボードで表示
menu-search = オンライン検索
copy-details = 詳細をコピー
copy-details-tip = ここに表示された内容をシリアル番号なしでコピー  Ctrl+C
copy-selected-details = 選択したデバイスの詳細をコピー
unplug-title = 取り外せます
done = 完了
ejected-event = 安全に取り出しました
history-title = 履歴（過去30日）
history-note = このコンピューターにのみ保存されます。設定でオフにしたり消去したりできます。
other-ports = その他の接続
sort-tip = この列で並べ替えます。もう一度クリックで逆順、3回目で通常の順に戻ります。
find-or-run = コマンドを検索または実行
shortcuts = キーボードショートカット
shortcuts-short = ショートカット
shortcuts-tip = キーボードショートカット  ?
sc-palette = コマンドとデバイス
sc-find = 検索
sc-scan = 再スキャン
sc-views = カード、表、ボード、ツリー
sc-step = 前または次のデバイス
sc-controls = コントロール間を移動
sc-panel = 詳細パネル
sc-copy-details = 詳細をコピー
sc-copy-id = IDをコピー
sc-search = オンライン検索
sc-settings = 設定
sc-close = メニューやシートを閉じる
sc-list = この一覧を表示
