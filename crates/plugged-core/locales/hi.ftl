# SPDX-License-Identifier: AGPL-3.0-or-later

## Application menu

about-plugged = Plugged के बारे में
menu-settings = सेटिंग...
quit = Plugged बंद करें
menu-view = देखें
cards = कार्ड
table = तालिका
board = बोर्ड
tree = ट्री
command-palette = कमांड पैलेट
menu-scan = हार्डवेयर बदलाव स्कैन करें
find = खोजें
menu-details = विवरण पैनल
menu-theme = गहरा या हल्का
no-vulkan = Plugged अपनी विंडो नहीं खोल सका: इस सिस्टम में कोई काम करने वाला Vulkan ग्राफ़िक्स ड्राइवर नहीं है। अपने डिस्ट्रीब्यूशन का Vulkan ड्राइवर इंस्टॉल करें (Debian और Ubuntu: mesa-vulkan-drivers; Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel या nvidia-utils)। कमांड इसके बिना भी काम करता है: plugged summary, plugged list, plugged report --json।
update-start-error = Plugged: अपडेट इंस्टॉल करना शुरू नहीं हो सका: { $error }

## Settings

appearance = रूप-रंग
devices = डिवाइस
notifications = सूचनाएँ
log-and-data = लॉग और डेटा
fleet = फ़्लीट
agents = AI एजेंट
updates = अपडेट
no-home = कोई होम फ़ोल्डर नहीं
settings = सेटिंग
close-esc = बंद करें  Esc
settings-apply = बदलाव तुरंत लागू होते हैं। Esc से बंद होता है।
system = सिस्टम
dark = गहरा
light = हल्का
theme = थीम
theme-system-help = सिस्टम आपके कंप्यूटर की हल्की या गहरी सेटिंग के अनुसार चलता है।
accent = एक्सेंट रंग
accent-help = चयन, लिंक और चालू बटन। स्थिति के रंगों का अर्थ वही रहता है।
scale = UI स्केल
scale-help = टेक्स्ट, पंक्तियाँ और आइकन साथ-साथ बड़े या छोटे होते हैं।
settings-panel = विवरण पैनल दिखाएँ (Ctrl+D)
settings-show-hidden = वर्चुअल और सॉफ़्टवेयर डिवाइस दिखाएँ
show-hidden-help = सॉफ़्टवेयर डिवाइस, वर्चुअल अडैप्टर और सिस्टम के अंदरूनी हिस्से। ये किसी चीज़ में प्लग नहीं होते, इसलिए डिफ़ॉल्ट रूप से छिपे रहते हैं।
update-check-help = नया वर्शन जानने के लिए plugged.t21.dev और GitHub से पूछता है। आपके या आपके डिवाइस के बारे में कुछ नहीं भेजता।
notify-problems = ड्रॉपआउट और नई समस्याओं की सूचना दें
notify-help = केवल तब, जब Plugged की विंडो सामने न हो: ड्राइव का अचानक हटना, धीमा या त्रुटियों वाला लिंक, ड्राइव की सेहत की चेतावनी, गायब ड्राइवर।
settings-data-help = 30 दिन का इवेंट लॉग और ड्रॉपआउट events.json में रहते हैं; सेटिंग, नाम और स्थान settings.json में। कुछ भी इस कंप्यूटर से बाहर नहीं जाता।
clear-history = इतिहास मिटाएँ
open-folder = फ़ोल्डर खोलें
settings-fleet-help = एक जगह पर कई कंप्यूटर: हर कंप्यूटर अपनी रिपोर्ट ऐसे फ़ोल्डर में रखता है जहाँ सब पहुँच सकें। फ़्लीट टैब उनकी सूची दिखाता है।
no-folder = कोई फ़ोल्डर नहीं चुना
open-fleet = फ़्लीट टैब खोलें
copied = कॉपी हो गया
copy = कॉपी करें
mcp-off = MCP सर्वर बंद है
mcp-waiting = MCP सर्वर चालू है, AI ऐप का इंतज़ार
mcp-switch-off = MCP सर्वर बंद करें
mcp-switch-on = MCP सर्वर चालू करें
mcp-restart = MCP सर्वर रीस्टार्ट करें
mcp-help = AI ऐप (Claude Desktop, Claude Code, Cursor, VS Code…) Plugged से पूछ सकते हैं कि क्या जुड़ा है, क्या धीमा है और क्यों। केवल पढ़ने की अनुमति: वे कुछ बदल नहीं सकते, और Plugged नेटवर्क पर कुछ नहीं भेजता। डिवाइस ID में सीरियल नंबर हो सकते हैं, इसलिए वे तभी दिए जाते हैं जब ऐप माँगे। इसे बंद करते ही हर सत्र तुरंत खत्म हो जाता है।
mcp-connect = AI ऐप जोड़ें
mcp-connect-help = सर्वर चालू करें, फिर उसे ऐप में एक बार जोड़ें।
mcp-claude-terminal = Claude Code, टर्मिनल में:
mcp-other-apps = अन्य ऐप, उनकी MCP सेटिंग में:
skill-command = या कमांड इस्तेमाल करें (एजेंट स्किल)
skill-help = टर्मिनल कमांड चलाने वाले एजेंट इसके बजाय plugged कमांड इस्तेमाल कर सकते हैं, सर्वर चालू हो या बंद। इसकी स्किल फ़ाइल तरीका बताती है: Claude Code इसे ~/.claude/skills/plugged/SKILL.md से पढ़ता है; अन्य एजेंट वहाँ से, जहाँ वे स्किल या निर्देश रखते हैं।
skill-copy = SKILL.md कॉपी करें
skill-added = Claude Code में जोड़ दिया
skill-add = Claude Code में जोड़ें
skill-save = स्किल को ~/.claude/skills/plugged/SKILL.md के रूप में सहेजता है
mcp-running = MCP सर्वर चल रहा है, इस्तेमाल कर रहे हैं: { $apps }
blue = नीला
violet = बैंगनी
emerald = पन्ना
orange = नारंगी
pink = गुलाबी
graphite = ग्रेफ़ाइट
language-name = हिन्दी
language = भाषा
language-help = सिस्टम चुनने पर, उपलब्ध होने पर आपके कंप्यूटर की डिस्प्ले भाषा इस्तेमाल होती है।

## Command palette

problem = समस्या
slow = धीमा
actions = कार्रवाइयाँ
scan-hardware = हार्डवेयर बदलाव स्कैन करें
show-cards = कार्ड दिखाएँ
show-table = तालिका दिखाएँ
show-board = बोर्ड दिखाएँ
show-tree = ट्री दिखाएँ
go-issues = समस्याओं पर जाएँ
go-log = लॉग पर जाएँ
go-fleet = फ़्लीट पर जाएँ
dark-or-light = गहरा या हल्का
show-details = विवरण पैनल दिखाएँ या छिपाएँ
search-selected = चुने गए डिवाइस को ऑनलाइन खोजें
copy-selected-id = चुने गए डिवाइस की ID कॉपी करें
export-markdown = Markdown रिपोर्ट एक्सपोर्ट करें
export-json = JSON रिपोर्ट एक्सपोर्ट करें
export-csv = CSV रिपोर्ट एक्सपोर्ट करें
check-updates = अपडेट की जाँच करें
go-leftovers = अवशेष पर जाएँ
settings-appearance = सेटिंग: रूप-रंग (थीम)
settings-devices = सेटिंग: डिवाइस (वर्चुअल डिवाइस)
settings-updates = सेटिंग: अपडेट
settings-notifications = सेटिंग: सूचनाएँ
settings-data = सेटिंग: लॉग और डेटा
settings-fleet = सेटिंग: फ़्लीट
settings-agents = सेटिंग: AI एजेंट (MCP)
palette-find = कोई डिवाइस, कार्रवाई या सेटिंग खोजें
no-match = कुछ नहीं मिला।
palette-choose = चुनने के लिए Up और Down
palette-run = चलाने के लिए Enter
eject-device = सुरक्षित निकालें: { $name }

## Event log

today = आज
yesterday = कल
log-help = कनेक्ट, डिस्कनेक्ट, ड्रॉपआउट, गति में बदलाव और स्कैन। इस कंप्यूटर पर 30 दिन तक रखे जाते हैं।
forget-events = हर इवेंट और ड्रॉपआउट भुला देता है
log-empty = अभी कुछ नहीं। कुछ लगाना या निकालना, ड्रॉपआउट, गति में बदलाव या स्कैन यहाँ दिखता है।
log-no-match = खोज बॉक्स से कोई इवेंट मेल नहीं खाता।
log-date = { $day } { $month ->
        [1] जन
        [2] फ़र
        [3] मार्च
        [4] अप्रै
        [5] मई
        [6] जून
        [7] जुल
        [8] अग
        [9] सित
        [10] अक्तू
        [11] नव
       *[12] दिस
    } { $year }
connected = जुड़ा
disconnected = हट गया
speed-changed = गति बदली
scan-event = स्कैन
scan-event-name = हार्डवेयर बदलाव का स्कैन
dropout-event = { $seconds } सेकंड के लिए गायब रहा, फिर अपने-आप लौट आया

