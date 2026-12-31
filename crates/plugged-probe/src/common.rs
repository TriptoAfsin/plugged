// SPDX-License-Identifier: AGPL-3.0-or-later

//! Pieces every platform's probe shares: name tidying, the memory card.

#![allow(dead_code)]

use crate::smbios::Memory;
use plugged_core::{Bus, Device, Kind, Limit, Port, PortKind, Snapshot, Speed, i18n::tr, msg};

/// "Generic Monitor (Mi Monitor)" → "Mi Monitor"; "X SCSI Disk Device" → "X".
pub fn tidy(name: &str) -> String {
    let mut n = name.trim().to_string();
    for wrap in ["Generic Monitor (", "Generic PnP Monitor ("] {
        if let Some(rest) = n.strip_prefix(wrap) {
            n = rest.trim_end_matches(')').to_string();
        }
    }
    for tail in [" SCSI Disk Device", " USB Device", " ATA Device"] {
        if let Some(rest) = n.strip_suffix(tail) {
            n = rest.to_string();
        }
    }
    n
}

/// What to search for: the device's name without its owner ("Sam's
/// AirPods Pro" -> "AirPods Pro"; SPECIFICATION.md F07). Only English forms
/// are recognised ("Sam's", "SAM'S", "James'"): everything up to the last
/// one goes. "Bluetooth" when nothing is left.
pub fn search_name(name: &str) -> String {
    let apostrophe = |c: char| matches!(c, '\'' | '’' | '‘');
    let is_s = |c: char| matches!(c, 's' | 'S');
    let chars: Vec<(usize, char)> = name.char_indices().collect();
    // Where the text after the last owner starts: after "'s" at the end of a
    // word, or "s'" before a space (at the very end it may close a quote).
    let cut = chars.windows(2).enumerate().rev().find_map(|(i, w)| {
        let (a, b) = (w[0].1, w[1].1);
        let next = chars.get(i + 2);
        let owner = match next {
            Some(&(_, c)) => {
                c.is_whitespace() && ((apostrophe(a) && is_s(b)) || (is_s(a) && apostrophe(b)))
            }
            None => apostrophe(a) && is_s(b),
        };
        owner.then(|| next.map_or(name.len(), |n| n.0))
    });
    let Some(cut) = cut else {
        return name.to_string();
    };
    match name[cut..].trim() {
        "" => "Bluetooth".to_string(),
        rest => rest.to_string(),
    }
}

