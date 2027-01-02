// SPDX-License-Identifier: AGPL-3.0-or-later

//! Desktop messages (F65). The app defaults to the system's UI languages.
//! The command and MCP keep English regardless of desktop settings.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, convert_vec_str_to_langids_lossy, negotiate_languages};
use fluent_syntax::ast::PatternElement;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};

const ENGLISH: (&str, &str) = ("en", include_str!("../locales/en.ftl"));
/// Every language, English first, then by tag. A new one needs a line here
/// and its file in `locales/`; `tools/check_locales.py` checks it.
const CATALOGS: &[(&str, &str)] = &[
    ENGLISH,
    ("ar", include_str!("../locales/ar.ftl")),
    ("bn", include_str!("../locales/bn.ftl")),
    ("de", include_str!("../locales/de.ftl")),
    ("es", include_str!("../locales/es.ftl")),
    ("fr", include_str!("../locales/fr.ftl")),
    ("hi", include_str!("../locales/hi.ftl")),
    ("it", include_str!("../locales/it.ftl")),
    ("ja", include_str!("../locales/ja.ftl")),
    ("pt-BR", include_str!("../locales/pt-BR.ftl")),
    ("uk", include_str!("../locales/uk.ftl")),
    ("ur", include_str!("../locales/ur.ftl")),
    ("vi", include_str!("../locales/vi.ftl")),
    ("zh-CN", include_str!("../locales/zh-CN.ftl")),
    ("zh-TW", include_str!("../locales/zh-TW.ftl")),
];

/// Languages written right to left.
const RTL: [&str; 2] = ["ar", "ur"];

/// Right-to-left embedding and its end. The interface lays text out left to
/// right; without these a full stop, "…" or "Ctrl+G" lands on the wrong side
/// of the Arabic. The isolates (U+2067, U+2069) would be the modern choice,
/// but DirectWrite places a label's last Latin word wrongly with them (seen
/// in Kitab). They have no width.
const RLE: char = '\u{202B}';
const PDF: char = '\u{202C}';

/// The catalog with its plain labels marked right to left, so they can still
/// be borrowed; messages with values are marked when they're put together.
fn mark_rtl(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + source.lines().count() * 6);
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let single = !lines.peek().is_some_and(|l| l.starts_with(' '));
        match line.split_once(" = ") {
            Some((id, text)) if single && !line.starts_with(['#', ' ']) && !text.contains('{') => {
                out.extend([id, " = "]);
                out.push(RLE);
                out.push_str(text);
                out.push(PDF);
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// A system's Chinese tag as the catalog that fits it: Traditional for
/// Taiwan, Hong Kong, Macau or the Hant script, Simplified otherwise.
fn chinese(tag: &str) -> Option<&'static str> {
    let tag = tag.to_ascii_lowercase();
    let mut parts = tag.split('-');
    if parts.next() != Some("zh") {
        return None;
    }
    let rest: Vec<&str> = parts.collect();
    let traditional = !rest.contains(&"hans")
        && rest
            .iter()
            .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"));
    Some(if traditional { "zh-TW" } else { "zh-CN" })
}

type Bundle = FluentBundle<FluentResource>;
pub static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(CATALOGS));

fn select(preferred: &[String], available: &[&str]) -> String {
    let requested = convert_vec_str_to_langids_lossy(preferred.iter().map(|s| {
        let tag = s
            .split(['.', '@'])
            .next()
            .unwrap_or_default()
            .trim()
            .replace('_', "-");
        chinese(&tag).map_or(tag, str::to_string)
    }));
    let supported = convert_vec_str_to_langids_lossy(available);
    negotiate_languages(&requested, &supported, None, NegotiationStrategy::Lookup)
        .first()
        .map_or_else(|| ENGLISH.0.to_string(), |id| id.to_string())
}

fn bundle((language, source): (&str, &str)) -> Bundle {
    let mut bundle = Bundle::new_concurrent(convert_vec_str_to_langids_lossy([language]));
    // Keep device names and hardware IDs byte-for-byte in copied messages.
    bundle.set_use_isolating(false);
    let source = if RTL.contains(&language) {
        mark_rtl(source)
    } else {
        source.to_string()
    };
    let resource = FluentResource::try_new(source).unwrap_or_else(|(valid, _)| valid);
    // A broken translation must not prevent startup. Tests reject syntax errors and duplicates.
    let _ = bundle.add_resource(resource);
    bundle
}

