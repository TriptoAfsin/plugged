# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Plugged সম্পর্কে
menu-settings = সেটিংস...
quit = Plugged বন্ধ করুন
menu-view = দেখুন
cards = কার্ড
table = টেবিল
board = বোর্ড
tree = ট্রি
command-palette = কমান্ড প্যালেট
menu-scan = হার্ডওয়্যার পরিবর্তন স্ক্যান করুন
find = খুঁজুন
menu-details = ডিটেইলস প্যানেল
menu-theme = ডার্ক বা লাইট
no-vulkan = Plugged তার উইন্ডো খুলতে পারেনি: এই সিস্টেমে কোনো সচল Vulkan গ্রাফিক্স ড্রাইভার নেই। আপনার ডিস্ট্রিবিউশনের Vulkan ড্রাইভার ইনস্টল করুন (Debian ও Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel বা nvidia-utils)। ড্রাইভার ছাড়াও কমান্ড কাজ করে: plugged summary, plugged list, plugged report --json।
update-start-error = Plugged: আপডেট ইনস্টল শুরু করা যায়নি: { $error }

## Settings

appearance = চেহারা
devices = ডিভাইস
notifications = নোটিফিকেশন
log-and-data = লগ ও ডেটা
fleet = ফ্লিট
agents = AI এজেন্ট
updates = আপডেট
no-home = কোনো হোম ফোল্ডার নেই
settings = সেটিংস
close-esc = বন্ধ করুন  Esc
settings-apply = পরিবর্তন সাথে সাথে কার্যকর হয়। Esc চাপলে বন্ধ হবে।
system = সিস্টেম
dark = ডার্ক
light = লাইট
theme = থিম
theme-system-help = সিস্টেম বেছে নিলে আপনার কম্পিউটারের লাইট বা ডার্ক সেটিং অনুসরণ করে।
accent = অ্যাকসেন্ট রং
accent-help = সিলেকশন, লিংক ও চালু থাকা বোতামে এই রং ব্যবহার হয়। স্ট্যাটাসের রঙের অর্থ বদলায় না।
scale = UI স্কেল
scale-help = লেখা, সারি ও আইকন একসাথে বড় বা ছোট হয়।
settings-panel = ডিটেইল প্যানেল দেখান (Ctrl+D)
settings-show-hidden = ভার্চুয়াল ও সফটওয়্যার ডিভাইস দেখান
show-hidden-help = সফটওয়্যার ডিভাইস, ভার্চুয়াল অ্যাডাপ্টার ও সিস্টেমের ভেতরের অংশ। এগুলো কিছুতে প্লাগ করা থাকে না বলে ডিফল্টভাবে লুকানো থাকে।
update-check-help = সর্বশেষ ভার্সন জানতে plugged.t21.dev ও GitHub-এ খোঁজ নেয়। আপনার বা আপনার ডিভাইস সম্পর্কে কিছুই পাঠায় না।
notify-problems = ড্রপআউট ও নতুন সমস্যা হলে আমাকে জানান
notify-help = শুধু যখন Plugged-এর উইন্ডো সামনে থাকে না: কোনো ড্রাইভ হঠাৎ বিচ্ছিন্ন হলে, লিংক ধীর হলে বা তাতে এরর এলে, ড্রাইভের হেলথ নিয়ে সতর্কতা থাকলে, বা ড্রাইভার না থাকলে।
settings-data-help = 30 দিনের ইভেন্ট লগ ও ড্রপআউট events.json-এ, আর সেটিংস, নাম ও প্লেসমেন্ট settings.json-এ রাখা হয়। কিছুই এই কম্পিউটারের বাইরে যায় না।
clear-history = হিস্ট্রি মুছুন
open-folder = ফোল্ডার খুলুন
settings-fleet-help = এক জায়গায় অনেক কম্পিউটার: প্রতিটি কম্পিউটার তার রিপোর্ট এমন একটি ফোল্ডারে রাখে যেখানে সবগুলোই পৌঁছাতে পারে। ফ্লিট ট্যাবে সেগুলোর তালিকা থাকে।
no-folder = কোনো ফোল্ডার বাছা হয়নি
open-fleet = ফ্লিট ট্যাব খুলুন
copied = কপি হয়েছে
copy = কপি
mcp-off = MCP সার্ভার বন্ধ
mcp-waiting = MCP সার্ভার চালু, AI অ্যাপের অপেক্ষায়
mcp-switch-off = MCP সার্ভার বন্ধ করুন
mcp-switch-on = MCP সার্ভার চালু করুন
mcp-restart = MCP সার্ভার রিস্টার্ট করুন
mcp-help = AI অ্যাপগুলো (Claude Desktop, Claude Code, Cursor, VS Code…) Plugged-কে জিজ্ঞেস করতে পারে কী কী কানেক্টেড, কোনটা ধীর আর কেন। শুধু পড়া যায়: তারা কিছু বদলাতে পারে না, আর Plugged নেটওয়ার্কে কিছু পাঠায় না। ডিভাইস ID-তে সিরিয়াল নম্বর থাকতে পারে, তাই অ্যাপ না চাইলে সেগুলো দেওয়া হয় না। বন্ধ করলে চলমান সব সেশন সাথে সাথে শেষ হয়।
mcp-connect = AI অ্যাপ যুক্ত করুন
mcp-connect-help = সার্ভার চালু করুন, তারপর অ্যাপে একবার যোগ করুন।
mcp-claude-terminal = Claude Code, টার্মিনালে:
mcp-other-apps = অন্য অ্যাপে, তাদের MCP সেটিংসে:
skill-command = অথবা কমান্ড ব্যবহার করুন (এজেন্ট স্কিল)
skill-help = যেসব এজেন্ট টার্মিনাল কমান্ড চালাতে পারে, তারা এর বদলে plugged কমান্ড ব্যবহার করতে পারে, সার্ভার চালু বা বন্ধ যা-ই থাকুক। কীভাবে, তা এর স্কিল ফাইলে লেখা আছে: Claude Code এটি পড়ে ~/.claude/skills/plugged/SKILL.md থেকে; অন্য এজেন্টরা তাদের স্কিল বা নির্দেশনা রাখার জায়গা থেকে।
skill-copy = SKILL.md কপি করুন
skill-added = Claude Code-এ যোগ হয়েছে
skill-add = Claude Code-এ যোগ করুন
skill-save = স্কিলটি ~/.claude/skills/plugged/SKILL.md হিসেবে সেভ করে
mcp-running = MCP সার্ভার চলছে, ব্যবহার করছে { $apps }
blue = নীল
violet = বেগুনি
emerald = পান্না
orange = কমলা
pink = গোলাপি
graphite = গ্রাফাইট
language-name = বাংলা
language = ভাষা
language-help = সিস্টেম বেছে নিলে, সম্ভব হলে আপনার কম্পিউটারের ডিসপ্লে ভাষা ব্যবহার করে।

## Command palette

problem = সমস্যা
slow = ধীর
actions = অ্যাকশন
scan-hardware = হার্ডওয়্যার পরিবর্তন স্ক্যান করুন
show-cards = কার্ড দেখান
show-table = টেবিল দেখান
show-board = বোর্ড দেখান
show-tree = ট্রি দেখান
go-issues = সমস্যা-তে যান
go-log = লগ-এ যান
go-fleet = ফ্লিট-এ যান
dark-or-light = ডার্ক বা লাইট
show-details = ডিটেইল প্যানেল দেখান বা লুকান
search-selected = বাছাই করা ডিভাইসটি অনলাইনে খুঁজুন
copy-selected-id = বাছাই করা ডিভাইসের ID কপি করুন
export-markdown = Markdown রিপোর্ট এক্সপোর্ট করুন
export-json = JSON রিপোর্ট এক্সপোর্ট করুন
export-csv = CSV রিপোর্ট এক্সপোর্ট করুন
check-updates = আপডেট আছে কি না দেখুন
go-leftovers = অবশিষ্ট-তে যান
settings-appearance = সেটিংস: চেহারা (থিম)
settings-devices = সেটিংস: ডিভাইস (ভার্চুয়াল ডিভাইস)
settings-updates = সেটিংস: আপডেট
settings-notifications = সেটিংস: নোটিফিকেশন
settings-data = সেটিংস: লগ ও ডেটা
settings-fleet = সেটিংস: ফ্লিট
settings-agents = সেটিংস: AI এজেন্ট (MCP)
palette-find = ডিভাইস, অ্যাকশন বা সেটিং খুঁজুন
no-match = কিছু মেলেনি।
palette-choose = বাছতে Up ও Down চাপুন
palette-run = চালাতে Enter চাপুন
eject-device = সেফ ইজেক্ট: { $name }

## Event log

today = আজ
yesterday = গতকাল
log-help = কানেক্ট, ডিসকানেক্ট, ড্রপআউট, স্পিড পরিবর্তন ও স্ক্যান। এই কম্পিউটারে 30 দিন রাখা হয়।
forget-events = সব ইভেন্ট ও ড্রপআউট মুছে ফেলে
log-empty = এখনো কিছু নেই। কিছু প্লাগ করা বা খোলা, ড্রপআউট, স্পিড পরিবর্তন বা স্ক্যান হলে এখানে দেখাবে।
log-no-match = খোঁজার বাক্সের লেখার সাথে কোনো ইভেন্ট মেলেনি।
log-date = { $day } { $month ->
        [1] জানু
        [2] ফেব
        [3] মার্চ
        [4] এপ্রিল
        [5] মে
        [6] জুন
        [7] জুলাই
        [8] আগস্ট
        [9] সেপ্টে
        [10] অক্টো
        [11] নভে
       *[12] ডিসে
    } { $year }
connected = কানেক্টেড
disconnected = ডিসকানেক্টেড
speed-changed = স্পিড বদলেছে
scan-event = স্ক্যান
scan-event-name = হার্ডওয়্যার পরিবর্তনের স্ক্যান
dropout-event = { $seconds } সেকেন্ড বিচ্ছিন্ন ছিল, তারপর নিজে থেকেই ফিরেছে