## Tray menu

no-issues = कोई समस्या नहीं
recently-connected = हाल में जुड़े
tray-mcp-running = MCP सर्वर · चल रहा है
tray-mcp-waiting = MCP सर्वर · चालू, कोई AI ऐप नहीं जुड़ा
tray-mcp-off = MCP सर्वर बंद करें
tray-mcp-on = MCP सर्वर चालू करें
open-plugged = Plugged खोलें
tray-settings = सेटिंग…
an-ai-app = कोई AI ऐप
tray-devices = Plugged · { $count ->
        [one] { $count } डिवाइस
       *[other] { $count } डिवाइस
    }
tray-issues = समस्याएँ · { $count }
tray-all-issues = सभी { $count } समस्याएँ…
tray-used-by = { $app } इस्तेमाल कर रहा है
tray-has-issues = Plugged: समस्याएँ हैं

## About and updates

open-store = Microsoft Store खोलें
open-store-tip = Store का Downloads पेज खोलता है, जहाँ इसके अपडेट होते हैं
update-daily = दिन में एक बार नए वर्शन की जाँच करता है।
update-off = अपने-आप जाँच बंद है।
checking-busy = जाँच हो रही है…
latest-version = यह नवीनतम वर्शन है।
checking = जाँच जारी
check-now = अभी जाँचें
check-daily = दिन में एक बार अपडेट की जाँच करें
restart-now = अभी रीस्टार्ट करें
restart-tip = Plugged बंद करता है, अपडेट इंस्टॉल करता है और उसे फिर खोलता है
downloading = डाउनलोड जारी
downloading-tip = अपडेट डाउनलोड करके जाँचा जा रहा है
install = इंस्टॉल
install-tip = अपडेट डाउनलोड करके जाँचता है; Plugged बंद होने पर इंस्टॉल होता है
update-copied = कॉपी हो गया। Plugged बंद करें, फिर इसे चलाएँ
download = डाउनलोड
release-page-tip = रिलीज़ पेज को ब्राउज़र में खोलता है
whats-new = नया क्या है
changelog-tip = GitHub पर चेंजलॉग खोलता है
skip = छोड़ें
skip-tip = यह वर्शन छोड़ें: इससे नया वर्शन आने तक टाइटल बार का अपडेट बटन छिपा रहेगा
auto-install = अपडेट अपने-आप इंस्टॉल करें
about-summary = देखें कि क्या प्लग है, वह कैसे जुड़ा है, और क्या वह अपनी पूरी गति से चल रहा है।
source = सोर्स
licence = लाइसेंस
licence-name = AGPL-3.0-or-later, मुफ़्त और ओपन सोर्स
privacy = निजता
privacy-summary = न टेलीमेट्री, न खाते
safety = सुरक्षा
safety-summary = केवल पढ़ता है: ड्राइवर या हार्डवेयर कभी नहीं बदलता
report-issue = समस्या की रिपोर्ट करें
releases = रिलीज़
privacy-policy = निजता नीति
terms = उपयोग की शर्तें
update-available = वर्शन { $version } आ गया है।
update-downloading = वर्शन { $version } डाउनलोड हो रहा है…
update-ready = वर्शन { $version } तैयार है। Plugged बंद होने पर इंस्टॉल होगा।
copy-cmd = { $command } कॉपी करें
copy-cmd-tip = टर्मिनल के लिए { $command } कॉपी करता है
open-url = ब्राउज़र में { $url } खोलता है
version = वर्शन { $version }
store-hint = Microsoft Store नए वर्शन खुद इंस्टॉल करता है।
flatpak-hint = आपका सॉफ़्टवेयर सेंटर नए वर्शन इंस्टॉल करता है, या चलाएँ: flatpak update
github-response = GitHub ने कुछ अनपेक्षित भेजा
github-empty = GitHub पर अभी कोई रिलीज़ नहीं है
website-response = वेबसाइट ने कुछ अनपेक्षित भेजा
update-check-failed = अपडेट की जाँच नहीं हो सकी। कनेक्शन जाँचकर फिर कोशिश करें।
update-no-curl = अपडेट की जाँच नहीं हो सकी: curl उपलब्ध नहीं है
github-busy = GitHub व्यस्त है और उसने Plugged को रुकने को कहा है। एक घंटे बाद फिर कोशिश करें।
setup-hint = नया वर्शन डाउनलोड करके जाँचता है और Plugged बंद होने पर इंस्टॉल करता है। तब Windows व्यवस्थापक की अनुमति माँगता है।
portable-hint = नया वर्शन डाउनलोड करके जाँचता है और Plugged बंद होने पर इस फ़ोल्डर में रखता है।
install-hint = नया वर्शन डाउनलोड करके जाँचता है और Plugged बंद होने पर इंस्टॉल करता है।
bad-version = रिलीज़ का वर्शन नंबर गलत लगता है
download-folder = डाउनलोड के लिए फ़ोल्डर नहीं बन सका
checksum-read = रिलीज़ के चेकसम पढ़े नहीं जा सके
checksum-failed = डाउनलोड का चेकसम मेल नहीं खाया, इसलिए इंस्टॉल नहीं किया गया
download-no-curl = डाउनलोड नहीं हो सका (curl उपलब्ध नहीं है)
download-failed = डाउनलोड विफल रहा। कनेक्शन जाँचकर फिर कोशिश करें।
download-read = डाउनलोड पढ़ा नहीं जा सका
update-folder = अपडेट के लिए फ़ोल्डर नहीं बन सका
update-no-tar = अपडेट अनपैक नहीं हो सका (tar उपलब्ध नहीं है)
unpack-failed = अपडेट अनपैक नहीं हो सका
make-runnable = अपडेट को चलने योग्य नहीं बनाया जा सका
dmg-open = डिस्क इमेज नहीं खुल सकी
dmg-copy = डिस्क इमेज से नया वर्शन कॉपी नहीं हो सका
checksum-missing = रिलीज़ में { $name } का चेकसम नहीं है

## Fleet

use-folder = यह फ़ोल्डर चुनें
unknown-time = समय अज्ञात
just-now = अभी-अभी
fleet-title = आपके सभी कंप्यूटर एक जगह
fleet-help = ऐसा फ़ोल्डर चुनें जहाँ हर कंप्यूटर पहुँच सके: नेटवर्क शेयर, NFS माउंट या Syncthing फ़ोल्डर। हर कंप्यूटर अपनी रिपोर्ट वहाँ रखता है, इस टैब से या किसी शेड्यूल किए टास्क में plugged report --json --to <folder> से, और यह टैब सबको दिखाता है, सबसे खराब पहले। न कोई सर्वर है, न खाता; जब तक आप वहाँ चालू न करें, किसी कंप्यूटर से कुछ बाहर नहीं जाता।
choose-folder = फ़ोल्डर चुनें
reading = पढ़ रहा है...
refresh = रीफ़्रेश
change-folder = फ़ोल्डर बदलें
fleet-share = इस कंप्यूटर की रिपोर्ट यहाँ रखें (कुछ भी लगाने या निकालने पर अपडेट होती है)
fleet-empty = इस फ़ोल्डर में अभी कोई रिपोर्ट नहीं है। ऊपर वाला बॉक्स यहाँ और हर कंप्यूटर पर चालू करें, या वहाँ plugged report --json --to <folder> चलाएँ।
ok = ठीक
fleet-no-issues = कोई समस्या नहीं।
minutes-ago = { $count } मिनट पहले
hours-ago = { $count } घंटे पहले
days-ago =
    { $count ->
        [one] { $count } दिन पहले
       *[other] { $count } दिन पहले
    }
count-problems =
    { $count ->
        [one] { $count } समस्या
       *[other] { $count } समस्याएँ
    }
count-warnings =
    { $count ->
        [one] { $count } चेतावनी
       *[other] { $count } चेतावनियाँ
    }
count-devices =
    { $count ->
        [one] { $count } डिवाइस
       *[other] { $count } डिवाइस
    }
reported-by = Plugged { $version } की रिपोर्ट

## Leftovers (Windows)

