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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Driver {
    pub service: Option<String>,
    pub inf: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    pub provider: Option<String>,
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
    /// adapters): only fewer lanes count as slow.
    pub idles_down: bool,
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
    /// `/dev/sdb` on Linux, `disk4` on macOS. None: not ejectable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eject: Option<String>,
    /// A network adapter's link: speed, duplex, errors, Wi-Fi signal (F27).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<crate::netlink::NetLink>,
    /// A drive's own health report (F32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<crate::health::DriveHealth>,
}

impl Device {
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

    /// Below the device's own best, beyond normal idling.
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
            ) => (rw < cw && !self.wifi_lanes_enough()) || (!self.idles_down && rg < cg),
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
    /// Values the probe couldn't read, said once ("PCIe link speed: not
    /// reported"), never as errors.
    pub notes: Vec<String>,
    /// The motherboard, CPU and chipset, when the firmware says.
    #[serde(default)]
    pub board: Option<Board>,
}

impl Snapshot {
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
