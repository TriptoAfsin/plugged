# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = حول Plugged
menu-settings = الإعدادات…
quit = إنهاء Plugged
menu-view = عرض
cards = البطاقات
table = الجدول
board = اللوحة
tree = الشجرة
command-palette = لوحة الأوامر
menu-scan = البحث عن تغييرات في العتاد
find = بحث
menu-details = لوحة التفاصيل
menu-theme = داكن أو فاتح
no-vulkan = تعذّر على Plugged فتح نافذته: لا يوجد في هذا النظام برنامج تشغيل رسوميات Vulkan يعمل. ثبّت برنامج تشغيل Vulkan الخاص بتوزيعتك (Debian وUbuntu: mesa-vulkan-drivers؛ Fedora: mesa-vulkan-drivers؛ Arch: vulkan-radeon أو vulkan-intel أو nvidia-utils). يعمل سطر الأوامر دونه: plugged summary وplugged list وplugged report --json.
update-start-error = Plugged: تعذّر بدء تثبيت التحديث: { $error }

## Settings

appearance = المظهر
devices = الأجهزة
notifications = الإشعارات
log-and-data = السجل والبيانات
fleet = الأسطول
agents = وكلاء AI
updates = التحديثات
no-home = لا يوجد مجلد رئيسي
settings = الإعدادات
close-esc = إغلاق  Esc
settings-apply = تُطبَّق التغييرات فورًا. اضغط Esc للإغلاق.
system = النظام
dark = داكن
light = فاتح
theme = السمة
theme-system-help = خيار «النظام» يتبع إعداد المظهر الفاتح أو الداكن في الكمبيوتر.
accent = لون التمييز
accent-help = للتحديد والروابط والأزرار المفعّلة. ألوان الحالة تحتفظ بمعناها.
scale = حجم الواجهة
scale-help = يكبر النص والصفوف والأيقونات أو تصغر معًا.
settings-panel = إظهار لوحة التفاصيل (Ctrl+D)
settings-show-hidden = إظهار الأجهزة الافتراضية والبرمجية
show-hidden-help = الأجهزة البرمجية والمحوّلات الافتراضية ومكوّنات النظام الداخلية. مخفية افتراضيًا لأنها غير موصولة بأي منفذ.
update-check-help = يسأل plugged.t21.dev وGitHub عن أحدث إصدار. لا يرسل أي شيء عنك أو عن أجهزتك.
notify-problems = أبلغني بالانقطاعات والمشكلات الجديدة
notify-help = فقط عندما لا تكون نافذة Plugged في المقدمة: انقطاع محرك أقراص، أو وصلة بطيئة أو بها أخطاء، أو تحذير صحي من محرك أقراص، أو برنامج تشغيل مفقود.
settings-data-help = يُحفظ سجل أحداث آخر 30 يومًا والانقطاعات في events.json، والإعدادات والأسماء والمواضع في settings.json. لا يغادر أي شيء هذا الكمبيوتر.
clear-history = مسح السجل
open-folder = فتح المجلد
settings-fleet-help = أجهزة كمبيوتر كثيرة في عرض واحد: يضع كل منها تقريره في مجلد يصل إليه الجميع، وتعرضها علامة تبويب «الأسطول».
no-folder = لم يُختر مجلد
open-fleet = فتح تبويب الأسطول
copied = تم النسخ
copy = نسخ
mcp-off = خادم MCP متوقف
mcp-waiting = خادم MCP يعمل، بانتظار تطبيق ذكاء اصطناعي
mcp-switch-off = إيقاف خادم MCP
mcp-switch-on = تشغيل خادم MCP
mcp-restart = إعادة تشغيل خادم MCP
mcp-help = يتيح لتطبيقات الذكاء الاصطناعي (Claude Desktop وClaude Code وCursor وVS Code…) أن تسأل Plugged عما هو متصل، وما هو بطيء ولماذا. للقراءة فقط: لا يمكنها تغيير أي شيء، ولا يرسل Plugged شيئًا عبر الشبكة. معرّفات الأجهزة، التي قد تتضمن أرقامًا تسلسلية، لا تُرسل إلا إذا طلبها التطبيق. إيقافه ينهي أي جلسة فورًا.
mcp-connect = ربط تطبيق ذكاء اصطناعي
mcp-connect-help = شغّل الخادم، ثم أضفه إلى التطبيق مرة واحدة.
mcp-claude-terminal = Claude Code، في الطرفية:
mcp-other-apps = التطبيقات الأخرى، في إعدادات MCP الخاصة بها:
skill-command = أو استخدم الأمر (مهارة الوكيل)
skill-help = يمكن للوكلاء الذين ينفّذون أوامر الطرفية استخدام الأمر plugged بدلًا من الخادم، سواء كان يعمل أو متوقفًا. يشرح لهم ملف المهارة الطريقة: يقرؤه Claude Code من ~/.claude/skills/plugged/SKILL.md؛ والوكلاء الآخرون من حيث يحتفظون بالمهارات أو التعليمات.
skill-copy = نسخ SKILL.md
skill-added = أُضيفت إلى Claude Code
skill-add = إضافة إلى Claude Code
skill-save = يحفظ المهارة في ~/.claude/skills/plugged/SKILL.md
mcp-running = خادم MCP يعمل، ويستخدمه { $apps }
blue = أزرق
violet = بنفسجي
emerald = زمردي
orange = برتقالي
pink = وردي
graphite = غرافيتي
language-name = العربية
language = اللغة
language-help = خيار «النظام» يستخدم لغة عرض الكمبيوتر عند توفرها.

## Command palette

problem = مشكلة
slow = بطيء
actions = الإجراءات
scan-hardware = البحث عن تغييرات في العتاد
show-cards = إظهار البطاقات
show-table = إظهار الجدول
show-board = إظهار اللوحة
show-tree = إظهار الشجرة
go-issues = الانتقال إلى المشكلات
go-log = الانتقال إلى السجل
go-fleet = الانتقال إلى الأسطول
dark-or-light = داكن أو فاتح
show-details = إظهار لوحة التفاصيل أو إخفاؤها
search-selected = البحث على الإنترنت عن الجهاز المحدد
copy-selected-id = نسخ معرّف الجهاز المحدد
export-markdown = تصدير تقرير Markdown
export-json = تصدير تقرير JSON
export-csv = تصدير تقرير CSV
check-updates = التحقق من وجود تحديثات
go-leftovers = الانتقال إلى المخلّفات
settings-appearance = الإعدادات: المظهر (السمة)
settings-devices = الإعدادات: الأجهزة (الأجهزة الافتراضية)
settings-updates = الإعدادات: التحديثات
settings-notifications = الإعدادات: الإشعارات
settings-data = الإعدادات: السجل والبيانات
settings-fleet = الإعدادات: الأسطول
settings-agents = الإعدادات: وكلاء الذكاء الاصطناعي (MCP)
palette-find = ابحث عن جهاز أو إجراء أو إعداد
no-match = لا نتائج مطابقة.
palette-choose = ↑ و↓ للاختيار
palette-run = Enter للتنفيذ
eject-device = إخراج آمن: { $name }

## Event log

today = اليوم
yesterday = أمس
log-help = التوصيل والفصل والانقطاعات وتغيّرات السرعة وعمليات الفحص. تُحفظ 30 يومًا على هذا الكمبيوتر.
forget-events = يمحو كل الأحداث والانقطاعات
log-empty = لا شيء بعد. يظهر هنا توصيل أي جهاز أو فصله، والانقطاعات وتغيّرات السرعة وعمليات الفحص.
log-no-match = لا توجد أحداث تطابق مربع البحث.
log-date = { $day } { $month ->
        [1] يناير
        [2] فبراير
        [3] مارس
        [4] أبريل
        [5] مايو
        [6] يونيو
        [7] يوليو
        [8] أغسطس
        [9] سبتمبر
        [10] أكتوبر
        [11] نوفمبر
       *[12] ديسمبر
    } { $year }
connected = تم التوصيل
disconnected = تم الفصل
speed-changed = تغيّرت السرعة
scan-event = فحص
scan-event-name = البحث عن تغييرات في العتاد
dropout-event = اختفى لمدة { $seconds } ث، ثم عاد من تلقاء نفسه

## Tray menu