bluetooth-settings = Bluetooth सेटिंग
no-pairings = कोई नहीं। हर पेयर किया डिवाइस जुड़ा है, या कुछ पेयर नहीं है।
pairings-tip = Windows पेयरिंग तब तक रखता है जब तक आप उसे न हटाएँ। सेटिंग › Bluetooth और डिवाइस › डिवाइस में, डिवाइस का ⋯ मेनू खोलें › डिवाइस निकालें। फिर से इस्तेमाल करने के लिए दोबारा पेयर करें।
pairings-caution = कीबोर्ड और माउस। जो केवल स्लीप में है, हो सकता है वही आप इस्तेमाल करते हों, और उसे दोबारा पेयर करने के लिए टाइप या क्लिक करने का कोई और तरीका चाहिए।
never-connected = कभी नहीं जुड़ा
leftovers-help = जो Windows को याद है पर अब इस्तेमाल में नहीं है। Plugged कभी कुछ नहीं हटाता: कमांड कॉपी करके टर्मिनल (व्यवस्थापक) में चलाएँ, या डिवाइस प्रबंधक में दृश्य › छिपे हुए डिवाइस दिखाएँ चुनें, फिर राइट-क्लिक › डिवाइस की स्थापना रद्द करें। Bluetooth पेयरिंग सेटिंग से हटाई जाती हैं।
device-manager = डिवाइस प्रबंधक
reading-short = पढ़ रहा है
reading-busy = पढ़ रहा है…
ghosts-safe = USB स्टिक, फ़ोन, माउस, हेडसेट वगैरह। कोई वापस लगे तो Windows उसे फिर सेट कर लेता है।
ghosts-careful = इन्हें हटाने से कोई सेटिंग खो सकती है: नेटवर्क अडैप्टर का फ़िक्स्ड IP, ड्राइव लेटर, COM पोर्ट नंबर, प्रिंटर का सेटअप।
ghosts-leave = कंप्यूटर या Windows का हिस्सा। इन्हें न छेड़ें।
copy-all-commands = इन सबके कमांड कॉपी करें
copy-command = कमांड कॉपी करें
packages-safe = कोई डिवाइस इन्हें इस्तेमाल नहीं करता। बाद में ज़रूरत वाला कोई डिवाइस लगाएँ तो Windows Update या निर्माता का इंस्टॉलर इसे वापस ले आता है।
packages-careful = केवल वे डिवाइस इन्हें इस्तेमाल करते हैं जो जुड़े नहीं हैं। पहले उन डिवाइस को हटाएँ, या अगर वे वापस आएँगे तो पैकेज रहने दें।
packages-leave = इस्तेमाल में, या ऐसे तरीके से जुड़े जिसे Plugged नहीं देख सकता (एक्सटेंशन, ऑडियो इफ़ेक्ट, सिस्टम के हिस्से)। इस्तेमाल वाले पैकेज को pnputil वैसे भी नहीं हटाता।
unknown-maker = अज्ञात निर्माता
offline-pairings = पेयर किए Bluetooth डिवाइस जो जुड़े नहीं हैं ({ $count })
last-connected = आखिरी बार जुड़ा { $date }
offline-devices = डिवाइस जो जुड़े नहीं हैं ({ $count })
last-seen = आखिरी बार दिखा { $date }
driver-packages = ड्राइवर पैकेज ({ $count })
care-safe = हटाना सुरक्षित
care-caution = सावधानी से हटाएँ
care-leave = न छेड़ें
package-unused = कोई डिवाइस इस्तेमाल नहीं करता
package-offline =
    { $count ->
        [one] केवल { $count } डिवाइस, जो जुड़ा नहीं है
       *[other] केवल { $count } डिवाइस, जो जुड़े नहीं हैं
    }
package-used =
    { $count ->
        [one] { $count } जुड़ा डिवाइस इस्तेमाल कर रहा है
       *[other] { $count } जुड़े डिवाइस इस्तेमाल कर रहे हैं
    }

## Devices

running-at = गति
capable-of = अधिकतम
status = स्थिति
no-driver = ड्राइवर नहीं
device = डिवाइस
problem-code = कोड { $code }

## Filters

display = डिस्प्ले
memory = मेमोरी
problems = समस्याएँ
free-ports = खाली पोर्ट
filter-usb = USB पर लगे डिवाइस
filter-usbc = USB-C पोर्ट में लगे डिवाइस
filter-pcie = PCIe डिवाइस और स्लॉट: ग्राफ़िक्स कार्ड, NVMe ड्राइव, नेटवर्क कार्ड
filter-nvme = NVMe ड्राइव
filter-sata = SATA ड्राइव
filter-bluetooth = Bluetooth डिवाइस और रेडियो
filter-display = मॉनिटर और ग्राफ़िक्स
filter-memory = RAM मॉड्यूल
filter-system = CPU और BIOS या सिस्टम फ़र्मवेयर
filter-slow = केवल वे लिंक जो डिवाइस की क्षमता से धीमे चल रहे हैं
filter-problems = केवल वे डिवाइस जिनमें ड्राइवर गायब है, प्रॉब्लम कोड है या ड्रॉपआउट हुआ है
filter-free = USB पोर्ट, PCIe और M.2 स्लॉट और SATA पोर्ट जिनमें कुछ नहीं लगा
find-help = शब्द टाइप करें, या फ़ील्ड से छाँटें: bus:usb, kind:storage, is:slow, is:problem, is:removable, speed:<5g। आगे - लगाने पर वे हट जाते हैं: -bus:bluetooth
find-placeholder = डिवाइस, पोर्ट या समस्या खोजें
clear-esc = साफ़ करें  Esc
show-panel = विवरण पैनल दिखाएँ  Ctrl+D
hide-panel = विवरण पैनल छिपाएँ  Ctrl+D
details = विवरण
back-to-devices = डिवाइस पर वापस जाएँ  Esc
more-views = और व्यू
filter-tip = केवल कुछ कनेक्शन या स्थितियाँ दिखाएँ
filter = फ़िल्टर
connection-filter = कनेक्शन: इनमें से कोई भी दिखाएँ
state-filter = स्थिति: केवल वे डिवाइस जो
instead-of-devices = डिवाइस के बजाय
clear-filters = फ़िल्टर हटाएँ
range-count = { $total } में से { $shown }
show-view = { $view } यहाँ दिखाएँ
remove-filter = { $filter } फ़िल्टर हटाएँ

## Main window

disconnected-tip = जुड़ा नहीं
click-details = विवरण के लिए क्लिक करें
kpi-slow = क्षमता से धीमे चल रहे डिवाइस · पहला देखने के लिए क्लिक करें
kpi-dropout = आज अपने-आप डिस्कनेक्ट हुई ड्राइव · देखने के लिए क्लिक करें
kpi-driver = गायब ड्राइवर और वे डिवाइस जिनमें सिस्टम समस्या बताता है · पहला देखने के लिए क्लिक करें
kpi-no-drivers = गायब ड्राइवर और वे डिवाइस जिनमें सिस्टम समस्या बताता है · कोई नहीं
reading-devices = डिवाइस पढ़े जा रहे हैं…
nothing-here = इस सिस्टम पर अभी दिखाने को कुछ नहीं
more = और
more-connections = और कनेक्शन
cards-tip = कार्ड  Ctrl+1
table-tip = तालिका  Ctrl+2
board-tip = बोर्ड: लेन, स्लॉट और क्या कहाँ लगा है  Ctrl+3
tree-tip = ट्री: कंट्रोलर, पोर्ट, डिवाइस  Ctrl+4
scan-tip = हार्डवेयर बदलाव स्कैन करें  F5
scanning = स्कैन जारी
scan = स्कैन
restart-update = अपडेट के लिए रीस्टार्ट
update = अपडेट
settings-tip = सेटिंग  Ctrl+,
theme-system-tip = गहरा या हल्का (अभी सिस्टम के अनुसार)  Ctrl+Shift+L
theme-tip = गहरा या हल्का  Ctrl+Shift+L
no-speeds = किसी लिंक की गति नहीं बताई गई
none = कोई नहीं
today-short = आज
all-fine = सब ठीक
nothing-connected = कुछ नहीं लगा
nothing-matches = इन फ़िल्टर से कुछ मेल नहीं खाता।
off-short = बंद
bus = बस
port = पोर्ट
off = बंद
everything-ok = कोई समस्या नहीं। सब कुछ अपनी पूरी गति से चल रहा है।
no-matching-issues = खोज बॉक्स या फ़िल्टर से कोई समस्या मेल नहीं खाती।
copy-message = संदेश कॉपी करें
copy-advice = संदेश और सलाह कॉपी करें
new-issues = { $count } नई समस्याएँ
safe-to-unplug = { $name } को अब निकाला जा सकता है।
running-of = { $capable } में से { $running } पर चल रहा है
running = { $speed } पर चल रहा है
reachable-ports = { $port } · हाथ की पहुँच वाले खाली पोर्ट
click-issue = { $title } · देखने के लिए क्लिक करें
full-speed = पूरी गति
slow-links = धीमे लिंक
dropouts = ड्रॉपआउट
drivers = ड्राइवर
kpi-devices = अभी जुड़े डिवाइस और वे पोर्ट जिन पर वे हैं
kpi-full = डिवाइस की सबसे तेज़ गति पर चल रहे लिंक
kpi-no-slow = क्षमता से धीमे चल रहे डिवाइस · अभी कोई नहीं
kpi-no-dropouts = आज अपने-आप डिस्कनेक्ट हुई ड्राइव · कोई नहीं
update-ready-tip = Plugged { $version } तैयार है: अभी रीस्टार्ट करें, वरना Plugged बंद होने पर इंस्टॉल होगा
update-out-tip = Plugged { $version } आ गया है: देखें नया क्या है
count-ports =
    { $count ->
        [one] { $count } पोर्ट
       *[other] { $count } पोर्ट
    }
nothing-found = “{ $query }” से कुछ मेल नहीं खाता।

