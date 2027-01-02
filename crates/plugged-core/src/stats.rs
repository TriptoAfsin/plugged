// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats in the taskbar (F66): what can be shown, how it's written and
//! how counters become rates. Pure: plugged-probe reads and draws.

use serde::{Deserialize, Serialize};

/// One value in the strip. Saved by these names: don't rename one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Item {
    Upload,
    Download,
    /// Both directions together.
    Network,
    Cpu,
    CpuTemp,
    Memory,
    Gpu,
    GpuTemp,
    GpuMemory,
    Disk,
    /// Connected Bluetooth devices, with their battery if they report it.
    Bluetooth,
    /// The hottest drive.
    DriveTemp,
    /// Free space on the system's drive.
    FreeSpace,
    /// How many issues Plugged found.
    Problems,
    /// The device that was just connected, for a few seconds.
    Arrived,
    /// The answer time of a server the user chose (ping.rs).
    Ping,
}

impl Item {
    pub const ALL: [Item; 16] = [
        Item::Upload,
        Item::Download,
        Item::Network,
        Item::Cpu,
        Item::CpuTemp,
        Item::Memory,
        Item::Gpu,
        Item::GpuTemp,
        Item::GpuMemory,
        Item::Disk,
        Item::Bluetooth,
        Item::DriveTemp,
        Item::FreeSpace,
        Item::Problems,
        Item::Arrived,
        Item::Ping,
    ];

    /// Needs a graphics card that reports it.
    pub fn is_gpu(self) -> bool {
        matches!(self, Item::Gpu | Item::GpuTemp | Item::GpuMemory)
    }

    /// The strip's own short label. Symbols and abbreviations that are the
    /// same in every language, so they aren't in the catalogs.
    pub fn label(self) -> &'static str {
        match self {
            Item::Upload => "↑:",
            Item::Download => "↓:",
            Item::Network => "NET:",
            Item::Cpu | Item::CpuTemp => "CPU:",
            Item::Memory => "MEM:",
            Item::Gpu | Item::GpuTemp => "GPU:",
            Item::GpuMemory => "VRAM:",
            Item::Disk => "DISK:",
            Item::DriveTemp => "SSD:",
            Item::FreeSpace => "C:",
            Item::Problems => "⚠:",
            Item::Ping => "PING:",
            Item::Bluetooth | Item::Arrived => "",
        }
    }

    /// The ways it can be shown: a bar needs a full end, a graph a history.
    pub fn shows(self) -> &'static [Show] {
        match self {
            Item::Upload | Item::Download | Item::Network | Item::Ping => {
                &[Show::Text, Show::Line, Show::History]
            }
            Item::Bluetooth => &[Show::Text, Show::Meter],
            Item::FreeSpace | Item::Problems | Item::Arrived => &[Show::Text],
            _ => &Show::ALL,
        }
    }

    /// Takes a place of its own in the strip, also as text.
    fn alone(self) -> bool {
        matches!(self, Item::Bluetooth | Item::Arrived)
    }
}

/// How a value is shown. One this version doesn't know is text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Show {
    /// A bar under the label and value; a battery for a Bluetooth device.
    Meter,
    /// An upright bar beside them.
    Column,
    /// An upright bar over the label, without the value.
    Bar,
    /// A line of the last readings.
    Line,
    /// The last readings as thin upright bars.
    History,
    #[default]
    #[serde(other)]
    Text,
}

impl Show {
    pub const ALL: [Show; 6] = [
        Show::Text,
        Show::Meter,
        Show::Column,
        Show::Bar,
        Show::Line,
        Show::History,
    ];

    pub fn is_graph(self) -> bool {
        matches!(self, Show::Line | Show::History)
    }
}

/// What the colours are for. One this version doesn't know is the labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tint {
    Values,
    None,
    #[default]
    #[serde(other)]
    Labels,
}

/// One chosen value, and how it's shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub item: Item,
    #[serde(default)]
    pub show: Show,
    /// The user's own label. None: `Item::label`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The user's own colour, 0xRRGGBB. None: the theme's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<u32>,
}

