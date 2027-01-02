// SPDX-License-Identifier: AGPL-3.0-or-later

//! Windows: CfgMgr32 for the device tree and properties, the USB hub driver
//! for port speeds, and CM_Register_Notification for changes. Read-only.

pub mod background;
mod canvas;
mod cm;
mod cpu;
mod display;
mod drive_temps;
pub mod echo;
mod face;
mod health;
pub mod leftovers;
mod net;
pub mod process;
pub mod sensor;
mod smbios;
pub mod startup_task;
mod stats;
pub mod strip;
mod temps;
mod usb;
mod wmi;

use crate::common::{search_name, tidy};
use cm::Val;
use plugged_core::model::Driver;
use plugged_core::{Bus, Device, Kind, Limit, Port, PortKind, Snapshot, Speed, i18n::tr, msg};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Safe eject: see `cm::eject`.
pub fn eject(id: &str) -> Result<(), String> {
    cm::eject(id)
}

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

/// What to call a device Windows has no name for: its ID without the last
/// part, which can be a serial number ("USB\\VID_1234&PID_5678"). Names go
/// into reports and web searches. A Bluetooth ID holds the address in the
/// middle too, so none of it is used.
fn name_from_id(id: &str) -> String {
    if id.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("BTH")) {
        return "Bluetooth".into();
    }
    match id.rsplit_once('\\') {
        Some((model, _)) => model.to_string(),
        None => plugged_core::i18n::tr("unknown").to_string(),
    }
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
            .unwrap_or_else(|| name_from_id(&id));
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
        let (vendor, device) = vid_pid(&self.hardware_ids);
        self.pcie.map(|(_, _, g, w)| {
            Speed::Pcie {
                generation: g,
                width: w,
            }
            .as_wired(vendor, device, self.pcie_running())
        })
    }
}

fn is_bt_device(n: &Node) -> bool {
    let u = n.id.to_uppercase();
    u.starts_with(r"BTHENUM\DEV_") || u.starts_with(r"BTHLE\DEV_")
}

/// A hub that only says it's a hub: "USB2.0 Hub", "USB 2.0 Hub", "4-Port USB
/// 3.0 Hub". They all read "USB hub", so they're counted together.
fn plain_hub(name: &str) -> bool {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .all(|w| {
            matches!(
                w,
                "usb" | "hub" | "port" | "generic" | "standard" | "superspeed"
            )
        })
}

