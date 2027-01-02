# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Giới thiệu Plugged
menu-settings = Cài đặt...
quit = Thoát Plugged
menu-view = Hiển thị
cards = Thẻ
table = Bảng
board = Bo mạch
tree = Cây
command-palette = Bảng lệnh
menu-scan = Quét thay đổi phần cứng
find = Tìm kiếm
menu-details = Bảng chi tiết
menu-theme = Tối hoặc Sáng
no-vulkan = Plugged không thể mở cửa sổ: hệ thống này không có driver đồ họa Vulkan hoạt động. Hãy cài driver Vulkan của bản phân phối (Debian và Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel hoặc nvidia-utils). Lệnh dòng lệnh vẫn hoạt động không cần Vulkan: plugged summary, plugged list, plugged report --json.
update-start-error = Plugged: không thể bắt đầu cài bản cập nhật: { $error }

## Settings

appearance = Giao diện
devices = Thiết bị
notifications = Thông báo
log-and-data = Nhật ký & dữ liệu
fleet = Nhiều máy
agents = Tác nhân AI
updates = Cập nhật
no-home = không có thư mục người dùng
settings = Cài đặt
close-esc = Đóng  Esc
settings-apply = Thay đổi áp dụng ngay. Nhấn Esc để đóng.
system = Hệ thống
dark = Tối
light = Sáng
theme = Chủ đề
theme-system-help = Hệ thống tự động theo chế độ sáng hoặc tối của máy tính.
accent = Màu nhấn
accent-help = Vùng chọn, liên kết và nút bật/tắt. Màu trạng thái giữ nguyên ý nghĩa.
scale = Tỷ lệ giao diện
scale-help = Chữ, hàng và biểu tượng phóng to hoặc thu nhỏ đồng bộ.
settings-panel = Hiện bảng chi tiết (Ctrl+D)
settings-show-hidden = Hiện thiết bị ảo và phần mềm
show-hidden-help = Thiết bị phần mềm, bộ điều hợp ảo và thành phần hệ thống. Mặc định bị ẩn vì chúng không cắm vật lý vào máy.
update-check-help = Kiểm tra phiên bản mới nhất trên plugged.t21.dev và GitHub. Không gửi thông tin về bạn hay thiết bị.
notify-problems = Thông báo khi rớt kết nối và có sự cố mới
notify-help = Chỉ khi cửa sổ Plugged không nằm ở trên cùng: ổ đĩa rớt kết nối, đường truyền chậm hoặc lỗi, cảnh báo sức khỏe ổ đĩa, thiếu driver.
settings-data-help = Nhật ký sự kiện 30 ngày và các lần rớt kết nối lưu tại events.json; cài đặt, tên tùy chỉnh và vị trí cổng lưu tại settings.json. Không có gì rời khỏi máy này.
clear-history = Xóa lịch sử
open-folder = Mở thư mục
settings-fleet-help = Xem nhiều máy tính cùng lúc: mỗi máy lưu báo cáo vào một thư mục dùng chung. Tab Nhiều máy sẽ liệt kê tất cả.
no-folder = Chưa chọn thư mục
open-fleet = Mở tab Nhiều máy
copied = Đã sao chép
copy = Sao chép
mcp-off = Máy chủ MCP đang tắt
mcp-waiting = Máy chủ MCP đang bật, chờ ứng dụng AI kết nối
mcp-switch-off = Tắt máy chủ MCP
mcp-switch-on = Bật máy chủ MCP
mcp-restart = Khởi động lại máy chủ MCP
mcp-help = Cho phép ứng dụng AI (Claude Desktop, Claude Code, Cursor, VS Code…) hỏi Plugged thiết bị nào đang cắm, thứ gì chạy chậm và vì sao. Chỉ đọc: không thể thay đổi gì, và Plugged không gửi dữ liệu qua mạng. Mã thiết bị (có thể chứa số sê-ri) được ẩn trừ khi ứng dụng yêu cầu. Tắt đi sẽ ngắt mọi phiên ngay lập tức.
mcp-connect = Kết nối ứng dụng AI
mcp-connect-help = Bật máy chủ lên, rồi thêm vào ứng dụng một lần.
mcp-claude-terminal = Claude Code, trong terminal:
mcp-other-apps = Ứng dụng khác, trong phần cài đặt MCP:
skill-command = Hoặc dùng lệnh dòng lệnh (agent skill)
skill-help = Các AI chạy lệnh terminal có thể dùng trực tiếp lệnh plugged dù MCP bật hay tắt. File skill hướng dẫn cách dùng: Claude Code đọc tại ~/.claude/skills/plugged/SKILL.md; các agent khác đọc từ thư mục skill hoặc hướng dẫn riêng của chúng.
skill-copy = Sao chép SKILL.md
skill-added = Đã thêm vào Claude Code
skill-add = Thêm vào Claude Code
skill-save = Lưu skill vào ~/.claude/skills/plugged/SKILL.md
mcp-running = Máy chủ MCP đang chạy, được dùng bởi { $apps }
blue = Xanh dương
violet = Tím
emerald = Ngọc lục bảo
orange = Cam
pink = Hồng
graphite = Xám chì
language-name = Tiếng Việt
language = Ngôn ngữ
language-help = Hệ thống dùng ngôn ngữ hiển thị của máy tính nếu được hỗ trợ.

## Command palette

problem = Sự cố
slow = Chậm
actions = Thao tác
scan-hardware = Quét thay đổi phần cứng
show-cards = Xem dạng thẻ
show-table = Xem dạng bảng
show-board = Xem bo mạch
show-tree = Xem dạng cây
go-issues = Mở mục Sự cố
go-log = Mở Nhật ký
go-fleet = Mở Nhiều máy
dark-or-light = Tối hoặc sáng
show-details = Hiện hoặc ẩn bảng chi tiết
search-selected = Tìm trực tuyến thiết bị đang chọn
copy-selected-id = Sao chép ID thiết bị đang chọn
export-markdown = Xuất báo cáo Markdown
export-json = Xuất báo cáo JSON
export-csv = Xuất báo cáo CSV
check-updates = Kiểm tra cập nhật
go-leftovers = Mở mục Còn sót lại
settings-appearance = Cài đặt: Giao diện (chủ đề)
settings-devices = Cài đặt: Thiết bị (thiết bị ảo)
settings-updates = Cài đặt: Cập nhật
settings-notifications = Cài đặt: Thông báo
settings-data = Cài đặt: Nhật ký & dữ liệu
settings-fleet = Cài đặt: Nhiều máy
settings-agents = Cài đặt: Tác nhân AI (MCP)
palette-find = Tìm thiết bị, thao tác hoặc cài đặt
no-match = Không có kết quả khớp.
palette-choose = Lên và Xuống để chọn
palette-run = Enter để chạy
eject-device = Tháo an toàn: { $name }