impl Entry {
    pub fn new(item: Item, show: Show) -> Entry {
        Entry {
            item,
            show,
            label: None,
            colour: None,
        }
    }

    pub fn label(&self) -> &str {
        self.label.as_deref().unwrap_or(self.item.label())
    }
}

/// The longest label a user can give: the strip has to fit the taskbar.
pub const LABEL_MAX: usize = 12;

/// Settings › Live stats. Off unless turned on. A value this version doesn't
/// know can't lose the other settings (`Saved`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Saved")]
pub struct Options {
    pub on: bool,
    /// Only the strip: no window, tray icon or device watching until asked.
    pub only: bool,
    /// What's shown, in order.
    pub items: Vec<Entry>,
    /// One row instead of two.
    pub one_row: bool,
    pub tint: Tint,
    /// The system's interface font instead of the fixed-width one.
    pub sans: bool,
    /// The text's size in points, one of `SIZES`.
    pub size: u8,
    /// Space between values: tight, normal or wide (0 to 2).
    pub spacing: u8,
    /// Values end at the right of their column.
    pub right: bool,
    /// Megabits instead of megabytes a second.
    pub bits: bool,
    /// Memory in GB instead of percent.
    pub gigabytes: bool,
    /// "%", "/s" and "C" after the numbers.
    pub units: bool,
    /// Bluetooth devices by name, not only an icon.
    pub names: bool,
    /// At the taskbar's left end instead of beside the clock.
    pub left: bool,
    /// Milliseconds between readings, one of `EVERY_MS`.
    pub every_ms: u32,
    /// A double click opens Task Manager.
    pub task_manager: bool,
    /// Details while the pointer is over the strip.
    pub hover: bool,
    /// Which server `Item::Ping` asks, and how often.
    pub ping: crate::ping::Choice,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            on: false,
            only: false,
            items: Preset::Classic.items(),
            one_row: false,
            tint: Tint::Labels,
            sans: false,
            size: SIZES[1],
            spacing: 1,
            right: false,
            bits: false,
            gigabytes: false,
            units: true,
            names: false,
            left: false,
            every_ms: EVERY_MS[0],
            task_manager: true,
            hover: true,
            ping: Default::default(),
        }
    }
}

/// The settings file's side of `Options`: every field may be missing, an item
/// from a later version is left out, and 1.1.0's switches become items.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Saved {
    on: bool,
    only: bool,
    items: Option<Vec<serde_json::Value>>,
    one_row: bool,
    tint: Option<Tint>,
    sans: bool,
    size: Option<u8>,
    spacing: Option<u8>,
    right: bool,
    bits: bool,
    gigabytes: bool,
    units: Option<bool>,
    names: bool,
    left: bool,
    every_ms: Option<u32>,
    task_manager: Option<bool>,
    hover: Option<bool>,
    ping: crate::ping::Choice,
    // 1.1.0
    seconds: Option<u8>,
    plain: bool,
    upload: Option<bool>,
    download: Option<bool>,
    cpu: Option<bool>,
    memory: Option<bool>,
    gpu: Option<bool>,
    gpu_temp: Option<bool>,
}

impl From<Saved> for Options {
    fn from(s: Saved) -> Options {
        let d = Options::default();
        let old = [
            (Item::Upload, s.upload),
            (Item::Download, s.download),
            (Item::Cpu, s.cpu),
            (Item::Memory, s.memory),
            (Item::Gpu, s.gpu),
            (Item::GpuTemp, s.gpu_temp),
        ];
        let items = match s.items {
            Some(list) => {
                let mut items: Vec<Entry> = Vec::new();
                for e in list {
                    if let Ok(mut e) = serde_json::from_value::<Entry>(e)
                        && !items.iter().any(|i| i.item == e.item)
                    {
                        e.label = e.label.map(|l| l.chars().take(LABEL_MAX).collect());
                        items.push(e);
                    }
                }
                items
            }
            None if old.iter().any(|(_, on)| on.is_some()) => old
                .into_iter()
                .filter(|(_, on)| on.unwrap_or(true))
                .map(|(i, _)| Entry::new(i, Show::Text))
                .collect(),
            None => d.items,
        };
        Options {
            on: s.on,
            only: s.only,
            items,
            one_row: s.one_row,
            tint: s.tint.unwrap_or(if s.plain { Tint::None } else { d.tint }),
            sans: s.sans,
            size: s.size.unwrap_or(d.size),
            spacing: s.spacing.unwrap_or(d.spacing),
            right: s.right,
            bits: s.bits,
            gigabytes: s.gigabytes,
            units: s.units.unwrap_or(d.units),
            names: s.names,
            left: s.left,
            every_ms: s
                .every_ms
                .or(s.seconds.map(|s| u32::from(s) * 1000))
                .unwrap_or(d.every_ms),
            task_manager: s.task_manager.unwrap_or(d.task_manager),
            hover: s.hover.unwrap_or(d.hover),
            ping: s.ping,
        }
    }
}