struct Catalog {
    tag: &'static str,
    source: &'static str,
    /// Parsed the first time it's used: most people only ever need one.
    bundle: OnceLock<Bundle>,
}

impl Catalog {
    fn bundle(&self) -> &Bundle {
        self.bundle.get_or_init(|| bundle((self.tag, self.source)))
    }

    /// The language's own name, without parsing the rest.
    fn name(&self) -> &'static str {
        self.source
            .lines()
            .find_map(|l| l.strip_prefix("language-name = "))
            .unwrap_or(self.tag)
    }
}

// Bundles don't move when the language changes. Existing menus and probe
// threads can finish using labels they borrowed before the switch.
pub struct Messages {
    catalogs: Vec<Catalog>,
    active: AtomicUsize,
}

impl Messages {
    fn new(catalogs: &[(&'static str, &'static str)]) -> Self {
        Self {
            catalogs: catalogs
                .iter()
                .map(|&(tag, source)| Catalog {
                    tag,
                    source,
                    bundle: OnceLock::new(),
                })
                .collect(),
            active: AtomicUsize::new(0),
        }
    }

    /// Return the saved preference, or System if it's absent or no longer available.
    pub fn set_language(&self, saved: Option<&str>, system: &[String]) -> Option<&'static str> {
        let tags: Vec<_> = self.catalogs.iter().map(|c| c.tag).collect();
        let choice = tags.iter().position(|&tag| Some(tag) == saved);
        let index = choice.unwrap_or_else(|| {
            let selected = select(system, &tags);
            tags.iter().position(|&tag| tag == selected).unwrap_or(0)
        });
        self.active.store(index, Ordering::Relaxed);
        choice.map(|i| tags[i])
    }

    /// The language System follows, by its own name.
    pub fn system_language(&self, system: &[String]) -> &'static str {
        let tags: Vec<_> = self.catalogs.iter().map(|c| c.tag).collect();
        let selected = select(system, &tags);
        self.catalogs
            .iter()
            .find(|c| c.tag == selected)
            .map_or(ENGLISH.0, Catalog::name)
    }

    pub fn language(&self) -> &'static str {
        self.catalogs[self.active.load(Ordering::Relaxed)].tag
    }

    /// Use each language's own name so it can be found from any other language.
    pub fn languages(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.catalogs.iter().map(|c| (c.tag, c.name()))
    }

    fn bundles(&self) -> impl Iterator<Item = &Bundle> {
        let i = self.active.load(Ordering::Relaxed);
        // English is only parsed when the language lacks a message.
        std::iter::once(i)
            .chain((i != 0).then_some(0))
            .map(|i| self.catalogs[i].bundle())
    }

    fn label(&self, id: &str) -> Option<&str> {
        self.bundles().find_map(|bundle| plain(bundle, id))
    }

    fn format(&self, id: &str, args: &FluentArgs) -> String {
        // Issue titles start with the device's name, which copying one swaps
        // for its model: nothing may come before it.
        let marked = args.get("device").is_none() && RTL.contains(&self.language());
        for (i, bundle) in self.bundles().enumerate() {
            if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                let value = bundle.format_pattern(pattern, Some(args), &mut errors);
                if errors.is_empty() {
                    // The second bundle is the English fallback.
                    return if marked && i == 0 {
                        format!("{RLE}{value}{PDF}")
                    } else {
                        value.into_owned()
                    };
                }
            }
        }
        id.to_string()
    }
}

// Plain labels are borrowed from the catalog, even in a hot render path.
fn plain<'a>(bundle: &'a Bundle, id: &str) -> Option<&'a str> {
    match bundle.get_message(id)?.value()?.elements.as_slice() {
        [PatternElement::TextElement { value }] => Some(*value),
        _ => None,
    }
}