## Event log

today = Hôm nay
yesterday = Hôm qua
log-help = Kết nối, ngắt kết nối, rớt kết nối, đổi tốc độ và quét phần cứng. Lưu 30 ngày trên máy này.
forget-events = Xóa mọi sự kiện và lịch sử rớt kết nối
log-empty = Chưa có gì. Khi cắm/rút thiết bị, rớt kết nối, đổi tốc độ hoặc quét phần cứng sẽ hiện ở đây.
log-no-match = Không có sự kiện nào khớp với ô tìm kiếm.
log-date = { $day } { $month ->
        [1] Th1
        [2] Th2
        [3] Th3
        [4] Th4
        [5] Th5
        [6] Th6
        [7] Th7
        [8] Th8
        [9] Th9
        [10] Th10
        [11] Th11
       *[12] Th12
    } { $year }
connected = Đã kết nối
disconnected = Đã ngắt kết nối
speed-changed = Đổi tốc độ
scan-event = Quét
scan-event-name = Quét thay đổi phần cứng
dropout-event = Mất kết nối { $seconds } giây rồi tự kết nối lại

## Tray menu

no-issues = Không có sự cố
recently-connected = Mới kết nối gần đây
tray-mcp-running = Máy chủ MCP · đang chạy
tray-mcp-waiting = Máy chủ MCP · đang bật, chưa có AI kết nối
tray-mcp-off = Tắt máy chủ MCP
tray-mcp-on = Bật máy chủ MCP
open-plugged = Mở Plugged
tray-settings = Cài đặt…
an-ai-app = một ứng dụng AI
tray-devices = Plugged · { $count } thiết bị
tray-issues = Sự cố · { $count }
tray-all-issues = Tất cả { $count } sự cố…
tray-used-by = Đang dùng bởi { $app }
tray-has-issues = Plugged: đang có sự cố

## About and updates

open-store = Mở Microsoft Store
open-store-tip = Mở trang Tải xuống của Store, nơi quản lý các bản cập nhật
update-daily = Kiểm tra bản mới mỗi ngày một lần.
update-off = Đã tắt kiểm tra tự động.
checking-busy = Đang kiểm tra…
latest-version = Đây là phiên bản mới nhất.
checking = Đang kiểm tra
check-now = Kiểm tra ngay
check-daily = Kiểm tra cập nhật mỗi ngày một lần
restart-now = Khởi động lại ngay
restart-tip = Thoát Plugged, cài bản cập nhật rồi mở lại
downloading = Đang tải
downloading-tip = Đang tải và xác minh bản cập nhật
install = Cài đặt
install-tip = Tải và xác minh bản cập nhật; sẽ tự cài khi thoát Plugged
update-copied = Đã sao chép. Hãy thoát Plugged rồi chạy lệnh
download = Tải xuống
release-page-tip = Mở trang phát hành trong trình duyệt
whats-new = Có gì mới
changelog-tip = Mở lịch sử thay đổi trên GitHub
skip = Bỏ qua
skip-tip = Bỏ qua bản này: ẩn nút Cập nhật trên thanh tiêu đề cho đến khi có bản mới hơn
auto-install = Tự động cài đặt cập nhật
about-summary = Xem những gì đang cắm vào máy, cách chúng kết nối và liệu có đang chạy hết tốc độ hay không.
source = Mã nguồn
licence = Giấy phép
licence-name = AGPL-3.0-or-later, phần mềm tự do và mã nguồn mở
privacy = Quyền riêng tư
privacy-summary = Không telemetry, không tài khoản
safety = An toàn
safety-summary = Chỉ đọc: không bao giờ thay đổi driver hay phần cứng
report-issue = Báo lỗi
releases = Các bản phát hành
privacy-policy = Chính sách quyền riêng tư
terms = Điều khoản sử dụng
update-available = Đã có phiên bản { $version }.
update-downloading = Đang tải phiên bản { $version }…
update-ready = Phiên bản { $version } đã sẵn sàng. Sẽ cài khi Plugged thoát.
copy-cmd = Sao chép { $command }
copy-cmd-tip = Sao chép { $command } để chạy trong terminal
open-url = Mở { $url } trong trình duyệt
version = Phiên bản { $version }
store-hint = Microsoft Store sẽ tự động cài phiên bản mới.
flatpak-hint = Trung tâm phần mềm sẽ tự cập nhật, hoặc chạy: flatpak update
github-response = GitHub trả về phản hồi không mong đợi
github-empty = GitHub chưa có bản phát hành nào
website-response = Trang web trả về phản hồi không mong đợi
update-check-failed = Không thể kiểm tra cập nhật. Kiểm tra kết nối mạng và thử lại.
update-no-curl = Không thể kiểm tra cập nhật: không tìm thấy curl
github-busy = GitHub đang bận và yêu cầu chờ. Hãy thử lại sau một giờ.
setup-hint = Tải bản mới, xác minh và cài đặt khi Plugged thoát. Khi đó Windows sẽ hỏi quyền quản trị viên.
portable-hint = Tải bản mới, xác minh và chép vào thư mục này khi Plugged thoát.
install-hint = Tải bản mới, xác minh và cài đặt khi Plugged thoát.
bad-version = Số phiên bản phát hành không hợp lệ
download-folder = Không thể tạo thư mục để tải về
checksum-read = Không thể đọc tệp checksum của bản phát hành
checksum-failed = Tệp tải về không khớp checksum nên đã hủy cài đặt
download-no-curl = Không thể tải về (không tìm thấy curl)
download-failed = Tải về thất bại. Kiểm tra kết nối mạng và thử lại.
download-read = Không thể đọc tệp đã tải về
update-folder = Không thể tạo thư mục cập nhật
update-no-tar = Không thể giải nén bản cập nhật (không tìm thấy tar)
unpack-failed = Không thể giải nén bản cập nhật
make-runnable = Không thể cấp quyền thực thi cho bản cập nhật
dmg-open = Không thể mở tệp ảnh đĩa (.dmg)
dmg-copy = Không thể sao chép bản mới ra khỏi tệp ảnh đĩa
checksum-missing = Bản phát hành không có checksum cho { $name }

## Fleet