/// Small, medium and large, in points.
pub const SIZES: [u8; 3] = [9, 11, 12];
/// Never more than once a second (AGENTS.md §2).
pub const EVERY_MS: [u32; 7] = [1000, 1500, 2000, 3000, 5000, 10_000, 30_000];

/// What stands beside or above what in the strip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cell<'a> {
    /// One or two values as text, one above the other.
    Stack(Vec<&'a Entry>),
    /// One that takes the strip's whole height.
    Tall(&'a Entry),
}

impl Options {
    pub fn has(&self, item: Item) -> bool {
        self.items.iter().any(|e| e.item == item)
    }

    /// Add an item at the end, or take it away.
    pub fn set(&mut self, item: Item, on: bool) {
        if !on {
            self.items.retain(|e| e.item != item);
        } else if !self.has(item) {
            self.items.push(Entry::new(item, Show::Text));
        }
    }

    /// Move an item to where another one is.
    pub fn move_to(&mut self, item: Item, place: Item) {
        let at = |i| self.items.iter().position(|e| e.item == i);
        if let (Some(from), Some(to)) = (at(item), at(place)) {
            let e = self.items.remove(from);
            self.items.insert(to, e);
        }
    }

    pub fn wants_gpu(&self) -> bool {
        self.items.iter().any(|e| e.item.is_gpu())
    }

    /// The chosen items as cells, left to right. Text fills columns top to
    /// bottom; anything drawn stands alone. GPU items are left out when
    /// there's no card to read them from.
    pub fn cells(&self, gpu: bool) -> Vec<Cell<'_>> {
        let rows = if self.one_row { 1 } else { 2 };
        let mut out: Vec<Cell> = Vec::new();
        for e in self.items.iter().filter(|e| gpu || !e.item.is_gpu()) {
            if e.show != Show::Text || e.item.alone() {
                out.push(Cell::Tall(e));
            } else if let Some(Cell::Stack(s)) = out.last_mut()
                && s.len() < rows
            {
                s.push(e);
            } else {
                out.push(Cell::Stack(vec![e]));
            }
        }
        out
    }

    /// The text size, if it's one of the steps; else medium.
    pub fn points(&self) -> u8 {
        if SIZES.contains(&self.size) {
            self.size
        } else {
            SIZES[1]
        }
    }

    pub fn interval_ms(&self) -> u32 {
        self.every_ms.clamp(EVERY_MS[0], 60_000)
    }

    /// A preset's look, with everything that isn't about looks kept.
    pub fn with(&self, preset: Preset) -> Options {
        Options {
            on: self.on,
            only: self.only,
            left: self.left,
            bits: self.bits,
            every_ms: self.every_ms,
            task_manager: self.task_manager,
            hover: self.hover,
            ping: self.ping.clone(),
            ..preset.options()
        }
    }

    /// The preset this is, unless the user changed something in it.
    pub fn preset(&self) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| self.with(*p) == *self)
    }

    /// A value as it's written in the strip.
    pub fn text(&self, item: Item, s: &Sample) -> String {
        let unit = |u| if self.units { u } else { "" };
        let percent = |v: Option<u8>| v.map(|v| format!("{v}{}", unit("%")));
        let degrees = |v: Option<u32>| v.map(|v| format!("{v}°{}", unit("C")));
        let speed = |v: Option<f64>| {
            v.map(|v| {
                let t = if self.bits { bit_rate(v) } else { rate(v) };
                match self.units {
                    true => t,
                    false => t.trim_end_matches("/s").trim_end_matches("bps").into(),
                }
            })
        };
        let gb = |v: Option<f32>| v.map(|v| format!("{v:.1}{}", unit("G")));
        match item {
            Item::Upload => speed(s.upload),
            Item::Download => speed(s.download),
            Item::Network => speed(s.upload.zip(s.download).map(|(u, d)| u + d)),
            Item::Cpu => percent(s.cpu),
            Item::CpuTemp => degrees(s.cpu_temp),
            Item::Memory if self.gigabytes => gb(s.memory_gb),
            Item::Memory => percent(s.memory),
            Item::Gpu => percent(s.gpu),
            Item::GpuTemp => degrees(s.gpu_temp),
            Item::GpuMemory if self.gigabytes => gb(s.gpu_memory_gb),
            Item::GpuMemory => percent(s.gpu_memory),
            Item::Disk => percent(s.disk),
            Item::DriveTemp => degrees(s.drive_temp),
            Item::FreeSpace => s.free_gb.map(|v| match v {
                v if v >= 1000.0 => format!("{:.1}{}", v / 1024.0, unit("T")),
                v if v >= 10.0 => format!("{v:.0}{}", unit("G")),
                v => format!("{v:.1}{}", unit("G")),
            }),
            Item::Problems => s.problems.map(|n| n.min(99).to_string()),
            Item::Ping => s.ping.map(|ms| {
                let about = if self.ping.estimate() { "~" } else { "" };
                format!("{about}{}{}", ms.min(9999), unit("ms"))
            }),
            Item::Arrived => s.arrived.clone(),
            Item::Bluetooth => None,
        }
        .unwrap_or_else(|| "–".into())
    }

    /// The widest value it can have: cells are this wide from the start, so
    /// nothing moves as the numbers change.
    pub fn widest(&self, item: Item) -> String {
        let s = Sample {
            upload: Some(88.8 * 1048576.0 / if self.bits { 8.0 } else { 1.0 }),
            download: Some(88.8 * 1048576.0 / if self.bits { 8.0 } else { 1.0 }),
            cpu: Some(100),
            cpu_temp: Some(100),
            memory: Some(100),
            memory_gb: Some(888.8),
            gpu: Some(100),
            gpu_temp: Some(100),
            gpu_memory: Some(100),
            gpu_memory_gb: Some(88.8),
            disk: Some(100),
            drive_temp: Some(100),
            free_gb: Some(888.0),
            problems: Some(88),
            ping: Some(888),
            ..Default::default()
        };
        match item {
            // The sum of both would round to another length.
            Item::Network => self.text(Item::Upload, &s),
            _ => self.text(item, &s),
        }
    }
}