pub fn tr(id: &'static str) -> &'static str {
    MESSAGES.label(id).unwrap_or(id)
}

/// Only translate known metadata at the point of display. Queries,
/// device identities and hardware lookups use the original keys.
pub fn label(key: &str) -> &str {
    match key {
        "System" => tr("system"),
        "Memory" => tr("memory"),
        "Storage" => tr("storage"),
        "Display" => tr("display"),
        "Audio" => tr("audio"),
        "Network" => tr("network"),
        "Other" => tr("other"),
        "Input" => tr("input"),
        "Video capture" => tr("video-capture"),
        "Unknown" => tr("unknown"),
        "Hardware ID" => tr("hardware-id"),
        "Model" => tr("model"),
        "Part number" => tr("part-number"),
        "Size" => tr("size"),
        "Type" => tr("type"),
        "Bank" => tr("bank"),
        "Slot" => tr("slot"),
        "Socket" => tr("socket"),
        "Cores" => tr("cores"),
        "Performance cores" => tr("performance-cores"),
        "Efficiency cores" => tr("efficiency-cores"),
        "Threads" => tr("threads"),
        "Base clock" => tr("base-clock"),
        "Temperature" => tr("temperature"),
        "Max clock" => tr("max-clock"),
        "Clock speed" => tr("clock-speed"),
        "L1 cache" => tr("cache-l1"),
        "L2 cache" => tr("cache-l2"),
        "L3 cache" => tr("cache-l3"),
        "Firmware" => tr("firmware"),
        "Version" => tr("version-label"),
        "Release date" => tr("release-date"),
        "Revision" => tr("revision"),
        "Chipset" => tr("chipset"),
        "Chipset link" => tr("chipset-link"),
        "Expansion slots" => tr("expansion-slots"),
        "Mode" => tr("mode"),
        "Modules" => tr("modules"),
        "Internal link" => tr("internal-link"),
        "Slot link" => tr("slot-link"),
        "Built in" => tr("built-in-label"),
        "Left battery" => tr("left-battery"),
        "Right battery" => tr("right-battery"),
        "Case battery" => tr("case-battery"),
        "Computer" => tr("computer"),
        "Phone" => tr("phone"),
        "Network access point" => tr("access-point"),
        "Headset" => tr("headset"),
        "Speaker" => tr("speaker"),
        "Headphones" => tr("headphones"),
        "Car audio" => tr("car-audio"),
        "Portable audio" => tr("portable-audio"),
        "Video device" => tr("video-device"),
        "Audio device" => tr("audio-device"),
        "Keyboard" => tr("keyboard"),
        "Mouse" => tr("mouse"),
        "Keyboard and mouse" => tr("keyboard-mouse"),
        "Game controller" => tr("game-controller"),
        "Drawing tablet" => tr("tablet"),
        "Remote control" => tr("remote-control"),
        "Input device" => tr("input-device"),
        "Printer or camera" => tr("printer-camera"),
        "Wearable" => tr("wearable"),
        "Toy" => tr("toy"),
        "Health device" => tr("health-device"),
        "Instance ID" => tr("instance-id"),
        "Class" => tr("class"),
        "Enumerator" => tr("enumerator"),
        "Service" => tr("service"),
        "Location" => tr("location"),
        "PCIe link" => tr("pcie-link"),
        "Interfaces" => tr("interfaces"),
        "Bluetooth Classic" => tr("bluetooth-classic"),
        _ => key,
    }
}

pub fn message<'a>(
    id: &str,
    values: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>,
) -> String {
    MESSAGES.format(id, &values.into_iter().collect())
}