no-issues = لا مشكلات
recently-connected = المتصلة مؤخرًا
tray-mcp-running = خادم MCP · يعمل
tray-mcp-waiting = خادم MCP · يعمل، بلا تطبيق متصل
tray-mcp-off = إيقاف خادم MCP
tray-mcp-on = تشغيل خادم MCP
open-plugged = فتح Plugged
tray-settings = الإعدادات…
an-ai-app = تطبيق ذكاء اصطناعي
tray-devices = Plugged · { $count ->
        [zero] لا أجهزة
        [one] جهاز واحد
        [two] جهازان
        [few] { $count } أجهزة
        [many] { $count } جهازًا
       *[other] { $count } جهاز
    }
tray-issues = المشكلات · { $count }
tray-all-issues = كل المشكلات ({ $count })…
tray-used-by = يستخدمه { $app }
tray-has-issues = Plugged: توجد مشكلات

## About and updates

open-store = فتح Microsoft Store
open-store-tip = يفتح صفحة «التنزيلات» في المتجر، حيث توجد تحديثاته
update-daily = يتحقق من وجود إصدار جديد مرة يوميًا.
update-off = التحقق التلقائي متوقف.
checking-busy = جارٍ التحقق…
latest-version = هذا هو أحدث إصدار.
checking = جارٍ التحقق
check-now = تحقّق الآن
check-daily = التحقق من التحديثات مرة يوميًا
restart-now = إعادة التشغيل الآن
restart-tip = ينهي Plugged ويثبّت التحديث ثم يفتحه من جديد
downloading = جارٍ التنزيل
downloading-tip = جارٍ تنزيل التحديث والتحقق منه
install = تثبيت
install-tip = ينزّل التحديث ويتحقق منه؛ ويُثبَّت عند إنهاء Plugged
update-copied = تم النسخ. أنهِ Plugged ثم شغّله
download = تنزيل
release-page-tip = يفتح صفحة الإصدار في المتصفح
whats-new = ما الجديد
changelog-tip = يفتح سجل التغييرات على GitHub
skip = تخطّي
skip-tip = تخطّي هذا الإصدار: يخفي زر «تحديث» في شريط العنوان حتى يصدر أحدث منه
auto-install = تثبيت التحديثات تلقائيًا
about-summary = اعرف ما هو موصول، وكيف هو متصل، وهل يعمل بأقصى سرعته.
source = المصدر
licence = الترخيص
licence-name = AGPL-3.0-or-later، مجاني ومفتوح المصدر
privacy = الخصوصية
privacy-summary = لا قياس عن بُعد ولا حسابات
safety = الأمان
safety-summary = للقراءة فقط: لا يغيّر برامج التشغيل أو العتاد أبدًا
report-issue = الإبلاغ عن مشكلة
releases = الإصدارات
privacy-policy = سياسة الخصوصية
terms = شروط الاستخدام
update-available = صدر الإصدار { $version }.
update-downloading = جارٍ تنزيل الإصدار { $version }…
update-ready = الإصدار { $version } جاهز. يُثبَّت عند إنهاء Plugged.
copy-cmd = نسخ { $command }
copy-cmd-tip = ينسخ { $command } لاستخدامه في الطرفية
open-url = يفتح { $url } في المتصفح
version = الإصدار { $version }
store-hint = يثبّت Microsoft Store الإصدارات الجديدة من تلقاء نفسه.
flatpak-hint = يثبّت مركز البرامج الإصدارات الجديدة، أو شغّل: flatpak update
github-response = أرسل GitHub ردًا غير متوقع
github-empty = لا يوجد إصدار على GitHub بعد
website-response = أرسل الموقع ردًا غير متوقع
update-check-failed = تعذّر التحقق من التحديثات. تحقق من الاتصال وحاول مرة أخرى.
update-no-curl = تعذّر التحقق من التحديثات: curl غير متوفر
github-busy = GitHub مشغول وطلب من Plugged الانتظار. حاول بعد ساعة.
setup-hint = ينزّل الإصدار الجديد ويتحقق منه ويثبّته عند إنهاء Plugged. يطلب Windows حينها إذن المسؤول.
portable-hint = ينزّل الإصدار الجديد ويتحقق منه ويضعه في هذا المجلد عند إنهاء Plugged.
install-hint = ينزّل الإصدار الجديد ويتحقق منه ويثبّته عند إنهاء Plugged.
bad-version = رقم إصدار النسخة المنشورة يبدو خاطئًا
download-folder = تعذّر إنشاء مجلد للتنزيل
checksum-read = تعذّرت قراءة المجاميع الاختبارية للإصدار
checksum-failed = لم يطابق التنزيل مجموعه الاختباري، فلم يُثبَّت
download-no-curl = تعذّر التنزيل (curl غير متوفر)
download-failed = فشل التنزيل. تحقق من الاتصال وحاول مرة أخرى.
download-read = تعذّرت قراءة الملف المنزَّل
update-folder = تعذّر إنشاء مجلد للتحديث
update-no-tar = تعذّر فك ضغط التحديث (tar غير متوفر)
unpack-failed = تعذّر فك ضغط التحديث
make-runnable = تعذّر جعل التحديث قابلًا للتشغيل
dmg-open = تعذّر فتح صورة القرص
dmg-copy = تعذّر نسخ الإصدار الجديد من صورة القرص
checksum-missing = لا يتضمن الإصدار مجموعًا اختباريًا لـ { $name }

## Fleet

use-folder = استخدام هذا المجلد
unknown-time = الوقت غير معروف
just-now = الآن
fleet-title = كل أجهزتك في مكان واحد
fleet-help = اختر مجلدًا يصل إليه كل كمبيوتر: مشاركة شبكة، أو وصلة NFS، أو مجلد Syncthing. يضع كل كمبيوتر تقريره هناك، من هذا التبويب أو بالأمر plugged report --json --to <folder> ضمن مهمة مجدولة، ويعرضها هذا التبويب كلها، الأسوأ أولًا. لا خادم ولا حساب؛ ولا يغادر شيء أي كمبيوتر ما لم تشغّل ذلك فيه.
choose-folder = اختيار مجلد
reading = جارٍ القراءة…
refresh = تحديث
change-folder = تغيير المجلد
fleet-share = ضع تقرير هذا الكمبيوتر هنا (يُحدَّث عند توصيل أي جهاز أو فصله)
fleet-empty = لا تقارير في هذا المجلد بعد. فعّل المربع أعلاه هنا وعلى كل كمبيوتر، أو شغّل هناك plugged report --json --to <folder>.
ok = سليم
fleet-no-issues = لا مشكلات.
minutes-ago = قبل { $count } د
hours-ago = قبل { $count } س
days-ago =
    { $count ->
        [zero] قبل { $count } يوم
        [one] قبل يوم واحد
        [two] قبل يومين
        [few] قبل { $count } أيام
        [many] قبل { $count } يومًا
       *[other] قبل { $count } يوم
    }
count-problems =
    { $count ->
        [zero] لا مشكلات
        [one] مشكلة واحدة
        [two] مشكلتان
        [few] { $count } مشكلات
        [many] { $count } مشكلة
       *[other] { $count } مشكلة
    }
count-warnings =
    { $count ->
        [zero] لا تحذيرات
        [one] تحذير واحد
        [two] تحذيران
        [few] { $count } تحذيرات
        [many] { $count } تحذيرًا
       *[other] { $count } تحذير
    }
count-devices =
    { $count ->
        [zero] لا أجهزة
        [one] جهاز واحد
        [two] جهازان
        [few] { $count } أجهزة
        [many] { $count } جهازًا
       *[other] { $count } جهاز
    }
