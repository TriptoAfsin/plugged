// SPDX-License-Identifier: AGPL-3.0-or-later

//! Windows: CfgMgr32 for the device tree and properties, the USB hub driver
//! for port speeds, and CM_Register_Notification for changes. Read-only.

mod cm;
mod smbios;
mod usb;

use cm::Val;
use plugged_core::model::Driver;
use plugged_core::{Bus, Device, Kind, Limit, Port, PortKind, Snapshot, Speed};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The container every built-in device shares ("this computer").
const LOCAL_CONTAINER: &str = "00000000-0000-0000-ffff-ffffffffffff";

/// One device node, as Device Manager lists it.
#[derive(Clone, Debug, Default)]
struct Node {
    id: String,
    parent: Option<String>,
    class: String,
    enumerator: String,
    name: String,
    bus_desc: Option<String>,
    container: Option<String>,
    driver_key: Option<String>,
    service: Option<String>,
    manufacturer: Option<String>,
    hardware_ids: Vec<String>,
    location: Option<String>,
    problem: u32,
    removable: bool,
    driver: Option<Driver>,
    /// (current gen, current width, max gen, max width)
    pcie: Option<(u8, u8, u8, u8)>,
    battery: Option<u8>,
    connected: Option<bool>,
}

impl Node {
    fn read(id: String) -> Option<Node> {
        let inst = cm::locate(&id)?;
        let s = |k| {
            cm::prop(inst, k)
                .and_then(Val::str)
                .filter(|s: &String| !s.trim().is_empty())
        };
        let n = |k| cm::prop(inst, k).and_then(Val::num);
        let name = s(&cm::FRIENDLY_NAME)
            .or_else(|| s(&cm::DEVICE_DESC))
            .unwrap_or_else(|| id.clone());
        let driver_key = s(&cm::DRIVER_KEY);
        let driver = driver_key.as_ref().map(|_| Driver {
            service: s(&cm::SERVICE),
            inf: s(&cm::DRIVER_INF),
            version: s(&cm::DRIVER_VERSION),
            date: s(&cm::DRIVER_DATE),
            provider: s(&cm::DRIVER_PROVIDER),
        });
        let pcie = match (
            n(&cm::PCI_CUR_SPEED),
            n(&cm::PCI_CUR_WIDTH),
            n(&cm::PCI_MAX_SPEED),
            n(&cm::PCI_MAX_WIDTH),
        ) {
            (Some(cs), Some(cw), Some(ms), Some(mw)) if cs > 0 && cw > 0 => {
                Some((cs as u8, cw as u8, ms.max(cs) as u8, mw.max(cw) as u8))
            }
            _ => None,
        };
        Some(Node {
            parent: s(&cm::PARENT),
            class: s(&cm::CLASS).unwrap_or_default(),
            enumerator: s(&cm::ENUMERATOR)
                .unwrap_or_else(|| id.split('\\').next().unwrap_or_default().to_string())
                .to_uppercase(),
            bus_desc: s(&cm::BUS_REPORTED_DESC),
            container: s(&cm::CONTAINER_ID).map(|c| c.trim_matches(['{', '}']).to_lowercase()),
            service: s(&cm::SERVICE),
            manufacturer: s(&cm::MANUFACTURER),
            hardware_ids: match cm::prop(inst, &cm::HARDWARE_IDS) {
                Some(Val::List(v)) => v,
                _ => Vec::new(),
            },
            location: s(&cm::LOCATION_INFO),
            problem: n(&cm::PROBLEM_CODE).unwrap_or(0) as u32,
            // CM_DEVCAP_REMOVABLE
            removable: n(&cm::CAPABILITIES).is_some_and(|c| c & 0x4 != 0),
            battery: n(&cm::BT_BATTERY).map(|b| b.min(100) as u8),
            connected: match cm::prop(inst, &cm::IS_CONNECTED) {
                Some(Val::Bool(b)) => Some(b),
                _ => None,
            },
            name,
            driver_key,
            driver,
            pcie,
            id,
        })
    }

    fn is_software(&self) -> bool {
        matches!(self.enumerator.as_str(), "SWD" | "ROOT" | "HTREE" | "SW")
    }

    fn class_is(&self, c: &str) -> bool {
        self.class.eq_ignore_ascii_case(c)
    }