/// A ready-made look: a start, which the user can then change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Classic,
    Quiet,
    Meters,
    Network,
    ClassicPlus,
    ClassicMono,
    ColourValues,
    ClassicMini,
    Columns,
    ColourColumns,
    JustBars,
    HistoryBars,
    CpuGpu,
    UpDown,
    TwoColumns,
    GpuCare,
    Temperatures,
    Bluetooth,
    ClassicBluetooth,
    Batteries,
}

impl Preset {
    pub const ALL: [Preset; 20] = [
        Preset::Classic,
        Preset::Quiet,
        Preset::Meters,
        Preset::Network,
        Preset::ClassicPlus,
        Preset::ClassicMono,
        Preset::ColourValues,
        Preset::ClassicMini,
        Preset::Columns,
        Preset::ColourColumns,
        Preset::JustBars,
        Preset::HistoryBars,
        Preset::CpuGpu,
        Preset::UpDown,
        Preset::TwoColumns,
        Preset::GpuCare,
        Preset::Temperatures,
        Preset::Bluetooth,
        Preset::ClassicBluetooth,
        Preset::Batteries,
    ];

    fn items(self) -> Vec<Entry> {
        use Item::*;
        const CLASSIC: [Item; 6] = [Upload, Download, Cpu, Memory, CpuTemp, GpuTemp];
        const LOADS: [Item; 4] = [Cpu, Memory, Gpu, GpuMemory];
        let all = |items: &[Item], show| items.iter().map(|i| Entry::new(*i, show)).collect();
        let named = |items: &[(Item, &str)], show| -> Vec<Entry> {
            items
                .iter()
                .map(|(i, l)| Entry {
                    label: Some((*l).into()),
                    ..Entry::new(*i, show)
                })
                .collect()
        };
        const BARE: [(Item, &str); 6] = [
            (Upload, "↑"),
            (Download, "↓"),
            (Cpu, "CPU"),
            (Memory, "MEM"),
            (CpuTemp, "CPU"),
            (GpuTemp, "GPU"),
        ];
        const BARE_LOADS: [(Item, &str); 4] = [
            (Cpu, "CPU"),
            (Memory, "MEM"),
            (Gpu, "GPU"),
            (GpuMemory, "VRAM"),
        ];
        match self {
            Preset::Classic => all(&CLASSIC, Show::Text),
            Preset::ClassicPlus => {
                let mut v: Vec<Entry> = all(&CLASSIC, Show::Text);
                v.extend([Gpu, GpuMemory].map(|i| Entry::new(i, Show::Text)));
                v
            }
            Preset::ClassicBluetooth => {
                let mut v: Vec<Entry> = all(&CLASSIC, Show::Text);
                v.push(Entry::new(Item::Bluetooth, Show::Text));
                v
            }
            Preset::ClassicMono | Preset::ColourValues => named(&BARE, Show::Text),
            Preset::ClassicMini => named(
                &[
                    (Upload, "↑"),
                    (Download, "↓"),
                    (Cpu, "C"),
                    (Memory, "M"),
                    (CpuTemp, "C"),
                    (GpuTemp, "G"),
                ],
                Show::Text,
            ),
            Preset::Quiet => named(&[BARE[2], BARE[4], BARE[3], BARE[5]], Show::Text),
            Preset::Network => {
                let mut v = named(&[(Item::Network, "")], Show::Line);
                v.extend(named(&BARE[..2], Show::Text));
                v
            }
            Preset::Meters => named(&BARE_LOADS, Show::Meter),
            Preset::Columns | Preset::ColourColumns => named(&BARE_LOADS, Show::Column),
            Preset::JustBars => named(&BARE_LOADS, Show::Bar),
            Preset::HistoryBars => named(&[BARE_LOADS[0], BARE_LOADS[2]], Show::History),
            Preset::TwoColumns => named(&[BARE_LOADS[0], BARE_LOADS[2]], Show::Column),
            Preset::CpuGpu => all(&[LOADS[0], LOADS[2]], Show::Text),
            Preset::UpDown => all(&CLASSIC[..2], Show::Text),
            Preset::GpuCare => all(&[GpuTemp, GpuMemory], Show::Text),
            Preset::Temperatures => all(&CLASSIC[4..], Show::Text),
            Preset::Bluetooth | Preset::Batteries => all(&[Item::Bluetooth], Show::Meter),
        }
    }

