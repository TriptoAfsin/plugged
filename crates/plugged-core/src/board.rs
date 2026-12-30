// SPDX-License-Identifier: AGPL-3.0-or-later

//! The motherboard: which devices get their PCIe lanes from the CPU and
//! which from the chipset, the board's slots, and where each device is
//! plugged in (back panel, front panel, on the board). Pure rules; the
//! probes supply the PCI tree and the firmware's slot table.

use crate::Speed;
use crate::i18n::tr;
use crate::model::{Bus, Device, Kind, PortKind, Snapshot};
use serde::{Deserialize, Serialize};

/// Where a device's PCIe lanes come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaneSource {
    Cpu,
    Chipset,
}

impl LaneSource {
    pub fn label(self) -> &'static str {
        match self {
            LaneSource::Cpu => "CPU",
            LaneSource::Chipset => tr("chipset"),
        }
    }

    pub fn origin(self) -> &'static str {
        match self {
            LaneSource::Cpu => tr("lanes-cpu"),
            LaneSource::Chipset => tr("lanes-chipset"),
        }
    }
}

/// Where on the computer a device is plugged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    Back,
    Front,
    Board,
}

impl Placement {
    pub const ALL: [Placement; 3] = [Placement::Back, Placement::Front, Placement::Board];

    pub fn label(self) -> &'static str {
        match self {
            Placement::Back => tr("back-panel"),
            Placement::Front => tr("front-panel"),
            Placement::Board => tr("on-board"),
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Placement::Back => tr("back"),
            Placement::Front => tr("front"),
            Placement::Board => tr("board"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Placement::Back => "back-panel",
            Placement::Front => "front-panel",
            Placement::Board => "board",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    Pcie,
    M2,
    Other,
}

/// One expansion slot from the firmware's table (SMBIOS type 9).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    /// The name printed on the board: "PCIE1", "M2_1", or a part reference
    /// like "J3502" when that's all the firmware says.
    pub name: String,
    pub kind: SlotKind,
    /// Lanes the slot is wired for (0 when not reported).
    pub width: u8,
    pub in_use: bool,
    /// The root port the slot hangs off, as (bus, device, function).
    pub root: Option<(u8, u8, u8)>,
    pub lanes_from: Option<LaneSource>,
}

/// The board, the CPU and the chipset link.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub maker: String,
    pub model: String,
    /// The board's revision ("1.0"), when the firmware says.
    #[serde(default)]
    pub version: String,
    pub cpu: String,
    /// "B850", "Z790"; None on systems without a separate chipset.
    pub chipset: Option<String>,
    /// The link between the chipset and the CPU, when known.
    pub chipset_link: Option<Speed>,
    pub slots: Vec<Slot>,
    /// Internal connectors the firmware lists ("USB 3.2", "Front Audio").
    pub headers: Vec<String>,
    /// A laptop, tablet or other portable (the firmware's chassis type):
    /// no back panel, front panel or slots to place devices in.
    #[serde(default)]
    pub portable: bool,
}

/// Whether an SMBIOS chassis type (System Enclosure, byte 5, low 7 bits)
/// is a portable computer: portable, laptop, notebook, hand held, sub
/// notebook, tablet, convertible or detachable.
pub fn chassis_portable(code: u8) -> bool {
    matches!(code & 0x7f, 0x08..=0x0b | 0x0e | 0x1e..=0x20)
}

/// One PCI function on the way from a device up to the CPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hop {
    pub vendor: u16,
    pub device: u16,
    /// (bus, device, function), when known.
    pub loc: Option<(u8, u8, u8)>,
}

const AMD: u16 = 0x1022;
const INTEL: u16 = 0x8086;

/// AMD chipset switch ports (Promontory). Anything behind one of these gets
/// its lanes from the chipset. Upstream ports first: 600/800 series,
/// X570, 500 series, 400 series.
const AMD_CHIPSET_UP: [u16; 4] = [0x43F4, 0x57AD, 0x43E9, 0x43C6];
const AMD_CHIPSET_DOWN: [u16; 5] = [0x43F5, 0x57A3, 0x57A4, 0x43EA, 0x43C7];