reported-by = أبلغ عنه Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = إعدادات Bluetooth
no-pairings = لا شيء. كل جهاز مقترن متصل، أو لا يوجد اقتران.
pairings-tip = يحتفظ Windows بالاقتران حتى تزيله. في الإعدادات › Bluetooth والأجهزة › الأجهزة، افتح قائمة ⋯ للجهاز › إزالة الجهاز. ولاستخدامه مجددًا، أعد إقرانه.
pairings-caution = لوحات المفاتيح والفأرات. قد يكون الجهاز النائم هو الذي تستخدمه، وإعادة إقرانه تتطلب وسيلة أخرى للكتابة أو النقر.
never-connected = لم يتصل قط
leftovers-help = ما يتذكره Windows ولا يستخدمه الآن. لا يزيل Plugged أي شيء أبدًا: انسخ أمرًا وشغّله في Terminal (المسؤول)، أو في «إدارة الأجهزة» اختر عرض › إظهار الأجهزة المخفية، ثم انقر بالزر الأيمن › إلغاء تثبيت الجهاز. تُزال اقترانات Bluetooth من الإعدادات.
device-manager = إدارة الأجهزة
reading-short = جارٍ القراءة
reading-busy = جارٍ القراءة…
ghosts-safe = ذاكرات USB والهواتف والفأرات وسماعات الرأس وما شابهها. إذا عاد أحدها، يعدّه Windows من جديد.
ghosts-careful = قد تؤدي إزالة هذه إلى فقدان إعداد: عنوان IP ثابت لمحوّل شبكة، أو حرف محرك أقراص، أو رقم منفذ COM، أو إعداد طابعة.
ghosts-leave = جزء من الكمبيوتر أو من Windows. اتركها كما هي.
copy-all-commands = نسخ أوامر كل هذه
copy-command = نسخ الأمر
packages-safe = لا يستخدمها أي جهاز. إذا وصلت لاحقًا جهازًا يحتاج إلى إحداها، يعيدها Windows Update أو مثبّت الشركة المصنّعة.
packages-careful = لا تستخدمها إلا أجهزة غير متصلة. أزل تلك الأجهزة أولًا، أو أبقِ الحزمة إن كانت ستعود.
packages-leave = قيد الاستخدام، أو مرتبطة بطرق لا يستطيع Plugged رؤيتها (ملحقات، تأثيرات صوتية، أجزاء من النظام). ويرفض pnputil حذف المستخدَمة منها على أي حال.
unknown-maker = شركة مصنّعة غير معروفة
offline-pairings = أجهزة Bluetooth المقترنة غير المتصلة ({ $count })
last-connected = آخر اتصال { $date }
offline-devices = الأجهزة غير المتصلة ({ $count })
last-seen = آخر ظهور { $date }
driver-packages = حزم برامج التشغيل ({ $count })
care-safe = آمنة للإزالة
care-caution = أزل بحذر
care-leave = اتركها
package-unused = لا يستخدمها أي جهاز
package-offline =
    { $count ->
        [zero] لا أجهزة غير متصلة تستخدمها
        [one] جهاز واحد غير متصل فقط
        [two] جهازان غير متصلين فقط
        [few] { $count } أجهزة غير متصلة فقط
        [many] { $count } جهازًا غير متصل فقط
       *[other] { $count } جهاز غير متصل فقط
    }
package-used =
    { $count ->
        [zero] لا يستخدمها أي جهاز متصل
        [one] يستخدمها جهاز متصل واحد
        [two] يستخدمها جهازان متصلان
        [few] يستخدمها { $count } أجهزة متصلة
        [many] يستخدمها { $count } جهازًا متصلًا
       *[other] يستخدمها { $count } جهاز متصل
    }

## Devices

running-at = يعمل بسرعة
capable-of = أقصى قدرة
status = الحالة
no-driver = بلا برنامج تشغيل
device = الجهاز
problem-code = الرمز { $code }

## Filters

display = الشاشات
memory = الذاكرة
problems = المشكلات
free-ports = المنافذ الفارغة
filter-usb = الأجهزة على USB
filter-usbc = الأجهزة الموصولة بمنفذ USB-C
filter-pcie = أجهزة PCIe وفتحاته: بطاقات الرسوميات ومحركات NVMe وبطاقات الشبكة
filter-nvme = محركات أقراص NVMe
filter-sata = محركات أقراص SATA
filter-bluetooth = أجهزة Bluetooth ووحدات الراديو
filter-display = الشاشات والرسوميات
filter-memory = وحدات RAM
filter-system = المعالج وBIOS أو البرنامج الثابت للنظام
filter-slow = الوصلات الأبطأ مما يستطيعه الجهاز فقط
filter-problems = الأجهزة التي ينقصها برنامج تشغيل أو لها رمز مشكلة أو انقطعت فقط
filter-free = منافذ USB وفتحات PCIe وM.2 ومنافذ SATA غير الموصول بها شيء
find-help = اكتب كلمات، أو حدّد بالحقول: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g. علامة - في البداية تستبعدها: -bus:bluetooth
find-placeholder = ابحث عن جهاز أو منفذ أو مشكلة
clear-esc = مسح  Esc
show-panel = إظهار لوحة التفاصيل  Ctrl+D
hide-panel = إخفاء لوحة التفاصيل  Ctrl+D
details = التفاصيل
back-to-devices = العودة إلى الأجهزة  Esc
more-views = طرق عرض أخرى
filter-tip = إظهار بعض الاتصالات أو الحالات فقط
filter = تصفية
connection-filter = الاتصال: إظهار أي من هذه
state-filter = الحالة: الأجهزة التي هي
instead-of-devices = بدلًا من الأجهزة
clear-filters = مسح عوامل التصفية
range-count = { $shown } من { $total }
show-view = إظهار { $view } هنا
remove-filter = إزالة عامل التصفية { $filter }

## Main window

disconnected-tip = غير متصل
click-details = انقر للتفاصيل
kpi-slow = أجهزة أبطأ مما تستطيع · انقر لرؤية أولها
kpi-dropout = محركات أقراص انفصلت من تلقاء نفسها اليوم · انقر لرؤية أحدها
kpi-driver = برامج تشغيل مفقودة وأجهزة يبلغ النظام عن مشكلة فيها · انقر لرؤية أولها
kpi-no-drivers = برامج تشغيل مفقودة وأجهزة يبلغ النظام عن مشكلة فيها · لا شيء
reading-devices = جارٍ قراءة الأجهزة…
nothing-here = لا شيء لعرضه على هذا النظام بعد
more = المزيد
more-connections = اتصالات أخرى
cards-tip = البطاقات  Ctrl+1
table-tip = الجدول  Ctrl+2
board-tip = اللوحة: المسارات والفتحات ومواضع التوصيل  Ctrl+3
tree-tip = الشجرة: المتحكم ثم المنفذ ثم الجهاز  Ctrl+4
scan-tip = البحث عن تغييرات في العتاد  F5
scanning = جارٍ الفحص
scan = فحص
restart-update = أعد التشغيل للتحديث
update = تحديث
settings-tip = الإعدادات  Ctrl+,
theme-system-tip = داكن أو فاتح (يتبع النظام حاليًا)  Ctrl+Shift+L
theme-tip = داكن أو فاتح  Ctrl+Shift+L
no-speeds = لا سرعات وصلات مُبلَّغ عنها
none = لا شيء
today-short = اليوم
all-fine = الكل سليم
nothing-connected = لا شيء موصول
nothing-matches = لا شيء يطابق عوامل التصفية هذه.
off-short = متوقف
bus = الناقل
port = المنفذ
off = متوقف
everything-ok = لا مشكلات. كل شيء يعمل بأقصى سرعة يستطيعها.
no-matching-issues = لا توجد مشكلات تطابق مربع البحث أو عوامل التصفية.
copy-message = نسخ الرسالة
copy-advice = نسخ الرسالة والنصيحة
new-issues = مشكلات جديدة: { $count }
safe-to-unplug = يمكن الآن فصل { $name }.
running-of = يعمل بسرعة { $running } من { $capable }
running = يعمل بسرعة { $speed }
reachable-ports = { $port } · منافذ فارغة يمكن الوصول إليها
click-issue = { $title } · انقر لعرضها
full-speed = بكامل السرعة
slow-links = وصلات بطيئة
dropouts = انقطاعات
drivers = برامج التشغيل
kpi-devices = الأجهزة المتصلة الآن والمنافذ الموصولة بها
kpi-full = وصلات تعمل بأفضل سرعة يستطيعها الجهاز
kpi-no-slow = أجهزة أبطأ مما تستطيع · لا شيء حاليًا
kpi-no-dropouts = محركات أقراص انفصلت من تلقاء نفسها اليوم · لا شيء
update-ready-tip = Plugged { $version } جاهز: أعد التشغيل الآن، أو يُثبَّت عند إنهاء Plugged
update-out-tip = صدر Plugged { $version }: اطّلع على الجديد
count-ports =
    { $count ->
        [zero] لا منافذ
        [one] منفذ واحد
        [two] منفذان
        [few] { $count } منافذ
        [many] { $count } منفذًا
       *[other] { $count } منفذ
    }
nothing-found = لا شيء يطابق «{ $query }».

## Device details

