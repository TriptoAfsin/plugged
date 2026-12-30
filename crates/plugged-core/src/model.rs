// SPDX-License-Identifier: AGPL-3.0-or-later

//! The device model: what a probe reports and the UI shows.

use crate::board::{Board, LaneSource, Placement};
use crate::speed::Speed;
use serde::{Deserialize, Serialize};

/// How a device is connected (the title-bar tabs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bus {
    /// The CPU and the firmware: in the board, not plugged into anything.
    System,
    Memory,
    Usb,
    Pcie,
    Storage,
    Bluetooth,
    Display,
    Audio,
    Network,
    Other,
}

impl Bus {
    pub const ALL: [Bus; 10] = [
        Bus::System,
        Bus::Memory,
        Bus::Usb,
        Bus::Pcie,
        Bus::Storage,
        Bus::Bluetooth,
        Bus::Display,
        Bus::Audio,
        Bus::Network,
        Bus::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Bus::System => "System",
            Bus::Memory => "Memory",
            Bus::Usb => "USB",
            Bus::Pcie => "PCIe",
            Bus::Storage => "Storage",
            Bus::Bluetooth => "Bluetooth",
            Bus::Display => "Display",
            Bus::Audio => "Audio",
            Bus::Network => "Network",
            Bus::Other => "Other",
        }
    }
}

/// What a device is (grouping by kind, and its icon).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Motherboard,
    Processor,
    Firmware,
    Memory,
    Storage,
    Graphics,
    Monitor,
    Mouse,
    Keyboard,
    Gamepad,
    Receiver,
    Pen,
    Microphone,
    Speaker,
    Headphones,
    Earbuds,
    SoundCard,
    Camera,
    Network,
    BluetoothRadio,
    Phone,
    Printer,
    Hub,
    Controller,
    Other,
    Unknown,
}

impl Kind {
    /// Group label when grouping by kind (SPECIFICATION.md §4).
    pub fn group(self) -> &'static str {
        match self {
            Kind::Motherboard | Kind::Processor | Kind::Firmware => "System",
            Kind::Memory => "Memory",
            Kind::Storage => "Storage",
            Kind::Graphics | Kind::Monitor => "Display",
            Kind::Mouse | Kind::Keyboard | Kind::Gamepad | Kind::Receiver | Kind::Pen => "Input",
            Kind::Microphone
            | Kind::Speaker
            | Kind::Headphones
            | Kind::Earbuds
            | Kind::SoundCard => "Audio",
            Kind::Camera => "Video capture",
            Kind::Network | Kind::BluetoothRadio => "Network",
            Kind::Phone | Kind::Printer | Kind::Hub | Kind::Controller | Kind::Other => "Other",
            Kind::Unknown => "Unknown",
        }
    }

    /// The icon name in `assets/icons/` (DESIGN.md § Icons).
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Motherboard => "board",
            Kind::Processor => "cpu",
            Kind::Firmware => "firmware",
            Kind::Memory => "ram",
            Kind::Storage => "ssd",
            Kind::Graphics => "gpu",
            Kind::Monitor => "monitor",
            Kind::Mouse => "mouse",
            Kind::Keyboard => "keyboard",
            Kind::Gamepad => "gamepad",
            Kind::Receiver => "receiver",
            Kind::Pen => "pen",
            Kind::Microphone => "mic",
            Kind::Speaker => "speaker",
            Kind::Headphones => "headphones",
            Kind::Earbuds => "earbuds",
            Kind::SoundCard => "sound",
            Kind::Camera => "webcam",
            Kind::Network => "ethernet",
            Kind::BluetoothRadio => "bluetooth",
            Kind::Phone => "phone",
            Kind::Printer => "printer",
            Kind::Hub => "hub",
            Kind::Controller => "chipset",
            Kind::Other => "plug",
            Kind::Unknown => "unknown",
        }
    }
}

/// Which part keeps a link below what the device can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limit {
    /// The port or slot can't go faster.
    Port,
    /// A hub between the port and the device.
    Hub,
    /// Port supports more, so the cable or an adapter is the likely limit.
    CableOrAdapter,
    /// Can't tell which part; only that the link is below the device's best.
    Unknown,
}