    fn options(self) -> Options {
        let d = Options {
            items: self.items(),
            ..Options::default()
        };
        match self {
            Preset::Quiet => Options {
                one_row: true,
                tint: Tint::None,
                sans: true,
                ..d
            },
            Preset::Meters | Preset::Network | Preset::Columns => Options {
                tint: Tint::None,
                sans: true,
                ..d
            },
            Preset::ColourColumns | Preset::JustBars | Preset::HistoryBars | Preset::TwoColumns => {
                Options {
                    tint: Tint::Values,
                    sans: true,
                    ..d
                }
            }
            Preset::ClassicMono => Options {
                tint: Tint::None,
                ..d
            },
            Preset::ColourValues => Options {
                tint: Tint::Values,
                ..d
            },
            Preset::ClassicMini => Options {
                size: SIZES[0],
                spacing: 0,
                units: false,
                ..d
            },
            Preset::Bluetooth => Options {
                names: true,
                sans: true,
                tint: Tint::None,
                ..d
            },
            Preset::Batteries => Options {
                one_row: true,
                sans: true,
                tint: Tint::None,
                ..d
            },
            _ => d,
        }
    }
}

/// The strip's colours (0xRRGGBB), from the app's theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Colours {
    /// One for each of `Item::ALL`, in its order.
    pub items: [u32; Item::ALL.len()],
    pub muted: u32,
    pub value: u32,
    /// Bars and lines when items have no colour of their own.
    pub accent: u32,
    /// The empty part of a bar.
    pub track: u32,
    /// A battery that's nearly empty, or issues.
    pub low: u32,
    /// Behind the details.
    pub card: u32,
}