    fn pcie_running(&self) -> Option<Speed> {
        self.pcie.map(|(g, w, _, _)| Speed::Pcie {
            generation: g,
            width: w,
        })
    }
    fn pcie_max(&self) -> Option<Speed> {
        self.pcie.map(|(_, _, g, w)| Speed::Pcie {
            generation: g,
            width: w,
        })
    }
}

/// "Generic Monitor (Mi Monitor)" → "Mi Monitor"; "X SCSI Disk Device" → "X".
fn tidy(name: &str) -> String {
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

fn is_bt_device(n: &Node) -> bool {
    let u = n.id.to_uppercase();
    u.starts_with(r"BTHENUM\DEV_") || u.starts_with(r"BTHLE\DEV_")
}

/// Names Windows gives generic drivers; a better one is usually nearby.
fn generic(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        "usb composite device",
        "usb input device",
        "usb mass storage device",
        "usb attached scsi",
        "hid-compliant",
        "generic usb hub",
        "usb root hub",
        "generic bluetooth",
        "bluetooth le generic",
        "usb audio device",
        "usb video device",
        "generic pnp monitor",
        "unknown usb device",
        "bluetooth peripheral device",
        "device identification service",
    ]
    .iter()
    .any(|g| n.contains(g))
}

fn vid_pid(hardware_ids: &[String]) -> (Option<u16>, Option<u16>) {
    let find = |tag: &str| {
        hardware_ids.iter().find_map(|h| {
            let u = h.to_uppercase();
            let at = u.find(tag)? + tag.len();
            u.get(at..at + 4)
                .and_then(|x| u16::from_str_radix(x, 16).ok())
        })
    };
    (
        find("VID_").or_else(|| find("VEN_")),
        find("PID_").or_else(|| find("DEV_")),
    )
}

/// What a group of nodes (one physical device) is.
fn classify(nodes: &[&Node], name: &str) -> Kind {
    let has = |c: &str| nodes.iter().any(|n| n.class_is(c));
    let lname = name.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|w| lname.contains(w));
    if has("DiskDrive") || has("CDROM") {
        return Kind::Storage;
    }
    if has("Camera") || has("Image") {
        return Kind::Camera;
    }
    if has("Monitor") {
        return Kind::Monitor;
    }
    if nodes
        .iter()
        .any(|n| n.class_is("Display") && n.enumerator == "PCI")
    {
        return Kind::Graphics;
    }
    if has("XnaComposite")
        || has("XboxComposite")
        || says(&[
            "controller",
            "gamepad",
            "dualsense",
            "dualshock",
            "joystick",
        ]) && has("HIDClass")
    {
        return Kind::Gamepad;
    }
    let count = |c: &str| nodes.iter().filter(|n| n.class_is(c)).count();
    let (mice, keyboards) = (count("Mouse"), count("Keyboard"));
    if mice + keyboards > 0 {
        return if says(&["receiver", "dongle", "unifying", "lightspeed", "bolt"]) {
            Kind::Receiver
        } else if says(&["keyboard", "keeb"]) {
            Kind::Keyboard
        } else if says(&["mouse", "mice", "trackball"]) {
            Kind::Mouse
        } else if keyboards > mice {
            Kind::Keyboard
        } else if mice > keyboards {
            Kind::Mouse
        } else {
            Kind::Receiver
        };
    }
    if has("AudioEndpoint") || has("MEDIA") || has("AudioEndpointControl") {
        if says(&["bud", "airpod", "earphone", "earbud"]) {
            return Kind::Earbuds;
        }
        if says(&["headset", "headphone"]) {
            return Kind::Headphones;
        }
        // Render endpoints are flow 0, capture flow 1 ({0.0.1.…}).
        let render = nodes
            .iter()
            .any(|n| n.class_is("AudioEndpoint") && n.id.contains("{0.0.0."));
        let capture = nodes
            .iter()
            .any(|n| n.class_is("AudioEndpoint") && n.id.contains("{0.0.1."));
        if says(&["mic", "microphone"]) || capture && !render {
            return Kind::Microphone;
        }
        return Kind::Speaker;
    }
    if has("WPD") || says(&["phone"]) {
        return Kind::Phone;
    }
    if has("Printer") || has("PrintQueue") || nodes.iter().any(|n| n.enumerator == "USBPRINT") {
        return Kind::Printer;
    }
    if nodes
        .iter()
        .any(|n| n.class_is("Bluetooth") && matches!(n.enumerator.as_str(), "USB" | "PCI"))
    {
        return Kind::BluetoothRadio;
    }
    if has("Net") {
        return Kind::Network;
    }
    if says(&["pen", "stylus", "wacom"]) {
        return Kind::Pen;
    }
    if nodes.iter().all(|n| n.class_is("USB")) && says(&["hub"]) {
        return Kind::Hub;
    }
    if nodes.iter().any(|n| n.problem == 28) {
        return Kind::Unknown;
    }
    Kind::Other
}