use-folder = Dùng thư mục này
unknown-time = không rõ thời gian
just-now = vừa xong
fleet-title = Tất cả máy tính ở một nơi
fleet-help = Chọn một thư mục mà mọi máy đều truy cập được: thư mục chia sẻ mạng (SMB), NFS hoặc Syncthing. Mỗi máy lưu báo cáo vào đó từ tab này hoặc bằng lệnh plugged report --json --to <folder> qua lịch chạy tự động, rồi tab này sẽ liệt kê máy có nhiều lỗi nhất lên đầu. Không cần máy chủ hay tài khoản; không dữ liệu nào rời máy trừ khi bạn tự bật.
choose-folder = Chọn thư mục
reading = Đang đọc...
refresh = Làm mới
change-folder = Đổi thư mục
fleet-share = Lưu báo cáo của máy này vào đây (tự cập nhật khi cắm hoặc rút thiết bị)
fleet-empty = Chưa có báo cáo nào trong thư mục này. Bật tùy chọn phía trên ở máy này và các máy khác, hoặc chạy plugged report --json --to <folder>.
ok = Ổn
fleet-no-issues = Không có sự cố.
minutes-ago = { $count } phút trước
hours-ago = { $count } giờ trước
days-ago = { $count } ngày trước
count-problems = { $count } sự cố
count-warnings = { $count } cảnh báo
count-devices = { $count } thiết bị
reported-by = Báo cáo bởi Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Cài đặt Bluetooth
no-pairings = Không có. Mọi thiết bị đã ghép đôi đều đang kết nối, hoặc chưa ghép đôi thiết bị nào.
pairings-tip = Windows giữ thông tin ghép đôi cho đến khi bạn xóa. Vào Settings › Bluetooth & devices › Devices, mở menu ⋯ của thiết bị › Remove device. Muốn dùng lại thì ghép đôi lại.
pairings-caution = Bàn phím và chuột. Thiết bị đang ngủ có thể chính là thiết bị bạn đang dùng, và ghép đôi lại sẽ cần một cách khác để gõ hoặc nhấp chuột.
never-connected = chưa từng kết nối
leftovers-help = Những gì Windows còn ghi nhớ nhưng hiện không dùng. Plugged không bao giờ tự xóa: hãy sao chép lệnh chạy trong Terminal (Admin), hoặc vào Device Manager chọn View › Show hidden devices, rồi nhấp chuột phải › Uninstall device. Thiết bị Bluetooth ghép đôi được xóa trong Settings.
device-manager = Device Manager
reading-short = Đang đọc
reading-busy = Đang đọc…
ghosts-safe = USB, điện thoại, chuột, tai nghe và các thiết bị tương tự. Nếu cắm lại sau, Windows sẽ tự cài lại.
ghosts-careful = Xóa các mục này có thể mất cấu hình: IP tĩnh của card mạng, ký tự ổ đĩa, số cổng COM hoặc cài đặt máy in.
ghosts-leave = Một phần của máy tính hoặc Windows. Không nên đụng vào.
copy-all-commands = Sao chép lệnh cho tất cả mục này
copy-command = Sao chép lệnh
packages-safe = Không thiết bị nào dùng các gói này. Nếu sau này cắm thiết bị cần đến, Windows Update hoặc bộ cài của hãng sẽ tải lại.
packages-careful = Chỉ các thiết bị đang ngắt kết nối dùng gói này. Hãy gỡ thiết bị đó trước, hoặc giữ lại nếu bạn sẽ cắm lại chúng.
packages-leave = Đang được sử dụng, hoặc gắn theo cách Plugged không thấy được (tiện ích mở rộng, hiệu ứng âm thanh, thành phần hệ thống). Dù sao pnputil cũng từ chối xóa gói đang dùng.
unknown-maker = Không rõ hãng
offline-pairings = Thiết bị Bluetooth đã ghép đôi nhưng không kết nối ({ $count })
last-connected = kết nối lần cuối { $date }
offline-devices = Thiết bị đang ngắt kết nối ({ $count })
last-seen = thấy lần cuối { $date }
driver-packages = Gói driver ({ $count })
care-safe = An toàn để xóa
care-caution = Cân nhắc khi xóa
care-leave = Nên giữ nguyên
package-unused = Không thiết bị nào dùng
package-offline = Chỉ { $count } thiết bị đang ngắt kết nối dùng
package-used = Đang dùng bởi { $count } thiết bị kết nối

## Devices

running-at = Đang chạy
capable-of = Tối đa
status = Trạng thái
no-driver = Thiếu driver
device = Thiết bị
problem-code = Mã lỗi { $code }

## Filters

display = Màn hình
memory = RAM
problems = Sự cố
free-ports = Cổng trống
filter-usb = Thiết bị cắm qua USB
filter-usbc = Thiết bị cắm vào cổng USB-C
filter-pcie = Thiết bị và khe PCIe: card đồ họa, ổ NVMe, card mạng
filter-nvme = Ổ cứng NVMe
filter-sata = Ổ cứng SATA
filter-bluetooth = Thiết bị và bộ thu phát Bluetooth
filter-display = Màn hình và đồ họa
filter-memory = Thanh RAM
filter-system = CPU và BIOS hoặc firmware hệ thống
filter-slow = Chỉ các kết nối chạy chậm hơn khả năng của thiết bị
filter-problems = Chỉ thiết bị thiếu driver, có mã lỗi hoặc bị rớt kết nối
filter-free = Cổng USB, khe PCIe/M.2 và cổng SATA đang để trống
find-help = Nhập từ khóa, hoặc lọc theo trường: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. Thêm dấu - ở trước để loại trừ: -bus:bluetooth
find-placeholder = Tìm thiết bị, cổng hoặc sự cố
clear-esc = Xóa  Esc
show-panel = Hiện bảng chi tiết  Ctrl+D
hide-panel = Ẩn bảng chi tiết  Ctrl+D
details = Chi tiết
back-to-devices = Về danh sách thiết bị  Esc
more-views = Chế độ khác
filter-tip = Chỉ hiện một số kết nối hoặc trạng thái
filter = Bộ lọc
connection-filter = Kết nối: hiện bất kỳ mục nào sau đây
state-filter = Trạng thái: chỉ các thiết bị đang
instead-of-devices = Thay cho danh sách thiết bị
clear-filters = Xóa bộ lọc
range-count = { $shown } / { $total }
show-view = Hiện { $view } ở đây
remove-filter = Bỏ bộ lọc { $filter }

## Main window