## Tray menu

no-issues = কোনো সমস্যা নেই
recently-connected = সম্প্রতি কানেক্ট হয়েছে
tray-mcp-running = MCP সার্ভার · চলছে
tray-mcp-waiting = MCP সার্ভার · চালু, কোনো AI অ্যাপ যুক্ত নেই
tray-mcp-off = MCP সার্ভার বন্ধ করুন
tray-mcp-on = MCP সার্ভার চালু করুন
open-plugged = Plugged খুলুন
tray-settings = সেটিংস…
an-ai-app = একটি AI অ্যাপ
tray-devices = Plugged · { $count ->
        [one] { $count }টি ডিভাইস
       *[other] { $count }টি ডিভাইস
    }
tray-issues = সমস্যা · { $count }
tray-all-issues = সব { $count }টি সমস্যা…
tray-used-by = ব্যবহার করছে { $app }
tray-has-issues = Plugged: সমস্যা আছে

## About and updates

open-store = Microsoft Store খুলুন
open-store-tip = Store-এর Downloads পেজ খোলে, যেখানে এর আপডেট থাকে
update-daily = দিনে একবার নতুন ভার্সন আছে কি না দেখে।
update-off = অটোমেটিক চেক বন্ধ।
checking-busy = চেক করা হচ্ছে…
latest-version = এটিই সর্বশেষ ভার্সন।
checking = চেক হচ্ছে
check-now = এখনই দেখুন
check-daily = দিনে একবার আপডেট আছে কি না দেখুন
restart-now = এখনই রিস্টার্ট
restart-tip = Plugged বন্ধ করে আপডেট ইনস্টল করে, তারপর আবার খোলে
downloading = ডাউনলোড হচ্ছে
downloading-tip = আপডেট ডাউনলোড করে যাচাই করা হচ্ছে
install = ইনস্টল
install-tip = আপডেট ডাউনলোড করে যাচাই করে; Plugged বন্ধ হলে ইনস্টল হয়
update-copied = কপি হয়েছে। Plugged বন্ধ করে এটি চালান
download = ডাউনলোড
release-page-tip = ব্রাউজারে রিলিজ পেজ খোলে
whats-new = নতুন কী
changelog-tip = GitHub-এ চেঞ্জলগ খোলে
skip = বাদ দিন
skip-tip = এই ভার্সন বাদ দিন: এর চেয়ে নতুন ভার্সন না আসা পর্যন্ত টাইটেল বারের আপডেট বোতাম লুকানো থাকবে
auto-install = আপডেট অটোমেটিক ইনস্টল করুন
about-summary = দেখুন কী কী প্লাগ করা আছে, কীভাবে কানেক্টেড, আর যতটা দ্রুত চলা সম্ভব ততটা চলছে কি না।
source = সোর্স
licence = লাইসেন্স
licence-name = AGPL-3.0-or-later, ফ্রি ও ওপেন সোর্স
privacy = গোপনীয়তা
privacy-summary = কোনো টেলিমেট্রি নেই, অ্যাকাউন্টও নেই
safety = নিরাপত্তা
safety-summary = শুধু পড়ে: ড্রাইভার বা হার্ডওয়্যার কখনো বদলায় না
report-issue = সমস্যা জানান
releases = রিলিজ
privacy-policy = প্রাইভেসি পলিসি
terms = ব্যবহারের শর্ত
update-available = ভার্সন { $version } বের হয়েছে।
update-downloading = ভার্সন { $version } ডাউনলোড হচ্ছে…
update-ready = ভার্সন { $version } রেডি। Plugged বন্ধ হলে ইনস্টল হবে।
copy-cmd = { $command } কপি করুন
copy-cmd-tip = টার্মিনালে চালানোর জন্য { $command } কপি করে
open-url = ব্রাউজারে { $url } খোলে
version = ভার্সন { $version }
store-hint = Microsoft Store নিজে থেকেই নতুন ভার্সন ইনস্টল করে।
flatpak-hint = আপনার সফটওয়্যার সেন্টার নতুন ভার্সন ইনস্টল করে, অথবা চালান: flatpak update
github-response = GitHub অপ্রত্যাশিত কিছু পাঠিয়েছে
github-empty = GitHub-এ এখনো কোনো রিলিজ নেই
website-response = ওয়েবসাইট অপ্রত্যাশিত কিছু পাঠিয়েছে
update-check-failed = আপডেট চেক করা যায়নি। কানেকশন দেখে আবার চেষ্টা করুন।
update-no-curl = আপডেট চেক করা যায়নি: curl নেই
github-busy = GitHub ব্যস্ত, তাই Plugged-কে অপেক্ষা করতে বলেছে। এক ঘণ্টা পরে আবার চেষ্টা করুন।
setup-hint = নতুন ভার্সন ডাউনলোড করে যাচাই করে, Plugged বন্ধ হলে ইনস্টল করে। তখন Windows অ্যাডমিনিস্ট্রেটর অনুমতি চায়।
portable-hint = নতুন ভার্সন ডাউনলোড করে যাচাই করে, Plugged বন্ধ হলে এই ফোল্ডারে রাখে।
install-hint = নতুন ভার্সন ডাউনলোড করে যাচাই করে, Plugged বন্ধ হলে ইনস্টল করে।
bad-version = রিলিজের ভার্সন নম্বর ঠিক মনে হচ্ছে না
download-folder = ডাউনলোডের জন্য ফোল্ডার তৈরি করা যায়নি
checksum-read = রিলিজের চেকসাম পড়া যায়নি
checksum-failed = ডাউনলোডটি চেকসামের সাথে মেলেনি, তাই ইনস্টল করা হয়নি
download-no-curl = ডাউনলোড করা যায়নি (curl নেই)
download-failed = ডাউনলোড ব্যর্থ হয়েছে। কানেকশন দেখে আবার চেষ্টা করুন।
download-read = ডাউনলোড করা ফাইল পড়া যায়নি
update-folder = আপডেটের জন্য ফোল্ডার তৈরি করা যায়নি
update-no-tar = আপডেট আনপ্যাক করা যায়নি (tar নেই)
unpack-failed = আপডেট আনপ্যাক করা যায়নি
make-runnable = আপডেটটিকে চালানোর উপযোগী করা যায়নি
dmg-open = ডিস্ক ইমেজ খোলা যায়নি
dmg-copy = ডিস্ক ইমেজ থেকে নতুন ভার্সন কপি করা যায়নি
checksum-missing = রিলিজে { $name }-এর কোনো চেকসাম নেই

## Fleet

use-folder = এই ফোল্ডার ব্যবহার করুন
unknown-time = সময় অজানা
just-now = এইমাত্র
fleet-title = আপনার সব কম্পিউটার এক জায়গায়
fleet-help = এমন একটি ফোল্ডার বাছুন যেখানে সব কম্পিউটার পৌঁছাতে পারে: নেটওয়ার্ক শেয়ার, NFS মাউন্ট বা Syncthing ফোল্ডার। প্রতিটি কম্পিউটার সেখানে তার রিপোর্ট রাখে, এই ট্যাব থেকে অথবা শিডিউল করা টাস্কে plugged report --json --to <folder> দিয়ে, আর এই ট্যাব সবচেয়ে খারাপ অবস্থারটি আগে রেখে সবগুলো দেখায়। কোনো সার্ভার বা অ্যাকাউন্ট লাগে না; আপনি চালু না করলে কোনো কম্পিউটার থেকে কিছু বাইরে যায় না।
choose-folder = ফোল্ডার বাছুন
reading = পড়া হচ্ছে...
refresh = রিফ্রেশ
change-folder = ফোল্ডার বদলান
fleet-share = এই কম্পিউটারের রিপোর্ট এখানে রাখুন (কিছু প্লাগ করা বা খোলা হলেই আপডেট হয়)
fleet-empty = এই ফোল্ডারে এখনো কোনো রিপোর্ট নেই। এখানে ও প্রতিটি কম্পিউটারে ওপরের বাক্সটি চালু করুন, অথবা সেখানে plugged report --json --to <folder> চালান।
ok = ঠিক আছে
fleet-no-issues = কোনো সমস্যা নেই।
minutes-ago = { $count } মিনিট আগে
hours-ago = { $count } ঘণ্টা আগে
days-ago =
    { $count ->
        [one] { $count } দিন আগে
       *[other] { $count } দিন আগে
    }
count-problems =
    { $count ->
        [one] { $count }টি সমস্যা
       *[other] { $count }টি সমস্যা
    }
count-warnings =
    { $count ->
        [one] { $count }টি সতর্কতা
       *[other] { $count }টি সতর্কতা
    }
count-devices =
    { $count ->
        [one] { $count }টি ডিভাইস
       *[other] { $count }টি ডিভাইস
    }
reported-by = রিপোর্ট করেছে Plugged { $version }

## Leftovers (Windows)