select-device = حدّد جهازًا لترى كيف هو متصل.
rename-help = Enter للحفظ وEsc للإلغاء. إذا تركته فارغًا يعود اسم الطراز.
rename-tip = إعادة التسمية (في Plugged فقط، على هذا الكمبيوتر)
paired-not-connected = مقترن، لكنه غير متصل الآن.
lanes-from = المسارات من
slot = الفتحة
health = الصحة
type = النوع
temperature = الحرارة
used-for = الاستخدام
link = الوصلة
interface = الواجهة
signal = الإشارة
errors = الأخطاء
standard = المعيار
polling = معدل الاستقصاء
removable = قابل للإزالة
yes = نعم
vendor = المورّد
maker = المصنّع
driver = برنامج التشغيل
version-label = الإصدار
date = التاريخ
provider = الموفّر
none-installed = غير مثبّت
battery = البطارية
last-known = آخر قراءة
search-online-tip = البحث على الإنترنت  Ctrl+Shift+G
choose-engine = اختر محرك بحث
eject-tip = يطلب من النظام إنهاء الكتابة وتحرير محرك الأقراص، كما تفعل «إزالة الأجهزة بأمان»
ejecting = جارٍ الإخراج…
safe-eject = إخراج آمن
copy-id = نسخ المعرّف
system-information = معلومات النظام
windows-system-tip = يفتح «معلومات النظام»، تقرير Windows نفسه عن اللوحة والمعالج وBIOS
properties = خصائص
device-properties-tip = يفتح خصائص هذا الجهاز من «إدارة الأجهزة»: برامج التشغيل والأحداث والإعدادات
mac-system-tip = يفتح «معلومات النظام»، تقرير العتاد الخاص بـ macOS
copy-all = نسخ الكل
wear = الاستهلاك
wear-percent = { $wear } % من العمر المقدَّر
link-errors = { $received } واردة، { $sent } صادرة
power = الطاقة
power-request = يطلب { $current } mA
kind = النوع
search-online = بحث على الإنترنت · { $engine }
searches-for = يبحث عن «{ $query }».
copy-version-tip = نسخ الإصدار  Ctrl+Shift+C
copy-name-tip = نسخ الاسم  Ctrl+Shift+C
copy-hardware-id-tip = نسخ معرّف العتاد  Ctrl+Shift+C
copy-part-tip = نسخ رقم القطعة  Ctrl+Shift+C
copy-device-id-tip = نسخ معرّف الجهاز  Ctrl+Shift+C
copy-id-tip = نسخ المعرّف  Ctrl+Shift+C
raw-properties = الخصائص الأولية ({ $count })

## Export and status bar

export-md-note = للقراءة أو اللصق
export-json-note = كل التفاصيل
export-csv-note = لجدول بيانات
export-tip = حفظ تقرير بكل الأجهزة والمشكلات
export-ids = تضمين الأرقام التسلسلية
export-ids-tip = JSON فقط: يضيف معرّفات الأجهزة في النظام وخصائصها الخام، وقد تحتوي على أرقام تسلسلية
export = تصدير
scanning-busy = جارٍ الفحص…
live-tip = مباشر: يُعلم النظام Plugged عند توصيل أي جهاز أو فصله
manual-tip = يدوي: لم يسمح هذا النظام لـ Plugged بمراقبة التغييرات، فاضغط «فحص» (F5) بعد توصيل أي جهاز
live = مباشر
manual = يدوي
saved = حُفظ في { $path }
save-error = تعذّر حفظ { $path }: { $error }
scanned = فُحص { $time } · { $count ->
        [zero] لا تغييرات
        [one] تغيير واحد
        [two] تغييران
        [few] { $count } تغييرات
        [many] { $count } تغييرًا
       *[other] { $count } تغيير
    }
last-scan = آخر فحص { $time }
not-reported-count =
    { $count ->
        [zero] لا شيء غير مُبلَّغ عنه
        [one] معلومة واحدة غير مُبلَّغ عنها
        [two] معلومتان غير مُبلَّغ عنهما
        [few] { $count } معلومات غير مُبلَّغ عنها
        [many] { $count } معلومة غير مُبلَّغ عنها
       *[other] { $count } معلومة غير مُبلَّغ عنها
    }
report-title = تقرير Plugged

## Connections

all = الكل
issues = المشكلات
log = السجل
leftovers = المخلّفات
not-connected = غير متصل
built-in-audio = صوت مدمج
built-in = { $bus } · مدمج
count-connected = المتصلة: { $count }
count-displays =
    { $count ->
        [zero] لا شاشات
        [one] شاشة واحدة
        [two] شاشتان
        [few] { $count } شاشات
        [many] { $count } شاشة
       *[other] { $count } شاشة
    }
free-usb =
    { $count ->
        [zero] لا منافذ { $port } فارغة
        [one] منفذ { $port } فارغ واحد
        [two] منفذا { $port } فارغان
        [few] { $count } منافذ { $port } فارغة
        [many] { $count } منفذ { $port } فارغًا
       *[other] { $count } منفذ { $port } فارغ
    }
free-slot = يدرج البرنامج الثابت { $slot } على أنه فارغ
free-slot-source = يدرج البرنامج الثابت { $slot } على أنه فارغ · { $source }
free-sata = عدد منافذ SATA في { $chip }: { $ports }، والمشغول منها بمحركات أقراص: { $used }. قد توصّل اللوحة منافذ أقل مما في الشريحة.

## Snapshot field names and device classes

storage = التخزين
audio = الصوت
network = الشبكة
other = أخرى
input = الإدخال
video-capture = التقاط الفيديو
unknown = غير معروف
hardware-id = معرّف العتاد
model = الطراز
part-number = رقم القطعة
size = الحجم
bank = المجموعة
socket = المقبس
cores = الأنوية
performance-cores = أنوية الأداء
efficiency-cores = أنوية الكفاءة
threads = خيوط المعالجة
base-clock = التردد الأساسي
max-clock = أقصى تردد
clock-speed = تردد الساعة
cache-l1 = ذاكرة L1 المخبئية
cache-l2 = ذاكرة L2 المخبئية
cache-l3 = ذاكرة L3 المخبئية
firmware = البرنامج الثابت
release-date = تاريخ الإصدار
revision = المراجعة
chipset = طقم الشرائح
chipset-link = وصلة طقم الشرائح
expansion-slots = فتحات التوسعة
mode = الوضع
modules = الوحدات
internal-link = وصلة داخلية
slot-link = الوصلة إلى الفتحة
slot-link-unknown = لا يبلغ Windows عنها لهذه البطاقة
built-in-label = مدمج
left-battery = البطارية اليسرى
right-battery = البطارية اليمنى
case-battery = بطارية العلبة
computer = كمبيوتر
phone = هاتف
access-point = نقطة وصول للشبكة
headset = سماعة رأس بميكروفون
speaker = مكبر صوت
headphones = سماعات رأس
car-audio = صوت السيارة
portable-audio = جهاز صوت محمول
video-device = جهاز فيديو
audio-device = جهاز صوت
keyboard = لوحة مفاتيح
mouse = فأرة
keyboard-mouse = لوحة مفاتيح وفأرة
game-controller = ذراع ألعاب
tablet = لوح رسم
remote-control = جهاز تحكم عن بُعد
input-device = جهاز إدخال
printer-camera = طابعة أو كاميرا
wearable = جهاز قابل للارتداء
toy = لعبة
health-device = جهاز صحي
instance-id = معرّف المثيل
class = الفئة
enumerator = المعدِّد
service = الخدمة
location = الموقع
pcie-link = وصلة PCIe
interfaces = الواجهات
bluetooth-classic = Bluetooth التقليدي

## Board