/// A full message with named arguments. Pass counts as numbers for Fluent plurals.
#[macro_export]
macro_rules! msg {
    ($id:literal, $($key:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::message($id, [$( (stringify!($key), ($value).into()) ),+])
    };
}

#[cfg(test)]
mod catalogs;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_display_language_has_priority_over_the_second_choice() {
        let languages: Vec<String> = serde_json::from_str(include_str!(
            "../../../tests/fixtures/windows/ui-languages.json"
        ))
        .unwrap();
        assert_eq!(select(&languages, &["pt-BR", "en"]), "en");
    }

    #[test]
    fn language_order_regions_and_fallback() {
        let choose = |tags: &[&str]| {
            select(
                &tags.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                &["en", "fr", "fr-CA"],
            )
        };
        assert_eq!(choose(&["de", "FR_ca.UTF-8@latin", "en-US"]), "fr-CA");
        assert_eq!(choose(&["fr-FR", "en"]), "fr");
        assert_eq!(choose(&["en-GB", "fr-CA"]), "en");
        assert_eq!(choose(&["!", "fr"]), "fr");
        assert_eq!(choose(&["C", "ja"]), "en");
        assert_eq!(choose(&[]), "en");
    }

    #[test]
    fn system_languages_find_their_catalog() {
        let tags: Vec<&str> = CATALOGS.iter().map(|c| c.0).collect();
        for (system, want) in [
            ("zh-Hans-CN", "zh-CN"),
            ("zh_CN.UTF-8", "zh-CN"),
            ("zh", "zh-CN"),
            ("zh-SG", "zh-CN"),
            ("zh-Hant-TW", "zh-TW"),
            ("zh-HK", "zh-TW"),
            ("bn-BD", "bn"),
            ("bn_IN", "bn"),
            ("ar-EG", "ar"),
            ("ur-PK", "ur"),
            ("es-MX", "es"),
            ("de-AT", "de"),
            ("ja-JP", "ja"),
            ("pt-BR", "pt-BR"),
            ("uk-UA", "uk"),
            ("vi-VN", "vi"),
            ("ko-KR", "en"),
        ] {
            assert_eq!(select(&[system.into()], &tags), want, "{system}");
        }
    }

    #[test]
    fn ukrainian_plural_categories_format_counts_and_elapsed_time() {
        let messages = Messages::new(CATALOGS);
        messages.set_language(Some("uk"), &[]);
        let mut args = FluentArgs::new();

        args.set("count", 1);
        assert_eq!(messages.format("count-devices", &args), "1 пристрій");
        args.set("count", 2);
        assert_eq!(messages.format("count-devices", &args), "2 пристрої");
        args.set("count", 5);
        assert_eq!(messages.format("count-devices", &args), "5 пристроїв");

        args.set("count", 1);
        assert_eq!(messages.format("minutes-ago", &args), "1 хвилину тому");
        args.set("count", 2);
        assert_eq!(messages.format("minutes-ago", &args), "2 хвилини тому");
        args.set("count", 5);
        assert_eq!(messages.format("hours-ago", &args), "5 годин тому");
    }

    #[test]
    fn right_to_left_text_is_marked() {
        let messages = Messages::new(&[
            (
                "en",
                "ok = Yes\nn = { $n } ports\nd = { $device } is slow\nx = Only",
            ),
            ("ar", "ok = نعم.\nn = المنافذ { $n }\nd = { $device }: بطيء"),
        ]);
        messages.set_language(Some("ar"), &[]);
        assert_eq!(messages.label("ok"), Some("\u{202B}نعم.\u{202C}"));
        let mut args = FluentArgs::new();
        args.set("n", 2);
        assert_eq!(messages.format("n", &args), "\u{202B}المنافذ 2\u{202C}");
        // English, and a name that copying replaces, stay as they are.
        assert_eq!(messages.label("x"), Some("Only"));
        args.set("device", "SSD");
        assert_eq!(messages.format("d", &args), "SSD: بطيء");
    }

    #[test]
    fn switching_keeps_borrowed_labels_and_respects_explicit_choice() {
        let messages = Messages::new(&[
            ("en", "language-name = English\nok = Yes"),
            ("fr", "language-name = Français\nok = Oui"),
        ]);
        let system = ["fr-FR".into()];
        assert_eq!(
            messages.languages().collect::<Vec<_>>(),
            [("en", "English"), ("fr", "Français")]
        );
        assert_eq!(messages.set_language(Some("en"), &system), Some("en"));
        let label = messages.label("ok");
        assert_eq!(messages.set_language(None, &system), None);
        assert_eq!(messages.language(), "fr");
        assert_eq!(messages.label("ok"), Some("Oui"));
        assert_eq!(label, Some("Yes"));
        assert_eq!(messages.set_language(Some("unknown"), &[]), None);
        assert_eq!(messages.language(), "en");
    }

    #[test]
    fn incomplete_catalog_falls_back_per_message_and_preserves_input() {
        let messages = Messages::new(&[
            ("en", "ok = Yes\nno = No\nbroken = Hi { $name }"),
            ("fr", "ok = Oui\nbroken = { $missing }"),
        ]);
        messages.set_language(Some("fr"), &[]);
        let mut args = FluentArgs::new();
        args.set("name", "José { $name }");
        assert_eq!(messages.label("ok"), Some("Oui"));
        assert_eq!(messages.label("no"), Some("No"));
        assert_eq!(messages.format("broken", &args), "Hi José { $name }");
        assert_eq!(messages.format("unknown", &args), "unknown");
    }
}