pub fn is_chipset_uplink(h: &Hop) -> bool {
    h.vendor == AMD && AMD_CHIPSET_UP.contains(&h.device)
}

fn is_chipset_port(h: &Hop) -> bool {
    h.vendor == AMD && (AMD_CHIPSET_UP.contains(&h.device) || AMD_CHIPSET_DOWN.contains(&h.device))
}

/// A Radeon card's own switch: RX 5000 and newer cards have one between the
/// slot and the graphics chip. The chip's link to it always runs at full
/// speed, whatever the slot does; the switch's upstream port has the link
/// that matters.
const ATI: u16 = 0x1002;
const CARD_SWITCH_UP: u16 = 0x1478;
const CARD_SWITCH_DOWN: u16 = 0x1479;

/// Whether `parent` and `grandparent`, as (vendor, device), are that switch.
pub fn is_card_switch(parent: (u16, u16), grandparent: (u16, u16)) -> bool {
    parent == (ATI, CARD_SWITCH_DOWN) && grandparent == (ATI, CARD_SWITCH_UP)
}

/// How many PCI functions there are from the device to the CPU or chipset,
/// not counting a card's own switch: 2 is a device right under a root port.
pub fn hops(chain: &[Hop]) -> usize {
    chain
        .iter()
        .filter(|h| h.vendor != ATI || !matches!(h.device, CARD_SWITCH_UP | CARD_SWITCH_DOWN))
        .count()
}

/// Where the lanes of the device at `chain[0]` come from. `chain` runs from
/// the device up to the function on bus 0 (its root port, or the device
/// itself when it's built into the CPU or chipset).
pub fn lane_source(chain: &[Hop]) -> Option<LaneSource> {
    if chain.iter().any(is_chipset_port) {
        return Some(LaneSource::Chipset);
    }
    let top = chain.last()?;
    match top.vendor {
        AMD => Some(LaneSource::Cpu),
        // Intel: the CPU's root ports are devices 1 (the x16 slot) and 6
        // (the CPU's M.2), plus 7 and 13 (Thunderbolt and USB in the CPU);
        // the PCH's are 26 to 29, and its USB, SATA and audio sit at 20, 23
        // and 31.
        INTEL => match top.loc.map(|l| l.1) {
            Some(1 | 6 | 7 | 13) => Some(LaneSource::Cpu),
            Some(20 | 23 | 26..=29 | 31) => Some(LaneSource::Chipset),
            _ => None,
        },
        _ => None,
    }
}

/// The chipset's usual link to the CPU, when the probe can't read it.
pub fn chipset_link_guess(uplink: &Hop) -> Option<Speed> {
    let generation = match uplink.device {
        0x43F4 | 0x57AD => 4,
        0x43E9 | 0x43C6 => 3,
        _ => return None,
    };
    Some(Speed::Pcie {
        generation,
        width: 4,
    })
}

/// "MAG B850 TOMAHAWK MAX WIFI (MS-7E62)" → "B850".
pub fn chipset_from_model(model: &str) -> Option<String> {
    model
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|w| {
            let b = w.as_bytes();
            (4..=5).contains(&b.len())
                && matches!(b[0], b'A' | b'B' | b'H' | b'X' | b'Z' | b'Q' | b'W')
                && b[1..4].iter().all(u8::is_ascii_digit)
                && b.get(4).is_none_or(|c| c.is_ascii_uppercase())
        })
        .map(str::to_string)
}

/// Graphics built into the CPU: AMD's "Radeon(TM) Graphics" and
/// "Radeon 780M Graphics", Intel's UHD, Iris and Arc (no model number).
/// They reach the CPU over an internal link, not a slot's lanes.
pub fn is_integrated_graphics(d: &Device) -> bool {
    if d.kind != Kind::Graphics {
        return false;
    }
    let n = d.name.to_lowercase();
    let n = n.trim();
    [
        "(tm) graphics",
        "radeon graphics",
        "uhd graphics",
        "iris",
        "intel(r) graphics",
    ]
    .iter()
    .any(|k| n.contains(k))
        || n == "intel(r) arc(tm) graphics"
        || (n.contains("radeon") && (n.ends_with("m graphics") || n.contains("vega")))
}