bluetooth-settings = Bluetooth সেটিংস
no-pairings = কিছু নেই। পেয়ার করা সব ডিভাইস কানেক্টেড আছে, অথবা কিছুই পেয়ার করা নেই।
pairings-tip = আপনি না সরানো পর্যন্ত Windows পেয়ারিং রেখে দেয়। সেটিংস › Bluetooth ও ডিভাইস › ডিভাইস-এ গিয়ে ডিভাইসের ⋯ মেনু খুলুন › ডিভাইস সরান। আবার ব্যবহার করতে নতুন করে পেয়ার করুন।
pairings-caution = কিবোর্ড ও মাউস। যেটি শুধু স্লিপে আছে সেটিই হয়তো আপনি ব্যবহার করেন, আর আবার পেয়ার করতে টাইপ বা ক্লিক করার অন্য উপায় লাগবে।
never-connected = কখনো কানেক্ট হয়নি
leftovers-help = যেসব জিনিস Windows মনে রেখেছে কিন্তু এখন ব্যবহার করছে না। Plugged কখনো কিছু সরায় না: কমান্ড কপি করে টার্মিনাল (অ্যাডমিন)-এ চালান, অথবা ডিভাইস ম্যানেজারে ভিউ › লুকানো ডিভাইস দেখান বেছে নিয়ে রাইট-ক্লিক › ডিভাইস আনইনস্টল করুন। Bluetooth পেয়ারিং সেটিংস থেকে সরাতে হয়।
device-manager = ডিভাইস ম্যানেজার
reading-short = পড়ছে
reading-busy = পড়া হচ্ছে…
ghosts-safe = USB স্টিক, ফোন, মাউস, হেডসেট ও এ ধরনের জিনিস। কোনোটি ফিরে এলে Windows আবার সেটআপ করে নেয়।
ghosts-careful = এগুলো সরালে কোনো সেটিং হারাতে পারে: নেটওয়ার্ক অ্যাডাপ্টারের ফিক্সড IP, ড্রাইভ লেটার, COM পোর্ট নম্বর, প্রিন্টারের সেটআপ।
ghosts-leave = কম্পিউটার বা Windows-এর অংশ। এগুলোতে হাত দেবেন না।
copy-all-commands = সবগুলোর কমান্ড কপি করুন
copy-command = কমান্ড কপি করুন
packages-safe = কোনো ডিভাইস এগুলো ব্যবহার করে না। পরে দরকার হয় এমন কোনো ডিভাইস লাগালে Windows Update বা নির্মাতার ইনস্টলার এটি আবার এনে দেবে।
packages-careful = শুধু কানেক্টেড নেই এমন ডিভাইস এগুলো ব্যবহার করে। আগে সেই ডিভাইসগুলো সরান, আর সেগুলো আবার লাগাবেন হলে প্যাকেজ রেখে দিন।
packages-leave = ব্যবহার হচ্ছে, অথবা এমনভাবে যুক্ত যা Plugged দেখতে পায় না (এক্সটেনশন, অডিও ইফেক্ট, সিস্টেমের অংশ)। ব্যবহার হচ্ছে এমনগুলো pnputil এমনিতেও সরাতে দেয় না।
unknown-maker = অজানা নির্মাতা
offline-pairings = কানেক্টেড নেই এমন পেয়ার করা Bluetooth ডিভাইস ({ $count })
last-connected = শেষ কানেক্ট হয়েছিল { $date }
offline-devices = কানেক্টেড নেই এমন ডিভাইস ({ $count })
last-seen = শেষ দেখা গেছে { $date }
driver-packages = ড্রাইভার প্যাকেজ ({ $count })
care-safe = সরানো নিরাপদ
care-caution = সাবধানে সরান
care-leave = হাত দেবেন না
package-unused = কোনো ডিভাইস ব্যবহার করে না
package-offline =
    { $count ->
        [one] শুধু { $count }টি ডিভাইস, যা কানেক্টেড নেই
       *[other] শুধু { $count }টি ডিভাইস, যেগুলো কানেক্টেড নেই
    }
package-used =
    { $count ->
        [one] { $count }টি কানেক্টেড ডিভাইস ব্যবহার করছে
       *[other] { $count }টি কানেক্টেড ডিভাইস ব্যবহার করছে
    }

## Devices

running-at = চলছে
capable-of = সর্বোচ্চ
status = স্ট্যাটাস
no-driver = ড্রাইভার নেই
device = ডিভাইস
problem-code = কোড { $code }

## Filters

display = ডিসপ্লে
memory = মেমরি
problems = সমস্যা
free-ports = খালি পোর্ট
filter-usb = USB-তে থাকা ডিভাইস
filter-usbc = USB-C পোর্টে লাগানো ডিভাইস
filter-pcie = PCIe ডিভাইস ও স্লট: গ্রাফিক্স কার্ড, NVMe ড্রাইভ, নেটওয়ার্ক কার্ড
filter-nvme = NVMe ড্রাইভ
filter-sata = SATA ড্রাইভ
filter-bluetooth = Bluetooth ডিভাইস ও রেডিও
filter-display = মনিটর ও গ্রাফিক্স
filter-memory = RAM মডিউল
filter-system = CPU এবং BIOS বা সিস্টেম ফার্মওয়্যার
filter-slow = শুধু সেসব লিংক, যেগুলো ডিভাইসের সক্ষমতার চেয়ে ধীরে চলছে
filter-problems = শুধু ড্রাইভার নেই, প্রবলেম কোড আছে বা ড্রপআউট হয়েছে এমন ডিভাইস
filter-free = যেসব USB পোর্ট, PCIe ও M.2 স্লট আর SATA পোর্টে কিছু লাগানো নেই
find-help = শব্দ লিখুন, অথবা ফিল্ড দিয়ে ছেঁকে নিন: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g। সামনে - দিলে সেগুলো বাদ যায়: -bus:bluetooth
find-placeholder = ডিভাইস, পোর্ট বা সমস্যা খুঁজুন
clear-esc = মুছুন  Esc
show-panel = ডিটেইলস প্যানেল দেখান  Ctrl+D
hide-panel = ডিটেইলস প্যানেল লুকান  Ctrl+D
details = ডিটেইলস
back-to-devices = ডিভাইসে ফিরে যান  Esc
more-views = আরও ভিউ
filter-tip = শুধু কিছু কানেকশন বা অবস্থা দেখান
filter = ফিল্টার
connection-filter = কানেকশন: এর যেকোনোটি দেখান
state-filter = অবস্থা: শুধু এই অবস্থার ডিভাইস
instead-of-devices = ডিভাইসের বদলে
clear-filters = ফিল্টার মুছুন
range-count = { $total }টির মধ্যে { $shown }টি
show-view = { $view } এখানে দেখান
remove-filter = { $filter } ফিল্টার সরান

## Main window

disconnected-tip = কানেক্টেড নেই
click-details = বিস্তারিত দেখতে ক্লিক করুন
kpi-slow = যেসব ডিভাইস সক্ষমতার চেয়ে ধীরে চলছে · প্রথমটি দেখতে ক্লিক করুন
kpi-dropout = আজ যেসব ড্রাইভ নিজে থেকে ডিসকানেক্ট হয়েছে · দেখতে ক্লিক করুন
kpi-driver = ড্রাইভার নেই বা সিস্টেম সমস্যা জানাচ্ছে এমন ডিভাইস · প্রথমটি দেখতে ক্লিক করুন
kpi-no-drivers = ড্রাইভার নেই বা সিস্টেম সমস্যা জানাচ্ছে এমন ডিভাইস · একটিও নেই
reading-devices = ডিভাইস পড়া হচ্ছে…
nothing-here = এই সিস্টেমে এখনো দেখানোর মতো কিছু নেই
more = আরও
more-connections = আরও কানেকশন
cards-tip = কার্ড  Ctrl+1
table-tip = টেবিল  Ctrl+2
board-tip = বোর্ড: লেন, স্লট আর কোথায় কী লাগানো  Ctrl+3
tree-tip = ট্রি: কন্ট্রোলার, পোর্ট, ডিভাইস  Ctrl+4
scan-tip = হার্ডওয়্যার পরিবর্তন স্ক্যান করুন  F5
scanning = স্ক্যান হচ্ছে
scan = স্ক্যান
restart-update = আপডেট করতে রিস্টার্ট
update = আপডেট
settings-tip = সেটিংস  Ctrl+,
theme-system-tip = ডার্ক বা লাইট (এখন সিস্টেম অনুসরণ করছে)  Ctrl+Shift+L
theme-tip = ডার্ক বা লাইট  Ctrl+Shift+L
no-speeds = কোনো লিংক স্পিড জানানো হয়নি
none = নেই
today-short = আজ
all-fine = সব ঠিক
nothing-connected = কিছু লাগানো নেই
nothing-matches = এই ফিল্টারগুলোর সাথে কিছু মেলেনি।
off-short = বন্ধ
bus = বাস
port = পোর্ট
off = বন্ধ
everything-ok = কোনো সমস্যা নেই। সবকিছু পূর্ণ সক্ষমতার স্পিডে চলছে।
no-matching-issues = খোঁজার বাক্স বা ফিল্টারের সাথে কোনো সমস্যা মেলেনি।
copy-message = মেসেজ কপি করুন
copy-advice = পরামর্শসহ মেসেজ কপি করুন
new-issues = { $count }টি নতুন সমস্যা
safe-to-unplug = { $name } এখন খুলে ফেলা যাবে।
running-of = { $capable }-এর মধ্যে { $running } স্পিডে চলছে
running = { $speed } স্পিডে চলছে
reachable-ports = { $port } · হাতের নাগালে থাকা খালি পোর্ট
click-issue = { $title } · দেখতে ক্লিক করুন
full-speed = ফুল স্পিড
slow-links = ধীর লিংক
dropouts = ড্রপআউট
drivers = ড্রাইভার
kpi-devices = এখন কানেক্টেড ডিভাইস ও সেগুলো যেসব পোর্টে আছে
kpi-full = ডিভাইসের সর্বোচ্চ সক্ষমতার স্পিডে চলা লিংক
kpi-no-slow = সক্ষমতার চেয়ে ধীরে চলা ডিভাইস · এখন একটিও নেই
kpi-no-dropouts = আজ নিজে থেকে ডিসকানেক্ট হওয়া ড্রাইভ · একটিও নেই
update-ready-tip = Plugged { $version } রেডি: এখনই রিস্টার্ট করুন, নাহলে Plugged বন্ধ হলে ইনস্টল হবে
update-out-tip = Plugged { $version } বের হয়েছে: নতুন কী আছে দেখুন
count-ports =
    { $count ->
        [one] { $count }টি পোর্ট
       *[other] { $count }টি পোর্ট
    }