disconnected-tip = chưa kết nối
click-details = nhấp để xem chi tiết
kpi-slow = Thiết bị chạy chậm hơn khả năng · nhấp để xem mục đầu tiên
kpi-dropout = Ổ đĩa tự ngắt kết nối hôm nay · nhấp để xem một mục
kpi-driver = Thiếu driver và thiết bị hệ thống báo lỗi · nhấp để xem mục đầu tiên
kpi-no-drivers = Thiếu driver và thiết bị hệ thống báo lỗi · không có
reading-devices = Đang đọc thiết bị…
nothing-here = Chưa có gì để hiển thị trên hệ thống này
more = Thêm
more-connections = Kết nối khác
cards-tip = Dạng thẻ  Ctrl+1
table-tip = Dạng bảng  Ctrl+2
board-tip = Bo mạch: làn PCIe, khe cắm và vị trí kết nối  Ctrl+3
tree-tip = Dạng cây: bộ điều khiển, cổng, thiết bị  Ctrl+4
scan-tip = Quét thay đổi phần cứng  F5
scanning = Đang quét
scan = Quét
restart-update = Khởi động lại để cập nhật
update = Cập nhật
settings-tip = Cài đặt  Ctrl+,
theme-system-tip = Tối hoặc sáng (đang theo hệ thống)  Ctrl+Shift+L
theme-tip = Tối hoặc sáng  Ctrl+Shift+L
no-speeds = không báo tốc độ kết nối
none = không có
today-short = hôm nay
all-fine = đều ổn
nothing-connected = Chưa cắm thiết bị nào
nothing-matches = Không có gì khớp với bộ lọc này.
off-short = tắt
bus = Bus
port = Cổng
off = Tắt
everything-ok = Không có sự cố. Mọi thứ đều chạy hết tốc độ vốn có.
no-matching-issues = Không có sự cố nào khớp ô tìm kiếm hoặc bộ lọc.
copy-message = Sao chép thông báo
copy-advice = Sao chép thông báo và hướng dẫn
new-issues = { $count } sự cố mới
safe-to-unplug = Giờ có thể rút { $name } an toàn.
running-of = đang chạy { $running } / { $capable }
running = đang chạy { $speed }
reachable-ports = { $port } · cổng trống có thể cắm trực tiếp
click-issue = { $title } · nhấp để xem
full-speed = Đủ tốc độ
slow-links = Chậm
dropouts = Rớt kết nối
drivers = Driver
kpi-devices = Thiết bị đang kết nối và cổng tương ứng
kpi-full = Kết nối đang chạy hết tốc độ tối đa của thiết bị
kpi-no-slow = Thiết bị chạy chậm hơn khả năng · hiện không có
kpi-no-dropouts = Ổ đĩa tự ngắt kết nối hôm nay · không có
update-ready-tip = Plugged { $version } đã sẵn sàng: khởi động lại ngay, hoặc tự cài khi thoát
update-out-tip = Đã có Plugged { $version }: xem có gì mới
count-ports = { $count } cổng
nothing-found = Không tìm thấy kết quả cho “{ $query }”.

## Device details

select-device = Chọn một thiết bị để xem cách kết nối.
rename-help = Enter để lưu, Esc để hủy. Để trống sẽ về tên mẫu gốc.
rename-tip = Đổi tên (chỉ trong Plugged, trên máy này)
paired-not-connected = Đã ghép đôi, nhưng hiện không kết nối.
lanes-from = Làn PCIe từ
slot = Khe cắm
health = Sức khỏe
type = Loại
temperature = Nhiệt độ
used-for = Thời gian dùng
link = Liên kết
interface = Giao tiếp
signal = Tín hiệu
errors = Lỗi
standard = Chuẩn
polling = Tần số gửi tín hiệu
removable = Rút nóng được
yes = Có
vendor = Hãng sản xuất
maker = Nhà sản xuất
driver = Driver
version-label = Phiên bản
date = Ngày
provider = Nhà cung cấp
none-installed = Chưa cài đặt
battery = Pin
last-known = ghi nhận gần nhất
search-online-tip = Tìm trực tuyến  Ctrl+Shift+G
choose-engine = Chọn công cụ tìm kiếm
eject-tip = Yêu cầu hệ thống ghi xong dữ liệu và ngắt ổ đĩa an toàn, giống Safely Remove Hardware
ejecting = Đang tháo…
safe-eject = Tháo an toàn
copy-id = Sao chép ID
system-information = Thông tin hệ thống
windows-system-tip = Mở System Information, báo cáo bo mạch, CPU và BIOS của Windows
properties = Thuộc tính
device-properties-tip = Mở cửa sổ Properties của thiết bị từ Device Manager: driver, sự kiện và cài đặt
mac-system-tip = Mở System Information, báo cáo phần cứng của macOS
copy-all = Sao chép tất cả
wear = Độ hao mòn
wear-percent = { $wear } % tuổi thọ định mức
link-errors = { $received } nhận, { $sent } gửi
power = Điện năng
power-request = yêu cầu { $current } mA
kind = Phân loại
search-online = Tìm trực tuyến · { $engine }
searches-for = Tìm kiếm “{ $query }”.
copy-version-tip = Sao chép phiên bản  Ctrl+Shift+C
copy-name-tip = Sao chép tên  Ctrl+Shift+C
copy-hardware-id-tip = Sao chép Hardware ID  Ctrl+Shift+C
copy-part-tip = Sao chép mã linh kiện  Ctrl+Shift+C
copy-device-id-tip = Sao chép Device ID  Ctrl+Shift+C
copy-id-tip = Sao chép ID  Ctrl+Shift+C
raw-properties = Thuộc tính gốc ({ $count })

## Export and status bar

export-md-note = để đọc hoặc dán
export-json-note = đầy đủ chi tiết
export-csv-note = cho bảng tính
export-tip = Lưu báo cáo toàn bộ thiết bị và sự cố
export-ids = Kèm số sê-ri
export-ids-tip = Chỉ dành cho JSON: thêm ID thiết bị và thuộc tính gốc từ hệ thống, có thể chứa số sê-ri
export = Xuất báo cáo
scanning-busy = Đang quét…
live-tip = Trực tiếp: hệ thống tự báo cho Plugged khi có thiết bị cắm vào hoặc rút ra
manual-tip = Thủ công: hệ thống này không cho phép Plugged tự theo dõi thay đổi, hãy nhấn Quét (F5) sau khi cắm thiết bị
live = Trực tiếp
manual = Thủ công
saved = Đã lưu { $path }
save-error = Không thể lưu { $path }: { $error }
scanned = Đã quét lúc { $time } · { $count } thay đổi
last-scan = Quét lần cuối lúc { $time }
not-reported-count = { $count } mục không được báo cáo
report-title = Báo cáo Plugged

## Connections

all = Tất cả
issues = Sự cố
log = Nhật ký
leftovers = Còn sót lại
not-connected = Chưa kết nối
built-in-audio = Âm thanh tích hợp
built-in = { $bus } · tích hợp sẵn
count-connected = { $count } đang kết nối
count-displays = { $count } màn hình
free-usb = { $count } cổng { $port } trống
free-slot = Firmware liệt kê khe { $slot } đang trống
free-slot-source = Firmware liệt kê khe { $slot } đang trống · { $source }
free-sata = Chip { $chip } có { $ports } cổng SATA và { $used } ổ đĩa đang dùng. Bo mạch chủ có thể chỉ nối ra ít cổng hơn số chip hỗ trợ.