## Device details

select-device = यह कैसे जुड़ा है, देखने के लिए कोई डिवाइस चुनें।
rename-help = Enter सहेजता है, Esc रद्द करता है। खाली छोड़ने पर मॉडल का नाम लौट आता है।
rename-tip = नाम बदलें (केवल Plugged में, इस कंप्यूटर पर)
paired-not-connected = पेयर है, पर अभी जुड़ा नहीं।
lanes-from = लेन कहाँ से
slot = स्लॉट
health = सेहत
type = प्रकार
temperature = तापमान
used-for = उपयोग
link = लिंक
interface = इंटरफ़ेस
signal = सिग्नल
errors = त्रुटियाँ
standard = स्टैंडर्ड
polling = पोलिंग
removable = रिमूवेबल
yes = हाँ
vendor = वेंडर
maker = निर्माता
driver = ड्राइवर
version-label = वर्शन
date = तारीख
provider = प्रदाता
none-installed = इंस्टॉल नहीं
battery = बैटरी
last-known = आखिरी ज्ञात
search-online-tip = ऑनलाइन खोजें  Ctrl+Shift+G
choose-engine = सर्च इंजन चुनें
eject-tip = “हार्डवेयर सुरक्षित रूप से निकालें” की तरह, सिस्टम से लिखना पूरा करके ड्राइव छोड़ने को कहता है
ejecting = निकाल रहा है…
safe-eject = सुरक्षित निकालें
copy-id = ID कॉपी करें
system-information = सिस्टम जानकारी
windows-system-tip = सिस्टम जानकारी खोलता है, जो बोर्ड, प्रोसेसर और BIOS पर Windows की अपनी रिपोर्ट है
properties = गुण
device-properties-tip = डिवाइस प्रबंधक से इस डिवाइस के गुण खोलता है: ड्राइवर, इवेंट और सेटिंग
mac-system-tip = सिस्टम जानकारी खोलता है, जो macOS की अपनी हार्डवेयर रिपोर्ट है
copy-all = सब कॉपी करें
wear = घिसाव
wear-percent = निर्धारित आयु का { $wear } %
link-errors = { $received } आने में, { $sent } जाने में
power = पावर
power-request = { $current } mA माँगता है
kind = किस्म
search-online = ऑनलाइन खोजें · { $engine }
searches-for = “{ $query }” खोजता है।
copy-version-tip = वर्शन कॉपी करें  Ctrl+Shift+C
copy-name-tip = नाम कॉपी करें  Ctrl+Shift+C
copy-hardware-id-tip = हार्डवेयर ID कॉपी करें  Ctrl+Shift+C
copy-part-tip = पार्ट नंबर कॉपी करें  Ctrl+Shift+C
copy-device-id-tip = डिवाइस ID कॉपी करें  Ctrl+Shift+C
copy-id-tip = ID कॉपी करें  Ctrl+Shift+C
raw-properties = रॉ प्रॉपर्टी ({ $count })

## Export and status bar

export-md-note = पढ़ने या पेस्ट करने के लिए
export-json-note = हर विवरण
export-csv-note = स्प्रेडशीट के लिए
export-tip = हर डिवाइस और समस्या की रिपोर्ट सहेजें
export-ids = सीरियल नंबर शामिल करें
export-ids-tip = केवल JSON: सिस्टम के डिवाइस ID और मूल गुण जोड़ता है, जिनमें सीरियल नंबर हो सकते हैं
export = एक्सपोर्ट
scanning-busy = स्कैन हो रहा है…
live-tip = लाइव: कुछ लगाने या निकालने पर सिस्टम Plugged को बताता है
manual-tip = मैनुअल: इस सिस्टम ने Plugged को बदलावों पर नज़र नहीं रखने दी, इसलिए कुछ लगाने के बाद स्कैन (F5) दबाएँ
live = लाइव
manual = मैनुअल
saved = सहेजा गया { $path }
save-error = { $path } सहेजा नहीं जा सका: { $error }
scanned = स्कैन { $time } · { $count ->
        [one] { $count } बदलाव
       *[other] { $count } बदलाव
    }
last-scan = पिछला स्कैन { $time }
not-reported-count =
    { $count ->
        [one] { $count } जानकारी नहीं मिली
       *[other] { $count } जानकारियाँ नहीं मिलीं
    }
report-title = Plugged रिपोर्ट

## Connections

all = सभी
issues = समस्याएँ
log = लॉग
leftovers = अवशेष
not-connected = जुड़ा नहीं
built-in-audio = बिल्ट-इन ऑडियो
built-in = { $bus } · बिल्ट इन
count-connected = { $count } जुड़े
count-displays =
    { $count ->
        [one] { $count } डिस्प्ले
       *[other] { $count } डिस्प्ले
    }
free-usb =
    { $count ->
        [one] { $count } खाली { $port } पोर्ट
       *[other] { $count } खाली { $port } पोर्ट
    }
free-slot = फ़र्मवेयर के अनुसार { $slot } खाली है
free-slot-source = फ़र्मवेयर के अनुसार { $slot } खाली है · { $source }
free-sata = { $chip } में { $ports } SATA पोर्ट हैं और { $used ->
        [one] { $used } ड्राइव उनका इस्तेमाल कर रही है
       *[other] { $used } ड्राइव उनका इस्तेमाल कर रही हैं
    }। बोर्ड पर चिप से कम पोर्ट निकाले गए हो सकते हैं।

## Snapshot field names and device classes

storage = स्टोरेज
audio = ऑडियो
network = नेटवर्क
other = अन्य
input = इनपुट
video-capture = वीडियो कैप्चर
unknown = अज्ञात
hardware-id = हार्डवेयर ID
model = मॉडल
part-number = पार्ट नंबर
size = आकार
bank = बैंक
socket = सॉकेट
cores = कोर
performance-cores = परफ़ॉर्मेंस कोर
efficiency-cores = एफ़िशिएंसी कोर
threads = थ्रेड
base-clock = बेस क्लॉक
max-clock = अधिकतम क्लॉक
clock-speed = क्लॉक स्पीड
cache-l1 = L1 कैश
cache-l2 = L2 कैश
cache-l3 = L3 कैश
firmware = फ़र्मवेयर
release-date = रिलीज़ तारीख
revision = रिवीज़न
chipset = चिपसेट
chipset-link = चिपसेट लिंक
expansion-slots = एक्सपेंशन स्लॉट
mode = मोड
modules = मॉड्यूल
internal-link = आंतरिक लिंक
slot-link = स्लॉट से लिंक
slot-link-unknown = इस कार्ड के लिए Windows ने नहीं बताया
built-in-label = बिल्ट इन
left-battery = बाईं बैटरी
right-battery = दाईं बैटरी
case-battery = केस बैटरी
computer = कंप्यूटर
phone = फ़ोन
access-point = नेटवर्क एक्सेस पॉइंट
headset = हेडसेट
speaker = स्पीकर
headphones = हेडफ़ोन
car-audio = कार ऑडियो
portable-audio = पोर्टेबल ऑडियो
video-device = वीडियो डिवाइस
audio-device = ऑडियो डिवाइस
keyboard = कीबोर्ड
mouse = माउस
keyboard-mouse = कीबोर्ड और माउस
game-controller = गेम कंट्रोलर
tablet = ड्रॉइंग टैबलेट
remote-control = रिमोट कंट्रोल
input-device = इनपुट डिवाइस
printer-camera = प्रिंटर या कैमरा
wearable = वियरेबल
toy = खिलौना
health-device = हेल्थ डिवाइस
instance-id = इंस्टेंस ID
class = क्लास
enumerator = एन्यूमरेटर
service = सर्विस
location = स्थान
pcie-link = PCIe लिंक
interfaces = इंटरफ़ेस
bluetooth-classic = Bluetooth Classic

## Board

