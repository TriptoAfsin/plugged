// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats in the taskbar (F66): what can be shown, how it's written and
//! how counters become rates. Pure: plugged-probe reads and draws.

use serde::{Deserialize, Serialize};

/// One value in the strip, in the order it's shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Upload,
    Download,
    Cpu,
    Memory,
    Gpu,
    GpuTemp,
}

impl Item {
    pub const ALL: [Item; 6] = [
        Item::Upload,
        Item::Download,
        Item::Cpu,
        Item::Memory,
        Item::Gpu,
        Item::GpuTemp,
    ];

    /// Needs a graphics card that reports it.
    pub fn is_gpu(self) -> bool {
        matches!(self, Item::Gpu | Item::GpuTemp)
    }

    /// The strip's own short label. Symbols and abbreviations that are the
    /// same in every language, so they aren't in the catalogs.
    pub fn label(self) -> &'static str {
        match self {
            Item::Upload => "↑: ",
            Item::Download => "↓: ",
            Item::Cpu => "CPU: ",
            Item::Memory => "MEM: ",
            Item::Gpu | Item::GpuTemp => "GPU: ",
        }
    }

    /// The widest value it can have: cells are this wide from the start, so
    /// nothing moves as the numbers change.
    pub fn widest(self) -> &'static str {
        match self {
            Item::Upload | Item::Download => "88.8M/s",
            Item::Cpu | Item::Memory | Item::Gpu => "100%",
            Item::GpuTemp => "100°C",
        }
    }
}

/// Settings › Live stats. Off unless turned on. Plain fields with defaults:
/// a value this version doesn't know can't lose the other settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub on: bool,
    pub upload: bool,
    pub download: bool,
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub gpu_temp: bool,
    /// One row instead of two.
    pub one_row: bool,
    /// Labels in grey instead of a colour each.
    pub plain: bool,
    /// The text's size in points, one of `SIZES`.
    pub size: u8,
    /// Seconds between readings, one of `SECONDS`.
    pub seconds: u8,
    /// A double click opens Task Manager.
    pub task_manager: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            on: false,
            upload: true,
            download: true,
            cpu: true,
            memory: true,
            gpu: true,
            gpu_temp: true,
            one_row: false,
            plain: false,
            size: SIZES[1],
            seconds: SECONDS[0],
            task_manager: true,
        }
    }
}

/// Small, medium and large, in points.
pub const SIZES: [u8; 3] = [9, 11, 12];
/// Never more than once a second (AGENTS.md §2).
pub const SECONDS: [u8; 3] = [1, 2, 5];

impl Options {
    pub fn has(&self, item: Item) -> bool {
        match item {
            Item::Upload => self.upload,
            Item::Download => self.download,
            Item::Cpu => self.cpu,
            Item::Memory => self.memory,
            Item::Gpu => self.gpu,
            Item::GpuTemp => self.gpu_temp,
        }
    }

    pub fn set(&mut self, item: Item, on: bool) {
        match item {
            Item::Upload => self.upload = on,
            Item::Download => self.download = on,
            Item::Cpu => self.cpu = on,
            Item::Memory => self.memory = on,
            Item::Gpu => self.gpu = on,
            Item::GpuTemp => self.gpu_temp = on,
        }
    }

    pub fn wants_gpu(&self) -> bool {
        self.gpu || self.gpu_temp
    }

    /// The chosen items as columns of one or two rows, filled top to bottom.
    /// GPU items are left out when there's no card to read them from.
    pub fn columns(&self, gpu: bool) -> Vec<Vec<Item>> {
        let items: Vec<Item> = Item::ALL
            .into_iter()
            .filter(|i| self.has(*i) && (gpu || !i.is_gpu()))
            .collect();
        let rows = if self.one_row { 1 } else { 2 };
        items.chunks(rows).map(<[Item]>::to_vec).collect()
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
        u32::from(self.seconds.clamp(1, 60)) * 1000
    }
}

/// The strip's colours (0xRRGGBB): a label each, in `Item::ALL`'s order, and
/// the values. From the app's theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    pub labels: [u32; 6],
    pub value: u32,
}

/// One reading. None: nothing to show yet, or the system doesn't say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// Bytes a second.
    pub upload: Option<f64>,
    pub download: Option<f64>,
    /// Percent.
    pub cpu: Option<u8>,
    pub memory: Option<u8>,
    pub gpu: Option<u8>,
    /// °C.
    pub gpu_temp: Option<u32>,
}

impl Sample {
    pub fn text(&self, item: Item) -> String {
        let percent = |v: Option<u8>| v.map(|v| format!("{v}%"));
        match item {
            Item::Upload => self.upload.map(rate),
            Item::Download => self.download.map(rate),
            Item::Cpu => percent(self.cpu),
            Item::Memory => percent(self.memory),
            Item::Gpu => percent(self.gpu),
            Item::GpuTemp => self.gpu_temp.map(|v| format!("{v}°C")),
        }
        .unwrap_or_else(|| "–".into())
    }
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
                    s.chars().count() <= Item::Upload.widest().chars().count(),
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
    fn columns_fill_top_to_bottom() {
        let mut o = Options::default();
        assert_eq!(
            o.columns(true),
            [
                vec![Item::Upload, Item::Download],
                vec![Item::Cpu, Item::Memory],
                vec![Item::Gpu, Item::GpuTemp],
            ]
        );
        assert_eq!(o.columns(false).len(), 2);
        o.one_row = true;
        assert_eq!(o.columns(true).len(), 6);
        for i in Item::ALL {
            o.set(i, false);
            assert!(!o.has(i));
        }
        assert!(o.columns(true).is_empty() && !o.wants_gpu());
    }

    #[test]
    fn off_by_default_and_odd_values_are_safe() {
        let o: Options = serde_json::from_str("{}").unwrap();
        assert_eq!(o, Options::default());
        assert!(!o.on);
        let o = Options {
            size: 90,
            seconds: 0,
            ..o
        };
        assert_eq!((o.points(), o.interval_ms()), (11, 1000));
    }

    #[test]
    fn missing_values_show_a_dash() {
        let s = Sample {
            cpu: Some(9),
            gpu_temp: Some(46),
            ..Default::default()
        };
        assert_eq!(s.text(Item::Cpu), "9%");
        assert_eq!(s.text(Item::GpuTemp), "46°C");
        assert_eq!(s.text(Item::Upload), "–");
    }
}