/// Where devices attach: a USB port, a PCIe slot, a Bluetooth radio, a GPU
/// output, a storage controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortKind {
    UsbA,
    UsbC,
    UsbInternal,
    PcieSlot,
    BluetoothRadio,
    DisplayOutput,
    StorageController,
    MemorySlots,
    Motherboard,
    CpuSocket,
    Firmware,
    Other,
}

impl PortKind {
    pub fn icon(self) -> &'static str {
        match self {
            PortKind::UsbA | PortKind::UsbInternal => "usb",
            PortKind::UsbC => "usbc",
            PortKind::PcieSlot => "pcie",
            PortKind::BluetoothRadio => "bluetooth",
            PortKind::DisplayOutput => "monitor",
            PortKind::StorageController => "sata",
            PortKind::MemorySlots => "ram",
            PortKind::Motherboard => "board",
            PortKind::CpuSocket => "cpu",
            PortKind::Firmware => "firmware",
            PortKind::Other => "plug",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Port {
    /// Stable within a snapshot; `Device::port` points here.
    pub id: String,
    pub name: String,
    pub kind: PortKind,
    pub bus: Bus,
    /// The best the port or slot can do, when the OS says.
    pub capable: Option<Speed>,
    /// A person can plug something in here (not an internal header).
    pub user_visible: bool,
    /// Hub ports: the hub is a USB 2.0 hub (limits everything behind it).
    pub on_usb2_hub: bool,
    /// One line for the card: "USB 3.2 Gen 1 · 900 mA".
    pub spec: String,
    /// USB: the heading it's listed under ("Rear USB", "USB hub 2"), and its
    /// number there (ports.rs). `name` says both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Driver {
    pub service: Option<String>,
    pub inf: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    pub provider: Option<String>,
}

/// See `Device::hub_power`: what the port gives, and what's asked, in mA.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubPower {
    pub gets: u32,
    pub asks: u32,
}

/// One physical device (a Windows device container, or an internal device).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Device {
    /// Stable across scans and reboots where the OS allows (container ID).
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub bus: Bus,
    /// Full bus label for the detail panel: "USB 3.2 Gen 1 · UASP".
    pub bus_label: String,
    pub port: Option<String>,
    pub running: Option<Speed>,
    pub capable: Option<Speed>,
    /// Set when `running` is below `capable`.
    pub limit: Option<Limit>,
    /// The link drops its PCIe generation when idle (GPUs, network
    /// adapters): only fewer lanes count as slow, and not even those while
    /// a graphics card rests (`lanes_at_rest`).
    pub idles_down: bool,
    /// Its PCIe link is wired by the computer's maker, with no other slot to
    /// move it to (inside a laptop): running below its best isn't a fault.
    #[serde(default)]
    pub fixed: bool,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub manufacturer: Option<String>,
    pub driver: Option<Driver>,
    /// The OS's problem code (Device Manager's yellow mark), 0 = none.
    pub problem: u32,
    /// Which part of the device reports the problem, when it's one of
    /// several (a sound card's serial port).
    #[serde(default)]
    pub problem_part: Option<String>,
    pub has_driver: bool,
    /// Removable storage (Safe eject applies).
    pub removable: bool,
    /// Polling rate of input devices, in Hz.
    pub polling_hz: Option<u32>,
    pub battery: Option<u8>,
    /// Power the device asks for, in mA (USB).
    pub power_ma: Option<u32>,
    /// A hub without its own power supply whose devices may ask for more
    /// than its port gives (F23).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub_power: Option<HubPower>,
    /// Software devices and other non-hardware entries.
    pub hidden: bool,
    /// Paired but switched off or out of range (Bluetooth).
    #[serde(default = "yes")]
    pub connected: bool,
    /// Facts only this kind of device has, in order, for the detail panel:
    /// ("Size", "16 GB"), ("Slot", "DIMM_A1").
    #[serde(default)]
    pub extra: Vec<(String, String)>,
    /// Where its PCIe lanes come from (PCIe devices, and USB and SATA
    /// devices through their controller).
    #[serde(default)]
    pub lanes_from: Option<LaneSource>,
    /// The board slot it sits in, when the firmware names it ("PCIE1").
    #[serde(default)]
    pub slot: Option<String>,
    /// Where it's plugged in: a guess the user can correct.
    #[serde(default)]
    pub placement: Option<Placement>,
    /// What the search button searches for: model and IDs, never labels
    /// or serials (SPECIFICATION.md F07).
    pub search_query: String,
    /// The OS instance IDs that make up this device.
    pub instance_ids: Vec<String>,
    /// Every property the OS reported, for the Raw section (F55).
    pub raw: Vec<(String, String)>,
    /// What Safe eject hands the OS (F33): a device instance ID on Windows,
    /// `/dev/sdb@…` on Linux, `disk4@…` on macOS (after the @, what tells the
    /// drive from another that gets its name later). None: not ejectable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eject: Option<String>,
    /// A network adapter's link: speed, duplex, errors, Wi-Fi signal (F27).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<crate::netlink::NetLink>,
    /// A drive's own health report (F32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<crate::health::DriveHealth>,
}