this-computer = यह कंप्यूटर
lane-map = लेन मैप
lane-map-tip = किन डिवाइस को CPU से लेन मिलती है और कौन चिपसेट का लिंक साझा करते हैं
placement = स्थान
placement-tip = बैक पैनल, फ़्रंट पैनल या बोर्ड पर
drawing = चित्र
drawing-tip = आपके स्लॉट और डिवाइस के साथ एक सामान्य बोर्ड का चित्र
no-lane-info = यह सिस्टम नहीं बताता कि PCIe लेन कहाँ से आती हैं। स्थान फिर भी काम करता है।
cpu-lanes = CPU लेन
no-chipset-link = इस सिस्टम पर CPU से चिपसेट का लिंक नहीं बताया जाता।
processor = प्रोसेसर
via-chipset = चिपसेट से होकर
memory-direct = मेमोरी CPU से सीधे बात करती है, PCIe लेन से नहीं
lanes = लेन
back-empty = बैक पैनल पर कुछ नहीं।
back-guess = डिवाइस के प्रकार से अनुमान। सुधारने के लिए डिवाइस चुनें।
front-empty = अभी कुछ फ़्रंट के रूप में चिह्नित नहीं। कोई डिवाइस चुनें और फ़्रंट चुनें।
placement-saved = आपने तय किया। इस कंप्यूटर पर सहेजा गया।
placement-board = स्लॉट, M.2, मेमोरी और आंतरिक हेडर।
where-connected = यह कहाँ लगा है?
placement-windows = अनुमान: Windows ज़्यादातर पोर्ट को पीछे का बताता है, अंदरूनी पोर्ट को भी।
placement-guess = सिस्टम की जानकारी से अनुमान। गलत हो तो सही विकल्प चुनें।
no-board = फ़र्मवेयर इस बोर्ड का विवरण नहीं देता, इसलिए बनाने को कुछ नहीं है।
back-panel = बैक पैनल
memory-unknown = मेमोरी: नहीं बताई गई
used-chipset = इस्तेमाल में, चिपसेट लेन पर
in-use = इस्तेमाल में
free = खाली
no-sata-drives = SATA: कोई ड्राइव नहीं
unknown-link = लिंक नहीं बताया गया
front-tip = जिन डिवाइस को आपने फ़्रंट पैनल चिह्नित किया। किसी डिवाइस को यहाँ लाने के लिए उसे चुनें और फ़्रंट चुनें।
lanes-cpu = CPU से लेन
lanes-chipset = चिपसेट से लेन
below-best = अपनी सबसे तेज़ गति से कम पर
drawing-note = स्लॉट, पोर्ट और लेन फ़र्मवेयर और PCI ट्री से आते हैं; उनकी जगहें एक सामान्य ATX लेआउट के अनुसार हैं, आपके ठीक बोर्ड के अनुसार नहीं।
front-panel = फ़्रंट पैनल
on-board = बोर्ड पर
back = बैक
front = फ़्रंट
lanes-of = { $total } में से x{ $used }
details-sentence = विवरण के लिए क्लिक करें।
chipset-name = { $name } चिपसेट
chipset-lanes = चिपसेट तक x{ $width }
lanes-used = { $count } इस्तेमाल में
chipset-shared = { count-devices }{ $other ->
        [0] { "" }
       *[other] { " " }और चिपसेट के USB व SATA पर { $other }
    } · CPU तक एक { $link } लिंक, कुल लगभग { $speed } GB/s।
chipset-limit = चिपसेट के पीछे के डिवाइस मिलकर x{ $requested } इस्तेमाल कर सकते हैं, पर CPU तक उसका लिंक x{ $width } है। जब कई एक साथ व्यस्त हों, तो वे एक-दूसरे को धीमा करते हैं।
lane-demand = x{ $width } लिंक पर x{ $requested } की माँग
lane-capacity = x{ $width } में से x{ $requested }
cpu-lanes-used =
    { $count ->
        [one] { $count } लेन इस्तेमाल में
       *[other] { $count } लेन इस्तेमाल में
    }
cpu-link = CPU तक x{ $width } लिंक
usb-cpu = CPU के USB कंट्रोलर पर { count-devices }
usb-chipset = चिपसेट के USB कंट्रोलर पर { count-devices }
count-drives =
    { $count ->
        [one] { $count } ड्राइव
       *[other] { $count } ड्राइव
    }
chipset-shared-lanes = चिपसेट तक x{ $width }, जिसे { count-devices } साझा करते हैं और x{ $requested } माँगते हैं
chipset-overview = चिपसेट x{ $width }, { $count } के बीच साझा
wireless-count =
    { $count ->
        [one] { $count } Bluetooth डिवाइस बिना केबल के जुड़ा है।
       *[other] { $count } Bluetooth डिवाइस बिना केबल के जुड़े हैं।
    }
plugged-back = बैक पैनल पर लगा
plugged-front = फ़्रंट पैनल पर लगा
plugged-board = बोर्ड पर लगा
more-devices = { $count } और
count-free-ports =
    { $count ->
        [one] { $count } पोर्ट खाली
       *[other] { $count } पोर्ट खाली
    }
cpu-targets = { $cpu } · { count-devices } और चिपसेट को लेन
memory-usage = { $total } में से { $used } मेमोरी स्लॉट इस्तेमाल में: { $modules }
slot-tip = { $name } · { $kind } x{ $width } स्लॉट · { $description }
chipset-devices = { $name } चिपसेट · CPU तक { $link } · पीछे { $count ->
        [one] { $count } PCIe डिवाइस
       *[other] { $count } PCIe डिवाइस
    }
front-count = फ़्रंट पैनल: { $count }

## Issues

dropout = ड्रॉपआउट
speed = गति
missing-driver-help = कोई ड्राइवर इंस्टॉल नहीं है। ड्राइवर ढूँढने के लिए हार्डवेयर ID खोजें।
slow-memory-help = मेमोरी अपनी रेटेड गति से कम पर चल रही है। ज़्यादा मॉड्यूल लगाने पर कुछ बोर्ड गति घटा देते हैं; वरना BIOS में मेमोरी सेटिंग (XMP या EXPO) जाँचें।
slow-chipset-help = स्लॉट इसे उतनी लेन नहीं देता जितनी यह इस्तेमाल कर सकता है, और यह चिपसेट के पीछे है, इसलिए CPU तक चिपसेट का एकमात्र लिंक भी वहाँ के हर दूसरे डिवाइस के साथ साझा करता है। CPU से सीधे जुड़ा स्लॉट इसे सारी लेन देगा: कौन-से स्लॉट ऐसे हैं, यह मदरबोर्ड के मैनुअल में देखें।
slow-pcie-help = स्लॉट इसे उतनी लेन नहीं देता जितनी यह इस्तेमाल कर सकता है। कई बोर्ड कुछ M.2 और PCIe स्लॉट को x1 या x2 पर जोड़ते हैं, या स्लॉट के बीच लेन बाँटते हैं: पूरी गति वाले स्लॉट के लिए मदरबोर्ड का मैनुअल देखें।
slow-generation-help = इसे सारी लेन मिली हैं, पर पुरानी PCIe पीढ़ी पर ({ $capable } के बजाय { $running })। या तो स्लॉट पुराने प्रकार का है, जो चिपसेट के पीछे के स्लॉट में आम है, या लिंक जितना होना चाहिए उससे धीमा बना। तेज़ स्लॉट के लिए मदरबोर्ड का मैनुअल देखें; अगर इसी स्लॉट को तेज़ होना चाहिए, तो डिवाइस निकालकर दोबारा लगाएँ और BIOS में स्लॉट की PCIe गति देखें।
slow-port-help = सीमा पोर्ट या स्लॉट की है। कोई तेज़ पोर्ट या स्लॉट आज़माएँ।
slow-hub-help = पोर्ट और डिवाइस के बीच एक धीमा हब है। इसे सीधे कंप्यूटर में लगाएँ।
slow-cable-help = पोर्ट इससे तेज़ गति देता है, इसलिए रुकावट शायद केबल या अडैप्टर है।
slow-other-help = कंप्यूटर और डिवाइस के बीच की कोई चीज़ लिंक को डिवाइस की क्षमता से धीमा रख रही है।
issue-hardware-id = हार्डवेयर ID: { $id }
issue-device = डिवाइस: { $model }
ratio-gbps = { $capable } Gbps में से { $running }
ratio-pcie = { $capable } के बजाय { $running }
ratio = { $capable } में से { $running }
dropout-times =
    { $count ->
        [1] एक बार
       *[other] { $count } बार
    }
issue-dropout = { $device }: आज { dropout-times } कनेक्शन टूटा
dropout-help = आज { dropout-times } कनेक्शन टूटा, आखिरी बार { $gap } सेकंड बाद लौटा। अक्सर वजह ढीली केबल, घिसा पोर्ट या पर्याप्त पावर न दे पाने वाला पोर्ट होती है।
issue-driver = { $device }: ड्राइवर नहीं है
issue-problem = { $device }: समस्या बता रहा है (कोड { $code })
problem-part-help = Windows इस डिवाइस के एक हिस्से, { $part }, पर प्रॉब्लम कोड { $code } बता रहा है; बाकी सामान्य रूप से काम कर सकता है। विवरण के लिए डिवाइस प्रबंधक खोलें।
problem-help = Windows प्रॉब्लम कोड { $code } बता रहा है। विवरण के लिए डिवाइस प्रबंधक खोलें।
issue-speed = { $device }: गति { $ratio }
slow-refresh-help = इस रिज़ॉल्यूशन पर डिस्प्ले एक सेकंड में { $maximum } बार रीफ़्रेश हो सकता है, पर { $running } पर सेट है। डिस्प्ले सेटिंग में { $capable } चुनें (Windows: सेटिंग › सिस्टम › प्रदर्शन › उन्नत प्रदर्शन; macOS: सिस्टम सेटिंग्स › डिस्प्ले)। लैपटॉप बैटरी पर पावर बचाने के लिए इसे घटा सकते हैं। अगर ऊँची दर विकल्पों में न हो, तो रुकावट केबल या पोर्ट है।

## Drive health