nothing-found = “{ $query }”-এর সাথে কিছু মেলেনি।

## Device details

select-device = কীভাবে কানেক্টেড তা দেখতে একটি ডিভাইস বাছুন।
rename-help = Enter চাপলে সেভ, Esc চাপলে বাতিল। খালি রাখলে মডেলের নাম ফিরে আসে।
rename-tip = নাম বদলান (শুধু Plugged-এ, এই কম্পিউটারে)
paired-not-connected = পেয়ার করা আছে, কিন্তু এখন কানেক্টেড নেই।
lanes-from = লেন আসে
slot = স্লট
health = হেলথ
type = ধরন
temperature = তাপমাত্রা
used-for = ব্যবহার
link = লিংক
interface = ইন্টারফেস
signal = সিগন্যাল
errors = এরর
standard = স্ট্যান্ডার্ড
polling = পোলিং
removable = রিমুভেবল
yes = হ্যাঁ
vendor = ভেন্ডর
maker = নির্মাতা
driver = ড্রাইভার
version-label = ভার্সন
date = তারিখ
provider = প্রোভাইডার
none-installed = ইনস্টল করা নেই
battery = ব্যাটারি
last-known = সর্বশেষ জানা
search-online-tip = অনলাইনে খুঁজুন  Ctrl+Shift+G
choose-engine = সার্চ ইঞ্জিন বাছুন
eject-tip = “নিরাপদে হার্ডওয়্যার সরান”-এর মতোই সিস্টেমকে লেখা শেষ করে ড্রাইভ ছেড়ে দিতে বলে
ejecting = ইজেক্ট হচ্ছে…
safe-eject = সেফ ইজেক্ট
copy-id = ID কপি করুন
system-information = সিস্টেম তথ্য
windows-system-tip = সিস্টেম তথ্য খোলে, যা বোর্ড, প্রসেসর ও BIOS নিয়ে Windows-এর নিজস্ব রিপোর্ট
properties = প্রোপার্টিজ
device-properties-tip = ডিভাইস ম্যানেজার থেকে এই ডিভাইসের প্রোপার্টিজ খোলে: ড্রাইভার, ইভেন্ট ও সেটিংস
mac-system-tip = সিস্টেম তথ্য খোলে, যা macOS-এর নিজস্ব হার্ডওয়্যার রিপোর্ট
copy-all = সব কপি করুন
wear = ক্ষয়
wear-percent = নির্ধারিত আয়ুর { $wear } %
link-errors = { $received }টি ইনকামিং, { $sent }টি আউটগোয়িং
power = পাওয়ার
power-request = { $current } mA চায়
kind = ধরন
search-online = অনলাইনে খুঁজুন · { $engine }
searches-for = “{ $query }” লিখে সার্চ করে।
copy-version-tip = ভার্সন কপি করুন  Ctrl+Shift+C
copy-name-tip = নাম কপি করুন  Ctrl+Shift+C
copy-hardware-id-tip = হার্ডওয়্যার ID কপি করুন  Ctrl+Shift+C
copy-part-tip = পার্ট নম্বর কপি করুন  Ctrl+Shift+C
copy-device-id-tip = ডিভাইস ID কপি করুন  Ctrl+Shift+C
copy-id-tip = ID কপি করুন  Ctrl+Shift+C
raw-properties = Raw প্রোপার্টি ({ $count })

## Export and status bar

export-md-note = পড়া বা পেস্ট করার জন্য
export-json-note = সব খুঁটিনাটি
export-csv-note = স্প্রেডশিটের জন্য
export-tip = সব ডিভাইস ও সমস্যার রিপোর্ট সেভ করুন
export-ids = সিরিয়াল নম্বর যোগ করুন
export-ids-tip = শুধু JSON: সিস্টেমের ডিভাইস আইডি ও মূল প্রপার্টি যোগ করে, যাতে সিরিয়াল নম্বর থাকতে পারে
export = এক্সপোর্ট
scanning-busy = স্ক্যান হচ্ছে…
live-tip = লাইভ: কিছু প্লাগ করা বা খোলা হলে সিস্টেম Plugged-কে জানায়
manual-tip = ম্যানুয়াল: এই সিস্টেম Plugged-কে পরিবর্তন নজরে রাখতে দেয়নি, তাই কিছু লাগানোর পর স্ক্যান (F5) চাপুন
live = লাইভ
manual = ম্যানুয়াল
saved = সেভ হয়েছে { $path }
save-error = { $path } সেভ করা যায়নি: { $error }
scanned = স্ক্যান { $time } · { $count ->
        [one] { $count }টি পরিবর্তন
       *[other] { $count }টি পরিবর্তন
    }
last-scan = শেষ স্ক্যান { $time }
not-reported-count =
    { $count ->
        [one] { $count }টি তথ্য পাওয়া যায়নি
       *[other] { $count }টি তথ্য পাওয়া যায়নি
    }
report-title = Plugged রিপোর্ট

## Connections

all = সব
issues = সমস্যা
log = লগ
leftovers = অবশিষ্ট
not-connected = কানেক্টেড নেই
built-in-audio = বিল্ট-ইন অডিও
built-in = { $bus } · বিল্ট ইন
count-connected = { $count }টি কানেক্টেড
count-displays =
    { $count ->
        [one] { $count }টি ডিসপ্লে
       *[other] { $count }টি ডিসপ্লে
    }
free-usb =
    { $count ->
        [one] { $count }টি খালি { $port } পোর্ট
       *[other] { $count }টি খালি { $port } পোর্ট
    }
free-slot = ফার্মওয়্যার অনুযায়ী { $slot } খালি
free-slot-source = ফার্মওয়্যার অনুযায়ী { $slot } খালি · { $source }
free-sata = { $chip }-এ { $ports }টি SATA পোর্ট আছে এবং { $used ->
        [one] { $used }টি ড্রাইভ
       *[other] { $used }টি ড্রাইভ
    } সেগুলো ব্যবহার করছে। চিপে যত পোর্ট থাকে, বোর্ডে তার চেয়ে কম দেওয়া থাকতে পারে।

## Snapshot field names and device classes

storage = স্টোরেজ
audio = অডিও
network = নেটওয়ার্ক
other = অন্যান্য
input = ইনপুট
video-capture = ভিডিও ক্যাপচার
unknown = অজানা
hardware-id = হার্ডওয়্যার ID
model = মডেল
part-number = পার্ট নম্বর
size = সাইজ
bank = ব্যাংক
socket = সকেট
cores = কোর
performance-cores = পারফরম্যান্স কোর
efficiency-cores = এফিশিয়েন্সি কোর
threads = থ্রেড
base-clock = বেস ক্লক
max-clock = ম্যাক্স ক্লক
clock-speed = ক্লক স্পিড
cache-l1 = L1 ক্যাশ
cache-l2 = L2 ক্যাশ
cache-l3 = L3 ক্যাশ
firmware = ফার্মওয়্যার
release-date = রিলিজের তারিখ
revision = রিভিশন
chipset = চিপসেট
chipset-link = চিপসেট লিংক
expansion-slots = এক্সপ্যানশন স্লট
mode = মোড
modules = মডিউল
internal-link = ইন্টারনাল লিংক
slot-link = স্লটের সাথে লিংক
slot-link-unknown = এই কার্ডের জন্য Windows জানায়নি
built-in-label = বিল্ট ইন
left-battery = বাঁ ব্যাটারি
right-battery = ডান ব্যাটারি
case-battery = কেস ব্যাটারি
computer = কম্পিউটার
phone = ফোন
access-point = নেটওয়ার্ক অ্যাক্সেস পয়েন্ট
headset = হেডসেট
speaker = স্পিকার
headphones = হেডফোন
car-audio = গাড়ির অডিও
portable-audio = পোর্টেবল অডিও
video-device = ভিডিও ডিভাইস
audio-device = অডিও ডিভাইস
keyboard = কিবোর্ড
mouse = মাউস
keyboard-mouse = কিবোর্ড ও মাউস
game-controller = গেম কন্ট্রোলার
tablet = ড্রয়িং ট্যাবলেট
remote-control = রিমোট কন্ট্রোল
input-device = ইনপুট ডিভাইস
printer-camera = প্রিন্টার বা ক্যামেরা
wearable = ওয়্যারেবল
toy = খেলনা
health-device = হেলথ ডিভাইস
instance-id = ইনস্ট্যান্স ID
class = ক্লাস
enumerator = এনিউমারেটর
service = সার্ভিস
location = লোকেশন
pcie-link = PCIe লিংক
interfaces = ইন্টারফেস
bluetooth-classic = Bluetooth Classic

## Board