/// Names Windows gives generic drivers; a better one is usually nearby.
fn generic(name: &str) -> bool {
    let n = name.to_lowercase();
    // Bare product strings some chips report (a board's Realtek codec says
    // "USB Audio"): Windows' own name for the device says more.
    if matches!(n.trim(), "usb audio" | "usb audio class 2.0" | "usb device") {
        return true;
    }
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

/// Whether a USB device's first interface is a mouse and not a keyboard.
/// Gaming mice add keyboard interfaces for their macro buttons, often more
/// than one, so counting alone calls them keyboards.
fn first_interface_is_mouse(nodes: &[&Node]) -> bool {
    let first = |c: &str| {
        nodes
            .iter()
            .any(|n| n.class_is(c) && n.id.to_uppercase().contains("&MI_00"))
    };
    first("Mouse") && !first("Keyboard")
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
        } else if keyboards > mice && !first_interface_is_mouse(nodes) {
            Kind::Keyboard
        } else if mice != keyboards {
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
        if crate::common::says_mic(&lname) || capture && !render {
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

/// The devices in one container. Usually that's one, but a dock gives its
/// hubs and everything built into it (network adapter, audio) the same
/// container (issue #30). When there's a hub in it, each other device on a
/// hub's port is its own, with the parts below it; the hubs and whatever
/// hangs off none of those stay together, first and without an ID.
fn split_dock<'a>(
    group: Vec<&'a Node>,
    hubs: &HashSet<&str>,
) -> Vec<(Option<&'a str>, Vec<&'a Node>)> {
    if !group.iter().any(|n| hubs.contains(n.id.as_str())) {
        return vec![(None, group)];
    }
    let by_id: HashMap<&str, &'a Node> = group.iter().map(|n| (n.id.as_str(), *n)).collect();
    let on_a_hub = |n: &Node| {
        !hubs.contains(n.id.as_str()) && n.parent.as_deref().is_some_and(|p| hubs.contains(p))
    };
    let mut rest = Vec::new();
    let mut own: BTreeMap<&'a str, Vec<&'a Node>> = BTreeMap::new();
    for n in group {
        let top = if on_a_hub(n) {
            Some(n)
        } else {
            ancestor(n, &by_id, on_a_hub)
        };
        match top {
            Some(t) => own.entry(t.id.as_str()).or_default().push(n),
            None => rest.push(n),
        }
    }
    let mut out = Vec::new();
    if !rest.is_empty() {
        out.push((None, rest));
    }
    out.extend(own.into_iter().map(|(id, nodes)| (Some(id), nodes)));
    out
}

/// A dock's own control interface or billboard: a part of it with no job a
/// person would look for, and no name of its own or only USB's.
fn dock_plumbing(kind: Kind, group: &[&Node], primary: &Node) -> bool {
    kind == Kind::Other
        && (group.iter().all(|n| n.class_is("USB"))
            || primary.bus_desc.as_deref().is_none_or(generic))
}

/// An empty slot a wireless receiver keeps for a device that isn't paired.
/// One with a problem code is a real device that failed, such as Code 43
/// on a hub's port (issue #30).
fn empty_slot(kind: Kind, via: bool, problem: u32) -> bool {
    via && problem == 0 && matches!(kind, Kind::Other | Kind::Unknown)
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
    // Each monitor's refresh rate, by instance ID (read-only, display.rs).
    let display_modes = display::modes();
    let by_driver: HashMap<String, &str> = nodes
        .iter()
        .filter_map(|n| {
            n.driver_key
                .as_ref()
                .map(|k| (k.to_lowercase(), n.id.as_str()))
        })
        .collect();
    let mut snap = Snapshot::default();
    let mut chains = crate::common::Chains::new();

    // USB ports.
    let mut usb_links: HashMap<String, UsbLink> = HashMap::new();
    let mut controllers: Vec<String> = Vec::new();
    let hubs = usb::hubs();
    // Each hub's name, for the card's line and as its ports' heading
    // (DESIGN.md › Port names).
    let owners: Vec<(String, bool)> = hubs
        .iter()
        .map(|hub| {
            let hub_node = by_id.get(hub.instance_id.as_str());
            let is_root = hub.kind == usb::HubType::Root
                || hub_node.is_some_and(|n| n.name.to_lowercase().contains("root hub"));
            if is_root {
                let ctrl = hub_node
                    .and_then(|n| n.parent.clone())
                    .unwrap_or_else(|| hub.instance_id.clone());
                if !controllers.contains(&ctrl) {
                    controllers.push(ctrl.clone());
                }
                let i = controllers.iter().position(|c| *c == ctrl).unwrap_or(0) + 1;
                return (msg!("controller-number", number = i), true);
            }
            let name = hub_node
                .and_then(|n| {
                    n.bus_desc
                        .as_deref()
                        .filter(|d| !generic(d) && !plain_hub(d))
                        .map(tidy)
                })
                .unwrap_or_else(|| tr("usb-hub").into());
            (name, false)
        })
        .collect();
    let places = plugged_core::ports::number_places(
        &hubs
            .iter()
            .zip(&owners)
            .map(|(hub, (owner, root))| {
                let name = match root {
                    // One controller needs no number.
                    true if controllers.len() < 2 => "USB".to_string(),
                    true => format!("USB {owner}"),
                    false => owner.clone(),
                };
                (hub.instance_id.clone(), name)
            })
            .collect::<Vec<_>>(),
    );
    for (hub, (owner, _)) in hubs.iter().zip(&owners) {
        let usb2_hub = hub.kind == usb::HubType::Usb2;
        let place = places.get(&hub.instance_id).map_or("USB", String::as_str);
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
            let spec = format!(
                "{} · {}",
                capable
                    .map(|s| s.standard())
                    .unwrap_or_else(|| "USB".into()),
                if usb2_hub {
                    tr("usb2-hub").to_string()
                } else {
                    owner.clone()
                }
            );
            let mut port = Port {
                id: port_id.clone(),
                name: String::new(),
                kind,
                bus: plugged_core::Bus::Usb,
                capable,
                user_visible: p.user_connectable,
                on_usb2_hub: usb2_hub,
                spec,
                place: None,
                number: None,
            };
            port.put(place, &p.index.to_string());
            snap.ports.push(port);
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
            spec: msg!(
                "radio-on",
                transport = if n.enumerator == "USB" { "USB" } else { "PCIe" }
            ),
            place: None,
            number: None,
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

    let hub_ids: HashSet<&str> = hubs
        .iter()
        .map(|h| h.instance_id.as_str())
        .chain(
            usb_links
                .iter()
                .filter(|(_, l)| l.conn.is_hub)
                .map(|(id, _)| id.as_str()),
        )
        .collect();
    let groups = groups.into_iter().flat_map(|(key, group)| {
        split_dock(group, &hub_ids)
            .into_iter()
            .map(move |(id, nodes)| match id {
                Some(id) => (format!("{key}:{id}"), true, nodes),
                None => (key.clone(), false, nodes),
            })
    });

    for (key, in_dock, group) in groups {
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
        // Safe eject goes to the node Windows marks removable (the USB
        // device a drive sits in), as the taskbar's eject does.
        d.eject = group.iter().find(|n| n.removable).map(|n| n.id.clone());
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
                        "ports" => tr("serial-part").to_string(),
                        "hidclass" => tr("hid-part").to_string(),
                        "media" => tr("audio-part").to_string(),
                        "usb" => tr("usb-part").to_string(),
                        c => msg!("device-part", class = c),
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
            || empty_slot(kind, via.is_some(), d.problem)
            || (in_dock && d.problem == 0 && dock_plumbing(kind, &group, primary));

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
                Some(r) => msg!("via", speed = running.standard(), receiver = r),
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
            // A Radeon card with its own switch: Windows gives the chip's
            // link to the switch, always at full speed, and nothing for the
            // switch's link to the slot (bridges don't report theirs).
            let edge = card_switch(pn, &by_id);
            let pn = edge.unwrap_or(pn);
            d.running = pn.pcie_running();
            d.capable = pn.pcie_max();
            if edge.is_some() && d.running.is_none() {
                d.extra
                    .push(("Slot link".into(), tr("slot-link-unknown").into()));
            }
            d.idles_down = matches!(kind, Kind::Graphics | Kind::Network);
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
                            name: tr("sata-controller").into(),
                            kind: PortKind::StorageController,
                            bus: Bus::Storage,
                            capable: Some(Speed::Sata { generation: 3 }),
                            user_visible: true,
                            on_usb2_hub: false,
                            spec: format!("{} · AHCI", tidy(&c.name)),
                            place: None,
                            number: None,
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
                            name: msg!("gpu-outputs", gpu = short_gpu(&gpu.name)),
                            kind: PortKind::DisplayOutput,
                            bus: Bus::Display,
                            capable: None,
                            user_visible: true,
                            on_usb2_hub: false,
                            spec: tr("display-outputs").into(),
                            place: None,
                            number: None,
                        });
                    }
                    d.port = Some(id);
                }
                d.bus_label = "Display".into();
                if let Some(m) = display_modes.get(&primary.id.to_uppercase()) {
                    d.running = Some(Speed::Refresh { hz: m.hz });
                    d.capable = Some(Speed::Refresh { hz: m.best_hz });
                    d.extra.push((
                        "Mode".into(),
                        format!("{} × {} · {} Hz", m.width, m.height, m.hz),
                    ));
                }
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

        // Bluetooth by any route, whatever tab the device ends up on: its
        // name may carry the owner's.
        let is_bth = |n: &Node| n.enumerator.starts_with("BTH");
        let bluetooth = d.bus == Bus::Bluetooth
            || group
                .iter()
                .any(|n| is_bth(n) || ancestor(n, &by_id, is_bth).is_some());
        d.search_query = search_query(
            d.bus,
            d.vendor_id,
            d.product_id,
            via.is_some(),
            bluetooth,
            &name,
        );
        d.raw = raw_props(primary);
        // The PCI path to the CPU, from the device's own PCI function or the
        // controller it hangs off (USB, SATA). Bluetooth has no wire.
        if !primary.enumerator.starts_with("BTH") {
            let start = if primary.enumerator == "PCI" {
                Some(primary)
            } else {
                ancestor(primary, &by_id, |a| a.enumerator == "PCI")
            };
            if let Some(a) = start {
                chains.insert(d.id.clone(), pci_chain(a, &by_id));
            }
        }
        snap.devices.push(d);
    }

    let firmware = smbios::memory();
    crate::common::add_memory(&mut snap, &firmware);
    let uplink = nodes.iter().find_map(|n| {
        let h = hop(n)?;
        plugged_core::board::is_chipset_uplink(&h).then(|| (h, n.pcie_running()))
    });
    crate::common::finish_board(&mut snap, Some(firmware.board), &chains, uplink);
    // The CPU from the firmware; Windows' own count of cores, threads and
    // the performance/efficiency split, which the firmware doesn't give.
    let mut processor = firmware.cpu;
    cpu::topology(&mut processor);
    plugged_core::system::add_system(&mut snap, Some(&processor), Some(&firmware.firmware));
    let board = snap.board.clone();
    plugged_core::system::add_motherboard(&mut snap, board.as_ref());

    snap.devices.sort_by(|a, b| {
        a.bus
            .cmp(&b.bus)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    // Network adapters: link speed, duplex, errors, Wi-Fi (F27).
    net::attach(&mut snap.devices);
    // Drives: health status, and the counters where Windows allows (F32).
    health::attach(&mut snap.devices);
    // Only drives are ejected; other removable nodes (mice, headsets) aren't.
    for d in &mut snap.devices {
        if !d.removable {
            d.eject = None;
        }
    }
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
        let place = short_location(dev);
        snap.ports.push(Port {
            id: id.clone(),
            name: match cap {
                Some(Speed::Pcie { width, .. }) => format!("PCIe x{width} · {place}"),
                _ => format!("PCIe · {place}"),
            },
            kind: PortKind::PcieSlot,
            bus: Bus::Pcie,
            capable: cap,
            user_visible: true,
            on_usb2_hub: false,
            spec: cap.map(|c| c.standard()).unwrap_or_default(),
            place: None,
            number: None,
        });
    }
    Some(id)
}