/// USB running speed from the hub's report.
fn usb_running(c: &usb::Connection) -> Speed {
    if c.flags & 0x4 != 0 {
        Speed::USB_10G
    } else if c.flags & 0x1 != 0 || c.speed == 3 {
        Speed::USB_5G
    } else {
        match c.speed {
            0 => Speed::USB_LOW,
            1 => Speed::USB_FULL,
            _ => Speed::USB_HIGH,
        }
    }
}

/// What the device itself can do; below SuperSpeed Windows doesn't say, so
/// the running speed stands (never a guess).
fn usb_capable(c: &usb::Connection) -> Speed {
    if c.flags & 0x8 != 0 {
        Speed::USB_10G
    } else if c.flags & 0x2 != 0 {
        Speed::USB_5G
    } else {
        usb_running(c)
    }
}

fn polling_hz(c: &usb::Connection) -> Option<u32> {
    let interval = *c.interrupt_in.iter().filter(|&&i| i > 0).min()?;
    Some(match c.speed {
        // Low and full speed: bInterval in milliseconds.
        0 | 1 => 1_000 / u32::from(interval),
        // High speed and up: 2^(bInterval-1) microframes of 125 µs.
        _ => 8_000 >> u32::from(interval.saturating_sub(1)).min(13),
    })
}

/// A USB port's attachment, keyed by the attached device's instance ID.
struct UsbLink {
    port_id: String,
    conn: usb::Connection,
    on_usb2_hub: bool,
    port_usb3: bool,
}