this-computer = এই কম্পিউটার
lane-map = লেন ম্যাপ
lane-map-tip = কোন ডিভাইস CPU থেকে লেন পায় আর কোনটি চিপসেটের লিংক ভাগ করে
placement = অবস্থান
placement-tip = ব্যাক প্যানেল, ফ্রন্ট প্যানেল বা বোর্ডের ওপর
drawing = নকশা
drawing-tip = আপনার স্লট ও ডিভাইসসহ একটি সাধারণ বোর্ডের নকশা
no-lane-info = PCIe লেন কোথা থেকে আসে তা এই সিস্টেম জানায় না। অবস্থান দেখা তবুও কাজ করে।
cpu-lanes = CPU লেন
no-chipset-link = CPU-র সাথে চিপসেটের লিংক এই সিস্টেমে জানানো হয় না।
processor = প্রসেসর
via-chipset = চিপসেট হয়ে
memory-direct = মেমরি PCIe লেন দিয়ে নয়, সরাসরি CPU-র সাথে যোগাযোগ করে
lanes = লেন
back-empty = ব্যাক প্যানেলে কিছু নেই।
back-guess = ডিভাইসের ধরন দেখে অনুমান। ঠিক করতে ডিভাইসটি বাছুন।
front-empty = এখনো কিছু ফ্রন্ট হিসেবে চিহ্নিত নেই। একটি ডিভাইস বেছে ফ্রন্ট সিলেক্ট করুন।
placement-saved = আপনার ঠিক করা। এই কম্পিউটারে সেভ আছে।
placement-board = স্লট, M.2, মেমরি ও ইন্টারনাল হেডার।
where-connected = এটি কোথায় লাগানো?
placement-windows = অনুমান: Windows বেশিরভাগ পোর্টকে, এমনকি ভেতরের পোর্টকেও, পেছনের বলে জানায়।
placement-guess = সিস্টেমের দেওয়া তথ্য থেকে অনুমান। ভুল হলে সঠিকটি বাছুন।
no-board = ফার্মওয়্যারে এই বোর্ডের বর্ণনা নেই, তাই আঁকার মতো কিছু নেই।
back-panel = ব্যাক প্যানেল
memory-unknown = মেমরি: জানানো হয়নি
used-chipset = ব্যবহার হচ্ছে, চিপসেট লেনে
in-use = ব্যবহার হচ্ছে
free = খালি
no-sata-drives = SATA: কোনো ড্রাইভ নেই
unknown-link = লিংক জানানো হয়নি
front-tip = আপনি যেসব ডিভাইস ফ্রন্ট প্যানেল হিসেবে চিহ্নিত করেছেন। কোনো ডিভাইস এখানে আনতে সেটি বেছে ফ্রন্ট সিলেক্ট করুন।
lanes-cpu = CPU থেকে আসা লেন
lanes-chipset = চিপসেট থেকে আসা লেন
below-best = সেরা স্পিডের নিচে চলছে
drawing-note = স্লট, পোর্ট ও লেনের তথ্য আসে ফার্মওয়্যার ও PCI ট্রি থেকে; অবস্থানগুলো একটি সাধারণ ATX লেআউট অনুযায়ী, হুবহু আপনার বোর্ড নয়।
front-panel = ফ্রন্ট প্যানেল
on-board = বোর্ডের ওপর
back = ব্যাক
front = ফ্রন্ট
lanes-of = { $total }টির মধ্যে x{ $used }
details-sentence = বিস্তারিত দেখতে ক্লিক করুন।
chipset-name = { $name } চিপসেট
chipset-lanes = চিপসেটে x{ $width }
lanes-used = { $count }টি ব্যবহার হচ্ছে
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }এবং চিপসেটের USB ও SATA-তে { $other }টি
    } · CPU পর্যন্ত একটিই { $link } লিংক, মোট প্রায় { $speed } GB/s।
chipset-limit = চিপসেটের পেছনের ডিভাইসগুলো মিলে x{ $requested } ব্যবহার করতে পারে, কিন্তু CPU পর্যন্ত এর লিংক x{ $width }। একসাথে কয়েকটি ব্যস্ত থাকলে একে অন্যকে ধীর করে দেয়।
lane-demand = x{ $width } লিংকে চাহিদা x{ $requested }
lane-capacity = x{ $width }-এ x{ $requested }
cpu-lanes-used =
    { $count ->
        [one] { $count }টি লেন ব্যবহার হচ্ছে
       *[other] { $count }টি লেন ব্যবহার হচ্ছে
    }
cpu-link = CPU পর্যন্ত x{ $width } লিংক
usb-cpu = CPU-র USB কন্ট্রোলারে { count-devices }
usb-chipset = চিপসেটের USB কন্ট্রোলারে { count-devices }
count-drives =
    { $count ->
        [one] { $count }টি ড্রাইভ
       *[other] { $count }টি ড্রাইভ
    }
chipset-shared-lanes = চিপসেটে x{ $width }, ভাগ করছে { count-devices }, যাদের চাহিদা x{ $requested }
chipset-overview = চিপসেট x{ $width }, ভাগ করছে { $count }টি
wireless-count =
    { $count ->
        [one] { $count }টি Bluetooth ডিভাইস তার ছাড়া কানেক্টেড।
       *[other] { $count }টি Bluetooth ডিভাইস তার ছাড়া কানেক্টেড।
    }
plugged-back = ব্যাক প্যানেলে লাগানো
plugged-front = ফ্রন্ট প্যানেলে লাগানো
plugged-board = বোর্ডে লাগানো
more-devices = আরও { $count }টি
count-free-ports =
    { $count ->
        [one] { $count }টি পোর্ট খালি
       *[other] { $count }টি পোর্ট খালি
    }
cpu-targets = { $cpu } · { count-devices } ও চিপসেটে লেন
memory-usage = { $total }টি মেমরি স্লটের { $used }টি ব্যবহার হচ্ছে: { $modules }
slot-tip = { $name } · { $kind } x{ $width } স্লট · { $description }
chipset-devices = { $name } চিপসেট · CPU পর্যন্ত { $link } · পেছনে { $count ->
        [one] { $count }টি PCIe ডিভাইস
       *[other] { $count }টি PCIe ডিভাইস
    }
front-count = ফ্রন্ট প্যানেল: { $count }

## Issues

dropout = ড্রপআউট
speed = স্পিড
missing-driver-help = কোনো ড্রাইভার ইনস্টল করা নেই। হার্ডওয়্যার ID দিয়ে খুঁজে নিন।
slow-memory-help = মেমরি তার রেটেড স্পিডের নিচে চলছে। বেশি মডিউল লাগালে কিছু বোর্ড স্পিড কমিয়ে দেয়; তা না হলে BIOS-এ মেমরি সেটিংস (XMP বা EXPO) দেখুন।
slow-chipset-help = ডিভাইসটি যত লেন ব্যবহার করতে পারে, স্লট তার চেয়ে কম দিচ্ছে, আর এটি চিপসেটের পেছনে আছে, তাই CPU পর্যন্ত চিপসেটের একমাত্র লিংকটিও সেখানকার অন্য সব ডিভাইসের সাথে ভাগ করে। CPU-র সাথে সরাসরি যুক্ত স্লটে সব লেন পাবে: কোনগুলো তেমন, তা মাদারবোর্ডের ম্যানুয়ালে দেখুন।
slow-pcie-help = ডিভাইসটি যত লেন ব্যবহার করতে পারে, স্লট তার চেয়ে কম দিচ্ছে। অনেক বোর্ডে কিছু M.2 ও PCIe স্লট x1 বা x2 হিসেবে যুক্ত থাকে, বা স্লটগুলো লেন ভাগ করে: ফুল স্পিড স্লটের জন্য মাদারবোর্ডের ম্যানুয়াল দেখুন।
slow-generation-help = সব লেনই পাচ্ছে, কিন্তু পুরনো PCIe জেনারেশনে ({ $capable }-এর বদলে { $running })। হয় স্লটটি পুরনো ধরনের, যা চিপসেটের পেছনের স্লটে প্রায়ই দেখা যায়, নয়তো লিংক যতটা হওয়ার কথা তার চেয়ে ধীরে চালু হয়েছে। দ্রুততর স্লটের জন্য মাদারবোর্ডের ম্যানুয়াল দেখুন; এই স্লটটিই দ্রুত হওয়ার কথা হলে ডিভাইসটি খুলে আবার বসান এবং BIOS-এ স্লটের PCIe স্পিড দেখুন।
slow-port-help = সীমাটা পোর্ট বা স্লটের। দ্রুততর একটিতে লাগিয়ে দেখুন।
slow-hub-help = পোর্ট আর ডিভাইসের মাঝে একটি ধীর হাব আছে। সরাসরি কম্পিউটারে লাগান।
slow-cable-help = পোর্ট আরও বেশি স্পিড সাপোর্ট করে, তাই সম্ভবত কেবল বা অ্যাডাপ্টারই বাধা।
slow-other-help = কম্পিউটার আর ডিভাইসের মাঝের কিছু একটা লিংককে ডিভাইসের সক্ষমতার চেয়ে ধীর রাখছে।
issue-hardware-id = হার্ডওয়্যার ID: { $id }
issue-device = ডিভাইস: { $model }
ratio-gbps = { $capable } Gbps-এর মধ্যে { $running }
ratio-pcie = { $capable }-এর বদলে { $running }
ratio = { $capable }-এর মধ্যে { $running }
dropout-times =
    { $count ->
        [1] একবার
       *[other] { $count } বার
    }
issue-dropout = { $device }: আজ { dropout-times } বিচ্ছিন্ন হয়েছে
dropout-help = আজ { dropout-times } বিচ্ছিন্ন হয়েছে, শেষবার { $gap } সেকেন্ড পরে ফিরেছে। সাধারণত ঢিলা কেবল, ক্ষয়ে যাওয়া পোর্ট বা যথেষ্ট পাওয়ার দিতে না পারা পোর্টের কারণে এমন হয়।
issue-driver = { $device }: ড্রাইভার নেই
issue-problem = { $device }: সমস্যা জানাচ্ছে (কোড { $code })
problem-part-help = এই ডিভাইসের একটি অংশ { $part }-এ Windows প্রবলেম কোড { $code } জানাচ্ছে; বাকিটা স্বাভাবিকভাবে কাজ করতে পারে। বিস্তারিত জানতে ডিভাইস ম্যানেজার খুলুন।
problem-help = Windows প্রবলেম কোড { $code } জানাচ্ছে। বিস্তারিত জানতে ডিভাইস ম্যানেজার খুলুন।
issue-speed = { $device }: চলছে { $ratio }
slow-refresh-help = এই রেজোলিউশনে ডিসপ্লে সেকেন্ডে { $maximum } বার রিফ্রেশ করতে পারে, কিন্তু সেট করা আছে { $running }-এ। ডিসপ্লে সেটিংসে { $capable } বাছুন (Windows: সেটিংস › সিস্টেম › ডিসপ্লে › উন্নত ডিসপ্লে; macOS: সিস্টেম সেটিংস › ডিসপ্লে)। ল্যাপটপ ব্যাটারিতে চলার সময় চার্জ বাঁচাতে এটি কমাতে পারে। বেশি রেট অপশনে না থাকলে কেবল বা পোর্টই বাধা।