/// "PCI\VEN_1B21&DEV_1064&SUBSYS_…" (anywhere in `id`) → (0x1B21, 0x1064).
pub fn pci_ids(id: &str) -> Option<(u16, u16)> {
    let up = id.to_uppercase();
    let hex = |key: &str| {
        let at = up.find(key)? + key.len();
        u16::from_str_radix(up.get(at..at + 4)?, 16).ok()
    };
    Some((hex("VEN_")?, hex("DEV_")?))
}

/// SATA ports on a SATA controller chip with a fixed count, and the chip's
/// name, by PCI IDs. Chipset SATA varies from board to board, so it isn't
/// listed. A board can wire fewer ports than the chip has.
pub fn sata_ports(vendor: u16, device: u16) -> Option<(u8, &'static str)> {
    match (vendor, device) {
        (0x1B21, 0x0612) => Some((2, "ASMedia ASM1062")),
        (0x1B21, 0x1064) => Some((4, "ASMedia ASM1064")),
        (0x1B21, 0x1164) => Some((4, "ASMedia ASM1164")),
        (0x1B21, 0x1166) => Some((6, "ASMedia ASM1166")),
        (0x197B, 0x0582) => Some((2, "JMicron JMB582")),
        (0x197B, 0x0585) => Some((5, "JMicron JMB585")),
        (0x1B4B, 0x9215) => Some((4, "Marvell 88SE9215")),
        _ => None,
    }
}

/// The SMBIOS slot type byte → kind. 0x14..0x17 are M.2 sockets; the PCIe
/// family is 0xA5..0xC6 (and 0x1F..0x25 for the newer PCIe codes).
pub fn slot_kind(code: u8) -> SlotKind {
    match code {
        0x14..=0x17 => SlotKind::M2,
        0x1F..=0x25 | 0xA5..=0xC6 => SlotKind::Pcie,
        _ => SlotKind::Other,
    }
}

/// The SMBIOS slot width byte → lanes.
pub fn slot_width(code: u8) -> u8 {
    match code {
        0x08 => 1,
        0x09 => 2,
        0x0A => 4,
        0x0B => 8,
        0x0C => 12,
        0x0D => 16,
        0x0E => 32,
        _ => 0,
    }
}

/// The USB vendor IDs a board maker uses for the audio chip it wires to an
/// internal USB port (Realtek ALC4080/ALC4082 and the like, on most boards
/// since 2021).
fn board_audio_vendors(maker: &str) -> &'static [u16] {
    let m = maker.to_lowercase();
    if m.contains("micro-star") || m.starts_with("msi") {
        &[0x0DB0]
    } else if m.contains("asus") {
        &[0x0B05]
    } else if m.contains("gigabyte") {
        &[0x0414]
    } else if m.contains("asrock") {
        &[0x26CE]
    } else {
        &[]
    }
}

/// An audio device that is the motherboard's own sound chip on an internal
/// USB link: the board maker's vendor ID, and only a bare name ("USB
/// Audio") or a Realtek one, so the same maker's headsets don't count.
pub fn is_onboard_usb_audio(d: &Device, board_maker: &str) -> bool {
    let audio = matches!(
        d.kind,
        Kind::SoundCard | Kind::Speaker | Kind::Headphones | Kind::Microphone
    );
    let n = d.name.trim().to_lowercase();
    let bare = matches!(
        n.as_str(),
        "usb audio" | "usb audio device" | "usb audio class 2.0"
    ) || n.contains("realtek");
    d.bus == Bus::Usb
        && audio
        && bare
        && d.vendor_id
            .is_some_and(|v| board_audio_vendors(board_maker).contains(&v))
}