pub fn snapshot() -> Snapshot {
    let nodes: Vec<Node> = cm::present_ids()
        .into_iter()
        .filter_map(Node::read)
        .collect();
    let by_id: HashMap<&str, &Node> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let by_driver: HashMap<String, &str> = nodes
        .iter()
        .filter_map(|n| {
            n.driver_key
                .as_ref()
                .map(|k| (k.to_lowercase(), n.id.as_str()))
        })
        .collect();
    let mut snap = Snapshot::default();

    // USB ports.
    let mut usb_links: HashMap<String, UsbLink> = HashMap::new();
    let mut controllers: Vec<String> = Vec::new();
    for hub in usb::hubs() {
        let hub_node = by_id.get(hub.instance_id.as_str());
        let is_root = hub.kind == usb::HubType::Root
            || hub_node.is_some_and(|n| n.name.to_lowercase().contains("root hub"));
        let usb2_hub = hub.kind == usb::HubType::Usb2;
        let owner = if is_root {
            let ctrl = hub_node
                .and_then(|n| n.parent.clone())
                .unwrap_or_else(|| hub.instance_id.clone());
            if !controllers.contains(&ctrl) {
                controllers.push(ctrl.clone());
            }
            let i = controllers.iter().position(|c| *c == ctrl).unwrap_or(0) + 1;
            format!("controller {i}")
        } else {
            hub_node
                .map(|n| {
                    n.bus_desc
                        .as_deref()
                        .filter(|d| !generic(d))
                        .map(tidy)
                        .unwrap_or_else(|| "USB hub".into())
                })
                .unwrap_or_else(|| "USB hub".into())
        };
        for p in &hub.ports {
            let port_id = format!("usb:{}:{}", hub.instance_id, p.index);
            let usb3 = p.protocols & 0x4 != 0;
            let connected_child = p
                .connection
                .as_ref()
                .and_then(|c| c.driver_key.as_ref())
                .and_then(|k| by_driver.get(&k.to_lowercase()).copied());
            // Show connected ports, and free ports a person can reach (one
            // entry per physical port: the SuperSpeed side, or a lone one).
            let show = connected_child.is_some() || (p.user_connectable && (usb3 || !p.companion));
            if !show {
                continue;
            }
            let running_cap = p.connection.as_ref().map(usb_running);
            let capable = if usb2_hub {
                Some(Speed::USB_HIGH)
            } else if usb3 {
                Some(if running_cap.is_some_and(|s| s.mbps() >= 10_000) {
                    Speed::USB_10G
                } else {
                    Speed::USB_5G
                })
            } else if p.protocols & 0x2 != 0 || p.protocols == 0 {
                Some(Speed::USB_HIGH)
            } else {
                Some(Speed::USB_FULL)
            };
            let kind = if p.type_c {
                PortKind::UsbC
            } else if p.user_connectable {
                PortKind::UsbA
            } else {
                PortKind::UsbInternal
            };
            let label = match kind {
                PortKind::UsbC => "USB-C",
                PortKind::UsbInternal => "Internal USB",
                _ => "USB",
            };
            let spec = format!(
                "{} · {}",
                capable
                    .map(|s| s.standard())
                    .unwrap_or_else(|| "USB".into()),
                if usb2_hub {
                    "USB 2.0 hub".to_string()
                } else {
                    owner.clone()
                }
            );
            snap.ports.push(Port {
                id: port_id.clone(),
                name: format!("{label} · port {}", p.index),
                kind,
                bus: plugged_core::Bus::Usb,
                capable,
                user_visible: p.user_connectable,
                on_usb2_hub: usb2_hub,
                spec,
            });
            if let (Some(child), Some(conn)) = (connected_child, p.connection.clone()) {
                usb_links.insert(
                    child.to_string(),
                    UsbLink {
                        port_id,
                        conn,
                        on_usb2_hub: usb2_hub,
                        port_usb3: usb3,
                    },
                );
            }
        }
    }

    // Bluetooth radios become ports their devices hang off.
    let mut bt_port = None;
    for n in nodes
        .iter()
        .filter(|n| n.class_is("Bluetooth") && matches!(n.enumerator.as_str(), "USB" | "PCI"))
    {
        let id = format!("bt:{}", n.id);
        snap.ports.push(Port {
            id: id.clone(),
            name: tidy(&n.name),
            kind: PortKind::BluetoothRadio,
            bus: Bus::Bluetooth,
            capable: None,
            user_visible: false,
            on_usb2_hub: false,
            spec: format!(
                "Bluetooth radio · on {}",
                if n.enumerator == "USB" { "USB" } else { "PCIe" }
            ),
        });
        bt_port.get_or_insert(id);
    }

    // Group nodes into physical devices: one per container, and each
    // built-in node on its own.
    let mut groups: BTreeMap<String, Vec<&Node>> = BTreeMap::new();
    for n in &nodes {
        let key = match n.container.as_deref() {
            Some(c) if c != LOCAL_CONTAINER => format!("c:{c}"),
            _ => format!("n:{}", n.id),
        };
        groups.entry(key).or_default().push(n);
    }

    for (key, group) in groups {
        let internal = key.starts_with("n:");
        let in_group: HashSet<&str> = group.iter().map(|n| n.id.as_str()).collect();
        let tops: Vec<&Node> = group
            .iter()
            .copied()
            .filter(|n| n.parent.as_deref().is_none_or(|p| !in_group.contains(p)))
            .collect();
        let primary = tops
            .iter()
            .copied()
            .find(|n| usb_links.contains_key(&n.id))
            .or_else(|| group.iter().copied().find(|n| is_bt_device(n)))
            .or_else(|| tops.iter().copied().find(|n| !n.is_software()))
            .or_else(|| group.iter().copied().find(|n| !n.is_software()))
            .unwrap_or(group[0]);
        if std::env::var_os("PLUGGED_DEBUG").is_some() && !internal {
            eprintln!("== {key}  primary={}", primary.id);
            for n in &group {
                eprintln!(
                    "   {:<14} {:<10} {:<40} prob={} pcie={:?}",
                    n.class, n.enumerator, n.name, n.problem, n.pcie
                );
            }
        }

        // Name: the drive's model, the device's own product string, the
        // Bluetooth name, else the most telling node.
        let defining = [
            "Camera", "Image", "Monitor", "Mouse", "Keyboard", "MEDIA", "Net", "Printer", "WPD",
        ];
        let real = |n: &&Node| !generic(&n.name) && !n.is_software();
        let name = group
            .iter()
            .find(|n| n.class_is("DiskDrive") && real(n))
            .map(|n| n.name.clone())
            .or_else(|| {
                primary
                    .bus_desc
                    .clone()
                    .filter(|d| primary.enumerator == "USB" && !generic(d))
            })
            .or_else(|| {
                Some(primary)
                    .filter(|p| is_bt_device(p) && !generic(&p.name))
                    .map(|p| p.name.clone())
            })
            .or_else(|| {
                defining.iter().find_map(|c| {
                    group
                        .iter()
                        .find(|n| n.class_is(c) && real(n))
                        .map(|n| n.name.clone())
                })
            })
            .or_else(|| {
                Some(primary)
                    .filter(|p| !generic(&p.name))
                    .map(|p| p.name.clone())
            })
            .or_else(|| group.iter().find(|n| real(n)).map(|n| n.name.clone()))
            .unwrap_or_else(|| primary.name.clone());
        let name = tidy(&name);
        let kind = classify(&group, &name);

        // Devices paired to a receiver (Logitech, gaming dongles) have their
        // own container under the receiver's: they share its link.
        let mut link = usb_links.get(&primary.id);
        let mut via = None;
        if link.is_none()
            && !internal
            && !primary.enumerator.starts_with("BTH")
            && let Some(a) = ancestor(primary, &by_id, |a| usb_links.contains_key(&a.id))
        {
            link = usb_links.get(&a.id);
            via = Some(tidy(
                a.bus_desc
                    .as_deref()
                    .filter(|d| !generic(d))
                    .unwrap_or(&a.name),
            ));
        }

        let bus = if link.is_some() || primary.enumerator == "USB" {
            Bus::Usb
        } else if primary.enumerator.starts_with("BTH") {
            Bus::Bluetooth
        } else if kind == Kind::Monitor {
            Bus::Display
        } else if kind == Kind::Storage {
            Bus::Storage
        } else if kind == Kind::Network {
            Bus::Network
        } else if primary.enumerator == "HDAUDIO" {
            Bus::Audio
        } else if primary.enumerator == "PCI" {
            Bus::Pcie
        } else {
            Bus::Other
        };

        let (vid, pid) = vid_pid(&primary.hardware_ids);
        let mut d = Device::new(key.clone(), name.clone(), kind, bus);
        d.instance_ids = group.iter().map(|n| n.id.clone()).collect();
        d.vendor_id = vid;
        d.product_id = pid;
        d.manufacturer = primary.manufacturer.clone().filter(|m| !m.starts_with('('));
        // 22 = disabled on purpose, 45 = not connected: not problems.
        if let Some(n) = group
            .iter()
            .find(|n| n.problem != 0 && n.problem != 22 && n.problem != 45)
        {
            d.problem = n.problem;
            if group.len() > 1 && n.id != primary.id {
                let part = tidy(&n.name);
                d.problem_part = Some(if part == name {
                    match n.class.to_lowercase().as_str() {
                        "ports" => "its serial port".to_string(),
                        "hidclass" => "its HID interface".to_string(),
                        "media" => "its audio part".to_string(),
                        "usb" => "its USB interface".to_string(),
                        c => format!("its {c} part"),
                    }
                } else {
                    format!("“{part}”")
                });
            }
        }
        d.has_driver = !group.iter().any(|n| n.problem == 28);
        // The driver of the part that makes the device what it is.
        let main_class = match kind {
            Kind::Storage => "DiskDrive",
            Kind::Camera => "Camera",
            Kind::Microphone
            | Kind::Speaker
            | Kind::Headphones
            | Kind::Earbuds
            | Kind::SoundCard => "MEDIA",
            Kind::Mouse => "Mouse",
            Kind::Keyboard | Kind::Receiver => "Keyboard",
            Kind::Monitor => "Monitor",
            Kind::Network => "Net",
            Kind::Graphics => "Display",
            Kind::Printer => "Printer",
            _ => "",
        };
        d.driver = group
            .iter()
            .copied()
            .find(|n| n.class_is(main_class) && n.driver.is_some())
            .or_else(|| Some(primary).filter(|p| p.driver.is_some()))
            .or_else(|| {
                group
                    .iter()
                    .copied()
                    .find(|n| !n.is_software() && n.driver.is_some())
            })
            .and_then(|n| n.driver.clone());
        d.battery = group.iter().find_map(|n| n.battery);

        // Hidden by default (F54): software-only groups, hubs and radios
        // (they show as ports), built-in plumbing, and the empty HID slots
        // a receiver keeps for devices that aren't paired.
        d.hidden = group.iter().all(|n| n.is_software())
            || matches!(kind, Kind::Hub | Kind::BluetoothRadio)
            || (internal && !interesting_internal(primary))
            || (via.is_some() && matches!(kind, Kind::Other | Kind::Unknown));

        if let Some(l) = link {
            let running = usb_running(&l.conn);
            let capable = usb_capable(&l.conn);
            d.port = Some(l.port_id.clone());
            d.running = Some(running);
            d.capable = Some(capable);
            if via.is_none() {
                d.vendor_id = Some(l.conn.vendor_id);
                d.product_id = Some(l.conn.product_id);
            }
            if running.mbps() < capable.mbps() {
                d.limit = Some(if l.on_usb2_hub {
                    Limit::Hub
                } else if !l.port_usb3 {
                    Limit::Port
                } else if running.mbps() <= 480 {
                    Limit::CableOrAdapter
                } else {
                    Limit::Unknown
                });
            }
            let uasp = group.iter().any(|n| {
                n.service
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case("UASPStor"))
            });
            d.bus_label = match &via {
                Some(r) => format!("{} · via {r}", running.standard()),
                None if kind == Kind::Storage => {
                    format!(
                        "{} · {}",
                        running.standard(),
                        if uasp { "UASP" } else { "BOT" }
                    )
                }
                None => running.standard(),
            };
            if matches!(
                kind,
                Kind::Mouse | Kind::Keyboard | Kind::Gamepad | Kind::Receiver
            ) {
                d.polling_hz = polling_hz(&l.conn);
            }
            d.removable = kind == Kind::Storage;
            if l.conn.is_hub && via.is_none() {
                d.hidden = true;
            }
        } else if primary.enumerator.starts_with("BTH") {
            d.port = bt_port.clone();
            d.connected = primary.connected.unwrap_or(true);
            d.bus_label = if group.iter().any(|n| n.enumerator.starts_with("BTHLE")) {
                "Bluetooth LE".into()
            } else {
                "Bluetooth Classic".into()
            };
        }

        // PCIe: the device's own link, or an NVMe drive's controller's.
        let pcie_node = if primary.pcie.is_some() && primary.enumerator == "PCI" {
            Some(primary)
        } else if kind == Kind::Storage && link.is_none() {
            ancestor(primary, &by_id, |a| a.pcie.is_some() && is_nvme(a))
        } else {
            None
        };
        if let Some(pn) = pcie_node {
            d.running = pn.pcie_running();
            d.capable = pn.pcie_max();
            d.idles_down = kind == Kind::Graphics;
            d.port = pcie_port(&mut snap, pn);
            if d.is_slow() {
                d.limit = Some(Limit::Unknown);
            }
        }

        match kind {
            Kind::Storage if link.is_none() => {
                if pcie_node.is_some() {
                    d.bus_label = "NVMe · PCIe".into();
                } else if let Some(c) = ancestor(primary, &by_id, |a| {
                    a.class_is("HDC") || a.name.to_lowercase().contains("sata")
                }) {
                    d.bus_label = "SATA · AHCI".into();
                    let id = format!("sata:{}", c.id);
                    if snap.port(&id).is_none() {
                        snap.ports.push(Port {
                            id: id.clone(),
                            name: "SATA controller".into(),
                            kind: PortKind::StorageController,
                            bus: Bus::Storage,
                            capable: Some(Speed::Sata { generation: 3 }),
                            user_visible: true,
                            on_usb2_hub: false,
                            spec: format!("{} · AHCI", tidy(&c.name)),
                        });
                    }
                    d.port = Some(id);
                }
                d.removable = primary.removable;
            }
            Kind::Graphics => d.bus_label = "PCI Express".into(),
            Kind::Monitor => {
                if let Some(gpu) = primary.parent.as_deref().and_then(|p| by_id.get(p)) {
                    let id = format!("gpu:{}", gpu.id);
                    if snap.port(&id).is_none() {
                        snap.ports.push(Port {
                            id: id.clone(),
                            name: format!("{} outputs", short_gpu(&gpu.name)),
                            kind: PortKind::DisplayOutput,
                            bus: Bus::Display,
                            capable: None,
                            user_visible: true,
                            on_usb2_hub: false,
                            spec: "Display outputs".into(),
                        });
                    }
                    d.port = Some(id);
                }
                d.bus_label = "Display".into();
            }
            _ => {}
        }
        if primary.enumerator == "HDAUDIO" {
            d.kind = Kind::SoundCard;
            d.bus = Bus::Audio;
            d.bus_label = "HD Audio".into();
        }
        if kind == Kind::Network && pcie_node.is_some() {
            d.bus_label = "PCI Express".into();
        }

        d.search_query = match (d.vendor_id, d.product_id) {
            (Some(v), Some(p)) if d.bus == Bus::Usb && via.is_none() => {
                format!("{name} USB VID_{v:04X} PID_{p:04X}")
            }
            _ => name.clone(),
        };
        d.raw = raw_props(primary);
        snap.devices.push(d);
    }

    memory(&mut snap);

    snap.devices.sort_by(|a, b| {
        a.bus
            .cmp(&b.bus)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    snap
}

fn is_nvme(n: &Node) -> bool {
    n.name.to_lowercase().contains("nvm")
        || n.service
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("stornvme"))
}