/// RAM modules from SMBIOS, in one "Memory slots" port.
pub fn add_memory(snap: &mut Snapshot, mem: &Memory) {
    if mem.modules.is_empty() {
        snap.notes.push(tr("memory-unreported").into());
        return;
    }
    let total_gb: u64 = mem.modules.iter().map(|m| m.size_mb).sum::<u64>() / 1024;
    let kind = mem.modules[0].kind;
    let slots = mem.slots.max(mem.modules.len());
    snap.memory_slots = Some(slots);
    // Channels from the bank names ("P0 CHANNEL A", "BANK 0"), when given.
    let mut channels: Vec<String> = mem
        .modules
        .iter()
        .filter_map(|m| {
            let b = m.bank.to_uppercase();
            b.find("CHANNEL").map(|i| b[i + 7..].trim().to_string())
        })
        .collect();
    channels.sort();
    channels.dedup();
    let running = mem
        .modules
        .iter()
        .map(|m| m.configured_mts)
        .filter(|&v| v > 0)
        .min();
    let mut spec = msg!(
        "memory-spec",
        kind = kind,
        used = mem.modules.len(),
        total = slots,
        size = total_gb
    );
    if let (Some(mts), n) = (running, channels.len())
        && n > 0
    {
        // 8 bytes per channel per transfer.
        let gbs = f64::from(mts) * 8.0 * n as f64 / 1000.0;
        spec.push_str(" · ");
        spec.push_str(&msg!(
            "memory-channels",
            count = n,
            bandwidth = format!("{gbs:.0}")
        ));
    }
    let port_id = "mem:slots".to_string();
    snap.ports.push(Port {
        id: port_id.clone(),
        name: tr("memory").into(),
        kind: PortKind::MemorySlots,
        bus: Bus::Memory,
        capable: None,
        user_visible: false,
        on_usb2_hub: false,
        spec,
        place: None,
        number: None,
    });
    for (i, m) in mem.modules.iter().enumerate() {
        let gb = m.size_mb as f64 / 1024.0;
        let size = if gb.fract() == 0.0 {
            format!("{gb:.0} GB")
        } else {
            format!("{gb:.1} GB")
        };
        let name = if m.manufacturer.is_empty() {
            format!("{size} {}", m.kind)
        } else {
            format!("{} {size} {}", m.manufacturer, m.kind)
        };
        let mut d = Device::new(
            format!("mem:{i}:{}", m.slot),
            name,
            Kind::Memory,
            Bus::Memory,
        );
        d.port = Some(port_id.clone());
        // The slot is part of the device ID above. Localize only the displayed value.
        let slot = match m.slot.as_str() {
            "Unified memory" => tr("unified-memory"),
            s => s,
        };
        d.bus_label = format!(
            "{} · {}",
            m.kind,
            if slot.is_empty() {
                tr("unnamed-slot")
            } else {
                slot
            }
        );
        if m.configured_mts > 0 {
            d.running = Some(Speed::Ram {
                mts: m.configured_mts,
            });
        }
        // Rated is the firmware's (JEDEC) speed; a kit running faster on an
        // XMP/EXPO profile is rated at what it runs at.
        let rated = m.rated_mts.max(m.configured_mts);
        if rated > 0 {
            d.capable = Some(Speed::Ram { mts: rated });
        }
        if d.is_slow() {
            d.limit = Some(Limit::Unknown);
        }
        d.manufacturer = Some(m.manufacturer.clone()).filter(|s| !s.is_empty());
        d.extra = [
            ("Size", size),
            (
                "Type",
                if m.form.is_empty() {
                    m.kind.to_string()
                } else {
                    format!("{} {}", m.kind, m.form)
                },
            ),
            ("Slot", slot.to_string()),
            ("Bank", m.bank.clone()),
            ("Part number", m.part.clone()),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        d.search_query = if m.part.is_empty() {
            d.name.clone()
        } else {
            format!("{} {}", m.manufacturer, m.part).trim().to_string()
        };
        snap.devices.push(d);
    }
}

/// Whether a lower-case name says it's a microphone. Speakers from Microsoft
/// have "mic" in their name too, so "micro" doesn't count.
pub fn says_mic(name: &str) -> bool {
    name.contains("microphone") || name.replace("micro", "").contains("mic")
}

/// Whether a lower-case name says LAN or WLAN. Elan makes fingerprint readers
/// and touchscreens, and a Lancehead is a mouse.
fn says_lan(name: &str) -> bool {
    name.split(|c: char| !c.is_alphabetic())
        .any(|w| w.ends_with("lan") && w != "elan")
}

/// What a USB device is, from its interface classes and name.
pub fn usb_kind(ifs: &[(u8, u8, u8)], device_class: u8, name: &str) -> Kind {
    let has = |c: u8| ifs.iter().any(|i| i.0 == c);
    let n = name.to_lowercase();
    let says = |w: &[&str]| w.iter().any(|x| n.contains(x));
    if device_class == 0x09 || has(0x09) {
        return Kind::Hub;
    }
    if ifs.contains(&(0xe0, 0x01, 0x01)) || says(&["bluetooth"]) {
        return Kind::BluetoothRadio;
    }
    if has(0x08) {
        return Kind::Storage;
    }
    if has(0x0e) {
        return Kind::Camera;
    }
    let keyboards = ifs.iter().filter(|i| **i == (0x03, 1, 1)).count();
    let mice = ifs.iter().filter(|i| **i == (0x03, 1, 2)).count();
    if keyboards + mice > 0 && !has(0x01) {
        return if says(&["receiver", "dongle", "unifying", "lightspeed"]) {
            Kind::Receiver
        } else if says(&["keyboard"]) {
            Kind::Keyboard
        } else if says(&["mouse", "trackball"]) {
            Kind::Mouse
        } else if keyboards > mice {
            Kind::Keyboard
        } else if mice > keyboards {
            Kind::Mouse
        } else {
            Kind::Receiver
        };
    }
    if has(0x01) {
        return if says(&["bud", "airpod", "earphone"]) {
            Kind::Earbuds
        } else if says(&["headset", "headphone"]) {
            Kind::Headphones
        } else if says_mic(&n) {
            Kind::Microphone
        } else {
            Kind::Speaker
        };
    }
    if has(0x07) {
        return Kind::Printer;
    }
    if has(0x06) || says(&["phone", "iphone", "android"]) {
        return Kind::Phone;
    }
    if has(0x02) || has(0x0a) || says_lan(&n) || says(&["ethernet", "wi-fi", "wireless adapter"]) {
        return Kind::Network;
    }
    if says(&["controller", "gamepad"]) && has(0x03) {
        return Kind::Gamepad;
    }
    Kind::Other
}

/// The PCI path of each device (device first, bus 0 last), for working out
/// lane sources and slots.
pub type Chains = std::collections::HashMap<String, Vec<plugged_core::board::Hop>>;

/// Fill in where each device's lanes come from, the slot it sits in and a
/// first guess at its placement, then attach the board. `uplink` is the
/// chipset's upstream port and its link as the OS reports it.
pub fn finish_board(
    snap: &mut Snapshot,
    board: Option<plugged_core::Board>,
    chains: &Chains,
    uplink: Option<(plugged_core::board::Hop, Option<Speed>)>,
) {
    use plugged_core::board::{LaneSource, guess_placement, hops, lane_source};
    let portable = board.as_ref().is_some_and(|b| b.portable);
    let slots: Vec<(String, (u8, u8, u8))> = board
        .as_ref()
        .map(|b| {
            b.slots
                .iter()
                .filter_map(|s| s.root.map(|r| (s.name.clone(), r)))
                .collect()
        })
        .unwrap_or_default();
    // The board's own sound chip on an internal USB link: built-in audio
    // (the Audio tab, on the board), with the USB link kept as a fact.
    let maker = board.as_ref().map(|b| b.maker.clone()).unwrap_or_default();
    let port_names: std::collections::HashMap<String, String> = snap
        .ports
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    for d in &mut snap.devices {
        if plugged_core::board::is_onboard_usb_audio(d, &maker) {
            let link = d.bus_label.clone();
            let port = d.port.take().and_then(|p| port_names.get(&p).cloned());
            d.kind = plugged_core::Kind::SoundCard;
            d.bus = plugged_core::Bus::Audio;
            d.bus_label = tr("onboard-audio").into();
            d.extra
                .insert(0, ("Built in".into(), tr("onboard-audio-tip").into()));
            d.extra.insert(
                1,
                (
                    "Internal link".into(),
                    match port {
                        Some(p) => format!("{link} · {p}"),
                        None => link,
                    },
                ),
            );
        }
    }
    for i in 0..snap.devices.len() {
        let d = &snap.devices[i];
        let placement = guess_placement(d, snap);
        let (lanes, slot) = match chains.get(&d.id) {
            Some(chain) => {
                let lanes = lane_source(chain);
                // A slot only when the device sits right under the root
                // port the firmware names, and only one slot names it.
                let root = chain.last().and_then(|h| h.loc);
                let named: Vec<&String> = slots
                    .iter()
                    .filter(|(_, r)| hops(chain) == 2 && Some(*r) == root)
                    .map(|(n, _)| n)
                    .collect();
                let slot = match named.as_slice() {
                    [one] if lanes != Some(LaneSource::Chipset) => Some((*one).clone()),
                    _ => None,
                };
                (lanes, slot)
            }
            None => (None, None),
        };
        // In a laptop, a device right under a root port is soldered on or in
        // the one socket made for it. Behind a switch it may be in a dock or
        // a Thunderbolt enclosure, where another port can be faster.
        let fixed = portable
            && matches!(d.running, Some(Speed::Pcie { .. }))
            && chains.get(&d.id).is_some_and(|c| hops(c) <= 2);
        let d = &mut snap.devices[i];
        d.fixed = fixed;
        d.placement = placement;
        d.lanes_from = lanes;
        d.slot = slot;
    }
    // Graphics built into the CPU hang off an internal bridge that looks
    // like an x16 slot. It isn't one, and it takes none of the CPU's lanes.
    let built_in: Vec<String> = snap
        .devices
        .iter()
        .filter(|d| plugged_core::board::is_integrated_graphics(d))
        .filter_map(|d| d.port.clone())
        .collect();
    for d in &mut snap.devices {
        if plugged_core::board::is_integrated_graphics(d) {
            d.lanes_from = None;
            d.slot = None;
        }
    }
    for p in &mut snap.ports {
        if p.kind == plugged_core::PortKind::PcieSlot && built_in.contains(&p.id) {
            p.name = tr("built-in-cpu").into();
            p.spec = tr("internal-no-lanes").into();
        }
    }
    let Some(mut board) = board else { return };
    // A slot's lanes: those of the devices under its root port.
    for s in &mut board.slots {
        let Some(root) = s.root else { continue };
        let under: Vec<Option<LaneSource>> = chains
            .values()
            .filter(|c| c.len() >= 2 && c.last().and_then(|h| h.loc) == Some(root))
            .map(|c| lane_source(c))
            .collect();
        s.lanes_from = if under.contains(&Some(LaneSource::Chipset)) {
            Some(LaneSource::Chipset)
        } else {
            under.into_iter().flatten().next()
        };
    }
    if let Some((up, link)) = uplink {
        board.chipset_link = link.or_else(|| plugged_core::board::chipset_link_guess(&up));
    }
    if !board.model.is_empty() || !board.cpu.is_empty() {
        snap.board = Some(board);
    }
}

/// A display's best refresh rate at its current resolution, from the rates
/// it offers there. A rate one hertz above the current one is the same
/// rate (59 and 60 are both 59.94 Hz).
#[cfg_attr(
    not(any(windows, target_os = "macos", target_os = "linux")),
    allow(dead_code)
)]
pub fn best_rate(hz: u32, rates: &[u32]) -> u32 {
    let best = rates.iter().copied().max().unwrap_or(hz).max(hz);
    if best <= hz + 1 { hz } else { best }
}