## Drive health

healthy = ভালো
warning = সতর্কতা
failing = নষ্ট হচ্ছে
not-reported = জানানো হয়নি
failing-help = ড্রাইভ নিজেই জানাচ্ছে যে এটি নষ্ট হচ্ছে। দরকারি যা আছে এখনই কপি করে নিন, তারপর ড্রাইভটি বদলান।
health-help = ড্রাইভ নিজের একটি সমস্যা জানাচ্ছে (ক্ষয়, স্পেয়ার ব্লক বা এরর)। ব্যাকআপ আছে কি না নিশ্চিত করুন এবং বদলানোর পরিকল্পনা করুন।
worn-help = SSD-র জন্য একটি নির্দিষ্ট পরিমাণ রাইট রেটিং থাকে। 100 % পার হওয়ার পরও অনেকগুলো চলতে থাকে, তবে ব্যাকআপ আছে কি না নিশ্চিত করুন।
hot-help = গরম ড্রাইভ নিজের স্পিড কমিয়ে দেয়। M.2 ড্রাইভে হিটসিংক লাগানো বা ওপর দিয়ে বেশি বাতাস চলাচল সাহায্য করে।
issue-failing = { $device }: জানাচ্ছে যে এটি নষ্ট হচ্ছে
issue-health = { $device }: হেলথ নিয়ে সতর্কতা দিচ্ছে
issue-wear = { $device }: নির্ধারিত আয়ুর { $percent } % ব্যবহার হয়ে গেছে
issue-hot = { $device }: বেশি গরম হচ্ছে ({ $temperature } °C)

## Network links

no-link = কেবল বা লিংক নেই
full-duplex = ফুল ডুপ্লেক্স
half-duplex = হাফ ডুপ্লেক্স
ethernet-min = তারযুক্ত অ্যাডাপ্টার অন্তত 1 Gbps দেয়
gigabit-help = আপনার রাউটার বা সুইচ যদি শুধু 1 Gbps দেয়, তাহলে এটাই স্বাভাবিক: লিংক চলে ধীর প্রান্তের স্পিডে। অন্য প্রান্তও দ্রুততর হলে কেবল (2.5 Gbps-এর জন্য Cat 5e বা ভালো, 5 ও 10 Gbps-এর জন্য Cat 6) এবং পোর্টের স্পিড সেটিং দেখুন।
network-speed-help = অ্যাডাপ্টারের সক্ষমতার চেয়ে কম স্পিডে লিংক হয়েছে। সাধারণ কারণ: নষ্ট কেবল বা প্লাগ, চার জোড়ার মাত্র দুই জোড়া তার যুক্ত পুরনো কেবল (Cat 5 বা ফ্ল্যাট কেবল), ধীর বা নির্দিষ্ট স্পিডে সেট করা সুইচ বা রাউটার পোর্ট, অথবা খারাপ জোড়াসহ লম্বা লাইন। অন্য কেবল ও অন্য পোর্ট দিয়ে দেখুন; স্পিড বদলালে সেটিই ছিল কারণ।
half-duplex-help = হাফ ডুপ্লেক্স মানে লিংক একই সাথে পাঠাতে ও নিতে পারে না, আর কলিশনে এটি ধীর হয়। এক প্রান্ত নির্দিষ্ট স্পিডে সেট করা আর অন্য প্রান্ত নেগোশিয়েট করলে এমন হয়। অ্যাডাপ্টার ও সুইচ পোর্ট দুটোই অটোমেটিক করুন, অথবা কেবল বদলান।
wifi-errors-help = Wi-Fi ফ্রেম ব্যর্থ হচ্ছে: ইন্টারফেয়ারেন্স, দূরত্ব বা ভিড়ে ভরা চ্যানেল। অ্যাক্সেস পয়েন্টের কাছে গেলে, বা অ্যাক্সেস পয়েন্টকে কম ভিড়ের চ্যানেলে রাখলে সাধারণত কাজ হয়।
wired-errors-help = প্যাকেট নষ্ট হয়ে পৌঁছাচ্ছে (ভুল চেকসাম, ছোট ফ্রেম)। তারযুক্ত লিংকে প্রায় সবসময়ই এর কারণ কেবল, প্লাগ বা অন্য প্রান্তের পোর্ট: আগে অন্য কেবল, তারপর সুইচের অন্য পোর্ট দিয়ে দেখুন।
weak-wifi-help = সিগন্যাল দুর্বল হলে স্পিড কমে ও কানেকশন কেটে যায়। অ্যাক্সেস পয়েন্ট বা মেশ নোডের কাছে যান, অথবা ধাতু ও মোটা দেয়াল থেকে দূরে থাকুন; এক জায়গায় থাকা কম্পিউটারের জন্য তারযুক্ত কানেকশন বেশি স্থিতিশীল।
channel = চ্যানেল { $channel }
adapter-capable = এটি { $speed } পারে
issue-network = { $device }: লিংক হয়েছে { $speed }-এ ({ $capability })
issue-half-duplex = { $device }: হাফ ডুপ্লেক্সে চলছে
issue-link-errors = { $device }: লিংকে { $errors }টি এরর
issue-weak-wifi = { $device }: Wi-Fi সিগন্যাল দুর্বল

## Speed notes

integrated-graphics = CPU-র ভেতরে বিল্ট ইন। এর PCIe লিংক হলো CPU-র নিজস্ব ভেতরের সংযোগ: এটি কোনো স্লট দখল করে না, আপনার গ্রাফিক্স কার্ড ও ড্রাইভের কোনো লেনও নেয় না।
graphics-cards = গ্রাফিক্স কার্ড
network-adapters = Wi-Fi ও নেটওয়ার্ক অ্যাডাপ্টার
some-devices = কিছু ডিভাইস
wifi-lanes-note = সাপোর্ট করা { $capable }টি PCIe লেনের { $running }টিতে চলছে। M.2 Wi-Fi সকেটে সাধারণত একটি লেন থাকে, আর PCIe 3.0 বা নতুনতরে একটি লেনে প্রায় 7.9 Gbps যায়, যা বাস্তবে Wi-Fi যা দেয় তার চেয়ে বেশি। ঠিক করার কিছু নেই।
network-lanes-note = { $running }-এ চলছে, যা সাপোর্ট করা { $capable }-এর কম। তবুও এতে প্রায় { $carries } Gbps যায়, যা { $needs } নেটওয়ার্ক পোর্টের জন্য যথেষ্ট। কার্ডের একাধিক পোর্ট একসাথে ব্যস্ত না থাকলে ঠিক করার কিছু নেই।
laptop-link-note = { $running }-এ চলছে; ডিভাইসটি নিজে { $capable } পর্যন্ত সাপোর্ট করে। ল্যাপটপে এই লিংক কীভাবে যুক্ত হবে তা নির্মাতা ঠিক করে, তাই সরিয়ে নেওয়ার মতো অন্য স্লট নেই। ঠিক করার কিছু নেই।
older-slot-note = { $running }-এ চলছে; এটি { $capable } পর্যন্ত সাপোর্ট করে। স্লটটি PCIe { $slot }.0 হলে এটাই স্বাভাবিক। মাদারবোর্ডে PCIe { $best }.0 স্লটও থাকলে কোনটি, তা ম্যানুয়ালে লেখা আছে।
idle-note = এখন PCIe { $running }.0-তে চলছে, আর { $capable }.0 পর্যন্ত যেতে পারে। কাজ কম থাকলে পাওয়ার বাঁচাতে { $devices } লিংক স্পিড কমায়, আর লোড পড়লে আবার বাড়ায়। ঠিক করার কিছু নেই।
idle-lanes-note = এখন { $running }-তে চলছে, আর { $capable } পর্যন্ত যেতে পারে। কাজ কম থাকলে গ্রাফিক্স কার্ড লিংক স্পিড কমাতে ও কম লেন ব্যবহার করতে পারে, আর লোড পড়লে আবার বাড়ায়। যাচাই করতে কোনো গেম বা 3D অ্যাপ চলার সময় F5 চাপুন: তখনও x{ $lanes } থাকলে স্লটটি কার্ডের সামর্থ্যের চেয়ে কম লেন দিচ্ছে।
memory-rated-note = { $running } MT/s-এ চলছে, যা { $generation }-এর বেস স্পিড, কিন্তু এর পার্ট নম্বর ({ $part }) অনুযায়ী এটি { $rated } MT/s রেটেড। রেটেড স্পিডে চালাতে BIOS-এ মেমরি প্রোফাইল (XMP, বা AMD বোর্ডে EXPO) চালু করুন।
memory-base-note = { $running } MT/s-এ চলছে, যা { $generation }-এর বেস স্পিড। অনেক কিটের রেটিং আরও বেশি: লেবেলে তা লেখা থাকে, যেমন { $generation }-{ $example }। আপনারটি তেমন হলে BIOS-এ মেমরি প্রোফাইল (XMP, বা AMD বোর্ডে EXPO) চালু করুন। ল্যাপটপ ও কিছু বোর্ডে এই অপশন থাকে না।
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = প্রতি লেনে { $speed } GT/s
memory-clock = { $clock } MHz মেমরি ক্লক
refresh-rate =
    { $count ->
        [one] সেকেন্ডে { $count } বার রিফ্রেশ
       *[other] সেকেন্ডে { $count } বার রিফ্রেশ
    }

## System

motherboard = মাদারবোর্ড
count-cores =
    { $count ->
        [one] { $count }টি কোর
       *[other] { $count }টি কোর
    }
count-threads =
    { $count ->
        [one] { $count }টি থ্রেড
       *[other] { $count }টি থ্রেড
    }