healthy = ठीक
warning = चेतावनी
failing = खराब हो रही
not-reported = नहीं बताया गया
failing-help = ड्राइव खुद बता रही है कि वह खराब हो रही है। उसमें से ज़रूरी चीज़ें अभी कॉपी करें, फिर उसे बदलें।
health-help = ड्राइव खुद में एक समस्या बता रही है (घिसाव, स्पेयर ब्लॉक या त्रुटियाँ)। पक्का करें कि बैकअप है और उसे बदलने की योजना बनाएँ।
worn-help = SSD एक तय मात्रा में लिखने के लिए रेट की जाती हैं। 100 % के पार भी कई चलती रहती हैं, पर पक्का करें कि बैकअप है।
hot-help = गर्म ड्राइव खुद को धीमा कर लेती हैं। M.2 ड्राइव पर हीटसिंक या उस पर ज़्यादा हवा से मदद मिलती है।
issue-failing = { $device }: बता रहा है कि वह खराब हो रहा है
issue-health = { $device }: सेहत की चेतावनी दे रहा है
issue-wear = { $device }: निर्धारित आयु का { $percent } % इस्तेमाल हो चुका है
issue-hot = { $device }: गर्म चल रहा है ({ $temperature } °C)

## Network links

no-link = केबल या लिंक नहीं
full-duplex = फ़ुल डुप्लेक्स
half-duplex = हाफ़ डुप्लेक्स
ethernet-min = वायर्ड अडैप्टर कम से कम 1 Gbps देते हैं
gigabit-help = अगर आपका राउटर या स्विच केवल 1 Gbps देता है, तो यह सामान्य है: लिंक धीमे सिरे की गति पर चलता है। अगर दूसरा सिरा भी तेज़ है, तो केबल (2.5 Gbps के लिए Cat 5e या बेहतर, 5 और 10 Gbps के लिए Cat 6) और पोर्ट की गति सेटिंग जाँचें।
network-speed-help = लिंक अडैप्टर की क्षमता से धीमा बना। आम कारण: खराब केबल या प्लग, पुरानी केबल जिसमें चार में से केवल दो जोड़े जुड़े हों (Cat 5 या चपटी केबल), धीमा या तय गति पर सेट स्विच या राउटर पोर्ट, या खराब जोड़ वाली लंबी लाइन। दूसरी केबल और दूसरा पोर्ट आज़माएँ; गति बदल जाए, तो वही कारण था।
half-duplex-help = हाफ़ डुप्लेक्स का मतलब है कि लिंक एक साथ भेज और पा नहीं सकता, और टकराव उसे धीमा करते हैं। ऐसा तब होता है जब एक सिरा तय गति पर सेट हो और दूसरा नेगोशिएट करे। अडैप्टर और स्विच पोर्ट दोनों को ऑटोमैटिक पर रखें, या केबल बदलें।
wifi-errors-help = Wi-Fi फ़्रेम विफल हो रहे हैं: इंटरफ़ेरेंस, दूरी या भीड़ वाला चैनल। एक्सेस पॉइंट के पास जाना, या उसे कम भीड़ वाले चैनल पर रखना, आम तौर पर मदद करता है।
wired-errors-help = पैकेट खराब होकर पहुँच रहे हैं (गलत चेकसम, छोटे फ़्रेम)। वायर्ड लिंक पर लगभग हमेशा वजह केबल, प्लग या दूसरे सिरे का पोर्ट होता है: पहले दूसरी केबल आज़माएँ, फिर स्विच का दूसरा पोर्ट।
weak-wifi-help = कमज़ोर सिग्नल का मतलब है कम गति और कनेक्शन टूटना। एक्सेस पॉइंट या मेश नोड के पास जाएँ, या धातु और मोटी दीवारों से दूर रहें; एक जगह रहने वाले कंप्यूटर के लिए वायर्ड कनेक्शन ज़्यादा स्थिर होता है।
channel = चैनल { $channel }
adapter-capable = यह { $speed } दे सकता है
issue-network = { $device }: लिंक गति { $speed } ({ $capability })
issue-half-duplex = { $device }: हाफ़ डुप्लेक्स पर चल रहा है
issue-link-errors = { $device }: लिंक पर { $errors } त्रुटियाँ हैं
issue-weak-wifi = { $device }: Wi-Fi सिग्नल कमज़ोर है

## Speed notes

integrated-graphics = CPU के अंदर बना है। इसका PCIe लिंक CPU का अपना अंदरूनी कनेक्शन है: यह न कोई स्लॉट लेता है, न आपके ग्राफ़िक्स कार्ड और ड्राइव वाली कोई लेन।
graphics-cards = ग्राफ़िक्स कार्ड
network-adapters = Wi-Fi और नेटवर्क अडैप्टर
some-devices = कुछ डिवाइस
wifi-lanes-note = अपनी { $capable } समर्थित PCIe लेन में से { $running } पर चल रहा है। M.2 Wi-Fi सॉकेट में आम तौर पर एक लेन होती है, और PCIe 3.0 या नए पर एक लेन लगभग 7.9 Gbps ले जाती है, जो Wi-Fi की वास्तविक गति से ज़्यादा है। कुछ ठीक करने की ज़रूरत नहीं।
network-lanes-note = { $running } पर चल रहा है, जो समर्थित { $capable } से कम है। फिर भी इससे लगभग { $carries } Gbps गुज़रता है, जो { $needs } नेटवर्क पोर्ट के लिए काफ़ी है। जब तक कार्ड के कई पोर्ट एक साथ व्यस्त न हों, कुछ ठीक करने की ज़रूरत नहीं।
laptop-link-note = { $running } पर चल रहा है; डिवाइस खुद { $capable } तक समर्थन करता है। लैपटॉप में यह लिंक कैसे जुड़ा हो, यह निर्माता तय करता है, इसलिए इसे ले जाने के लिए कोई दूसरा स्लॉट नहीं है। कुछ ठीक करने की ज़रूरत नहीं।
older-slot-note = { $running } पर चल रहा है; यह { $capable } तक समर्थन करता है। स्लॉट PCIe { $slot }.0 हो तो यह सामान्य है। अगर मदरबोर्ड में PCIe { $best }.0 स्लॉट भी है, तो उसका मैनुअल बताता है कि कौन-सा है।
idle-note = अभी PCIe { $running }.0 पर चल रहा है और { $capable }.0 तक जा सकता है। काम कम होने पर पावर बचाने के लिए { $devices } अपनी लिंक गति घटा देते हैं, और लोड पड़ने पर फिर बढ़ाते हैं। कुछ ठीक करने की ज़रूरत नहीं।
idle-lanes-note = अभी { $running } पर चल रहा है और { $capable } तक जा सकता है। काम कम होने पर ग्राफ़िक्स कार्ड अपनी लिंक गति घटा सकते हैं और कम लेन इस्तेमाल कर सकते हैं, और लोड पड़ने पर फिर बढ़ाते हैं। जाँचने के लिए कोई गेम या 3D ऐप चलते समय F5 दबाएँ: अगर तब भी x{ $lanes } रहे, तो स्लॉट कार्ड की क्षमता से कम लेन दे रहा है।
memory-rated-note = { $running } MT/s पर चल रही है, जो { $generation } की बेस गति है, पर इसके पार्ट नंबर ({ $part }) के अनुसार यह { $rated } MT/s के लिए रेटेड है। रेटेड गति पर चलाने के लिए BIOS में मेमोरी प्रोफ़ाइल (XMP, या AMD बोर्ड पर EXPO) चालू करें।
memory-base-note = { $running } MT/s पर चल रही है, जो { $generation } की बेस गति है। कई किट की रेटिंग ज़्यादा होती है: लेबल पर लिखा होता है, जैसे { $generation }-{ $example }। अगर आपकी ऐसी है, तो BIOS में मेमोरी प्रोफ़ाइल (XMP, या AMD बोर्ड पर EXPO) चालू करें। लैपटॉप और कुछ बोर्ड में यह विकल्प नहीं होता।
usb-low = USB 1.1 · Low Speed
usb-full = USB 1.1 · Full Speed
usb-high = USB 2.0 · High Speed
transfer-rate = { $speed } GT/s प्रति लेन
memory-clock = { $clock } MHz मेमोरी क्लॉक
refresh-rate =
    { $count ->
        [one] एक सेकंड में { $count } रीफ़्रेश
       *[other] एक सेकंड में { $count } रीफ़्रेश
    }

## System

motherboard = मदरबोर्ड
count-cores =
    { $count ->
        [one] { $count } कोर
       *[other] { $count } कोर
    }
count-threads =
    { $count ->
        [one] { $count } थ्रेड
       *[other] { $count } थ्रेड
    }
cpu-socket = CPU सॉकेट · { $socket }
cpu-processor = प्रोसेसर · { $socket }
count-slots =
    { $count ->
        [one] { $count } स्लॉट
       *[other] { $count } स्लॉट
    }