/// A first guess at where a device is plugged in. Firmware location data
/// is too often wrong to trust (every port "rear", internal RGB headers
/// included), so this goes by what the device is; the user corrects it.
pub fn guess_placement(d: &Device, snap: &Snapshot) -> Option<Placement> {
    match d.bus {
        // The board, CPU and firmware aren't plugged in anywhere.
        Bus::Bluetooth | Bus::System => return None,
        Bus::Memory | Bus::Pcie | Bus::Audio => return Some(Placement::Board),
        _ => {}
    }
    // Lighting and cooler controllers live on internal headers, whatever
    // the firmware says about their port.
    let n = d.name.to_lowercase();
    if [
        "mystic light",
        "mystique",
        "rgb",
        "aura",
        "polychrome",
        "led controller",
        "lighting",
        "commander",
        "kraken",
        "argb",
    ]
    .iter()
    .any(|k| n.contains(k))
    {
        return Some(Placement::Board);
    }
    if d.kind == Kind::Monitor {
        return Some(Placement::Back);
    }
    let port = d.port.as_deref().and_then(|p| snap.port(p));
    match port.map(|p| p.kind) {
        Some(PortKind::UsbInternal) => Some(Placement::Board),
        Some(PortKind::UsbA | PortKind::UsbC) => Some(if port.is_some_and(|p| !p.user_visible) {
            Placement::Board
        } else {
            Placement::Back
        }),
        Some(PortKind::PcieSlot | PortKind::MemorySlots | PortKind::StorageController) => {
            Some(Placement::Board)
        }
        Some(PortKind::DisplayOutput) => Some(Placement::Back),
        _ if d.bus == Bus::Usb => Some(Placement::Back),
        _ if matches!(d.bus, Bus::Storage | Bus::Network) && !d.removable => Some(Placement::Board),
        _ => None,
    }
}