/// The upstream port of the switch a Radeon card carries, for a device
/// behind one.
fn card_switch<'a>(dev: &Node, by_id: &HashMap<&str, &'a Node>) -> Option<&'a Node> {
    let above = |n: &Node| n.parent.as_deref().and_then(|p| by_id.get(p).copied());
    let ids = |n: &Node| match vid_pid(&n.hardware_ids) {
        (Some(v), Some(d)) => Some((v, d)),
        _ => None,
    };
    let down = above(dev)?;
    let up = above(down)?;
    plugged_core::board::is_card_switch(ids(down)?, ids(up)?).then_some(up)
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

/// A PCI function's IDs and address, from "PCI\VEN_1022&DEV_43F5&…" and
/// "PCI bus 0, device 2, function 1".
fn hop(n: &Node) -> Option<plugged_core::board::Hop> {
    if n.enumerator != "PCI" {
        return None;
    }
    let hw = n.hardware_ids.first()?.to_uppercase();
    let hex = |tag: &str| {
        let i = hw.find(tag)? + tag.len();
        u16::from_str_radix(hw.get(i..i + 4)?, 16).ok()
    };
    let loc = n.location.as_deref().and_then(|l| {
        let nums: Vec<u8> = l
            .split(',')
            .filter_map(|p| p.split_whitespace().last()?.parse().ok())
            .collect();
        match nums.as_slice() {
            [b, d, f] => Some((*b, *d, *f)),
            _ => None,
        }
    });
    Some(plugged_core::board::Hop {
        vendor: hex("VEN_")?,
        device: hex("DEV_")?,
        loc,
    })
}