/// A short stand-in for an ID that may hold a serial number: `prefix-` and 8
/// hex digits (FNV-1a). The same ID always gives the same stand-in.
fn short_id(prefix: &str, id: &str) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in id.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{prefix}-{h:08x}")
}

impl Device {
    /// A handle that's safe to show or share: `d-3f2a1b9c`.
    pub fn handle(&self) -> String {
        short_id("d", &self.id)
    }

    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: Kind, bus: Bus) -> Self {
        let name = name.into();
        Device {
            id: id.into(),
            search_query: name.clone(),
            name,
            kind,
            bus,
            bus_label: bus.label().into(),
            port: None,
            running: None,
            capable: None,
            limit: None,
            idles_down: false,
            fixed: false,
            vendor_id: None,
            product_id: None,
            manufacturer: None,
            driver: None,
            problem: 0,
            problem_part: None,
            has_driver: true,
            removable: false,
            polling_hz: None,
            battery: None,
            power_ma: None,
            hub_power: None,
            hidden: false,
            connected: true,
            extra: Vec::new(),
            lanes_from: None,
            slot: None,
            placement: None,
            instance_ids: Vec::new(),
            raw: Vec::new(),
            eject: None,
            link: None,
            health: None,
        }
    }

    /// A Wi-Fi adapter (its link says so, or its name does).
    pub fn is_wifi(&self) -> bool {
        if self.kind != Kind::Network {
            return false;
        }
        if let Some(l) = &self.link {
            return l.wireless;
        }
        let n = self.name.to_lowercase();
        ["wi-fi", "wifi", "wireless", "wlan", "802.11"]
            .iter()
            .any(|k| n.contains(k))
    }

    /// A Wi-Fi card on fewer lanes than it supports, at PCIe 3.0 or newer.
    /// One lane then carries about 7.9 Gbps, more than Wi-Fi delivers in
    /// practice, and M.2 Wi-Fi sockets are usually wired with one lane.
    pub fn wifi_lanes_enough(&self) -> bool {
        match (self.running, self.capable) {
            (
                Some(Speed::Pcie {
                    generation: rg,
                    width: rw,
                }),
                Some(Speed::Pcie { width: cw, .. }),
            ) => self.is_wifi() && rw >= 1 && rw < cw && rg >= 3,
            _ => false,
        }
    }

    /// A wired network adapter whose PCIe link, though narrower than the
    /// card supports, still carries more than its network port does.
    pub fn network_lanes_enough(&self) -> bool {
        let (Some(run @ Speed::Pcie { width: rw, .. }), Some(Speed::Pcie { width: cw, .. })) =
            (self.running, self.capable)
        else {
            return false;
        };
        self.kind == Kind::Network
            && !self.is_wifi()
            && rw < cw
            && self.network_mbps().is_some_and(|need| run.mbps() >= need)
    }

    /// What a wired adapter's network port can carry: the speed its name
    /// says or the one it's linked at, whichever is more.
    pub(crate) fn network_mbps(&self) -> Option<u64> {
        let linked = self.link.as_ref().filter(|l| l.up).and_then(|l| l.mbps);
        let named = match crate::netlink::expected_mbps(&self.name) {
            (mbps, true) => Some(mbps),
            _ => None,
        };
        linked.max(named)
    }

    /// Whether a lower PCIe generation on all its lanes is worth a warning.
    /// A PCIe 4.0 or 5.0 drive in a 3.0 slot is the usual case of a board
    /// older than the drive: a note says so. Below 3.0 it's an old slot or a
    /// link that came up slower than it should. Devices that idle down, and
    /// the sound function of a graphics card that does, never count.
    fn old_generation(&self, running: u8, capable: u8) -> bool {
        !self.idles_down && self.kind != Kind::SoundCard && running < 3 && running < capable
    }

    /// A graphics card (or its sound function) at rest: a link slowed to
    /// PCIe 1.0 or 2.0 may have fewer lanes too, and gets them back under
    /// load. NVIDIA documents both. At PCIe 3.0 or newer the card isn't
    /// resting, and a slot known to have fewer lanes is a real limit.
    pub fn lanes_at_rest(&self) -> bool {
        let (
            Some(Speed::Pcie {
                generation: rg,
                width: rw,
            }),
            Some(Speed::Pcie {
                generation: cg,
                width: cw,
            }),
        ) = (self.running, self.capable)
        else {
            return false;
        };
        matches!(self.kind, Kind::Graphics | Kind::SoundCard)
            && self.limit != Some(Limit::Port)
            && rw < cw
            && rg < 3
            && rg < cg
    }

    /// Below the device's own best, beyond normal idling, in a way that may
    /// be worth doing something about.
    pub fn is_slow(&self) -> bool {
        match (self.running, self.capable) {
            (
                Some(Speed::Pcie {
                    generation: rg,
                    width: rw,
                }),
                Some(Speed::Pcie {
                    generation: cg,
                    width: cw,
                }),
            ) => {
                !self.fixed
                    && ((rw < cw
                        && !self.wifi_lanes_enough()
                        && !self.network_lanes_enough()
                        && !self.lanes_at_rest())
                        || self.old_generation(rg, cg))
            }
            (Some(r), Some(c)) => r.mbps() < c.mbps(),
            _ => false,
        }
    }

    /// "USB 2.0", "PCIe", "NVMe", "BT LE": the table's Bus column.
    pub fn bus_short(&self) -> String {
        self.bus_label
            .split(" · ")
            .next()
            .unwrap_or(self.bus.label())
            .to_string()
    }
}