memory-unreported = मेमोरी मॉड्यूल: फ़र्मवेयर ने नहीं बताए।
unnamed-slot = स्लॉट
onboard-audio = ऑनबोर्ड ऑडियो · USB
onboard-audio-tip = मदरबोर्ड की साउंड चिप, जो एक अंदरूनी USB पोर्ट से जुड़ी है
built-in-cpu = CPU के अंदर बना
internal-no-lanes = आंतरिक लिंक · स्लॉट की लेन नहीं लेता
memory-spec = { $kind } · { $total } में से { $used } स्लॉट · { $size } GB
memory-channels = { $count ->
        [one] { $count } चैनल
       *[other] { $count } चैनल
    } · ~{ $bandwidth } GB/s

## Ports and devices

usb-hub = USB हब
internal-usb = आंतरिक USB
usb2-hub = USB 2.0 हब
serial-part = इसका सीरियल पोर्ट
hid-part = इसका HID इंटरफ़ेस
audio-part = इसका ऑडियो हिस्सा
usb-part = इसका USB इंटरफ़ेस
sata-controller = SATA कंट्रोलर
display-outputs = डिस्प्ले आउटपुट
controller-number = कंट्रोलर { $number }
port-name = { $bus } · पोर्ट { $number }
radio-on = Bluetooth रेडियो · { $transport } पर
device-part = इसका { $class } हिस्सा
via = { $speed } · { $receiver } के ज़रिए
gpu-outputs = { $gpu } आउटपुट
hub = हब
internal-display = बिल्ट-इन डिस्प्ले
internal = बिल्ट-इन
radio = Bluetooth रेडियो
bus-number = बस { $number }
unnamed-usb = USB डिवाइस { $id }
unnamed-pci = PCI डिवाइस { $id }
memory-gb = { $size } GB मेमोरी
graphics = ग्राफ़िक्स
network-adapter = नेटवर्क अडैप्टर
internal-drive = बिल्ट-इन ड्राइव
drive = ड्राइव
internal-ssd = बिल्ट-इन SSD
external-display = बाहरी डिस्प्ले
system-firmware = सिस्टम फ़र्मवेयर
unified-memory = यूनिफ़ाइड मेमोरी
usb-bus-number = USB बस { $number }
drive-on = { $bus } ड्राइव
usb-storage = { $speed } · USB स्टोरेज
radio-chip = Bluetooth रेडियो · { $chip }

## Safe eject and probe errors

eject-disconnected = डिवाइस अब जुड़ा नहीं है
eject-in-use = Windows इसे निकाल नहीं सका: कोई चीज़ अभी इसका इस्तेमाल कर रही है। इस पर खुली फ़ाइलें या विंडो बंद करके फिर कोशिश करें।
eject-in-use-by = Windows इसे निकाल नहीं सका: यह इस्तेमाल में है ({ $app })। इस पर खुली फ़ाइलें या विंडो बंद करके फिर कोशिश करें।
eject-windows = Windows इसे निकाल नहीं सका (त्रुटि { $code })
eject-mac = macOS इसे निकाल नहीं सका: { $error }
eject-linux = इसे निकाला नहीं जा सका: { $error }
health-admin = तापमान, घिसाव और इस्तेमाल के घंटे: Windows इन्हें केवल व्यवस्थापकों को दिखाता है
packages-read = ड्राइवर स्टोर की पैकेज सूची पढ़ी नहीं जा सकी
unsupported-system = Plugged डिवाइस को Windows, macOS और Linux पर पढ़ता है; यह सिस्टम समर्थित नहीं है।
not-ejectable-disk = यह ऐसी डिस्क नहीं जिसे Plugged निकाल सके
diskutil-missing = diskutil उपलब्ध नहीं है
eject-unsupported = इस सिस्टम पर सुरक्षित निकालना उपलब्ध नहीं है
not-ejectable-drive = यह ऐसी ड्राइव नहीं जिसे Plugged निकाल सके
udisks-missing = सुरक्षित निकालने के लिए udisks (udisksctl) चाहिए, जो इंस्टॉल नहीं है
bluez-note = पेयर किए गए Bluetooth डिवाइस नहीं दिख रहे: Bluetooth सेवा (BlueZ) जवाब नहीं दे रही।
memory-root = पढ़ने के लिए root चाहिए (sudo plugged list)
usb-root = USB डिवाइस की अधिकतम गति उनके USB वर्शन से अनुमानित है: सटीक पढ़ने के लिए root चाहिए (sudo plugged)।
health-root = ड्राइव की सेहत रिपोर्ट के लिए root चाहिए: sudo smartctl -a
mac-no-bluetooth = Bluetooth डिवाइस: सिस्टम जानकारी ने कोई Bluetooth रिपोर्ट नहीं दी।
mac-unreported = macOS ने नहीं बताया