this-computer = هذا الكمبيوتر
lane-map = خريطة المسارات
lane-map-tip = الأجهزة التي تأخذ مساراتها من المعالج، والتي تتشارك وصلة طقم الشرائح
placement = المواضع
placement-tip = اللوحة الخلفية أو الأمامية أو على اللوحة الأم
drawing = الرسم
drawing-tip = رسم للوحة نموذجية بفتحاتك وأجهزتك
no-lane-info = لا يبلغ هذا النظام عن مصدر مسارات PCIe. عرض المواضع يعمل رغم ذلك.
cpu-lanes = مسارات المعالج
no-chipset-link = وصلة طقم الشرائح بالمعالج غير مُبلَّغ عنها في هذا النظام.
processor = المعالج
via-chipset = عبر طقم الشرائح
memory-direct = تتصل الذاكرة بالمعالج مباشرة، لا عبر مسارات PCIe
lanes = المسارات
back-empty = لا شيء على اللوحة الخلفية.
back-guess = تخمين من نوع الجهاز. حدّد جهازًا لتصحيحه.
front-empty = لم يُعلَّم شيء بأنه في الأمام بعد. حدّد جهازًا واختر «أمام».
placement-saved = حدّدته أنت. محفوظ على هذا الكمبيوتر.
placement-board = الفتحات وM.2 والذاكرة والموصلات الداخلية.
where-connected = أين هو موصول؟
placement-windows = تخمين: يبلغ Windows عن معظم المنافذ على أنها خلفية، حتى الداخلية.
placement-guess = تخمين مما يبلغ عنه النظام. اختر الموضع الصحيح إن كان خطأ.
no-board = لا يصف البرنامج الثابت هذه اللوحة، فلا يوجد ما يُرسم.
back-panel = اللوحة الخلفية
memory-unknown = الذاكرة: غير مُبلَّغ عنها
used-chipset = مستخدَم، على مسارات طقم الشرائح
in-use = مستخدَم
free = فارغ
no-sata-drives = SATA: لا محركات
unknown-link = الوصلة غير مُبلَّغ عنها
front-tip = الأجهزة التي علّمتها على اللوحة الأمامية. حدّد جهازًا واختر «أمام» لنقله إلى هنا.
lanes-cpu = مسارات من المعالج
lanes-chipset = مسارات من طقم الشرائح
below-best = يعمل دون أفضل سرعته
drawing-note = الفتحات والمنافذ والمسارات مأخوذة من البرنامج الثابت وشجرة PCI؛ أما المواضع فتتبع تخطيط ATX نموذجيًا، لا لوحتك بالضبط.
front-panel = اللوحة الأمامية
on-board = على اللوحة الأم
back = خلف
front = أمام
lanes-of = x{ $used } من { $total }
details-sentence = انقر للتفاصيل.
chipset-name = طقم الشرائح { $name }
chipset-lanes = x{ $width } إلى طقم الشرائح
lanes-used = المستخدَم: { $count }
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }و{ $other } على منافذ USB وSATA التابعة لطقم الشرائح
    } · وصلة { $link } واحدة إلى المعالج، بنحو { $speed } GB/s إجمالًا.
chipset-limit = يمكن للأجهزة خلف طقم الشرائح أن تستخدم معًا x{ $requested }، لكن وصلته بالمعالج x{ $width }. وعندما ينشغل عدة منها في آن واحد، يبطّئ بعضها بعضًا.
lane-demand = المطلوب x{ $requested } من وصلة x{ $width }
lane-capacity = x{ $requested } من x{ $width }
cpu-lanes-used =
    { $count ->
        [zero] لا مسارات مستخدَمة
        [one] مسار واحد مستخدَم
        [two] مساران مستخدَمان
        [few] { $count } مسارات مستخدَمة
        [many] { $count } مسارًا مستخدَمًا
       *[other] { $count } مسار مستخدَم
    }
cpu-link = وصلة x{ $width } إلى المعالج
usb-cpu = { count-devices } على متحكمات USB في المعالج
usb-chipset = { count-devices } على متحكمات USB في طقم الشرائح
count-drives =
    { $count ->
        [zero] لا محركات أقراص
        [one] محرك أقراص واحد
        [two] محركا أقراص
        [few] { $count } محركات أقراص
        [many] { $count } محرك أقراص
       *[other] { $count } محرك أقراص
    }
chipset-shared-lanes = x{ $width } إلى طقم الشرائح، يتشاركه: { count-devices }، والمطلوب x{ $requested }
chipset-overview = طقم الشرائح x{ $width }، يتشاركه { $count }
wireless-count =
    { $count ->
        [zero] لا أجهزة Bluetooth متصلة لاسلكيًا.
        [one] جهاز Bluetooth واحد متصل دون كابل.
        [two] جهازا Bluetooth متصلان دون كابل.
        [few] { $count } أجهزة Bluetooth متصلة دون كابل.
        [many] { $count } جهاز Bluetooth متصلًا دون كابل.
       *[other] { $count } جهاز Bluetooth متصل دون كابل.
    }
plugged-back = موصول باللوحة الخلفية
plugged-front = موصول باللوحة الأمامية
plugged-board = موصول باللوحة الأم
more-devices = +{ $count } أخرى
count-free-ports =
    { $count ->
        [zero] لا منافذ فارغة
        [one] منفذ واحد فارغ
        [two] منفذان فارغان
        [few] { $count } منافذ فارغة
        [many] { $count } منفذًا فارغًا
       *[other] { $count } منفذ فارغ
    }
cpu-targets = { $cpu } · مسارات إلى: { count-devices }، وإلى طقم الشرائح
memory-usage = فتحات الذاكرة المستخدَمة: { $used } من { $total }: { $modules }
slot-tip = { $name } · فتحة { $kind } x{ $width } · { $description }
chipset-devices = طقم الشرائح { $name } · { $link } إلى المعالج · { $count ->
        [zero] لا أجهزة PCIe خلفه
        [one] جهاز PCIe واحد خلفه
        [two] جهازا PCIe خلفه
        [few] { $count } أجهزة PCIe خلفه
        [many] { $count } جهاز PCIe خلفه
       *[other] { $count } جهاز PCIe خلفه
    }
front-count = اللوحة الأمامية: { $count }

## Issues

dropout = انقطاع
speed = السرعة
missing-driver-help = لا يوجد برنامج تشغيل مثبّت. ابحث بمعرّف العتاد للعثور عليه.
slow-memory-help = تعمل الذاكرة دون سرعتها المقدَّرة. تخفضها بعض اللوحات عند تركيب وحدات أكثر؛ وإلا فتحقق من إعدادات الذاكرة في BIOS (XMP أو EXPO).
slow-chipset-help = تمنحه الفتحة مسارات أقل مما يستطيع استخدامه، وهي تقع خلف طقم الشرائح، فيتشارك أيضًا وصلة طقم الشرائح الوحيدة بالمعالج مع كل جهاز آخر هناك. الفتحة الموصولة بالمعالج تمنحه كل مساراته: راجع دليل اللوحة الأم لمعرفة هذه الفتحات.
slow-pcie-help = تمنحه الفتحة مسارات أقل مما يستطيع استخدامه. كثير من اللوحات توصّل بعض فتحات M.2 وPCIe بـ x1 أو x2، أو تقسّم المسارات بين الفتحات: راجع دليل اللوحة الأم لمعرفة فتحة كاملة السرعة.
slow-generation-help = لديه كل مساراته، لكن بجيل PCIe أقدم ({ $running } بدلًا من { $capable }). إما أن الفتحة من نوع أقدم، وهذا شائع في الفتحات خلف طقم الشرائح، أو أن الوصلة قامت أبطأ مما ينبغي. راجع دليل اللوحة الأم لمعرفة فتحة أسرع؛ وإن كان يُفترض أن تكون هذه أسرع، فأعد تركيب الجهاز وتحقق من سرعة PCIe للفتحة في BIOS.
slow-port-help = المنفذ أو الفتحة هو ما يحدّ السرعة. جرّب واحدًا أسرع.
slow-hub-help = يوجد موزّع أبطأ بين المنفذ والجهاز. صِل الجهاز بالكمبيوتر مباشرة.
slow-cable-help = المنفذ يدعم أكثر، لذا فالمحدِّد على الأرجح هو الكابل أو محوّل.
slow-other-help = شيء ما بين الكمبيوتر والجهاز يُبقي الوصلة أبطأ مما يستطيعه الجهاز.
issue-hardware-id = معرّف العتاد: { $id }
issue-device = الجهاز: { $model }
ratio-gbps = { $running } من { $capable } Gbps
ratio-pcie = { $running } بدلًا من { $capable }
ratio = { $running } من { $capable }
dropout-times =
    { $count ->
        [zero] { $count } مرة
        [one] مرة واحدة
        [two] مرتين
        [few] { $count } مرات
        [many] { $count } مرة
       *[other] { $count } مرة
    }
issue-dropout = { $device }: انقطع { dropout-times } اليوم
dropout-help = انقطع { dropout-times } اليوم، وعاد آخر مرة بعد { $gap } ث. السبب غالبًا كابل مرتخٍ، أو منفذ متآكل، أو منفذ لا يوفر طاقة كافية.
issue-driver = { $device }: بلا برنامج تشغيل
issue-problem = { $device }: يبلغ عن مشكلة (الرمز { $code })
problem-part-help = يبلغ Windows عن رمز المشكلة { $code } في { $part }، وهو أحد أجزاء هذا الجهاز؛ وقد تعمل البقية بشكل طبيعي. افتح «إدارة الأجهزة» للتفاصيل.
problem-help = يبلغ Windows عن رمز المشكلة { $code }. افتح «إدارة الأجهزة» للتفاصيل.
issue-speed = { $device }: يعمل بسرعة { $ratio }
slow-refresh-help = تستطيع الشاشة التحديث { $maximum } مرة في الثانية بهذه الدقة، لكنها مضبوطة على { $running }. اختر { $capable } في إعدادات العرض (Windows: الإعدادات › النظام › العرض › العرض المتقدم؛ macOS: إعدادات النظام › شاشات العرض). قد تخفضه أجهزة الكمبيوتر المحمولة عند العمل على البطارية لتوفير الطاقة. وإذا لم يظهر المعدل الأعلى، فالكابل أو المنفذ هو المحدِّد.