/// The PCIe slot a device sits in: its parent bridge. Bridges don't report
/// their own link on Windows, so the slot is named after what's in it.
fn pcie_port(snap: &mut Snapshot, dev: &Node) -> Option<String> {
    let parent = dev.parent.as_deref()?;
    let id = format!("pcie:{parent}");
    if snap.port(&id).is_none() {
        let cap = dev.pcie_max();
        let width = match cap {
            Some(Speed::Pcie { width, .. }) => width,
            _ => 1,
        };
        snap.ports.push(Port {
            id: id.clone(),
            name: format!("PCIe x{width} · {}", short_location(dev)),
            kind: PortKind::PcieSlot,
            bus: Bus::Pcie,
            capable: cap,
            user_visible: true,
            on_usb2_hub: false,
            spec: cap.map(|c| c.standard()).unwrap_or_default(),
        });
    }
    Some(id)
}

/// RAM modules from SMBIOS, in one "Memory slots" port.
fn memory(snap: &mut Snapshot) {
    let mem = smbios::memory();
    if mem.modules.is_empty() {
        snap.notes
            .push("Memory modules: not reported by the firmware.".into());
        return;
    }
    let total_gb: u64 = mem.modules.iter().map(|m| m.size_mb).sum::<u64>() / 1024;
    let kind = mem.modules[0].kind;
    let slots = mem.slots.max(mem.modules.len());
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
    let mut spec = format!(
        "{kind} · {} of {slots} slots · {total_gb} GB",
        mem.modules.len()
    );
    if let (Some(mts), n) = (running, channels.len())
        && n > 0
    {
        // 8 bytes per channel per transfer.
        let gbs = f64::from(mts) * 8.0 * n as f64 / 1000.0;
        spec.push_str(&format!(
            " · {n} channel{} · ~{gbs:.0} GB/s",
            if n == 1 { "" } else { "s" }
        ));
    }
    let port_id = "mem:slots".to_string();
    snap.ports.push(Port {
        id: port_id.clone(),
        name: "Memory".into(),
        kind: PortKind::MemorySlots,
        bus: Bus::Memory,
        capable: None,
        user_visible: false,
        on_usb2_hub: false,
        spec,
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
        d.bus_label = format!(
            "{} · {}",
            m.kind,
            if m.slot.is_empty() { "slot" } else { &m.slot }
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
            ("Slot", m.slot.clone()),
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

/// Built-in devices worth listing; the rest is system plumbing (F54).
fn interesting_internal(n: &Node) -> bool {
    if n.is_software() {
        return false;
    }
    let c = n.class.to_lowercase();
    match c.as_str() {
        "display" | "diskdrive" | "cdrom" | "camera" | "image" | "monitor" | "mouse"
        | "keyboard" | "biometric" => true,
        "net" => matches!(n.enumerator.as_str(), "PCI" | "USB"),
        "media" => n.enumerator == "HDAUDIO" || n.enumerator == "PCI",
        _ => n.problem == 28,
    }
}

fn ancestor<'a>(
    n: &Node,
    by_id: &HashMap<&str, &'a Node>,
    pred: impl Fn(&Node) -> bool,
) -> Option<&'a Node> {
    let mut cur = n.parent.as_deref().and_then(|p| by_id.get(p).copied());
    for _ in 0..16 {
        let a = cur?;
        if pred(a) {
            return Some(a);
        }
        cur = a.parent.as_deref().and_then(|p| by_id.get(p).copied());
    }
    None
}

/// "PCI bus 1, device 0, function 0" → "bus 1".
fn short_location(n: &Node) -> String {
    n.location
        .as_deref()
        .and_then(|l| l.split(',').next())
        .map(|s| s.trim().trim_start_matches("PCI ").to_string())
        .unwrap_or_else(|| "slot".into())
}

fn short_gpu(name: &str) -> String {
    name.split(" (").next().unwrap_or(name).to_string()
}

fn raw_props(n: &Node) -> Vec<(String, String)> {
    let mut v = vec![
        ("Instance ID".into(), n.id.clone()),
        ("Class".into(), n.class.clone()),
        ("Enumerator".into(), n.enumerator.clone()),
    ];
    if let Some(s) = &n.service {
        v.push(("Service".into(), s.clone()));
    }
    if let Some(l) = &n.location {
        v.push(("Location".into(), l.clone()));
    }
    for h in n.hardware_ids.iter().take(4) {
        v.push(("Hardware ID".into(), h.clone()));
    }
    if let Some((cg, cw, mg, mw)) = n.pcie {
        v.push((
            "PCIe link".into(),
            format!("gen {cg} x{cw} (max gen {mg} x{mw})"),
        ));
    }
    v
}

// ---- Change notifications -------------------------------------------------

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_NOTIFY_ACTION, CM_NOTIFY_EVENT_DATA, CM_NOTIFY_FILTER,
    CM_NOTIFY_FILTER_FLAG_ALL_DEVICE_INSTANCES, CM_NOTIFY_FILTER_TYPE_DEVICEINSTANCE,
    CM_Register_Notification, CM_Unregister_Notification, CR_SUCCESS, HCMNOTIFICATION,
};

type Callback = Box<dyn Fn() + Send + Sync>;

pub struct Watch {
    handle: HCMNOTIFICATION,
    _callback: Box<Callback>,
}

// SAFETY: the notification handle is only used to unregister, from Drop.
#[allow(unsafe_code)]
unsafe impl Send for Watch {}

impl Drop for Watch {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: unregistering the handle this Watch registered; Windows
        // waits for running callbacks before it returns.
        let _ = unsafe { CM_Unregister_Notification(self.handle) };
    }
}