## Snapshot field names and device classes

storage = Lưu trữ
audio = Âm thanh
network = Mạng
other = Khác
input = Nhập liệu
video-capture = Ghi hình
unknown = Không rõ
hardware-id = Hardware ID
model = Mẫu mã
part-number = Mã linh kiện
size = Dung lượng
bank = Nhóm khe
socket = Socket
cores = Nhân
performance-cores = Nhân hiệu năng
efficiency-cores = Nhân tiết kiệm điện
threads = Luồng
base-clock = Xung cơ bản
max-clock = Xung tối đa
clock-speed = Tốc độ xung
cache-l1 = Bộ nhớ đệm L1
cache-l2 = Bộ nhớ đệm L2
cache-l3 = Bộ nhớ đệm L3
firmware = Firmware
release-date = Ngày phát hành
revision = Phiên bản mạch
chipset = Chipset
chipset-link = Liên kết chipset
expansion-slots = Khe mở rộng
mode = Chế độ
modules = Thanh RAM
internal-link = Liên kết nội bộ
slot-link = Liên kết tới khe cắm
slot-link-unknown = Windows không báo cáo cho card này
built-in-label = Tích hợp sẵn
left-battery = Pin tai trái
right-battery = Pin tai phải
case-battery = Pin hộp sạc
computer = Máy tính
phone = Điện thoại
access-point = Điểm truy cập mạng
headset = Tai nghe kèm mic
speaker = Loa
headphones = Tai nghe
car-audio = Âm thanh ô tô
portable-audio = Âm thanh di động
video-device = Thiết bị hình ảnh
audio-device = Thiết bị âm thanh
keyboard = Bàn phím
mouse = Chuột
keyboard-mouse = Bàn phím và chuột
game-controller = Tay cầm chơi game
tablet = Bảng vẽ điện tử
remote-control = Điều khiển từ xa
input-device = Thiết bị nhập liệu
printer-camera = Máy in hoặc máy ảnh
wearable = Thiết bị đeo
toy = Đồ chơi
health-device = Thiết bị sức khỏe
instance-id = Instance ID
class = Lớp thiết bị
enumerator = Bộ liệt kê
service = Dịch vụ
location = Vị trí
pcie-link = Liên kết PCIe
interfaces = Giao diện
bluetooth-classic = Bluetooth Classic

## Board

this-computer = Máy tính này
lane-map = Sơ đồ làn PCIe
lane-map-tip = Thiết bị nào lấy làn trực tiếp từ CPU và thiết bị nào dùng chung đường dẫn chipset
placement = Vị trí cổng
placement-tip = Mặt sau, mặt trước hoặc trên bo mạch
drawing = Bản vẽ
drawing-tip = Hình minh họa bo mạch tiêu chuẩn với các khe cắm và thiết bị của bạn
no-lane-info = Hệ thống này không báo cáo nguồn làn PCIe. Chế độ Vị trí cổng vẫn hoạt động.
cpu-lanes = Làn từ CPU
no-chipset-link = Liên kết giữa chipset và CPU không được báo cáo trên hệ thống này.
processor = Bộ xử lý
via-chipset = qua chipset
memory-direct = RAM giao tiếp trực tiếp với CPU, không đi qua làn PCIe
lanes = Làn PCIe
back-empty = Không có gì ở mặt sau.
back-guess = Dự đoán theo loại thiết bị. Chọn thiết bị để chỉnh lại.
front-empty = Chưa có gì được đánh dấu ở mặt trước. Chọn thiết bị rồi chọn Mặt trước.
placement-saved = Do bạn đặt. Lưu trên máy này.
placement-board = Khe cắm, M.2, RAM và các chân cắm trên bo mạch.
where-connected = Thiết bị này cắm ở đâu?
placement-windows = Dự đoán: Windows báo hầu hết cổng là mặt sau, kể cả cổng nội bộ.
placement-guess = Dự đoán từ dữ liệu hệ thống. Chọn lại nếu không đúng.
no-board = Firmware không mô tả bo mạch này nên không có gì để vẽ.
back-panel = Mặt sau
memory-unknown = RAM: không báo cáo
used-chipset = Đang dùng, trên làn chipset
in-use = Đang dùng
free = Trống
no-sata-drives = SATA: không có ổ đĩa
unknown-link = không rõ liên kết
front-tip = Thiết bị bạn đánh dấu ở mặt trước. Chọn một thiết bị rồi chọn Mặt trước để chuyển vào đây.
lanes-cpu = Làn từ CPU
lanes-chipset = Làn từ chipset
below-best = Chạy thấp hơn tối đa
drawing-note = Khe cắm, cổng và làn lấy từ firmware và cây PCI; bố cục minh họa theo chuẩn ATX phổ thông, không phải đúng mẫu bo mạch của bạn.
front-panel = Mặt trước
on-board = Trên bo mạch
back = Sau
front = Trước
lanes-of = x{ $used } / { $total }
details-sentence = Nhấp để xem chi tiết.
chipset-name = Chipset { $name }
chipset-lanes = x{ $width } tới chipset
lanes-used = đang dùng { $count }
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }và { $other } trên USB và SATA của chipset
    } · chung một liên kết { $link } tới CPU, tổng khoảng { $speed } GB/s.
chipset-limit = Các thiết bị sau chipset cần tổng cộng x{ $requested }, nhưng đường nối tới CPU chỉ có x{ $width }. Khi nhiều thiết bị chạy nặng cùng lúc, chúng sẽ làm chậm nhau.
lane-demand = yêu cầu x{ $requested } trên liên kết x{ $width }
lane-capacity = x{ $requested } / x{ $width }
cpu-lanes-used = đang dùng { $count } làn
cpu-link = liên kết x{ $width } tới CPU
usb-cpu = { count-devices } trên bộ điều khiển USB của CPU
usb-chipset = { count-devices } trên bộ điều khiển USB của chipset
count-drives = { $count } ổ đĩa
chipset-shared-lanes = x{ $width } tới chipset, dùng chung bởi { count-devices } cần x{ $requested }
chipset-overview = chipset x{ $width }, chia sẻ cho { $count }
wireless-count = { $count } thiết bị Bluetooth đang kết nối không dây.
plugged-back = Cắm ở mặt sau
plugged-front = Cắm ở mặt trước
plugged-board = Gắn trên bo mạch
more-devices = +{ $count } nữa
count-free-ports = { $count } cổng trống
cpu-targets = { $cpu } · cấp làn cho { count-devices } và chipset
memory-usage = Đang dùng { $used } / { $total } khe RAM: { $modules }
slot-tip = { $name } · khe { $kind } x{ $width } · { $description }
chipset-devices = Chipset { $name } · { $link } tới CPU · { $count } thiết bị PCIe phía sau
front-count = Mặt trước: { $count }