#[cfg(test)]
mod tests {
    #[test]
    fn memory_layout_does_not_depend_on_the_caption() {
        use crate::smbios::{Memory, Module};
        let mut snap = super::Snapshot::default();
        super::add_memory(
            &mut snap,
            &Memory {
                modules: vec![Module {
                    slot: "DIMM A2".into(),
                    kind: "DDR5",
                    size_mb: 8192,
                    ..Default::default()
                }],
                slots: 4,
                ..Default::default()
            },
        );
        assert_eq!(snap.memory_slots, Some(4));
        assert_eq!(snap.devices[0].id, "mem:0:DIMM A2");
        assert!(snap.ports[0].spec.contains("1 of 4"));
    }

    #[test]
    fn best_rate_at_the_resolution() {
        use super::best_rate;
        assert_eq!(best_rate(60, &[60, 59, 120, 144]), 144);
        assert_eq!(best_rate(59, &[59, 60]), 59);
        assert_eq!(best_rate(144, &[60, 144]), 144);
        assert_eq!(best_rate(60, &[]), 60);
    }

    #[test]
    fn a_word_inside_another_word_is_not_the_kind() {
        use super::{Kind, usb_kind};
        let vendor = [(0xff, 0, 0)];
        assert_eq!(usb_kind(&vendor, 0, "ELAN:Fingerprint"), Kind::Other);
        for n in ["USB 10/100/1000 LAN", "802.11ac WLAN Adapter", "LAN9500A"] {
            assert_eq!(usb_kind(&vendor, 0, n), Kind::Network, "{n}");
        }
        let audio = [(0x01, 1, 0), (0x01, 2, 0)];
        assert_eq!(usb_kind(&audio, 0, "Microsoft Audio Dock"), Kind::Speaker);
        for n in ["Samson Go Mic", "GoMic", "USB Microphone"] {
            assert_eq!(usb_kind(&audio, 0, n), Kind::Microphone, "{n}");
        }
    }

