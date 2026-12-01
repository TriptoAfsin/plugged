// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the window shows, worked out from a snapshot: port cards, table rows,
//! KPI numbers. Pure functions, no GPUI.

use plugged_core::{Bus, Device, Issue, IssueKind, PortKind, Snapshot, Speed};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    All,
    Bus(Bus),
    Issues,
    /// The event log (F30).
    Log,
    /// Devices that aren't connected and old driver packages (Windows).
    Leftovers,
    /// Every computer whose report is in a shared folder (F44).
    Fleet,
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Tab::All => "All",
            Tab::Bus(b) => b.label(),
            Tab::Issues => "Issues",
            Tab::Log => "Log",
            Tab::Leftovers => "Leftovers",
            Tab::Fleet => "Fleet",
        }
    }

    pub fn shows(self, d: &Device) -> bool {
        match self {
            Tab::All | Tab::Issues | Tab::Log | Tab::Leftovers | Tab::Fleet => true,
            Tab::Bus(b) => d.bus == b,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Bad,
    Warn,
    Ok,
    Neutral,
}

pub fn level(d: &Device) -> Level {
    if !d.has_driver || d.problem != 0 {
        Level::Bad
    } else if d.is_slow() {
        Level::Warn
    } else {
        Level::Ok
    }
}

/// The short speed a device line shows on the right.
pub fn speed_text(d: &Device) -> String {
    if !d.connected {
        return "Not connected".into();
    }
    if let Some(hz) = d.polling_hz {
        return format!("{hz} Hz");
    }
    match (d.running, d.battery) {
        (Some(s), _) => s.short(),
        (None, Some(b)) => format!("{b} %"),
        _ => String::new(),
    }
}

pub struct Card {
    pub id: String,
    pub name: String,
    pub icon: &'static str,
    pub spec: String,
    pub pill: Option<(String, Level)>,
    /// Filled lanes, total lanes, colour.
    pub lanes: Option<(usize, usize, Level)>,
    pub devices: Vec<Device>,
}

impl Card {
    /// Rough height, for packing cards into columns (masonry).
    pub fn height(&self) -> f32 {
        44.0 + if self.lanes.is_some() { 13.0 } else { 0.0 }
            + 18.0
            + 28.0 * self.devices.len() as f32
    }
}

fn worst(devs: &[Device]) -> Level {
    devs.iter()
        .filter(|d| d.connected)
        .map(level)
        .min()
        .unwrap_or(Level::Neutral)
}

fn lanes_for(cap: Option<Speed>, devs: &[Device], lvl: Level) -> Option<(usize, usize, Level)> {
    let cap = cap?;
    let run = devs
        .iter()
        .filter_map(|d| d.running)
        .max_by_key(|s| s.mbps())?;
    let (num, den) = match (run, cap) {
        (Speed::Pcie { width: r, .. }, Speed::Pcie { width: c, .. }) => {
            (u64::from(r), u64::from(c.max(1)))
        }
        _ => (run.mbps(), cap.mbps().max(1)),
    };
    let filled = ((4 * num + den / 2) / den).clamp(1, 4) as usize;
    Some((
        filled,
        4,
        if lvl == Level::Warn {
            Level::Warn
        } else {
            Level::Ok
        },
    ))
}

/// One card per port or slot that has something on it, plus cards for
/// devices that hang off nothing (built-in audio), worst first.
pub fn cards(snap: &Snapshot, tab: Tab) -> Vec<Card> {
    let mut by_port: BTreeMap<String, Vec<Device>> = BTreeMap::new();
    for d in snap.visible().filter(|d| tab.shows(d)) {
        let key = d
            .port
            .clone()
            .unwrap_or_else(|| format!("bus:{}", d.bus.label()));
        by_port.entry(key).or_default().push(d.clone());
    }
    let mut out: Vec<Card> = by_port
        .into_iter()
        .map(|(id, mut devices)| {
            devices.sort_by(|a, b| b.connected.cmp(&a.connected).then(a.name.cmp(&b.name)));
            let lvl = worst(&devices);
            let port = snap.port(&id);
            let (name, icon, spec, cap) = match port {
                Some(p) => (p.name.clone(), p.kind.icon(), p.spec.clone(), p.capable),
                None => {
                    let bus = devices.first().map(|d| d.bus).unwrap_or(Bus::Other);
                    let name = match bus {
                        Bus::Audio => "Built-in audio".to_string(),
                        Bus::Bluetooth => "Bluetooth".to_string(),
                        b => format!("{} · built in", b.label()),
                    };
                    let icon = devices.first().map(|d| d.kind.icon()).unwrap_or("plug");
                    (name, icon, String::new(), None)
                }
            };
            let pill = match lvl {
                Level::Bad => Some((
                    if devices.iter().any(|d| !d.has_driver) {
                        "No driver"
                    } else {
                        "Problem"
                    }
                    .to_string(),
                    Level::Bad,
                )),
                Level::Warn => devices
                    .iter()
                    .find(|d| d.is_slow())
                    .and_then(|d| Some((ratio_short(d.running?, d.capable?), Level::Warn))),
                _ => match port.map(|p| p.kind) {
                    Some(PortKind::BluetoothRadio) => {
                        let n = devices.iter().filter(|d| d.connected).count();
                        Some((format!("{n} connected"), Level::Neutral))
                    }
                    Some(PortKind::DisplayOutput) => {
                        Some((format!("{} displays", devices.len()), Level::Neutral))
                    }
                    _ => cap
                        .or_else(|| {
                            devices
                                .iter()
                                .filter_map(|d| d.running)
                                .max_by_key(|s| s.mbps())
                        })
                        .map(|s| (pill_speed(s), Level::Ok)),
                },
            };
            let lanes = if matches!(
                port.map(|p| p.kind),
                Some(PortKind::BluetoothRadio | PortKind::DisplayOutput)
            ) {
                None
            } else {
                lanes_for(
                    cap.or_else(|| devices.iter().find_map(|d| d.capable)),
                    &devices,
                    lvl,
                )
            };
            Card {
                id,
                name,
                icon,
                spec,
                pill,
                lanes,
                devices,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        let la = a.pill.as_ref().map(|p| p.1).unwrap_or(Level::Neutral);
        let lb = b.pill.as_ref().map(|p| p.1).unwrap_or(Level::Neutral);
        la.cmp(&lb).then(a.name.cmp(&b.name))
    });
    out
}

fn pill_speed(s: Speed) -> String {
    match s {
        Speed::Pcie { generation, width } => format!("{generation}.0 x{width}"),
        s => s.short(),
    }
}

fn ratio_short(r: Speed, c: Speed) -> String {
    match (r, c) {
        (Speed::Pcie { width: rw, .. }, Speed::Pcie { width: cw, .. }) if rw != cw => {
            format!("x{rw} / x{cw}")
        }
        (Speed::Pcie { generation: rg, .. }, Speed::Pcie { generation: cg, .. }) => {
            format!("{rg}.0 / {cg}.0")
        }
        (Speed::Usb { mbps: a }, Speed::Usb { mbps: b }) if a >= 1_000 => {
            format!("{} / {} Gbps", a / 1_000, b / 1_000)
        }
        _ => format!("{} / {}", r.short(), c.short()),
    }
}

/// Free ports a person can reach, grouped: ("USB-C · 5 Gbps", 3).
pub fn free_ports(snap: &Snapshot) -> Vec<(String, usize)> {
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    for p in snap.ports.iter().filter(|p| {
        p.user_visible && matches!(p.kind, PortKind::UsbA | PortKind::UsbC) && !p.on_usb2_hub
    }) {
        if snap
            .devices
            .iter()
            .any(|d| d.port.as_deref() == Some(p.id.as_str()))
        {
            continue;
        }
        let label = format!(
            "{} · {}",
            if p.kind == PortKind::UsbC {
                "USB-C"
            } else {
                "USB"
            },
            p.capable.map(|c| c.short()).unwrap_or_else(|| "USB".into())
        );
        *m.entry(label).or_default() += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v
}

/// What a free port or slot takes, for the filter chips and tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreeKind {
    Usb,
    UsbC,
    Slot,
    Sata,
}

/// One line of the Free ports card: "SATA · ASM1064 × 2".
#[derive(Clone, Debug, PartialEq)]
pub struct Free {
    pub label: String,
    pub n: usize,
    pub kind: FreeKind,
    pub icon: &'static str,
    pub tip: String,
}

/// Everything with nothing plugged in: USB ports a person can reach, the
/// slots the firmware lists as empty, and SATA ports on a controller chip
/// whose port count is known. The OS doesn't list an empty slot's link, so
/// free PCIe and M.2 slots come only from the firmware's table.
pub fn free_all(snap: &Snapshot) -> Vec<Free> {
    let mut out: Vec<Free> = free_ports(snap)
        .into_iter()
        .map(|(label, n)| {
            let c = label.starts_with("USB-C");
            Free {
                tip: format!("{n} free {label} port{}", if n == 1 { "" } else { "s" }),
                label,
                n,
                kind: if c { FreeKind::UsbC } else { FreeKind::Usb },
                icon: if c { "usbc" } else { "usb" },
            }
        })
        .collect();
    if let Some(b) = &snap.board {
        for s in b.slots.iter().filter(|s| !s.in_use) {
            let m2 = s.kind == plugged_core::board::SlotKind::M2;
            let what = match (m2, s.width) {
                (true, _) => "M.2".to_string(),
                (false, 0) => "PCIe".to_string(),
                (false, w) => format!("PCIe x{w}"),
            };
            out.push(Free {
                label: format!("{what} · {}", s.name),
                n: 1,
                kind: FreeKind::Slot,
                icon: if m2 { "m2" } else { "pcie" },
                tip: format!(
                    "The firmware lists {} as empty{}",
                    s.name,
                    s.lanes_from
                        .map(|l| format!(" · lanes from the {}", l.label().to_lowercase()))
                        .unwrap_or_default()
                ),
            });
        }
    }
    for p in snap
        .ports
        .iter()
        .filter(|p| p.kind == PortKind::StorageController)
    {
        let Some((ports, chip)) = plugged_core::board::pci_ids(&p.id)
            .and_then(|(v, d)| plugged_core::board::sata_ports(v, d))
        else {
            continue;
        };
        let used = snap
            .connected()
            .filter(|d| d.port.as_deref() == Some(p.id.as_str()))
            .count();
        let n = usize::from(ports).saturating_sub(used);
        if n > 0 {
            out.push(Free {
                label: format!("SATA · {}", chip.rsplit(' ').next().unwrap_or(chip)),
                n,
                kind: FreeKind::Sata,
                icon: "sata",
                tip: format!(
                    "The {chip} has {ports} SATA ports and {used} drive{} use{} them. A board can wire fewer ports than the chip has.",
                    if used == 1 { "" } else { "s" },
                    if used == 1 { "s" } else { "" }
                ),
            });
        }
    }
    out
}

pub struct Kpis {
    pub devices: usize,
    pub ports: usize,
    pub linked: usize,
    pub full: usize,
    pub slow: Vec<String>,
    pub dropouts: usize,
    pub no_driver: usize,
    pub no_driver_first: Option<String>,
}

pub fn kpis(snap: &Snapshot, issues: &[Issue]) -> Kpis {
    let live: Vec<&Device> = snap.connected().collect();
    let linked: Vec<&&Device> = live.iter().filter(|d| d.running.is_some()).collect();
    let bad: Vec<&&Device> = live
        .iter()
        .filter(|d| !d.has_driver || d.problem != 0)
        .collect();
    let mut ports: Vec<&str> = live.iter().filter_map(|d| d.port.as_deref()).collect();
    ports.sort_unstable();
    ports.dedup();
    Kpis {
        devices: live.len(),
        ports: ports.len(),
        linked: linked.len(),
        full: linked.iter().filter(|d| !d.is_slow()).count(),
        slow: live
            .iter()
            .filter(|d| d.is_slow())
            .map(|d| d.name.clone())
            .collect(),
        dropouts: issues
            .iter()
            .filter(|i| i.kind == IssueKind::Dropout)
            .count(),
        no_driver: bad.len(),
        no_driver_first: bad.first().map(|d| d.name.clone()),
    }
}

/// Spread cards over `cols` columns, each card into the shortest column,
/// so nothing leaves a gap (DESIGN.md: masonry).
pub fn masonry(cards: Vec<Card>, cols: usize) -> Vec<Vec<Card>> {
    let cols = cols.max(1);
    let mut out: Vec<Vec<Card>> = (0..cols).map(|_| Vec::new()).collect();
    let mut heights = vec![0.0f32; cols];
    for c in cards {
        let i = heights
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap_or(0);
        heights[i] += c.height() + 10.0;
        out[i].push(c);
    }
    out
}

/// Percent-encode a search query for a URL.
pub fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries() {
        assert_eq!(url_encode("PD100X mic & co"), "PD100X+mic+%26+co");
    }

    #[test]
    fn masonry_balances_columns() {
        let card = |n: usize| Card {
            id: n.to_string(),
            name: String::new(),
            icon: "usb",
            spec: String::new(),
            pill: None,
            lanes: None,
            devices: Vec::new(),
        };
        let cols = masonry((0..7).map(card).collect(), 3);
        assert_eq!(cols.iter().map(Vec::len).collect::<Vec<_>>(), vec![3, 2, 2]);
    }
}