## Issues

dropout = Rớt kết nối
speed = Tốc độ
missing-driver-help = Chưa cài driver. Hãy tìm kiếm theo Hardware ID để tải driver phù hợp.
slow-memory-help = RAM đang chạy thấp hơn tốc độ định mức. Một số bo mạch tự giảm xung khi gắn nhiều thanh; nếu không, hãy kiểm tra cấu hình RAM trong BIOS (XMP hoặc EXPO).
slow-chipset-help = Khe này cấp ít làn hơn khả năng của thiết bị và nằm sau chipset, nên còn phải chia sẻ chung một đường nối tới CPU với các thiết bị khác. Khe nối trực tiếp vào CPU sẽ cấp đủ làn: hãy xem sách hướng dẫn bo mạch chủ để biết khe nào nối thẳng CPU.
slow-pcie-help = Khe này cấp ít làn hơn khả năng của thiết bị. Nhiều bo mạch chỉ đi dây x1 hoặc x2 cho một số khe M.2/PCIe, hoặc chia sẻ làn giữa các khe: hãy xem hướng dẫn bo mạch chủ để chọn khe đủ tốc độ.
slow-generation-help = Thiết bị có đủ số làn, nhưng lại chạy ở thế hệ PCIe cũ hơn ({ $running } thay vì { $capable }). Có thể khe cắm thuộc đời cũ (thường gặp ở khe qua chipset), hoặc liên kết khởi tạo thấp hơn mức chuẩn. Kiểm tra sách hướng dẫn để tìm khe nhanh hơn; nếu khe này vốn hỗ trợ cao hơn, hãy tháo ra gắn lại và kiểm tra tốc độ PCIe trong BIOS.
slow-port-help = Giới hạn nằm ở cổng hoặc khe cắm. Hãy thử cắm sang cổng nhanh hơn.
slow-hub-help = Có một hub chậm hơn nằm giữa cổng máy tính và thiết bị. Hãy cắm trực tiếp vào máy tính.
slow-cable-help = Cổng hỗ trợ tốc độ cao hơn, nên giới hạn nhiều khả năng nằm ở dây cáp hoặc đầu chuyển.
slow-other-help = Có thành phần giữa máy tính và thiết bị làm giới hạn tốc độ thấp hơn khả năng của thiết bị.
issue-hardware-id = Hardware ID: { $id }
issue-device = Thiết bị: { $model }
ratio-gbps = { $running } / { $capable } Gbps
ratio-pcie = { $running } thay vì { $capable }
ratio = { $running } / { $capable }
dropout-times = { $count } lần
issue-dropout = { $device } đã rớt kết nối { dropout-times } hôm nay
dropout-help = Đã rớt kết nối { dropout-times } hôm nay, lần gần nhất kết nối lại sau { $gap } giây. Thường do dây cáp lỏng, cổng bị mòn hoặc cổng không cấp đủ điện.
issue-driver = { $device } chưa có driver
issue-problem = { $device } báo sự cố (mã { $code })
problem-part-help = Windows báo mã lỗi { $code } tại { $part }, một phần của thiết bị này; các phần còn lại có thể vẫn hoạt động bình thường. Mở Device Manager để xem chi tiết.
problem-help = Windows báo mã lỗi { $code }. Mở Device Manager để xem chi tiết.
issue-speed = { $device } đang chạy ở mức { $ratio }
slow-refresh-help = Màn hình hỗ trợ tần số quét { $maximum } Hz ở độ phân giải này nhưng đang đặt ở { $running }. Hãy chọn { $capable } trong cài đặt hiển thị (Windows: Settings › System › Display › Advanced display; macOS: System Settings › Displays). Laptop có thể tự hạ xuống khi dùng pin để tiết kiệm điện. Nếu không có tùy chọn cao hơn, giới hạn nằm ở dây cáp hoặc cổng xuất hình.

## Drive health

healthy = Tốt
warning = Cảnh báo
failing = Sắp hỏng
not-reported = Không báo cáo
failing-help = Chính ổ đĩa báo đang bị hỏng. Hãy sao chép ngay dữ liệu quan trọng rồi thay ổ đĩa.
health-help = Ổ đĩa báo có vấn đề nội bộ (hao mòn, khối dự phòng hoặc lỗi). Hãy sao lưu dữ liệu và lên kế hoạch thay thế.
worn-help = Ổ SSD có định mức lượng dữ liệu ghi nhất định. Vượt 100 % nhiều ổ vẫn chạy tiếp, nhưng nhớ sao lưu dữ liệu thường xuyên.
hot-help = Ổ đĩa quá nóng sẽ tự giảm tốc độ. Lắp tản nhiệt cho ổ M.2 hoặc tăng luồng gió làm mát sẽ giúp cải thiện.
issue-failing = { $device } báo sắp hỏng
issue-health = { $device } có cảnh báo sức khỏe
issue-wear = { $device } đã dùng { $percent } % tuổi thọ định mức
issue-hot = { $device } đang chạy nóng ({ $temperature } °C)

## Network links

no-link = Không có cáp hoặc mất tín hiệu
full-duplex = song công toàn phần
half-duplex = bán song công
ethernet-min = card mạng dây hỗ trợ ít nhất 1 Gbps
gigabit-help = Nếu router hoặc switch chỉ hỗ trợ 1 Gbps thì đây là bình thường: kết nối chạy theo đầu chậm hơn. Nếu đầu bên kia cũng nhanh hơn, hãy kiểm tra dây mạng (Cat 5e trở lên cho 2.5 Gbps, Cat 6 cho 5 và 10 Gbps) cùng thiết lập tốc độ cổng.
network-speed-help = Kết nối mạng chạy chậm hơn khả năng của card mạng. Nguyên nhân thường gặp: dây mạng hoặc đầu bấm hỏng, dây cũ chỉ nối 2 trong 4 cặp dây (Cat 5 hoặc dây dẹt), cổng router/switch chậm hơn hoặc bị ép tốc độ cố định, hoặc dây đi xa có mối nối kém. Thử đổi dây và đổi cổng khác để kiểm tra.
half-duplex-help = Chế độ bán song công (half duplex) không thể gửi và nhận cùng lúc nên va chạm gói tin sẽ làm chậm mạng. Thường xảy ra khi một đầu ép tốc độ cứng còn đầu kia tự đàm phán. Hãy đặt cả card mạng và cổng switch về tự động, hoặc thay dây cáp.
wifi-errors-help = Các khung dữ liệu Wi-Fi bị lỗi do nhiễu sóng, khoảng cách xa hoặc kênh bị trùng đông. Di chuyển gần bộ phát Wi-Fi hơn hoặc đổi sang kênh ít nhiễu thường sẽ khắc phục.
wired-errors-help = Gói tin đến bị hỏng (sai checksum, khung ngắn). Với mạng dây, nguyên nhân hầu như luôn ở dây cáp, đầu cắm hoặc cổng đầu bên kia: hãy thử thay dây trước rồi thử cổng switch khác.
weak-wifi-help = Tín hiệu yếu làm giảm tốc độ và dễ rớt mạng. Hãy đến gần điểm phát Wi-Fi/node mesh hơn hoặc tránh xa tường dày và vật cản kim loại; với máy để bàn cố định, mạng dây sẽ ổn định hơn.
channel = kênh { $channel }
adapter-capable = hỗ trợ tối đa { $speed }
issue-network = { $device } đang nối ở { $speed } ({ $capability })
issue-half-duplex = { $device } đang chạy bán song công
issue-link-errors = { $device } có { $errors } lỗi trên đường truyền
issue-weak-wifi = { $device } có tín hiệu Wi-Fi yếu