cpu-socket = CPU সকেট · { $socket }
cpu-processor = প্রসেসর · { $socket }
count-slots =
    { $count ->
        [one] { $count }টি স্লট
       *[other] { $count }টি স্লট
    }
memory-unreported = মেমরি মডিউল: ফার্মওয়্যার জানায়নি।
unnamed-slot = স্লট
onboard-audio = অনবোর্ড অডিও · USB
onboard-audio-tip = মাদারবোর্ডের সাউন্ড চিপ, ভেতরের একটি USB পোর্টে যুক্ত
built-in-cpu = CPU-র ভেতরে বিল্ট ইন
internal-no-lanes = ইন্টারনাল লিংক · স্লটের লেন নেয় না
memory-spec = { $kind } · { $total }টি স্লটের { $used }টি · { $size } GB
memory-channels = { $count ->
        [one] { $count }টি চ্যানেল
       *[other] { $count }টি চ্যানেল
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB হাব
internal-usb = ইন্টারনাল USB
usb2-hub = USB 2.0 হাব
serial-part = এর সিরিয়াল পোর্ট
hid-part = এর HID ইন্টারফেস
audio-part = এর অডিও অংশ
usb-part = এর USB ইন্টারফেস
sata-controller = SATA কন্ট্রোলার
display-outputs = ডিসপ্লে আউটপুট
controller-number = কন্ট্রোলার { $number }
port-name = { $bus } · পোর্ট { $number }
radio-on = Bluetooth রেডিও · { $transport }-এ
device-part = এর { $class } অংশ
via = { $speed } · { $receiver } হয়ে
gpu-outputs = { $gpu } আউটপুট
hub = হাব
internal-display = বিল্ট-ইন ডিসপ্লে
internal = বিল্ট-ইন
radio = Bluetooth রেডিও
bus-number = বাস { $number }
unnamed-usb = USB ডিভাইস { $id }
unnamed-pci = PCI ডিভাইস { $id }
memory-gb = { $size } GB মেমরি
graphics = গ্রাফিক্স
network-adapter = নেটওয়ার্ক অ্যাডাপ্টার
internal-drive = বিল্ট-ইন ড্রাইভ
drive = ড্রাইভ
internal-ssd = বিল্ট-ইন SSD
external-display = এক্সটার্নাল ডিসপ্লে
system-firmware = সিস্টেম ফার্মওয়্যার
unified-memory = ইউনিফাইড মেমরি
usb-bus-number = USB বাস { $number }
drive-on = { $bus } ড্রাইভ
usb-storage = { $speed } · USB স্টোরেজ
radio-chip = Bluetooth রেডিও · { $chip }

## Safe eject and probe errors

eject-disconnected = ডিভাইসটি আর কানেক্টেড নেই
eject-in-use = Windows এটি ইজেক্ট করতে পারেনি: কিছু একটা এখনো এটি ব্যবহার করছে। এর খোলা ফাইল বা উইন্ডো বন্ধ করে আবার চেষ্টা করুন।
eject-in-use-by = Windows এটি ইজেক্ট করতে পারেনি: এটি ব্যবহার হচ্ছে ({ $app })। এর খোলা ফাইল বা উইন্ডো বন্ধ করে আবার চেষ্টা করুন।
eject-windows = Windows এটি ইজেক্ট করতে পারেনি (এরর { $code })
eject-mac = macOS এটি ইজেক্ট করতে পারেনি: { $error }
eject-linux = ইজেক্ট করা যায়নি: { $error }
health-admin = তাপমাত্রা, ক্ষয় ও ব্যবহারের ঘণ্টা: Windows এগুলো শুধু অ্যাডমিনিস্ট্রেটরকে দেখায়
packages-read = ড্রাইভার স্টোরের প্যাকেজ তালিকা পড়া যায়নি
unsupported-system = Plugged শুধু Windows, macOS ও Linux-এ ডিভাইস পড়ে; এই সিস্টেম সাপোর্ট করা হয় না।
not-ejectable-disk = Plugged এই ডিস্ক ইজেক্ট করতে পারে না
diskutil-missing = diskutil পাওয়া যাচ্ছে না
eject-unsupported = এই সিস্টেমে সেফ ইজেক্ট নেই
not-ejectable-drive = Plugged এই ড্রাইভ ইজেক্ট করতে পারে না
udisks-missing = সেফ ইজেক্টের জন্য udisks (udisksctl) লাগে, যা ইনস্টল করা নেই
bluez-note = পেয়ার করা Bluetooth ডিভাইস দেখানো যাচ্ছে না: Bluetooth সার্ভিস (BlueZ) সাড়া দিচ্ছে না।
memory-root = পড়তে root লাগে (sudo plugged list)
usb-root = USB ডিভাইসের সর্বোচ্চ স্পিড তাদের USB ভার্সন থেকে অনুমান করা: সঠিকভাবে পড়তে root লাগে (sudo plugged)।
health-root = ড্রাইভের হেলথ রিপোর্টের জন্য root লাগে: sudo smartctl -a
mac-no-bluetooth = Bluetooth ডিভাইস: সিস্টেম তথ্য কোনো Bluetooth রিপোর্ট দেয়নি।
mac-unreported = macOS জানায়নি

faster-port-help = { $here } এটিকে { $running } গতিতে চালাচ্ছে। { $free } খালি আছে এবং { $speed } পারে: সেখানে লাগান। ড্রাইভ হলে আগে ইজেক্ট করুন।
issue-hub-power = { $device }: এর ডিভাইসগুলো { $asks } mA চাইতে পারে, কিন্তু এটি পাচ্ছে { $gets } mA
hub-power-help = এই হাবের নিজস্ব পাওয়ার সাপ্লাই নেই, তাই এতে লাগানো সবকিছু একটি পোর্টের বিদ্যুৎ ভাগ করে নেয়। সব ডিভাইস একসঙ্গে বিদ্যুৎ টানলে সংযোগ চলে যেতে পারে। নিজস্ব পাওয়ার সাপ্লাইওয়ালা হাব ব্যবহার করুন, অথবা ড্রাইভ বা চার্জার সরাসরি কম্পিউটারে লাগান।
rear-usb = পেছনের USB
front-usb = সামনের USB
port-name-c = { $bus } · USB-C পোর্ট { $number }
port-short = পোর্ট { $number }
port-short-c = USB-C পোর্ট { $number }
startup = স্টার্টআপ
settings-startup = সেটিংস: স্টার্টআপ
start-at-login = সাইন ইন করলে চালু করুন
start-at-login-help = উইন্ডো ছাড়াই ট্রেতে খোলে: উইন্ডো দেখতে আইকনে ক্লিক করুন। উইন্ডো বন্ধ করলে Plugged বন্ধ হয়ে যায়।
start-at-login-error = এটি বদলানো যায়নি: { $error }
startup-store = এই কপি নিজেকে সাইন-ইন অ্যাপে যোগ করতে পারে না। আপনার সিস্টেমের স্টার্টআপ সেটিংসে চালু করুন।
live-stats = লাইভ তথ্য
settings-live-stats = সেটিংস: লাইভ তথ্য
stats-show = টাস্কবারে লাইভ তথ্য দেখান
stats-help = ফুল-স্ক্রিন অ্যাপের পেছনে লুকিয়ে যায় এবং তখন পড়া বন্ধ রাখে। চালু থাকলে উইন্ডো বন্ধ করলেও Plugged ট্রেতে থাকে।
stats-items-help = বদলাতে কোনো মানে ক্লিক করুন, সরাতে টেনে নিন। গ্রাফিক্সের মানের জন্য NVIDIA কার্ড লাগে।
stats-upload = আপলোড
stats-download = ডাউনলোড
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU তাপমাত্রা
stats-layout = বিন্যাস
stats-two-rows = দুই সারি
stats-one-row = এক সারি
stats-colours = রং
stats-plain = সাদামাটা
stats-text = লেখার আকার
stats-small = ছোট
stats-medium = মাঝারি
stats-large = বড়
stats-every = আপডেটের বিরতি
stats-task-manager = ডাবল-ক্লিকে টাস্ক ম্যানেজার খোলে
sensor-update = সেন্সর আপডেট করুন…
sensor-silent = Plugged-এর সেন্সর আছে, কিন্তু তাপমাত্রা দিচ্ছে না। Windows রিস্টার্ট করুন, আর দেখুন কোনো অ্যান্টি-চিট এর ড্রাইভার PawnIO আটকাচ্ছে কি না।
sensor-store = এখনো CPU তাপমাত্রা নেই: Windows-এ তা পড়তে ড্রাইভার লাগে, যা Microsoft Store সংস্করণ যোগ করে না। Argus, HWiNFO বা Core Temp চালু থাকলে তাপমাত্রা দেখায়।
sensor-add = Plugged-এর সেন্সর যোগ করুন…
sensor-remove = সেন্সর সরান
sensor-confirm = এটি একটি ছোট Windows সার্ভিস যোগ করে যা শুধু CPU তাপমাত্রা পড়ে, আর না থাকলে PawnIO ড্রাইভার, যা Microsoft-স্বাক্ষরিত ও নির্মাতার কাছ থেকে ডাউনলোড হয়। Windows একবার অ্যাডমিনিস্ট্রেটরের অনুমতি চায়। FACEIT-এর মতো কিছু অ্যান্টি-চিট ওই ড্রাইভার আটকাতে পারে।
sensor-yes = যোগ করুন
sensor-no = এখন নয়
sensor-working = কাজ চলছে… Windows অনুমতি চাইতে পারে।
sensor-unsupported = সেন্সর এই প্রসেসর পড়তে পারে না, তাই কিছু যোগ হয়নি।
sensor-download = ড্রাইভার ডাউনলোড করা যায়নি। সংযোগ দেখে আবার চেষ্টা করুন।
sensor-restart = ড্রাইভার ইনস্টল হয়েছে। Windows রিস্টার্ট করে আবার সেন্সর যোগ করুন।
sensor-failed = কাজ হয়নি। আবার চেষ্টা করুন, বা আগে Windows রিস্টার্ট করুন।
stats-network = নেটওয়ার্কের গতি
stats-cpu-temp = CPU তাপমাত্রা
stats-vram = গ্রাফিক্স মেমরি
stats-disk = ডিস্কের ব্যস্ততা
stats-bluetooth = Bluetooth ডিভাইস
stats-drive-temp = ড্রাইভের তাপমাত্রা
stats-free = খালি জায়গা
stats-arrived = এইমাত্র যুক্ত
stats-ping = পিং
preset-classic = ক্লাসিক
preset-quiet = শান্ত
preset-meters = মিটার
preset-network = নেটওয়ার্ক
preset-classic-plus = ক্লাসিক প্লাস
preset-classic-mono = ক্লাসিক এক রঙ
preset-colour-values = রঙিন মান
preset-classic-mini = ক্লাসিক মিনি
preset-columns = কলাম
preset-colour-columns = রঙিন কলাম
preset-just-bars = শুধু বার
preset-history-bars = ইতিহাস বার
preset-cpu-gpu = CPU + GPU
preset-up-down = আপলোড + ডাউনলোড
preset-two-columns = দুই কলাম
preset-gpu-care = GPU যত্ন
preset-temperatures = তাপমাত্রা
preset-bluetooth = Bluetooth
preset-classic-bluetooth = ক্লাসিক + Bluetooth
preset-batteries = ব্যাটারি
stats-all-presets = সব প্রিসেট দেখান
stats-customise = কাস্টমাইজ…
stats-running = চালু থাকা
stats-only = শুধু লাইভ পরিসংখ্যান
stats-only-help = সাইন ইন করলে বা উইন্ডো বন্ধ করলে শুধু টাস্কবারের অংশ থাকে: Plugged না খোলা পর্যন্ত ট্রে আইকন, ডিভাইসের সতর্কতা বা ইতিহাস নেই। কম মেমরি লাগে।
stats-remove = সরান
stats-sooner = আগে নিন
stats-later = পরে নিন
stats-order = ক্রম
stats-label = লেবেল
stats-colour = রঙ
stats-own-colour = ডিফল্ট রঙ
stats-show-as = যেভাবে দেখাবে
show-text = লেখা
show-meter = মিটার
show-column = কলাম
show-bar = বার
show-line = গ্রাফ
show-history = ইতিহাস
stats-look = চেহারা
stats-values = মান
stats-tint-labels = লেবেল
stats-tint-values = মান
stats-font = ফন্ট
stats-font-fixed = সমান প্রস্থ
stats-spacing = ফাঁক
stats-tight = কম
stats-normal = সাধারণ
stats-wide = বেশি
stats-align = মান সাজানো
stats-left = বাঁয়ে
stats-right = ডানে
stats-units = একক ও % চিহ্ন দেখান
stats-names = Bluetooth ডিভাইসের নাম দেখান
stats-place = জায়গা ও ক্লিক
stats-side = টাস্কবারের পাশ
stats-side-help = বাঁ পাশের জন্য Windows 11-এ আইকন মাঝখানে থাকতে হবে। জায়গা করতে Widgets বন্ধ করুন।
stats-hover = পয়েন্টার রাখলে বিস্তারিত দেখান
stats-hide = লাইভ পরিসংখ্যান লুকান
stats-preset = প্রিসেট
stats-settings = লাইভ পরিসংখ্যানের সেটিংস
stats-task-manager-name = টাস্ক ম্যানেজার
stats-source = তাপমাত্রা আসে { $app } থেকে।
stats-no-source = এখনো CPU তাপমাত্রা নেই: Windows-এ তা পড়তে ড্রাইভার লাগে। Plugged-এর নিজের সেন্সর যোগ করুন, অথবা Argus, HWiNFO বা Core Temp চালান।
ping-router = রাউটার
ping-lost = হারানো
ping-server = সার্ভার
ping-every = পিং প্রতি
ping-help = একবারে একটি ছোট অনুরোধ পাঠায়, শুধু পরিসংখ্যান দেখা গেলে। যেকোনো ওয়েবসাইটের মতো সার্ভার আপনার IP ঠিকানা দেখে।
ping-internet = ইন্টারনেট
ping-games = গেম
ping-cloud = ক্লাউড অঞ্চল
ping-own = আপনার নিজের
ping-custom = আমার নিজের ঠিকানা
ping-valorant-region = Valorant, অঞ্চল অনুযায়ী (আনুমানিক)
ping-valorant-entry = Valorant, নিকটতম প্রবেশপথ
ping-valorant-region-help = ওই শহরের Amazon ডেটা সেন্টার পর্যন্ত সময়, ম্যাচ সার্ভার পর্যন্ত নয়। ম্যাচে আপনার পিং আলাদা হতে পারে।
ping-valorant-entry-help = আপনার কাছে যেখানে Valorant-এর ট্রাফিক Amazon-এর নেটওয়ার্কে ঢোকে সেখান পর্যন্ত সময়: ম্যাচের পিংয়ের চেয়ে কম।
ping-cloud-help = ওই শহরের Amazon ডেটা সেন্টার পর্যন্ত সময়: সেখানে থাকা গেম ও অ্যাপের মোটামুটি ধারণা।
ping-valve-help = এই গেমের জন্য Valve-এর নিজস্ব রিলে। ঠিকানা আসে Valve-এর প্রকাশ্য তালিকা থেকে, যা প্রতিবার পিং শুরু হলে Plugged পড়ে।
ping-loading = নিকটতমটি মাপা হচ্ছে…
ping-no-list = Valve-এর তালিকা পাওয়া যায়নি
ping-address = ঠিকানা
ping-address-help = play.example.com-এর মতো নাম, বা IP ঠিকানা। লিংক বা পোর্ট নম্বর নয়। ঠিক হলে Enter চাপুন।
ping-confirm = { $host } পিং করবেন? এটি আপনার IP ঠিকানা দেখবে। শুধু নিজের বা বিশ্বস্ত সার্ভার ব্যবহার করুন।
ping-confirm-yes = এই সার্ভার ব্যবহার করুন
ping-confirm-no = ব্যবহার করবেন না
ping-refused-name = এটি পুরো সার্ভারের নাম বা IP ঠিকানা নয়।
ping-refused-plain = শুধু নাম বা নম্বর: লিংক, পোর্ট, পাথ বা ফাঁকা জায়গা নয়।
ping-refused-reserved = এই ঠিকানা পিং করা যায় না: এটি এই কম্পিউটারের নিজের বা সংরক্ষিত।
startup-blocked = এটি Windows-এ বন্ধ আছে। সেটিংস › অ্যাপস › স্টার্টআপে চালু করুন।
on = চালু
density = ঘনত্ব
density-dense = ঘন
density-compact = কমপ্যাক্ট
density-standard = স্ট্যান্ডার্ড
density-help = সারি ও কার্ড কতটা উঁচু হবে।
group-ports = জায়গা অনুযায়ী পোর্ট সাজান
group-ports-help = USB পোর্টের কার্ডগুলো “পেছনের USB”-র মতো শিরোনামের নিচে থাকে। বন্ধ করলে পুরো নামসহ একটিই তালিকা দেখাবে, 1.0-এর আগের মতো।
group-ports-tip = জায়গা অনুযায়ী পোর্ট সাজান
ungroup-ports-tip = সব পোর্ট এক তালিকায় দেখান
animations = অ্যানিমেশন
animations-help = সিস্টেম আপনার কম্পিউটারের কম-মোশন সেটিং মেনে চলে।
quiet-hours = নীরব সময়
quiet-times = শুরু ও শেষ
quiet-help = এই কম্পিউটারের ঘড়ি অনুযায়ী এই সময়ে কোনো নোটিফিকেশন আসবে না। সমস্যাগুলো Plugged-এ দেখা যাবে।
keep-history = ডিভাইসের হিস্ট্রি রাখুন
menu-show = ডিটেইলস দেখান
menu-board = বোর্ডে দেখান
menu-search = অনলাইনে খুঁজুন
copy-details = ডিটেইলস কপি করুন
copy-details-tip = এখানে দেখানো সবকিছু কপি করুন, সিরিয়াল নম্বর ছাড়া  Ctrl+C
copy-selected-details = বাছাই করা ডিভাইসের ডিটেইলস কপি করুন
unplug-title = এখন খুলে ফেলা নিরাপদ
done = ঠিক আছে
ejected-event = নিরাপদে ইজেক্ট হয়েছে
history-title = হিস্ট্রি, গত ৩০ দিন
history-note = শুধু এই কম্পিউটারে রাখা হয়। সেটিংসে বন্ধ করুন বা মুছুন।
other-ports = অন্যান্য সংযোগ
sort-tip = এই কলাম দিয়ে সাজান। উল্টাতে আবার ক্লিক করুন, স্বাভাবিক ক্রমে ফিরতে তৃতীয়বার।
find-or-run = কমান্ড খুঁজুন বা চালান
shortcuts = কীবোর্ড শর্টকাট
shortcuts-short = শর্টকাট
shortcuts-tip = কীবোর্ড শর্টকাট  ?
sc-palette = কমান্ড ও ডিভাইস
sc-find = খুঁজুন
sc-scan = আবার স্ক্যান করুন
sc-views = কার্ড, টেবিল, বোর্ড, ট্রি
sc-step = আগের বা পরের ডিভাইস
sc-controls = কন্ট্রোলের মধ্যে যান
sc-panel = ডিটেইলস প্যানেল
sc-copy-details = ডিটেইলস কপি করুন
sc-copy-id = ID কপি করুন
sc-search = অনলাইনে খুঁজুন
sc-settings = সেটিংস
sc-close = মেনু বা শিট বন্ধ করুন
sc-list = এই তালিকা দেখান