## Drive health

healthy = سليم
warning = تحذير
failing = يتعطل
not-reported = غير مُبلَّغ عنها
failing-help = محرك الأقراص نفسه يقول إنه يتعطل. انسخ منه الآن كل ما تحتاج إليه، ثم استبدله.
health-help = يبلغ محرك الأقراص عن مشكلة في نفسه (استهلاك أو كتل احتياطية أو أخطاء). تأكد من وجود نسخة احتياطية وخطّط لاستبداله.
worn-help = تُصنَّف أقراص SSD لقدر محدد من الكتابة. يستمر كثير منها في العمل بعد 100 %، لكن تأكد من وجود نسخة احتياطية.
hot-help = محركات الأقراص الساخنة تبطئ نفسها. يفيد تركيب مشتت حراري على قرص M.2 أو زيادة تدفق الهواء فوقه.
issue-failing = { $device }: يبلغ بأنه يتعطل
issue-health = { $device }: يبلغ عن تحذير صحي
issue-wear = { $device }: استهلك { $percent } % من عمره المقدَّر
issue-hot = { $device }: حرارته مرتفعة ({ $temperature } °C)

## Network links

no-link = لا كابل أو لا وصلة
full-duplex = ازدواج كامل
half-duplex = نصف مزدوج
ethernet-min = المحوّلات السلكية تبلغ 1 Gbps على الأقل
gigabit-help = إذا كان الموجّه أو المبدّل لديك لا يتجاوز 1 Gbps، فهذا متوقع: تعمل الوصلة بسرعة الطرف الأبطأ. وإذا كان الطرف الآخر أسرع أيضًا، فتحقق من الكابل (Cat 5e أو أفضل لـ 2.5 Gbps، وCat 6 لـ 5 و10 Gbps) ومن إعداد سرعة المنفذ.
network-speed-help = قامت الوصلة أبطأ مما يستطيعه المحوّل. الأسباب المعتادة: كابل أو قابس تالف، أو كابل قديم موصول فيه زوجان فقط من أزواجه الأربعة (Cat 5 أو كابل مسطح)، أو منفذ في المبدّل أو الموجّه أبطأ أو مضبوط على سرعة ثابتة، أو تمديد طويل فيه وصلة رديئة. جرّب كابلًا آخر ومنفذًا آخر؛ فإن تغيرت السرعة، فهذا هو السبب.
half-duplex-help = نصف المزدوج يعني أن الوصلة لا تستطيع الإرسال والاستقبال في الوقت نفسه، والتصادمات تبطئها. يحدث ذلك حين يُضبط طرف على سرعة ثابتة ويتفاوض الآخر. اضبط المحوّل ومنفذ المبدّل كليهما على الوضع التلقائي، أو استبدل الكابل.
wifi-errors-help = إطارات Wi-Fi تفشل: تداخل أو مسافة أو قناة مزدحمة. يفيد عادةً الاقتراب من نقطة الوصول، أو نقلها إلى قناة أقل ازدحامًا.
wired-errors-help = تصل الحزم تالفة (مجاميع اختبارية خاطئة، إطارات قصيرة). في الوصلة السلكية يكون السبب دائمًا تقريبًا الكابل أو القابس أو المنفذ في الطرف الآخر: جرّب كابلًا آخر أولًا، ثم منفذًا آخر في المبدّل.
weak-wifi-help = ضعف الإشارة يعني سرعات أقل وانقطاعات. اقترب من نقطة الوصول أو من إحدى عقد الشبكة المتداخلة، أو ابتعد عن المعادن والجدران السميكة؛ والاتصال السلكي أثبت لكمبيوتر لا يتحرك من مكانه.
channel = القناة { $channel }
adapter-capable = يستطيع { $speed }
issue-network = { $device }: سرعة الوصلة { $speed } ({ $capability })
issue-half-duplex = { $device }: يعمل بنمط نصف مزدوج
issue-link-errors = { $device }: أخطاء في وصلته: { $errors }
issue-weak-wifi = { $device }: إشارة Wi-Fi ضعيفة

## Speed notes

integrated-graphics = مدمجة في المعالج. وصلة PCIe الخاصة بها هي اتصال داخلي في المعالج نفسه: لا تشغل أي فتحة ولا أيًّا من المسارات التي تستخدمها بطاقة الرسوميات ومحركات الأقراص.
graphics-cards = بطاقات الرسوميات
network-adapters = محوّلات Wi-Fi والشبكة
some-devices = بعض الأجهزة
wifi-lanes-note = يعمل على { $running } من مسارات PCIe البالغة { $capable } التي يدعمها. مقابس M.2 لـ Wi-Fi فيها عادةً مسار واحد، وبـ PCIe 3.0 أو أحدث يحمل المسار الواحد نحو 7.9 Gbps، وهو أكثر مما يقدمه Wi-Fi فعليًا. لا شيء يحتاج إلى إصلاح.
network-lanes-note = يعمل بـ { $running }، دون { $capable } التي يدعمها. يظل ذلك يحمل نحو { $carries } Gbps، وهو كافٍ لمنفذ شبكة بسرعة { $needs }. لا شيء يحتاج إلى إصلاح، إلا إذا كان في البطاقة عدة منافذ مشغولة معًا.
laptop-link-note = يعمل بـ { $running }؛ والجهاز نفسه يدعم حتى { $capable }. في الكمبيوتر المحمول تحدد الشركة المصنّعة طريقة توصيل هذه الوصلة، فلا توجد فتحة أخرى لنقله إليها. لا شيء يحتاج إلى إصلاح.
older-slot-note = يعمل بـ { $running }؛ ويدعم حتى { $capable }. هذا طبيعي حين تكون الفتحة PCIe { $slot }.0. وإن كانت في اللوحة الأم أيضًا فتحة PCIe { $best }.0، فدليلها يبيّن أيها.
idle-note = يعمل الآن بـ PCIe { $running }.0 ويمكنه بلوغ { $capable }.0. { $devices } تخفض سرعة وصلتها عند قلة العمل لتوفير الطاقة، وترفعها مجددًا تحت الحمل. لا شيء يحتاج إلى إصلاح.
idle-lanes-note = يعمل الآن بـ { $running } ويمكنه بلوغ { $capable }. قد تخفض بطاقات الرسوميات سرعة وصلتها وتستخدم مسارات أقل عند قلة العمل، ثم ترفعها مجددًا تحت الحمل. للتحقق، اضغط F5 أثناء تشغيل لعبة أو تطبيق ثلاثي الأبعاد: إذا بقيت x{ $lanes } فالفتحة تمنحها مسارات أقل مما تستطيع استخدامه.
memory-rated-note = تعمل بـ { $running } MT/s، وهي السرعة الأساسية لـ { $generation }، لكن رقم القطعة ({ $part }) يفيد بأنها مقدَّرة لـ { $rated } MT/s. فعّل ملف تعريف الذاكرة في BIOS (XMP، أو EXPO في لوحات AMD) لتشغيلها بسرعتها المقدَّرة.
memory-base-note = تعمل بـ { $running } MT/s، وهي السرعة الأساسية لـ { $generation }. كثير من الأطقم مقدَّرة لسرعة أعلى: يذكرها الملصق، كما في { $generation }-{ $example }. إن كان طقمك كذلك، ففعّل ملف تعريف الذاكرة في BIOS (XMP، أو EXPO في لوحات AMD). أجهزة الكمبيوتر المحمولة وبعض اللوحات لا توفره.
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s لكل مسار
memory-clock = تردد الذاكرة { $clock } MHz
refresh-rate =
    { $count ->
        [zero] { $count } تحديث في الثانية
        [one] تحديث واحد في الثانية
        [two] تحديثان في الثانية
        [few] { $count } تحديثات في الثانية
        [many] { $count } تحديثًا في الثانية
       *[other] { $count } تحديث في الثانية
    }

## System