/// From a PCI function up through its bridges to bus 0.
fn pci_chain(start: &Node, by_id: &HashMap<&str, &Node>) -> Vec<plugged_core::board::Hop> {
    let mut out = Vec::new();
    let mut cur = Some(start);
    while let Some(n) = cur {
        let Some(h) = hop(n) else { break };
        out.push(h);
        if h.loc.is_some_and(|l| l.0 == 0) || out.len() > 12 {
            break;
        }
        cur = n.parent.as_deref().and_then(|p| by_id.get(p).copied());
    }
    out
}

/// "PCI bus 1, device 0, function 0" → "bus 1".
fn short_location(n: &Node) -> String {
    n.location
        .as_deref()
        .and_then(|l| l.split(',').next())
        .map(|s| {
            let location = s.trim().trim_start_matches("PCI ");
            match location.strip_prefix("bus ") {
                Some(number) => msg!("bus-number", number = number),
                None => location.to_owned(),
            }
        })
        .unwrap_or_else(|| tr("unnamed-slot").into())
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

/// What "Search online" looks for (SPECIFICATION.md F07): the name, without
/// its owner for a Bluetooth device, plus the IDs of a USB device (not one
/// behind a receiver, whose IDs are the receiver's).
fn search_query(
    bus: Bus,
    vendor: Option<u16>,
    product: Option<u16>,
    via_receiver: bool,
    bluetooth: bool,
    name: &str,
) -> String {
    let name = if bluetooth {
        search_name(name)
    } else {
        name.to_string()
    };
    match (vendor, product) {
        (Some(v), Some(p)) if bus == Bus::Usb && !via_receiver => {
            format!("{name} USB VID_{v:04X} PID_{p:04X}")
        }
        _ => name,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(name: &str, nodes: &[(&str, &str)]) -> Kind {
        let nodes: Vec<Node> = nodes
            .iter()
            .map(|(class, id)| Node {
                id: id.to_string(),
                class: class.to_string(),
                enumerator: "HID".into(),
                ..Default::default()
            })
            .collect();
        classify(&nodes.iter().collect::<Vec<_>>(), name)
    }

    #[test]
    fn bluetooth_searches_leave_out_the_owner() {
        for (vid, pid) in [(Some(0x004C), Some(0x200E)), (None, None)] {
            assert_eq!(
                search_query(Bus::Bluetooth, vid, pid, false, true, "Sam's AirPods Pro"),
                "AirPods Pro"
            );
        }
        // Bluetooth, but listed as USB: the IDs stay, the owner goes.
        assert_eq!(
            search_query(
                Bus::Usb,
                Some(0x004C),
                Some(0x200E),
                false,
                true,
                "Sam's AirPods Pro"
            ),
            "AirPods Pro USB VID_004C PID_200E"
        );
    }

    #[test]
    fn other_searches_keep_the_name() {
        let (vid, pid) = (Some(0x0781), Some(0x5581));
        assert_eq!(
            search_query(Bus::Usb, vid, pid, false, false, "Sam's Ultra"),
            "Sam's Ultra USB VID_0781 PID_5581"
        );
        assert_eq!(
            search_query(Bus::Usb, vid, pid, true, false, "Ultra"),
            "Ultra"
        );
        assert_eq!(
            search_query(Bus::Display, None, None, false, false, "Mi Monitor"),
            "Mi Monitor"
        );
    }

    /// What Windows reports for an RTX 5060 Ti at full speed (issue #8).
    #[test]
    fn hubs_that_only_say_hub() {
        for n in [
            "USB2.0 Hub",
            "USB 2.0 Hub",
            "4-Port USB 3.0 Hub",
            "USB2.1 Hub",
        ] {
            assert!(super::plain_hub(n), "{n}");
        }
        for n in ["CalDigit TS4 Hub", "Dell Monitor Hub"] {
            assert!(!super::plain_hub(n), "{n}");
        }
    }

    #[test]
    fn a_nameless_device_never_shows_its_serial() {
        assert_eq!(
            name_from_id(r"USB\VID_0781&PID_5581\4C530001230987"),
            r"USB\VID_0781&PID_5581"
        );
        assert_eq!(
            name_from_id(r"BTHENUM\DEV_A1B2C3D4E5F6\7&1&0&BLUETOOTHDEVICE_A1B2C3D4E5F6"),
            "Bluetooth"
        );
        assert_eq!(
            name_from_id(r"BTHLEDevice\{0000180F}_A1B2C3D4E5F6\8&2"),
            "Bluetooth"
        );
        assert!(!name_from_id("4C530001230987").contains("4C53"));
    }

    #[test]
    fn x8_card_is_not_capable_of_x16() {
        let mut n = Node {
            hardware_ids: vec![r"PCI\VEN_10DE&DEV_2D04&SUBSYS_00000000&REV_A1".into()],
            pcie: Some((5, 8, 5, 16)),
            ..Default::default()
        };
        assert_eq!(n.pcie_max(), n.pcie_running());
        // An x16 card at x8 keeps its x16.
        n.hardware_ids = vec![r"PCI\VEN_10DE&DEV_2684&SUBSYS_00000000&REV_A1".into()];
        assert_ne!(n.pcie_max(), n.pcie_running());
    }

    /// An RX 7900 XT says PCIe 4.0 x16 on a PCIe 3.0 board: that's its link
    /// to the switch on the card (issue #8's comments).
    #[test]
    fn radeon_card_switch_is_found() {
        let node = |id: &str, dev: &str, parent: Option<&str>| Node {
            id: id.into(),
            hardware_ids: vec![format!(r"PCI\VEN_1002&DEV_{dev}&SUBSYS_00000000")],
            parent: parent.map(Into::into),
            ..Default::default()
        };
        let nodes = [
            node("gpu", "744C", Some("down")),
            node("down", "1479", Some("up")),
            node("up", "1478", Some("root")),
            node("plain", "744C", Some("root")),
        ];
        let by_id: HashMap<&str, &Node> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        assert_eq!(
            card_switch(&nodes[0], &by_id).map(|n| n.id.as_str()),
            Some("up")
        );
        assert!(card_switch(&nodes[3], &by_id).is_none());
    }

    /// The Surface Thunderbolt 4 Dock of issue #30: one container for two
    /// hubs, the network adapter and the audio. The report lists the nodes;
    /// their parents and the IDs' last parts are filled in here.
    #[test]
    fn a_docks_devices_are_not_part_of_its_hub() {
        let node = |id: &str, class: &str, name: &str, parent: &str| Node {
            id: id.into(),
            class: class.into(),
            enumerator: id.split('\\').next().unwrap_or("").into(),
            name: name.into(),
            parent: Some(parent.into()),
            ..Default::default()
        };
        let hub2 = r"USB\VID_045E&PID_0858\1";
        let hub3 = r"USB\VID_045E&PID_0859\1";
        let net = r"USB\VID_045E&PID_085C\1";
        let audio = r"USB\VID_045E&PID_085B\1";
        let hid = r"USB\VID_045E&PID_085B&MI_03\1";
        let nodes = [
            node(hid, "HIDClass", "USB-Eingabegerät", audio),
            node(net, "Net", "Surface Ethernet Adapter #2", hub3),
            node(
                r"USB\VID_045E&PID_085B&MI_00\1",
                "MEDIA",
                "Microsoft Surface Thunderbolt(TM) 4 Dock Audio",
                audio,
            ),
            node(audio, "USB", "USB-Verbundgerät", hub2),
            node(hub2, "USB", "Generischer USB-Hub", "root"),
            node(r"HID\VID_045E&PID_085B&MI_03\1", "HIDClass", "HID", hid),
            node(hub3, "USB", "Generischer SuperSpeed-USB-Hub", "root"),
        ];
        let hubs = HashSet::from([hub2, hub3, "root"]);
        let parts = split_dock(nodes.iter().collect(), &hubs);
        let of = |id: Option<&str>| {
            parts
                .iter()
                .find(|(i, _)| *i == id)
                .map(|(_, n)| n.clone())
                .unwrap_or_default()
        };
        assert_eq!(parts.len(), 3);
        assert_eq!(of(None).len(), 2);
        assert_eq!(of(Some(net)).len(), 1);
        assert_eq!(classify(&of(Some(net)), "Surface Ethernet"), Kind::Network);
        assert_eq!(of(Some(audio)).len(), 4);
        assert_eq!(classify(&of(Some(audio)), "Dock Audio"), Kind::Speaker);

        // Without a hub in the container, nothing is split.
        let own: Vec<&Node> = nodes.iter().filter(|n| n.id.contains("085B")).collect();
        let parts = split_dock(own.clone(), &hubs);
        assert_eq!((parts.len(), parts[0].1.len()), (1, own.len()));
    }

    #[test]
    fn a_docks_control_interface_stays_hidden() {
        let node = |class: &str, desc: Option<&str>| Node {
            class: class.into(),
            bus_desc: desc.map(Into::into),
            ..Default::default()
        };
        let hidden = |kind, n: &Node| dock_plumbing(kind, &[n], n);
        assert!(hidden(Kind::Other, &node("HIDClass", None)));
        assert!(hidden(Kind::Other, &node("USB", Some("USB Billboard"))));
        // The light controller in the report's monitor has a name.
        let aura = node("HIDClass", Some("ROG Gaming Display Aura Device"));
        assert!(!hidden(Kind::Other, &aura));
        assert!(!hidden(Kind::Network, &node("Net", None)));
    }

    #[test]
    fn a_failed_usb_device_is_not_an_empty_slot() {
        assert!(empty_slot(Kind::Other, true, 0));
        assert!(!empty_slot(Kind::Other, true, 43));
        assert!(!empty_slot(Kind::Unknown, true, 28));
        assert!(!empty_slot(Kind::Mouse, true, 0));
        assert!(!empty_slot(Kind::Other, false, 0));
    }

    /// Device trees from a real machine.
    #[test]
    fn gaming_mouse_with_keyboard_interfaces() {
        let mouse = [
            ("Mouse", r"HID\VID_1532&PID_006E&MI_00\8&0&0&0000"),
            ("Keyboard", r"HID\VID_1532&PID_006E&MI_01&COL01\8&0&0&0000"),
            ("Keyboard", r"HID\VID_1532&PID_006E&MI_02\8&0&0&0000"),
        ];
        assert_eq!(kind("Razer DeathAdder Essential", &mouse), Kind::Mouse);
        let keyboard = [
            ("Keyboard", r"HID\VID_0C45&PID_800A&MI_00\8&0&0&0000"),
            ("Keyboard", r"HID\VID_0C45&PID_800A&MI_01&COL03\8&0&0&0002"),
            ("Mouse", r"HID\VID_0C45&PID_800A&MI_01&COL04\8&0&0&0003"),
        ];
        assert_eq!(kind("AULA F108Pro", &keyboard), Kind::Keyboard);
        // One of each stays a receiver.
        assert_eq!(kind("USB Device", &keyboard[1..]), Kind::Receiver);
    }

    #[test]
    fn microsoft_is_not_a_mic() {
        let dock = [("MEDIA", r"USB\VID_045E&PID_085B&MI_00\8&0&0&0000")];
        let name = "Microsoft Surface Thunderbolt(TM) 4 Dock Audio";
        assert_eq!(kind(name, &dock), Kind::Speaker);
        assert_eq!(kind("Samson Go Mic", &dock), Kind::Microphone);
    }
}