impl Colours {
    /// An item's own colour: the user's, else the theme's.
    pub fn of(&self, e: &Entry) -> u32 {
        e.colour.unwrap_or(self.items[e.item as usize])
    }
}

/// One reading. None: nothing to show yet, or the system doesn't say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// Bytes a second.
    pub upload: Option<f64>,
    pub download: Option<f64>,
    /// Percent.
    pub cpu: Option<u8>,
    pub memory: Option<u8>,
    pub gpu: Option<u8>,
    pub gpu_memory: Option<u8>,
    pub disk: Option<u8>,
    /// In use, in GiB.
    pub memory_gb: Option<f32>,
    pub gpu_memory_gb: Option<f32>,
    /// °C.
    pub cpu_temp: Option<u32>,
    pub gpu_temp: Option<u32>,
    pub drive_temp: Option<u32>,
    /// Free on the system's drive, in GiB.
    pub free_gb: Option<f32>,
    pub problems: Option<u32>,
    /// The name, and speed, of what was just connected.
    pub arrived: Option<String>,
    /// Milliseconds.
    pub ping: Option<u32>,
    /// Percent of the last requests without an answer.
    pub ping_lost: Option<u8>,
    /// The home router's answer time, beside the server's.
    pub router: Option<u32>,
    pub bluetooth: Vec<BtDevice>,
}

/// A connected Bluetooth device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BtDevice {
    pub name: String,
    pub kind: crate::model::Kind,
    /// Percent, if it reports it.
    pub battery: Option<u8>,
}

/// A battery this low is shown in the warning colour.
pub const LOW_BATTERY: u8 = 20;

impl Sample {
    /// How full an item's bar is, 0 to 1. Speeds have no end, so a graph
    /// scales them to its own highest reading instead.
    pub fn part(&self, item: Item) -> Option<f32> {
        let of_100 = |v: f32| (v / 100.0).clamp(0.0, 1.0);
        let percent = |v: Option<u8>| v.map(|v| of_100(f32::from(v)));
        match item {
            Item::Cpu => percent(self.cpu),
            Item::Memory => percent(self.memory),
            Item::Gpu => percent(self.gpu),
            Item::GpuMemory => percent(self.gpu_memory),
            Item::Disk => percent(self.disk),
            Item::CpuTemp => self.cpu_temp.map(|t| of_100(t as f32)),
            Item::GpuTemp => self.gpu_temp.map(|t| of_100(t as f32)),
            Item::DriveTemp => self.drive_temp.map(|t| of_100(t as f32)),
            _ => None,
        }
    }

    /// A speed, or an answer time, for a graph's own scale.
    pub fn speed(&self, item: Item) -> Option<f64> {
        match item {
            Item::Upload => self.upload,
            Item::Download => self.download,
            Item::Network => self.upload.zip(self.download).map(|(u, d)| u + d),
            Item::Ping => self.ping.map(f64::from),
            _ => None,
        }
    }
}

/// Bits a second from bytes a second, as short as `rate`: "9.8Mbps".
pub fn bit_rate(bytes: f64) -> String {
    rate(bytes * 8.0).replace("/s", "bps")
}

/// Bytes a second in at most seven characters: "1.2K/s", "412K/s", "86.3M/s".
pub fn rate(bytes: f64) -> String {
    let mut v = bytes.max(0.0) / 1024.0;
    let mut unit = 'K';
    for next in ['M', 'G'] {
        // 999.5 would be written as 1000.
        if v < 999.5 {
            break;
        }
        v /= 1024.0;
        unit = next;
    }
    // 99.95 would be written as 100.0.
    if v < 99.95 {
        format!("{v:.1}{unit}/s")
    } else {
        format!("{v:.0}{unit}/s")
    }
}