## Speed notes

integrated-graphics = Tích hợp sẵn trong CPU. Liên kết PCIe của nó là kết nối nội bộ của CPU: không chiếm khe cắm hay làn PCIe của card rời và ổ cứng.
graphics-cards = Card đồ họa
network-adapters = Card Wi-Fi và card mạng
some-devices = Một số thiết bị
wifi-lanes-note = Đang chạy { $running } / { $capable } làn PCIe hỗ trợ. Khe M.2 Wi-Fi thường chỉ có 1 làn, và từ PCIe 3.0 trở lên 1 làn đã đạt khoảng 7.9 Gbps, vượt xa tốc độ Wi-Fi thực tế. Không cần sửa gì.
network-lanes-note = Đang chạy { $running }, thấp hơn mức { $capable } hỗ trợ. Tuy nhiên mức này vẫn tải được khoảng { $carries } Gbps, đủ cho cổng mạng { $needs }. Không cần sửa, trừ khi card có nhiều cổng hoạt động hết tải cùng lúc.
laptop-link-note = Đang chạy { $running }; bản thân thiết bị hỗ trợ tối đa { $capable }. Trên laptop, đường truyền này do hãng đi dây cố định nên không có khe khác để chuyển. Không cần sửa gì.
older-slot-note = Đang chạy { $running }; thiết bị hỗ trợ tối đa { $capable }. Điều này là bình thường với khe PCIe { $slot }.0. Nếu bo mạch chủ có khe PCIe { $best }.0, hãy xem sách hướng dẫn để biết vị trí.
idle-note = Hiện chạy ở PCIe { $running }.0 và có thể lên tới { $capable }.0. { $devices } tự hạ tốc độ liên kết khi nhàn rỗi để tiết kiệm điện và tăng lại khi có tải. Không cần sửa gì.
idle-lanes-note = Hiện chạy ở { $running } và có thể lên tới { $capable }. Card đồ họa có thể hạ tốc độ liên kết và dùng ít làn hơn khi nhàn rỗi, rồi tăng lại khi có tải. Để kiểm tra, nhấn F5 khi đang chạy trò chơi hoặc ứng dụng 3D: nếu vẫn là x{ $lanes } thì khe cắm cấp ít làn hơn mức card dùng được.
memory-rated-note = Đang chạy ở { $running } MT/s (tốc độ cơ bản của { $generation }), nhưng mã linh kiện ({ $part }) cho thấy RAM đạt định mức { $rated } MT/s. Hãy bật cấu hình RAM trong BIOS (XMP, hoặc EXPO trên bo mạch AMD) để chạy đúng tốc độ.
memory-base-note = Đang chạy ở { $running } MT/s, tốc độ cơ bản của { $generation }. Nhiều bộ RAM có mức xung cao hơn ghi trên tem (ví dụ { $generation }-{ $example }). Nếu RAM của bạn hỗ trợ, hãy bật XMP/EXPO trong BIOS. Laptop và một số bo mạch không có tùy chọn này.
usb-low = USB 1.1 · Tốc độ thấp
usb-full = USB 1.1 · Tốc độ đầy đủ
usb-high = USB 2.0 · Tốc độ cao
transfer-rate = { $speed } GT/s mỗi làn
memory-clock = Xung bộ nhớ { $clock } MHz
refresh-rate = { $count } lần làm tươi mỗi giây

## System

motherboard = Bo mạch chủ
count-cores = { $count } nhân
count-threads = { $count } luồng
cpu-socket = Socket CPU · { $socket }
cpu-processor = Bộ xử lý · { $socket }
count-slots = { $count } khe
memory-unreported = Các thanh RAM: firmware không báo cáo.
unnamed-slot = khe cắm
onboard-audio = Âm thanh onboard · USB
onboard-audio-tip = Chip âm thanh của bo mạch chủ, nối qua cổng USB nội bộ
built-in-cpu = Tích hợp trong CPU
internal-no-lanes = Liên kết nội bộ · không chiếm làn khe cắm
memory-spec = { $kind } · { $used } / { $total } khe · { $size } GB
memory-channels = { $count } kênh · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = Hub USB
internal-usb = USB nội bộ
usb2-hub = Hub USB 2.0
serial-part = cổng nối tiếp của nó
hid-part = giao diện HID của nó
audio-part = phần âm thanh của nó
usb-part = giao diện USB của nó
sata-controller = Bộ điều khiển SATA
display-outputs = Cổng xuất hình
controller-number = bộ điều khiển { $number }
port-name = { $bus } · cổng { $number }
radio-on = Bộ phát Bluetooth · qua { $transport }
device-part = phần { $class } của nó
via = { $speed } · qua { $receiver }
gpu-outputs = Cổng xuất của { $gpu }
hub = hub
internal-display = Màn hình tích hợp
internal = Tích hợp sẵn
radio = Bộ phát Bluetooth
bus-number = bus { $number }
unnamed-usb = Thiết bị USB { $id }
unnamed-pci = Thiết bị PCI { $id }
memory-gb = RAM { $size } GB
graphics = Đồ họa
network-adapter = Card mạng
internal-drive = Ổ đĩa tích hợp
drive = Ổ đĩa
internal-ssd = Ổ SSD tích hợp
external-display = Màn hình ngoài
system-firmware = Firmware hệ thống
unified-memory = Bộ nhớ hợp nhất
usb-bus-number = Bus USB { $number }
drive-on = Ổ đĩa { $bus }
usb-storage = { $speed } · Lưu trữ USB
radio-chip = Bộ phát Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = Thiết bị không còn kết nối nữa
eject-in-use = Windows không thể tháo ổ đĩa: có chương trình vẫn đang dùng nó. Hãy đóng các tệp hoặc cửa sổ đang mở trên ổ rồi thử lại.
eject-in-use-by = Windows không thể tháo ổ đĩa: đang được dùng bởi ({ $app }). Hãy đóng các tệp hoặc cửa sổ liên quan rồi thử lại.
eject-windows = Windows không thể tháo ổ đĩa (mã lỗi { $code })
eject-mac = macOS không thể tháo ổ đĩa: { $error }
eject-linux = Không thể tháo ổ đĩa: { $error }
health-admin = Nhiệt độ, độ hao mòn và giờ sử dụng: Windows chỉ hiển thị cho quyền quản trị viên
packages-read = Không thể đọc danh sách gói trong kho driver
unsupported-system = Plugged đọc thiết bị trên Windows, macOS và Linux; hệ thống này chưa được hỗ trợ.
not-ejectable-disk = Không phải ổ đĩa mà Plugged có thể tháo an toàn
diskutil-missing = Không tìm thấy lệnh diskutil
eject-unsupported = Không hỗ trợ tháo an toàn trên hệ thống này
not-ejectable-drive = Không phải ổ mà Plugged có thể tháo an toàn
udisks-missing = Tháo an toàn cần udisks (udisksctl), hiện chưa được cài đặt
bluez-note = Không liệt kê được thiết bị Bluetooth đã ghép đôi: dịch vụ Bluetooth (BlueZ) không phản hồi.
memory-root = Cần quyền root để đọc (sudo plugged list)
usb-root = Tốc độ tối đa của thiết bị USB đang được ước tính từ phiên bản USB: cần quyền root để đọc chính xác (sudo plugged).
health-root = Báo cáo sức khỏe ổ đĩa cần quyền root: sudo smartctl -a
mac-no-bluetooth = Thiết bị Bluetooth: System Information không trả về báo cáo Bluetooth.
mac-unreported = macOS không báo cáo