#[allow(unsafe_code)]
unsafe extern "system" fn on_event(
    _h: HCMNOTIFICATION,
    context: *const core::ffi::c_void,
    _action: CM_NOTIFY_ACTION,
    _data: *const CM_NOTIFY_EVENT_DATA,
    _size: u32,
) -> u32 {
    if !context.is_null() {
        // SAFETY: `context` is the Box<Callback> owned by the live Watch.
        let cb = unsafe { &*(context as *const Callback) };
        cb();
    }
    0
}

/// Device instance arrivals and removals, for every device. Listening only.
#[allow(unsafe_code)]
pub fn watch(callback: Callback) -> Option<Watch> {
    let callback = Box::new(callback);
    let mut filter = CM_NOTIFY_FILTER {
        cbSize: std::mem::size_of::<CM_NOTIFY_FILTER>() as u32,
        Flags: CM_NOTIFY_FILTER_FLAG_ALL_DEVICE_INSTANCES,
        FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINSTANCE,
        ..Default::default()
    };
    filter.cbSize = std::mem::size_of::<CM_NOTIFY_FILTER>() as u32;
    let mut handle = HCMNOTIFICATION::default();
    let ctx: *const Callback = &*callback;
    // SAFETY: `filter` is fully initialised; `ctx` points into the Box kept
    // in the returned Watch, which unregisters before it is freed.
    let cr =
        unsafe { CM_Register_Notification(&filter, Some(ctx.cast()), Some(on_event), &mut handle) };
    (cr == CR_SUCCESS).then_some(Watch {
        handle,
        _callback: callback,
    })
}