    #[test]
    fn searches_leave_out_the_owner() {
        use super::search_name;
        assert_eq!(search_name("Sam's AirPods Pro"), "AirPods Pro");
        assert_eq!(search_name("Sam’s AirPods Pro"), "AirPods Pro");
        assert_eq!(search_name("AirPods Pro"), "AirPods Pro");
        assert_eq!(search_name("Sam's "), "Bluetooth");
        assert_eq!(search_name("Sam's"), "Bluetooth");
        assert_eq!(search_name("Sam‘s AirPods Pro"), "AirPods Pro");
        assert_eq!(search_name("SAM'S AIRPODS"), "AIRPODS");
        assert_eq!(search_name("James' AirPods"), "AirPods");
        assert_eq!(search_name("Chris’ iPhone"), "iPhone");
        assert_eq!(search_name("Sam's\u{a0}AirPods"), "AirPods");
        assert_eq!(search_name("Sam's Mom's AirPods"), "AirPods");
        assert_eq!(search_name("José's AirPods"), "AirPods");
        assert_eq!(search_name(""), "");
        assert_eq!(search_name("Bose QC35"), "Bose QC35");
        assert_eq!(search_name("Sam's ‘Buds’"), "‘Buds’");
        assert_eq!(search_name("James'"), "James'");
    }
}