faster-port-help = { $here } chỉ cho thiết bị chạy ở { $running }. { $free } đang trống và đạt { $speed }: hãy chuyển sang đó. Nếu là ổ đĩa, hãy tháo an toàn trước.
issue-hub-power = { $device }: các thiết bị trên đó có thể cần { $asks } mA, nhưng hub chỉ nhận { $gets } mA
hub-power-help = Hub này không có nguồn riêng, nên mọi thứ cắm vào phải chia nhau nguồn của một cổng. Thiết bị có thể rớt kết nối khi tất cả cùng dùng điện. Hãy dùng hub có nguồn riêng, hoặc cắm ổ đĩa hay bộ sạc thẳng vào máy tính.
rear-usb = USB phía sau
front-usb = USB phía trước
port-name-c = { $bus } · cổng USB-C { $number }
port-short = Cổng { $number }
port-short-c = Cổng USB-C { $number }
startup = Khởi động
settings-startup = Cài đặt: Khởi động
start-at-login = Mở khi tôi đăng nhập
start-at-login-help = Mở trong khay hệ thống, không có cửa sổ: bấm vào biểu tượng để xem cửa sổ. Đóng cửa sổ sẽ thoát Plugged.
start-at-login-error = Không thay đổi được: { $error }
startup-store = Bản này không thể tự thêm vào danh sách ứng dụng khởi động. Hãy bật trong phần cài đặt khởi động của hệ thống.
live-stats = Số liệu trực tiếp
settings-live-stats = Cài đặt: Số liệu trực tiếp
stats-show = Hiện số liệu trực tiếp trên thanh tác vụ
stats-help = Ẩn sau ứng dụng toàn màn hình và ngừng đọc khi bị ẩn. Khi đang bật, đóng cửa sổ thì Plugged vẫn ở trong khay.
stats-items-help = Số liệu GPU cần card NVIDIA. Không có nhiệt độ CPU: trên Windows, đọc nó cần trình điều khiển.
stats-upload = Tải lên
stats-download = Tải xuống
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = Nhiệt độ GPU
stats-layout = Bố cục
stats-two-rows = Hai hàng
stats-one-row = Một hàng
stats-colours = Màu sắc
stats-per-item = Theo mục
stats-plain = Đơn giản
stats-text = Cỡ chữ
stats-small = Nhỏ
stats-medium = Vừa
stats-large = Lớn
stats-every = Cập nhật mỗi
stats-task-manager = Nhấp đúp để mở Trình quản lý tác vụ
startup-blocked = đã bị tắt trong Windows. Hãy bật trong Cài đặt › Ứng dụng › Khởi động.
on = Bật
density = Mật độ
density-dense = Dày
density-compact = Gọn
density-standard = Tiêu chuẩn
density-help = Chiều cao của hàng và thẻ.
group-ports = Nhóm cổng theo vị trí
group-ports-help = Thẻ của các cổng USB nằm dưới tiêu đề như “USB phía sau”. Tắt để xem một danh sách với tên đầy đủ, như trước bản 1.0.
group-ports-tip = Nhóm cổng theo vị trí
ungroup-ports-tip = Hiện các cổng trong một danh sách
animations = Hiệu ứng động
animations-help = Hệ thống làm theo thiết lập giảm chuyển động của máy tính.
quiet-hours = Giờ yên lặng
quiet-times = Từ và đến
quiet-help = Không có thông báo trong những giờ này, theo đồng hồ của máy tính. Sự cố vẫn hiện trong Plugged.
keep-history = Lưu lịch sử thiết bị
menu-show = Xem chi tiết
menu-board = Xem trên bo mạch
menu-search = Tìm trực tuyến
copy-details = Sao chép chi tiết
copy-details-tip = Sao chép mọi thứ hiện ở đây, không kèm số sê-ri  Ctrl+C
copy-selected-details = Sao chép chi tiết của thiết bị đang chọn
unplug-title = Có thể rút ra an toàn
done = Xong
ejected-event = Đã tháo an toàn
history-title = Lịch sử, 30 ngày qua
history-note = Chỉ lưu trên máy tính này. Tắt hoặc xóa trong Cài đặt.
other-ports = Kết nối khác
sort-tip = Sắp xếp theo cột này. Bấm lần nữa để đảo ngược, lần thứ ba để về thứ tự thường.
find-or-run = Tìm hoặc chạy lệnh
shortcuts = Phím tắt
shortcuts-short = Phím tắt
shortcuts-tip = Phím tắt  ?
sc-palette = Lệnh và thiết bị
sc-find = Tìm
sc-scan = Quét lại
sc-views = Thẻ, bảng, bo mạch, cây
sc-step = Thiết bị trước hoặc sau
sc-controls = Di chuyển giữa các nút
sc-panel = Bảng chi tiết
sc-copy-details = Sao chép chi tiết
sc-copy-id = Sao chép ID
sc-search = Tìm trực tuyến
sc-settings = Cài đặt
sc-close = Đóng menu hoặc cửa sổ
sc-list = Hiện danh sách này