fn yes() -> bool {
    true
}

/// Everything a probe saw at one moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub ports: Vec<Port>,
    /// The Board view needs the count, not the translated memory card text.
    #[serde(skip)]
    pub memory_slots: Option<usize>,
    /// Values the probe couldn't read, said once ("PCIe link speed: not
    /// reported"), never as errors.
    pub notes: Vec<String>,
    /// The motherboard, CPU and chipset, when the firmware says.
    #[serde(default)]
    pub board: Option<Board>,
}

impl Snapshot {
    /// This snapshot and its issues without the OS's IDs, which can hold
    /// serial numbers and Bluetooth addresses (AGENTS.md §3). Devices and
    /// ports get short stand-ins, so what points at them still does. A new
    /// field that can carry an OS ID must be cleared here too.
    pub fn without_os_ids(&self, issues: &[crate::Issue]) -> (Snapshot, Vec<crate::Issue>) {
        let mut snap = self.clone();
        for d in &mut snap.devices {
            d.id = d.handle();
            d.port = d.port.as_deref().map(|p| short_id("p", p));
            d.instance_ids.clear();
            d.raw.clear();
            d.eject = None;
        }
        for p in &mut snap.ports {
            p.id = short_id("p", &p.id);
        }
        let mut issues = issues.to_vec();
        for i in &mut issues {
            i.device = short_id("d", &i.device);
        }
        (snap, issues)
    }

    pub fn visible(&self) -> impl Iterator<Item = &Device> {
        self.devices.iter().filter(|d| !d.hidden)
    }

    /// Visible and connected right now.
    pub fn connected(&self) -> impl Iterator<Item = &Device> {
        self.visible().filter(|d| d.connected)
    }

    pub fn device(&self, id: &str) -> Option<&Device> {
        self.devices.iter().find(|d| d.id == id)
    }

    pub fn port(&self, id: &str) -> Option<&Port> {
        self.ports.iter().find(|p| p.id == id)
    }

    /// Devices attached to a port, visible ones only.
    pub fn on_port<'a>(&'a self, port: &'a str) -> impl Iterator<Item = &'a Device> {
        self.visible()
            .filter(move |d| d.port.as_deref() == Some(port))
    }
}