motherboard = اللوحة الأم
count-cores =
    { $count ->
        [zero] لا أنوية
        [one] نواة واحدة
        [two] نواتان
        [few] { $count } أنوية
        [many] { $count } نواة
       *[other] { $count } نواة
    }
count-threads =
    { $count ->
        [zero] لا خيوط
        [one] خيط واحد
        [two] خيطان
        [few] { $count } خيوط
        [many] { $count } خيطًا
       *[other] { $count } خيط
    }
cpu-socket = مقبس المعالج · { $socket }
cpu-processor = المعالج · { $socket }
count-slots =
    { $count ->
        [zero] لا فتحات
        [one] فتحة واحدة
        [two] فتحتان
        [few] { $count } فتحات
        [many] { $count } فتحة
       *[other] { $count } فتحة
    }
memory-unreported = وحدات الذاكرة: لا يبلغ عنها البرنامج الثابت.
unnamed-slot = فتحة
onboard-audio = صوت اللوحة · USB
onboard-audio-tip = شريحة الصوت في اللوحة الأم، موصولة بمنفذ USB داخلي
built-in-cpu = مدمج في المعالج
internal-no-lanes = وصلة داخلية · لا تشغل مسارات الفتحات
memory-spec = { $kind } · الفتحات { $used } من { $total } · { $size } GB
memory-channels = { $count ->
        [zero] لا قنوات
        [one] قناة واحدة
        [two] قناتان
        [few] { $count } قنوات
        [many] { $count } قناة
       *[other] { $count } قناة
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = موزّع USB
internal-usb = USB داخلي
usb2-hub = موزّع USB 2.0
serial-part = منفذه التسلسلي
hid-part = واجهة HID فيه
audio-part = جزء الصوت فيه
usb-part = واجهة USB فيه
sata-controller = متحكم SATA
display-outputs = مخارج العرض
controller-number = المتحكم { $number }
port-name = { $bus } · المنفذ { $number }
radio-on = راديو Bluetooth · على { $transport }
device-part = جزء { $class } فيه
via = { $speed } · عبر { $receiver }
gpu-outputs = مخارج { $gpu }
hub = موزّع
internal-display = الشاشة المدمجة
internal = مدمج
radio = راديو Bluetooth
bus-number = الناقل { $number }
unnamed-usb = جهاز USB { $id }
unnamed-pci = جهاز PCI { $id }
memory-gb = ذاكرة { $size } GB
graphics = الرسوميات
network-adapter = محوّل شبكة
internal-drive = محرك أقراص مدمج
drive = محرك أقراص
internal-ssd = قرص SSD مدمج
external-display = شاشة خارجية
system-firmware = البرنامج الثابت للنظام
unified-memory = ذاكرة موحدة
usb-bus-number = ناقل USB { $number }
drive-on = محرك { $bus }
usb-storage = { $speed } · تخزين USB
radio-chip = راديو Bluetooth · { $chip }

## Safe eject and probe errors

eject-disconnected = لم يعد الجهاز متصلًا
eject-in-use = تعذّر على Windows إخراجه: ما زال شيء يستخدمه. أغلق أي ملفات أو نوافذ عليه وحاول مرة أخرى.
eject-in-use-by = تعذّر على Windows إخراجه: إنه قيد الاستخدام ({ $app }). أغلق أي ملفات أو نوافذ عليه وحاول مرة أخرى.
eject-windows = تعذّر على Windows إخراجه (الخطأ { $code })
eject-mac = تعذّر على macOS إخراجه: { $error }
eject-linux = تعذّر إخراجه: { $error }
health-admin = الحرارة والاستهلاك وساعات الاستخدام: لا يعرضها Windows إلا للمسؤولين
packages-read = تعذّرت قراءة قائمة الحزم في مخزن برامج التشغيل
unsupported-system = يقرأ Plugged الأجهزة على Windows وmacOS وLinux؛ هذا النظام غير مدعوم.
not-ejectable-disk = ليس قرصًا يستطيع Plugged إخراجه
diskutil-missing = diskutil غير متوفر
eject-unsupported = الإخراج الآمن غير متوفر على هذا النظام
not-ejectable-drive = ليس محركًا يستطيع Plugged إخراجه
udisks-missing = يتطلب الإخراج الآمن udisks (udisksctl)، وهو غير مثبّت
bluez-note = أجهزة Bluetooth المقترنة غير معروضة: خدمة Bluetooth (BlueZ) لا تستجيب.
memory-root = تتطلب قراءتها صلاحيات root (sudo plugged list)
usb-root = السرعات القصوى لأجهزة USB مقدَّرة من إصدار USB فيها: قراءتها بدقة تتطلب root (sudo plugged).
health-root = يتطلب تقرير صحة محرك الأقراص صلاحيات root: sudo smartctl -a
mac-no-bluetooth = أجهزة Bluetooth: لم تقدّم «معلومات النظام» أي تقرير Bluetooth.
mac-unreported = لا يبلغ عنها macOS

faster-port-help = { $here } يشغّله بسرعة { $running }. { $free } متاح ويدعم { $speed }: انقله إليه. إذا كان وحدة تخزين فأخرجها بأمان أولاً.
issue-hub-power = { $device }: قد تطلب أجهزته { $asks } mA، لكنه يحصل على { $gets } mA
hub-power-help = لا يملك هذا الموزّع مصدر طاقة خاصاً، لذا يتقاسم كل ما يتصل به طاقة منفذ واحد. قد تنقطع الأجهزة عندما تسحب الطاقة معاً. استخدم موزّعاً بمصدر طاقة خاص، أو صِل وحدة تخزين أو شاحناً بالكمبيوتر مباشرة.
rear-usb = USB الخلفي
front-usb = USB الأمامي
port-name-c = { $bus } · منفذ USB-C { $number }
port-short = المنفذ { $number }
port-short-c = منفذ USB-C { $number }
startup = بدء التشغيل
settings-startup = الإعدادات: بدء التشغيل
start-at-login = التشغيل عند تسجيل الدخول
start-at-login-help = يفتح في شريط النظام دون نافذة: انقر على أيقونته لرؤية النافذة. إغلاق النافذة ينهي Plugged.
start-at-login-error = تعذّر التغيير: { $error }
startup-store = لا يمكن لهذه النسخة إضافة نفسها إلى تطبيقات تسجيل الدخول. فعّلها من إعدادات بدء التشغيل في نظامك.
live-stats = قراءات مباشرة
settings-live-stats = الإعدادات: قراءات مباشرة
stats-show = عرض القراءات المباشرة في شريط المهام
stats-help = تختفي خلف تطبيقات ملء الشاشة وتتوقف عن القراءة أثناء ذلك. ما دامت مفعّلة، يبقى Plugged في شريط النظام عند إغلاق النافذة.
stats-items-help = انقر على قيمة لتغييرها، واسحبها لنقلها. قيم الرسومات تحتاج إلى بطاقة NVIDIA.
stats-upload = الرفع
stats-download = التنزيل
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = حرارة GPU
stats-layout = التخطيط
stats-two-rows = صفّان
stats-one-row = صف واحد
stats-colours = الألوان
stats-plain = بسيطة
stats-text = حجم النص
stats-small = صغير
stats-medium = متوسط
stats-large = كبير
stats-every = التحديث كل
stats-task-manager = النقر المزدوج يفتح مدير المهام
sensor-update = تحديث المستشعر…
sensor-silent = مستشعر Plugged موجود لكنه لا يعطي حرارة. أعد تشغيل Windows وتحقق مما إذا كان نظام مكافحة غش يحظر برنامج تشغيله PawnIO.
sensor-store = لا توجد حرارة للمعالج بعد: قراءتها في Windows تحتاج إلى برنامج تشغيل لا تضيفه نسخة Microsoft Store. تظهر الحرارة عند تشغيل Argus أو HWiNFO أو Core Temp.
sensor-add = إضافة مستشعر Plugged…
sensor-remove = إزالة المستشعر
sensor-confirm = يضيف هذا خدمة Windows صغيرة تقرأ حرارة المعالج فقط، وبرنامج التشغيل PawnIO الموقّع من Microsoft والمنزّل من مطوّره إن لم يكن موجودًا. يطلب Windows صلاحيات المسؤول مرة واحدة. قد تحظره بعض أنظمة مكافحة الغش مثل FACEIT.
sensor-yes = إضافة
sensor-no = ليس الآن
sensor-working = جارٍ العمل… قد يطلب Windows الإذن.
sensor-unsupported = لا يستطيع المستشعر قراءة هذا المعالج، لذلك لم يُضف شيء.
sensor-download = تعذّر تنزيل برنامج التشغيل. تحقق من اتصالك وحاول مجددًا.
sensor-restart = تم تثبيت برنامج التشغيل. أعد تشغيل Windows ثم أضف المستشعر مجددًا.
sensor-failed = لم ينجح ذلك. حاول مجددًا أو أعد تشغيل Windows أولًا.
stats-network = سرعة الشبكة
stats-cpu-temp = حرارة المعالج
stats-vram = ذاكرة الرسومات
stats-disk = نشاط القرص
stats-bluetooth = أجهزة Bluetooth
stats-drive-temp = حرارة القرص
stats-free = المساحة الحرة
stats-arrived = تم توصيله للتو
stats-ping = زمن الاستجابة
preset-classic = كلاسيكي
preset-quiet = هادئ
preset-meters = مؤشرات
preset-network = الشبكة
preset-classic-plus = كلاسيكي بلس
preset-classic-mono = كلاسيكي بلون واحد
preset-colour-values = قيم ملونة
preset-classic-mini = كلاسيكي مصغر
preset-columns = أعمدة
preset-colour-columns = أعمدة ملونة
preset-just-bars = أشرطة فقط
preset-history-bars = أشرطة السجل
preset-cpu-gpu = CPU + GPU
preset-up-down = رفع + تنزيل
preset-two-columns = عمودان
preset-gpu-care = عناية بالرسومات
preset-temperatures = درجات الحرارة
preset-bluetooth = Bluetooth
preset-classic-bluetooth = كلاسيكي + Bluetooth
preset-batteries = البطاريات
stats-all-presets = عرض كل الإعدادات الجاهزة
stats-customise = تخصيص…
stats-running = التشغيل
stats-only = الإحصاءات المباشرة فقط
stats-only-help = عند تسجيل الدخول أو إغلاق النافذة يبقى جزء شريط المهام فقط: لا أيقونة في علبة النظام ولا تنبيهات أجهزة ولا سجل حتى تفتح Plugged. يستهلك ذاكرة أقل.
stats-remove = إزالة
stats-sooner = نقل إلى الأمام
stats-later = نقل إلى الخلف
stats-order = الترتيب
stats-label = التسمية
stats-colour = اللون
stats-own-colour = اللون الافتراضي
stats-show-as = العرض كـ
show-text = نص
show-meter = مؤشر
show-column = عمود
show-bar = شريط
show-line = رسم بياني
show-history = السجل
stats-look = المظهر
stats-values = القيم
stats-tint-labels = التسميات
stats-tint-values = القيم
stats-font = الخط
stats-font-fixed = عرض ثابت
stats-spacing = التباعد
stats-tight = ضيق
stats-normal = عادي
stats-wide = واسع
stats-align = محاذاة القيم
stats-left = يسار
stats-right = يمين
stats-units = إظهار الوحدات وعلامة %
stats-names = إظهار أسماء أجهزة Bluetooth
stats-place = المكان والنقرات
stats-side = جانب شريط المهام
stats-side-help = الجانب الأيسر يتطلب Windows 11 مع الأيقونات في الوسط. أوقف الأدوات المصغرة هناك لإفساح المجال.
stats-hover = إظهار التفاصيل عند الإشارة إليها
stats-hide = إخفاء الإحصاءات المباشرة
stats-preset = إعداد جاهز
stats-settings = إعدادات الإحصاءات المباشرة
stats-task-manager-name = إدارة المهام
stats-source = درجات الحرارة من { $app }.
stats-no-source = لا توجد حرارة للمعالج بعد: قراءتها في Windows تحتاج إلى برنامج تشغيل. أضف مستشعر Plugged، أو شغّل Argus أو HWiNFO أو Core Temp.
ping-router = الموجّه
ping-lost = مفقود
ping-server = الخادم
ping-every = كل
ping-help = يرسل طلبًا صغيرًا واحدًا في كل مرة، فقط أثناء ظهور الإحصاءات. يرى الخادم عنوان IP الخاص بك، كأي موقع.
ping-internet = الإنترنت
ping-games = الألعاب
ping-cloud = مناطق السحابة
ping-own = خاص بك
ping-custom = عنواني الخاص
ping-valorant-region = Valorant حسب المنطقة (تقدير)
ping-valorant-entry = Valorant، أقرب نقطة دخول
ping-valorant-region-help = الوقت إلى مركز بيانات Amazon في تلك المدينة، وليس إلى خادم مباراة. قد يختلف زمن الاستجابة داخل المباراة.
ping-valorant-entry-help = الوقت إلى نقطة دخول بيانات Valorant إلى شبكة Amazon بالقرب منك: أقل من زمن الاستجابة في المباراة.
ping-cloud-help = الوقت إلى مركز بيانات Amazon في تلك المدينة: دليل تقريبي للألعاب والتطبيقات المستضافة هناك.
ping-valve-help = مُرحِّل Valve الخاص بهذه اللعبة. يأتي عنوانه من قائمة Valve العامة التي يقرأها Plugged عند بدء القياس كل مرة.
ping-loading = جارٍ قياس الأقرب…
ping-no-list = تعذّر الحصول على قائمة Valve
ping-address = العنوان
ping-address-help = اسم مثل play.example.com أو عنوان IP. بدون روابط أو أرقام منافذ. اضغط Enter عند الانتهاء.
ping-confirm = هل تريد قياس { $host }؟ سيرى عنوان IP الخاص بك. استخدم فقط خادمًا تملكه أو تثق به.
ping-confirm-yes = استخدام هذا الخادم
ping-confirm-no = عدم الاستخدام
ping-refused-name = هذا ليس اسم خادم كاملًا أو عنوان IP.
ping-refused-plain = الاسم أو الرقم فقط: بدون رابط أو منفذ أو مسار أو مسافات.
ping-refused-reserved = لا يمكن قياس هذا العنوان: إنه لهذا الكمبيوتر أو محجوز.
startup-blocked = متوقف في Windows. فعّله من الإعدادات › التطبيقات › بدء التشغيل.
on = مفعّل
density = الكثافة
density-dense = كثيف
density-compact = مضغوط
density-standard = قياسي
density-help = ارتفاع الصفوف والبطاقات.
group-ports = تجميع المنافذ حسب المكان
group-ports-help = تظهر بطاقات منافذ USB تحت عناوين مثل «USB الخلفي». أوقفه لعرض قائمة واحدة بالأسماء الكاملة، كما كان قبل 1.0.
group-ports-tip = تجميع المنافذ حسب المكان
ungroup-ports-tip = عرض المنافذ في قائمة واحدة
animations = الحركات
animations-help = يتبع خيار النظام إعداد تقليل الحركة في الكمبيوتر.
quiet-hours = ساعات الهدوء
quiet-times = من وإلى
quiet-help = لا إشعارات خلال هذه الساعات، حسب ساعة هذا الكمبيوتر. تبقى المشكلات ظاهرة في Plugged.
keep-history = الاحتفاظ بسجل للأجهزة
menu-show = إظهار التفاصيل
menu-board = إظهار على اللوحة
menu-search = بحث على الإنترنت
copy-details = نسخ التفاصيل
copy-details-tip = نسخ كل ما يظهر هنا، دون الأرقام التسلسلية  Ctrl+C
copy-selected-details = نسخ تفاصيل الجهاز المحدد
unplug-title = يمكنك فصله بأمان
done = تم
ejected-event = أُخرج بأمان
history-title = السجل، آخر 30 يوماً
history-note = يُحفظ على هذا الكمبيوتر فقط. أوقفه أو امسحه من الإعدادات.
other-ports = اتصالات أخرى
sort-tip = الترتيب حسب هذا العمود. انقر مرة أخرى للعكس، ومرة ثالثة للترتيب المعتاد.
find-or-run = البحث عن أمر أو تشغيله
shortcuts = اختصارات لوحة المفاتيح
shortcuts-short = الاختصارات
shortcuts-tip = اختصارات لوحة المفاتيح  ?
sc-palette = الأوامر والأجهزة
sc-find = بحث
sc-scan = الفحص مجدداً
sc-views = البطاقات والجدول واللوحة والشجرة
sc-step = الجهاز السابق أو التالي
sc-controls = التنقل بين عناصر التحكم
sc-panel = لوحة التفاصيل
sc-copy-details = نسخ التفاصيل
sc-copy-id = نسخ المعرّف
sc-search = بحث على الإنترنت
sc-settings = الإعدادات
sc-close = إغلاق قائمة أو نافذة
sc-list = إظهار هذه القائمة