/// Lanes a device asks for: the width it can run at, else what it runs at.
pub fn lanes_of(d: &Device) -> Option<u8> {
    match d.capable.or(d.running)? {
        Speed::Pcie { width, .. } => Some(width),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onboard_usb_audio() {
        let audio = |name: &str, vid: u16| {
            let mut d = Device::new("u", name, Kind::SoundCard, Bus::Usb);
            d.vendor_id = Some(vid);
            d
        };
        let msi = "Micro-Star International Co., Ltd.";
        assert!(is_onboard_usb_audio(&audio("USB Audio", 0x0DB0), msi));
        assert!(is_onboard_usb_audio(
            &audio("Realtek USB2.0 Audio", 0x0DB0),
            msi
        ));
        assert!(is_onboard_usb_audio(
            &audio("USB Audio", 0x0B05),
            "ASUSTeK COMPUTER INC."
        ));
        // A headset from the board's maker, another maker's chip, a dongle.
        assert!(!is_onboard_usb_audio(
            &audio("ROG Delta S", 0x0B05),
            "ASUSTeK COMPUTER INC."
        ));
        assert!(!is_onboard_usb_audio(&audio("USB Audio", 0x0B05), msi));
        assert!(!is_onboard_usb_audio(&audio("USB Audio", 0x0D8C), msi));
    }

    fn hop(vendor: u16, device: u16, loc: (u8, u8, u8)) -> Hop {
        Hop {
            vendor,
            device,
            loc: Some(loc),
        }
    }

    #[test]
    fn integrated_graphics_and_sata_chips() {
        let gpu = |name: &str| Device::new("g", name, Kind::Graphics, Bus::Pcie);
        for n in [
            "AMD Radeon(TM) Graphics",
            "AMD Radeon 780M Graphics",
            "Intel(R) UHD Graphics 770",
            "Intel(R) Iris(R) Xe Graphics",
            "Intel(R) Arc(TM) Graphics",
        ] {
            assert!(is_integrated_graphics(&gpu(n)), "{n}");
        }
        for n in [
            "NVIDIA GeForce RTX 5070",
            "AMD Radeon RX 7900 XTX",
            "Intel(R) Arc(TM) A770 Graphics",
        ] {
            assert!(!is_integrated_graphics(&gpu(n)), "{n}");
        }
        assert_eq!(
            pci_ids(r"sata:PCI\VEN_1B21&DEV_1064&SUBSYS_21161B21&REV_02\6&a571220&0&00380011"),
            Some((0x1B21, 0x1064))
        );
        assert_eq!(pci_ids("sata:0000:0a:00.0"), None);
        assert_eq!(sata_ports(0x1B21, 0x1064), Some((4, "ASMedia ASM1064")));
        assert_eq!(sata_ports(0x1022, 0x7901), None);
    }

    #[test]
    fn amd_chipset_and_cpu() {
        // NVMe behind Promontory 21: device, downstream, upstream, root port.
        let chip = [
            hop(0x144D, 0xA809, (6, 0, 0)),
            hop(AMD, 0x43F5, (5, 8, 0)),
            hop(AMD, 0x43F4, (4, 0, 0)),
            hop(AMD, 0x14DB, (0, 2, 1)),
        ];
        assert_eq!(lane_source(&chip), Some(LaneSource::Chipset));
        let cpu = [hop(0x10DE, 0x2F04, (1, 0, 0)), hop(AMD, 0x14DB, (0, 1, 1))];
        assert_eq!(lane_source(&cpu), Some(LaneSource::Cpu));
        assert!(is_chipset_uplink(&chip[2]));
        assert_eq!(
            chipset_link_guess(&chip[2]),
            Some(Speed::Pcie {
                generation: 4,
                width: 4
            })
        );
    }

    #[test]
    fn intel_root_ports() {
        let cpu = [
            hop(0x10DE, 0x2684, (1, 0, 0)),
            hop(INTEL, 0xA70D, (0, 1, 0)),
        ];
        assert_eq!(lane_source(&cpu), Some(LaneSource::Cpu));
        let pch = [
            hop(0x15B7, 0x5017, (4, 0, 0)),
            hop(INTEL, 0x7A40, (0, 28, 0)),
        ];
        assert_eq!(lane_source(&pch), Some(LaneSource::Chipset));
        let unknown = [hop(0x1AF4, 0x1000, (0, 3, 0))];
        assert_eq!(lane_source(&unknown), None);
    }

    #[test]
    fn chipset_names() {
        assert_eq!(
            chipset_from_model("MAG B850 TOMAHAWK MAX WIFI (MS-7E62)").as_deref(),
            Some("B850")
        );
        assert_eq!(
            chipset_from_model("ROG STRIX Z790-E GAMING").as_deref(),
            Some("Z790")
        );
        assert_eq!(
            chipset_from_model("X870E AORUS MASTER").as_deref(),
            Some("X870E")
        );
        assert_eq!(chipset_from_model("MacBookPro18,3"), None);
    }

    #[test]
    fn placement_guesses() {
        use crate::model::{Port, PortKind};
        let mut snap = Snapshot::default();
        snap.ports.push(Port {
            id: "u1".into(),
            name: "USB · port 1".into(),
            kind: PortKind::UsbA,
            bus: Bus::Usb,
            capable: None,
            user_visible: true,
            on_usb2_hub: false,
            spec: String::new(),
            place: None,
            number: None,
        });
        let mut kb = Device::new("kb", "USB Keyboard", Kind::Keyboard, Bus::Usb);
        kb.port = Some("u1".into());
        assert_eq!(guess_placement(&kb, &snap), Some(Placement::Back));
        let mut rgb = Device::new("rgb", "MYSTIC LIGHT", Kind::Other, Bus::Usb);
        rgb.port = Some("u1".into());
        assert_eq!(guess_placement(&rgb, &snap), Some(Placement::Board));
        let gpu = Device::new("gpu", "RTX", Kind::Graphics, Bus::Pcie);
        assert_eq!(guess_placement(&gpu, &snap), Some(Placement::Board));
        let bt = Device::new("bt", "Buds", Kind::Earbuds, Bus::Bluetooth);
        assert_eq!(guess_placement(&bt, &snap), None);
    }

    #[test]
    fn slot_codes() {
        assert_eq!(slot_kind(0x17), SlotKind::M2);
        assert_eq!(slot_kind(0xAA), SlotKind::Pcie);
        assert_eq!(slot_width(0x0D), 16);
        assert_eq!(slot_width(0x0A), 4);
    }
}
