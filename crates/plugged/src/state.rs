// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the window shows, worked out from a snapshot: port cards, table rows,
//! KPI numbers. Pure functions, no GPUI.

use plugged_core::{
    Bus, Device, Issue, IssueKind, PortKind, Snapshot, Speed,
    i18n::{label, tr},
    msg,
};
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
            Tab::All => tr("all"),
            Tab::Bus(b) => label(b.label()),
            Tab::Issues => tr("issues"),
            Tab::Log => tr("log"),
            Tab::Leftovers => tr("leftovers"),
            Tab::Fleet => tr("fleet"),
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
        return tr("not-connected").into();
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
    pub fn height(&self, line: f32) -> f32 {
        44.0 + if self.lanes.is_some() { 13.0 } else { 0.0 }
            + 18.0
            + line * self.devices.len() as f32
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
                        Bus::Audio => tr("built-in-audio").to_string(),
                        Bus::Bluetooth => "Bluetooth".to_string(),
                        b => msg!("built-in", bus = label(b.label())),
                    };
                    let icon = devices.first().map(|d| d.kind.icon()).unwrap_or("plug");
                    (name, icon, String::new(), None)
                }
            };
            let pill = match lvl {
                Level::Bad => Some((
                    if devices.iter().any(|d| !d.has_driver) {
                        tr("no-driver")
                    } else {
                        tr("problem")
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
                        Some((msg!("count-connected", count = n), Level::Neutral))
                    }
                    Some(PortKind::DisplayOutput) => Some((
                        msg!("count-displays", count = devices.len()),
                        Level::Neutral,
                    )),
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

/// The port's spec without the group's own name at the end.
pub fn port_spec(card: &Card) -> &str {
    if card.id.starts_with("usb:") {
        card.spec.rsplit_once(" · ").map_or("", |(speed, _)| speed)
    } else {
        &card.spec
    }
}

/// Cards under one heading; none for the ones that aren't grouped.
pub struct Group {
    pub heading: Option<String>,
    pub cards: Vec<Card>,
}

/// The cards in reading order: what needs a look first, then the USB ports
/// under the place they belong to with their short names ("Port 1"), then
/// the rest. A place with a single port in use isn't worth a heading: its
/// card keeps its full name ("Rear USB · port 1").
pub fn grouped(snap: &Snapshot, cards: Vec<Card>) -> Vec<Group> {
    let mut first = Vec::new();
    let mut places: BTreeMap<(String, u32), (String, Vec<Card>)> = BTreeMap::new();
    let mut rest = Vec::new();
    for c in cards {
        let level = c.pill.as_ref().map_or(Level::Neutral, |p| p.1);
        let place = snap.port(&c.id).and_then(|p| p.place.clone());
        match place {
            _ if level <= Level::Warn => first.push(c),
            Some(p) => {
                let (name, cards) = places.entry(natural(&p)).or_default();
                *name = p;
                cards.push(c);
            }
            None => rest.push(c),
        }
    }
    let mut out = vec![Group {
        heading: None,
        cards: first,
    }];
    let mut single = Vec::new();
    for (place, mut cards) in places.into_values() {
        if cards.len() < 2 {
            single.append(&mut cards);
            continue;
        }
        cards.sort_by_key(|c| port_order(snap, &c.id));
        for c in &mut cards {
            if let Some(p) = snap.port(&c.id) {
                c.name = p.short_name();
                c.spec = port_spec(c).to_string();
            }
        }
        out.push(Group {
            heading: Some(place),
            cards,
        });
    }
    single.append(&mut rest);
    out.push(Group {
        heading: None,
        cards: single,
    });
    out.retain(|g| !g.cards.is_empty());
    out
}

/// The same cards as one list, each port with its full name ("Rear USB ·
/// port 2"): the look before 1.0, for who turns the headings off.
pub fn ungrouped(cards: Vec<Card>) -> Vec<Group> {
    vec![Group {
        heading: None,
        cards,
    }]
}

/// A name and the number at its end, so "USB hub 3" comes before "USB hub
/// 10".
fn natural(s: &str) -> (String, u32) {
    let name = s.trim_end_matches(|c: char| c.is_ascii_digit());
    (name.to_string(), s[name.len()..].parse().unwrap_or(0))
}

/// Where a port comes in its place: 2 before 10. Ports without a place
/// come after those with one, by name.
pub fn port_order(snap: &Snapshot, id: &str) -> (bool, (String, u32), Vec<u32>, String) {
    let Some(p) = snap.port(id) else {
        return (true, ("\u{10ffff}".into(), 0), Vec::new(), String::new());
    };
    let number = p
        .number
        .as_deref()
        .unwrap_or("")
        .split('.')
        .filter_map(|n| n.parse().ok())
        .collect();
    (
        p.place.is_none(),
        natural(p.place.as_deref().unwrap_or_default()),
        number,
        p.name.clone(),
    )
}

/// A column the table can be sorted by (F03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBy {
    Device,
    Bus,
    Running,
    Capable,
    Port,
    Status,
}

/// Put devices in the table's order: by a column, or what needs a look
/// first. Equal ones stay in name order.
pub fn sort_devices(devs: &mut [&Device], snap: &Snapshot, by: Option<(SortBy, bool)>) {
    let speed = |s: Option<Speed>| s.map_or(0, |s| s.mbps());
    devs.sort_by(|a, b| {
        let name = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        let Some((col, down)) = by else {
            return level(a)
                .cmp(&level(b))
                .then(b.connected.cmp(&a.connected))
                .then(a.bus.cmp(&b.bus))
                .then(a.name.cmp(&b.name));
        };
        let port = |d: &Device| port_order(snap, d.port.as_deref().unwrap_or(""));
        let o = match col {
            SortBy::Device => name,
            SortBy::Bus => label(&a.bus_short()).cmp(label(&b.bus_short())),
            // The fastest first; what's off runs at nothing.
            SortBy::Running => {
                let run = |d: &Device| speed(d.running.filter(|_| d.connected));
                run(b).cmp(&run(a))
            }
            SortBy::Capable => speed(b.capable).cmp(&speed(a.capable)),
            SortBy::Port => port(a).cmp(&port(b)),
            SortBy::Status => level(a).cmp(&level(b)).then(b.connected.cmp(&a.connected)),
        };
        if down { o.reverse() } else { o }.then(name)
    });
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
                tip: msg!("free-usb", count = n, port = &label),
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
                tip: match s.lanes_from {
                    Some(source) => {
                        msg!("free-slot-source", slot = &s.name, source = source.origin())
                    }
                    None => msg!("free-slot", slot = &s.name),
                },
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
                tip: msg!("free-sata", chip = chip, ports = ports, used = used),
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
pub fn masonry(cards: Vec<Card>, cols: usize, line: f32) -> Vec<Vec<Card>> {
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
        heights[i] += c.height(line) + 10.0;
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
    fn usb_ports_go_under_their_place() {
        let mut snap = Snapshot::default();
        let mut add = |hub: &str, n: &str, place: &str, slow: bool| {
            let mut p = plugged_core::Port {
                id: format!("usb:{hub}:{n}"),
                name: String::new(),
                kind: PortKind::UsbA,
                bus: Bus::Usb,
                capable: Some(Speed::USB_5G),
                user_visible: true,
                on_usb2_hub: false,
                spec: format!("USB 3.2 Gen 1 · {place}"),
                place: None,
                number: None,
            };
            p.put(place, n);
            let mut d = Device::new(
                format!("d{hub}{n}"),
                "Stick",
                plugged_core::Kind::Storage,
                Bus::Usb,
            );
            d.port = Some(p.id.clone());
            d.capable = Some(Speed::USB_5G);
            d.running = Some(if slow { Speed::USB_HIGH } else { Speed::USB_5G });
            snap.ports.push(p);
            snap.devices.push(d);
        };
        add("a", "10", "Rear USB", false);
        add("a", "2", "Rear USB", false);
        add("a", "3", "Rear USB", true);
        add("b", "1", "USB hub", false);
        let out: Vec<(Option<String>, Vec<String>)> = grouped(&snap, cards(&snap, Tab::All))
            .into_iter()
            .map(|g| (g.heading, g.cards.into_iter().map(|c| c.name).collect()))
            .collect();
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            out,
            [
                // Slow ones stay on top, with their whole name.
                (None, s(&["Rear USB · port 3"])),
                (Some("Rear USB".into()), s(&["Port 2", "Port 10"])),
                // One port in a place needs no heading.
                (None, s(&["USB hub · port 1"])),
            ]
        );
        // Without headings: one list, every name whole, in the same order
        // as the cards come (what needs a look first).
        let flat = ungrouped(cards(&snap, Tab::All));
        assert!(flat.len() == 1 && flat[0].heading.is_none());
        let names: Vec<&str> = flat[0].cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names.len(), 4);
        assert_eq!(names[0], "Rear USB · port 3");
        assert!(names.contains(&"Rear USB · port 10"));
    }

    #[test]
    fn hub_3_before_hub_10() {
        let mut v = ["USB hub 10", "USB hub 3", "Rear USB", "USB hub"];
        v.sort_by_key(|s| natural(s));
        assert_eq!(v, ["Rear USB", "USB hub", "USB hub 3", "USB hub 10"]);
    }

    #[test]
    fn sorts_by_a_column() {
        let dev = |id: &str, name: &str, mbps: u64| {
            let mut d = Device::new(id, name, plugged_core::Kind::Other, Bus::Usb);
            d.running = Some(Speed::Usb { mbps: mbps as _ });
            d.capable = d.running;
            d
        };
        let snap = Snapshot {
            devices: vec![
                dev("1", "beta", 480),
                dev("2", "Alpha", 12),
                dev("3", "gamma", 5_000),
            ],
            ..Default::default()
        };
        let order = |by| {
            let mut v: Vec<&Device> = snap.devices.iter().collect();
            sort_devices(&mut v, &snap, by);
            v.iter().map(|d| d.id.as_str()).collect::<String>()
        };
        assert_eq!(order(Some((SortBy::Device, false))), "213");
        assert_eq!(order(Some((SortBy::Device, true))), "312");
        assert_eq!(order(Some((SortBy::Running, false))), "312");
        assert_eq!(order(Some((SortBy::Running, true))), "213");
    }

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
        let cols = masonry((0..7).map(card).collect(), 3, 28.0);
        assert_eq!(cols.iter().map(Vec::len).collect::<Vec<_>>(), vec![3, 2, 2]);
    }
}