faster-port-help = { $here } इसे { $running } पर चला रहा है। { $free } खाली है और { $speed } दे सकता है: इसे वहाँ लगाएँ। ड्राइव हो तो पहले उसे सुरक्षित निकालें।
issue-hub-power = { $device }: इसके डिवाइस { $asks } mA माँग सकते हैं, लेकिन इसे { $gets } mA मिलता है
hub-power-help = इस हब की अपनी पावर सप्लाई नहीं है, इसलिए इससे जुड़ी हर चीज़ एक ही पोर्ट की बिजली बाँटती है। सब एक साथ बिजली लें तो डिवाइस डिस्कनेक्ट हो सकते हैं। अपनी पावर सप्लाई वाला हब इस्तेमाल करें, या ड्राइव या चार्जर को सीधे कंप्यूटर में लगाएँ।
rear-usb = पीछे का USB
front-usb = आगे का USB
port-name-c = { $bus } · USB-C पोर्ट { $number }
port-short = पोर्ट { $number }
port-short-c = USB-C पोर्ट { $number }
startup = स्टार्टअप
settings-startup = सेटिंग: स्टार्टअप
start-at-login = साइन इन करने पर शुरू करें
start-at-login-help = बिना विंडो के ट्रे में खुलता है: विंडो देखने के लिए आइकन पर क्लिक करें। विंडो बंद करने पर Plugged बंद हो जाता है।
start-at-login-error = इसे बदला नहीं जा सका: { $error }
startup-store = यह कॉपी खुद को साइन-इन ऐप्स में नहीं जोड़ सकती। इसे अपने सिस्टम की स्टार्टअप सेटिंग में चालू करें।
live-stats = लाइव आँकड़े
settings-live-stats = सेटिंग्स: लाइव आँकड़े
stats-show = टास्कबार में लाइव आँकड़े दिखाएँ
stats-help = फ़ुल-स्क्रीन ऐप के पीछे छिप जाता है और तब पढ़ना रोक देता है। चालू रहने पर, विंडो बंद करने से Plugged ट्रे में बना रहता है।
stats-items-help = बदलने के लिए किसी मान पर क्लिक करें, हटाने के लिए खींचें। ग्राफ़िक्स मानों के लिए NVIDIA कार्ड चाहिए।
stats-upload = अपलोड
stats-download = डाउनलोड
stats-cpu = CPU
stats-gpu = GPU
stats-gpu-temp = GPU तापमान
stats-layout = लेआउट
stats-two-rows = दो पंक्तियाँ
stats-one-row = एक पंक्ति
stats-colours = रंग
stats-plain = सादा
stats-text = टेक्स्ट का आकार
stats-small = छोटा
stats-medium = मध्यम
stats-large = बड़ा
stats-every = अपडेट का अंतराल
stats-task-manager = डबल-क्लिक से टास्क मैनेजर खुलता है
sensor-update = सेंसर अपडेट करें…
sensor-silent = Plugged का सेंसर मौजूद है, पर उससे तापमान नहीं आ रहा। Windows रीस्टार्ट करें, और देखें कि कोई एंटी-चीट इसके ड्राइवर PawnIO को रोक तो नहीं रहा।
sensor-store = अभी CPU तापमान नहीं है: Windows पर इसे पढ़ने के लिए ड्राइवर चाहिए, जो Microsoft Store संस्करण नहीं जोड़ता। Argus, HWiNFO या Core Temp चलने पर यह तापमान दिखाता है।
sensor-add = Plugged का सेंसर जोड़ें…
sensor-remove = सेंसर हटाएँ
sensor-confirm = यह एक छोटी Windows सेवा जोड़ता है जो सिर्फ़ CPU तापमान पढ़ती है, और न होने पर PawnIO ड्राइवर, जो Microsoft द्वारा हस्ताक्षरित है और निर्माता से डाउनलोड होता है। Windows एक बार एडमिनिस्ट्रेटर अनुमति माँगता है। FACEIT जैसे कुछ एंटी-चीट इस ड्राइवर को रोक सकते हैं।
sensor-yes = जोड़ें
sensor-no = अभी नहीं
sensor-working = काम जारी है… Windows अनुमति माँग सकता है।
sensor-unsupported = सेंसर इस प्रोसेसर को नहीं पढ़ सकता, इसलिए कुछ नहीं जोड़ा गया।
sensor-download = ड्राइवर डाउनलोड नहीं हुआ। कनेक्शन जाँचें और फिर कोशिश करें।
sensor-restart = ड्राइवर इंस्टॉल हो गया। Windows रीस्टार्ट करें, फिर सेंसर दोबारा जोड़ें।
sensor-failed = यह नहीं हुआ। फिर कोशिश करें, या पहले Windows रीस्टार्ट करें।
stats-network = नेटवर्क गति
stats-cpu-temp = CPU तापमान
stats-vram = ग्राफ़िक्स मेमोरी
stats-disk = डिस्क गतिविधि
stats-bluetooth = Bluetooth डिवाइस
stats-drive-temp = ड्राइव तापमान
stats-free = खाली जगह
stats-arrived = अभी जोड़ा गया
stats-ping = पिंग
preset-classic = क्लासिक
preset-quiet = शांत
preset-meters = मीटर
preset-network = नेटवर्क
preset-classic-plus = क्लासिक प्लस
preset-classic-mono = क्लासिक एकरंगा
preset-colour-values = रंगीन मान
preset-classic-mini = क्लासिक मिनी
preset-columns = कॉलम
preset-colour-columns = रंगीन कॉलम
preset-just-bars = सिर्फ़ बार
preset-history-bars = इतिहास बार
preset-cpu-gpu = CPU + GPU
preset-up-down = अपलोड + डाउनलोड
preset-two-columns = दो कॉलम
preset-gpu-care = GPU देखभाल
preset-temperatures = तापमान
preset-bluetooth = Bluetooth
preset-classic-bluetooth = क्लासिक + Bluetooth
preset-batteries = बैटरियाँ
stats-all-presets = सभी प्रीसेट दिखाएँ
stats-customise = कस्टमाइज़ करें…
stats-running = चलना
stats-only = सिर्फ़ लाइव आँकड़े
stats-only-help = साइन इन करने या विंडो बंद करने पर सिर्फ़ टास्कबार वाला हिस्सा रहता है: Plugged खोलने तक ट्रे आइकन, डिवाइस सूचनाएँ या इतिहास नहीं। कम मेमोरी लेता है।
stats-remove = हटाएँ
stats-sooner = पहले ले जाएँ
stats-later = बाद में ले जाएँ
stats-order = क्रम
stats-label = लेबल
stats-colour = रंग
stats-own-colour = डिफ़ॉल्ट रंग
stats-show-as = ऐसे दिखाएँ
show-text = टेक्स्ट
show-meter = मीटर
show-column = कॉलम
show-bar = बार
show-line = ग्राफ़
show-history = इतिहास
stats-look = रूप
stats-values = मान
stats-tint-labels = लेबल
stats-tint-values = मान
stats-font = फ़ॉन्ट
stats-font-fixed = समान चौड़ाई
stats-spacing = दूरी
stats-tight = कम
stats-normal = सामान्य
stats-wide = ज़्यादा
stats-align = मान संरेखित करें
stats-left = बाएँ
stats-right = दाएँ
stats-units = इकाइयाँ और % चिह्न दिखाएँ
stats-names = Bluetooth डिवाइस के नाम दिखाएँ
stats-place = जगह और क्लिक
stats-side = टास्कबार की ओर
stats-side-help = बाएँ के लिए Windows 11 में आइकन बीच में होने चाहिए। जगह बनाने के लिए Widgets बंद करें।
stats-hover = पॉइंटर ले जाने पर विवरण दिखाएँ
stats-hide = लाइव आँकड़े छिपाएँ
stats-preset = प्रीसेट
stats-settings = लाइव आँकड़ों की सेटिंग
stats-task-manager-name = टास्क मैनेजर
stats-source = तापमान { $app } से आता है।
stats-no-source = अभी CPU तापमान नहीं है: Windows पर इसे पढ़ने के लिए ड्राइवर चाहिए। Plugged का अपना सेंसर जोड़ें, या Argus, HWiNFO या Core Temp चलाएँ।
ping-router = राउटर
ping-lost = खोए
ping-server = सर्वर
ping-every = पिंग हर
ping-help = एक बार में एक छोटा अनुरोध भेजता है, सिर्फ़ जब आँकड़े दिखते हैं। किसी भी वेबसाइट की तरह सर्वर आपका IP पता देखता है।
ping-internet = इंटरनेट
ping-games = गेम
ping-cloud = क्लाउड क्षेत्र
ping-own = आपका अपना
ping-custom = मेरा अपना पता
ping-valorant-region = Valorant, क्षेत्र के अनुसार (अनुमान)
ping-valorant-entry = Valorant, निकटतम प्रवेश बिंदु
ping-valorant-region-help = उस शहर के Amazon डेटा सेंटर तक का समय, मैच सर्वर तक का नहीं। मैच में आपका पिंग अलग हो सकता है।
ping-valorant-entry-help = आपके पास जहाँ Valorant का ट्रैफ़िक Amazon के नेटवर्क में जाता है, वहाँ तक का समय: मैच के पिंग से कम।
ping-cloud-help = उस शहर के Amazon डेटा सेंटर तक का समय: वहाँ चलने वाले गेम और ऐप का मोटा अंदाज़ा।
ping-valve-help = इस गेम के लिए Valve का अपना रिले। इसका पता Valve की सार्वजनिक सूची से आता है, जिसे Plugged हर बार पिंग शुरू होने पर पढ़ता है।
ping-loading = निकटतम मापा जा रहा है…
ping-no-list = Valve की सूची नहीं मिली
ping-address = पता
ping-address-help = play.example.com जैसा नाम, या IP पता। लिंक या पोर्ट नंबर नहीं। सही होने पर Enter दबाएँ।
ping-confirm = { $host } को पिंग करें? उसे आपका IP पता दिखेगा। सिर्फ़ अपना या भरोसेमंद सर्वर इस्तेमाल करें।
ping-confirm-yes = यह सर्वर इस्तेमाल करें
ping-confirm-no = इस्तेमाल न करें
ping-refused-name = यह पूरा सर्वर नाम या IP पता नहीं है।
ping-refused-plain = सिर्फ़ नाम या नंबर: लिंक, पोर्ट, पथ या स्पेस नहीं।
ping-refused-reserved = इस पते को पिंग नहीं किया जा सकता: यह इसी कंप्यूटर का है या आरक्षित है।
startup-blocked = यह Windows में बंद है। सेटिंग्स › ऐप्स › स्टार्टअप में चालू करें।
on = चालू
density = घनत्व
density-dense = घना
density-compact = कॉम्पैक्ट
density-standard = सामान्य
density-help = पंक्तियाँ और कार्ड कितने ऊँचे हों।
group-ports = पोर्ट को जगह के हिसाब से समूहित करें
group-ports-help = USB पोर्ट के कार्ड “पीछे का USB” जैसे शीर्षकों के नीचे रहते हैं। बंद करने पर पूरे नामों वाली एक ही सूची दिखती है, जैसे 1.0 से पहले।
group-ports-tip = पोर्ट को जगह के हिसाब से समूहित करें
ungroup-ports-tip = पोर्ट एक ही सूची में दिखाएँ
animations = ऐनिमेशन
animations-help = सिस्टम आपके कंप्यूटर की कम-मोशन सेटिंग के अनुसार चलता है।
quiet-hours = शांत समय
quiet-times = कब से कब तक
quiet-help = इस कंप्यूटर की घड़ी के अनुसार इन घंटों में कोई सूचना नहीं आएगी। समस्याएँ Plugged में दिखती रहेंगी।
keep-history = डिवाइस का इतिहास रखें
menu-show = विवरण दिखाएँ
menu-board = बोर्ड पर दिखाएँ
menu-search = ऑनलाइन खोजें
copy-details = विवरण कॉपी करें
copy-details-tip = यहाँ दिखाई गई हर चीज़ कॉपी करें, सीरियल नंबर के बिना  Ctrl+C
copy-selected-details = चुने हुए डिवाइस का विवरण कॉपी करें
unplug-title = अब निकालना सुरक्षित है
done = हो गया
ejected-event = सुरक्षित निकाला गया
history-title = इतिहास, पिछले 30 दिन
history-note = केवल इस कंप्यूटर पर रखा जाता है। इसे सेटिंग में बंद करें या मिटाएँ।
other-ports = अन्य कनेक्शन
sort-tip = इस कॉलम से क्रम लगाएँ। उलटने के लिए फिर क्लिक करें, सामान्य क्रम के लिए तीसरी बार।
find-or-run = कमांड खोजें या चलाएँ
shortcuts = कीबोर्ड शॉर्टकट
shortcuts-short = शॉर्टकट
shortcuts-tip = कीबोर्ड शॉर्टकट  ?
sc-palette = कमांड और डिवाइस
sc-find = खोजें
sc-scan = फिर से स्कैन करें
sc-views = कार्ड, तालिका, बोर्ड, ट्री
sc-step = पिछला या अगला डिवाइस
sc-controls = कंट्रोल के बीच जाएँ
sc-panel = विवरण पैनल
sc-copy-details = विवरण कॉपी करें
sc-copy-id = ID कॉपी करें
sc-search = ऑनलाइन खोजें
sc-settings = सेटिंग
sc-close = मेनू या शीट बंद करें
sc-list = यह सूची दिखाएँ