/// Processor time since start-up, all cores together, in any one unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuTimes {
    pub idle: u64,
    pub total: u64,
}

/// How busy the processor was between two readings, in percent.
pub fn cpu_percent(before: CpuTimes, now: CpuTimes) -> Option<u8> {
    let total = now.total.checked_sub(before.total).filter(|t| *t > 0)?;
    let idle = now.idle.checked_sub(before.idle)?.min(total);
    Some((((total - idle) as f64 / total as f64) * 100.0).round() as u8)
}

/// One network adapter's byte counters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetCount {
    pub id: u64,
    pub rx: u64,
    pub tx: u64,
}

/// Bytes received and sent between two readings. Counted per adapter: one
/// that just connected, or whose counters started again, adds nothing, where
/// a plain sum would jump by everything it ever moved. None with no adapter.
pub fn net_moved(before: &[NetCount], now: &[NetCount]) -> Option<(u64, u64)> {
    if now.is_empty() {
        return None;
    }
    Some(now.iter().fold(
        (0, 0),
        |(rx, tx), n| match before.iter().find(|b| b.id == n.id) {
            Some(b) => (
                rx + n.rx.saturating_sub(b.rx),
                tx + n.tx.saturating_sub(b.tx),
            ),
            None => (rx, tx),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_stay_short() {
        assert_eq!(rate(0.0), "0.0K/s");
        assert_eq!(rate(1229.0), "1.2K/s");
        assert_eq!(rate(412.0 * 1024.0), "412K/s");
        assert_eq!(rate(1000.0 * 1024.0), "1.0M/s");
        assert_eq!(rate(86.3 * 1048576.0), "86.3M/s");
        assert_eq!(rate(2.5 * 1073741824.0), "2.5G/s");
        for p in 0..43 {
            for near in [0.97, 0.999, 1.0, 1.01] {
                let s = rate(2f64.powi(p) * near);
                assert!(
                    s.chars().count() <= Options::default().widest(Item::Upload).chars().count(),
                    "{s}"
                );
            }
        }
    }

    #[test]
    fn cpu_is_busy_time() {
        let t = |idle, total| CpuTimes { idle, total };
        assert_eq!(cpu_percent(t(100, 200), t(175, 300)), Some(25));
        assert_eq!(cpu_percent(t(100, 200), t(100, 300)), Some(100));
        // No time passed, or the counters went back.
        assert_eq!(cpu_percent(t(100, 200), t(100, 200)), None);
        assert_eq!(cpu_percent(t(100, 200), t(50, 100)), None);
    }

    #[test]
    fn a_new_adapter_is_not_a_spike() {
        let n = |id, rx, tx| NetCount { id, rx, tx };
        let before = [n(1, 1000, 500)];
        assert_eq!(net_moved(&before, &[n(1, 1600, 700)]), Some((600, 200)));
        assert_eq!(
            net_moved(&before, &[n(1, 1600, 700), n(2, 9_000_000, 9_000_000)]),
            Some((600, 200))
        );
        // Started again from zero.
        assert_eq!(net_moved(&before, &[n(1, 10, 10)]), Some((0, 0)));
        assert_eq!(net_moved(&before, &[]), None);
    }

    #[test]
    fn cells_fill_top_to_bottom() {
        let items = |o: &Options, gpu| -> Vec<Vec<Item>> {
            o.cells(gpu)
                .into_iter()
                .map(|c| match c {
                    Cell::Stack(s) => s.iter().map(|e| e.item).collect(),
                    Cell::Tall(e) => vec![e.item],
                })
                .collect()
        };
        let mut o = Options::default();
        assert_eq!(
            items(&o, true),
            [
                vec![Item::Upload, Item::Download],
                vec![Item::Cpu, Item::Memory],
                vec![Item::CpuTemp, Item::GpuTemp],
            ]
        );
        assert_eq!(items(&o, false)[2], [Item::CpuTemp]);
        o.one_row = true;
        assert_eq!(items(&o, true).len(), 6);
        let n = Options::default().with(Preset::Network);
        assert_eq!(
            items(&n, true),
            [vec![Item::Network], vec![Item::Upload, Item::Download]]
        );
        for i in Item::ALL {
            o.set(i, false);
        }
        assert!(o.cells(true).is_empty() && !o.wants_gpu());
    }

    #[test]
    fn items_move() {
        let mut o = Options::default();
        o.move_to(Item::GpuTemp, Item::Upload);
        assert_eq!(o.items[0].item, Item::GpuTemp);
        o.move_to(Item::GpuTemp, Item::Cpu);
        assert_eq!(o.items[3].item, Item::GpuTemp);
        o.move_to(Item::Disk, Item::Cpu);
        assert_eq!(o.items.len(), 6);
    }

    #[test]
    fn each_preset_is_itself_and_survives_saving() {
        let mut mine = Options {
            on: true,
            left: true,
            every_ms: 5000,
            ..Default::default()
        };
        for p in Preset::ALL {
            let o = mine.with(p);
            assert_eq!(o.preset(), Some(p));
            assert!(o.on && o.left && o.every_ms == 5000 && !o.items.is_empty());
            let json = serde_json::to_string(&o).unwrap();
            assert_eq!(serde_json::from_str::<Options>(&json).unwrap(), o);
        }
        mine.size = 12;
        assert_eq!(mine.preset(), None);
    }

    #[test]
    fn settings_from_1_1_0_are_kept() {
        let o: Options = serde_json::from_str(
            r#"{"on":true,"upload":true,"download":true,"cpu":true,"memory":false,"gpu":true,
            "gpu_temp":false,"one_row":true,"plain":true,"size":12,"seconds":2,"task_manager":false}"#,
        )
        .unwrap();
        let items: Vec<Item> = o.items.iter().map(|e| e.item).collect();
        assert_eq!(items, [Item::Upload, Item::Download, Item::Cpu, Item::Gpu]);
        assert!(o.on && o.one_row && !o.task_manager && o.tint == Tint::None);
        assert_eq!((o.size, o.every_ms), (12, 2000));
    }

    #[test]
    fn off_by_default_and_odd_values_are_safe() {
        let o: Options = serde_json::from_str("{}").unwrap();
        assert_eq!(o, Options::default());
        assert!(!o.on && !o.only);
        let o: Options = serde_json::from_str(
            r#"{"size":90,"every_ms":0,"tint":"rainbow","items":[{"item":"fan"},
            {"item":"cpu","show":"hologram","label":"a label that is far too long"},{"item":"cpu"}]}"#,
        )
        .unwrap();
        assert_eq!((o.points(), o.interval_ms()), (11, 1000));
        assert_eq!((o.items.len(), o.items[0].show), (1, Show::Text));
        assert_eq!(o.items[0].label().chars().count(), LABEL_MAX);
        assert_eq!(o.tint, Tint::Labels);
    }

    #[test]
    fn values_as_text() {
        let s = Sample {
            cpu: Some(9),
            gpu_temp: Some(46),
            memory: Some(52),
            memory_gb: Some(32.3),
            upload: Some(1048576.0),
            ..Default::default()
        };
        let mut o = Options::default();
        assert_eq!(o.text(Item::Cpu, &s), "9%");
        assert_eq!(o.text(Item::GpuTemp, &s), "46°C");
        assert_eq!(o.text(Item::CpuTemp, &s), "–");
        assert_eq!(o.text(Item::Network, &s), "–");
        o.gigabytes = true;
        o.bits = true;
        assert_eq!(o.text(Item::Memory, &s), "32.3G");
        assert_eq!(o.text(Item::Upload, &s), "8.0Mbps");
        o.units = false;
        assert_eq!(o.text(Item::Upload, &s), "8.0M");
        assert_eq!(o.text(Item::GpuTemp, &s), "46°");
        assert_eq!(s.part(Item::Memory), Some(0.52));
        assert_eq!(s.part(Item::Upload), None);
    }
}
