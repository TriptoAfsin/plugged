// SPDX-License-Identifier: AGPL-3.0-or-later

//! Linux: sysfs for every device, link speed and driver; the kernel's uevent
//! socket for changes; BlueZ for Bluetooth devices (linux_bt.rs). Every file
//! read is under /sys, /proc or /usr/share; nothing is written, and no root is
//! needed except for the memory table (shown as a note when it can't be read).

use crate::common::{add_memory, tidy};
use crate::ids::Ids;
use plugged_core::model::Driver;
use plugged_core::{Bus, Device, Kind, Limit, Port, PortKind, Snapshot, Speed, i18n::tr, msg};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn read(p: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(p)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn hex(p: impl AsRef<Path>) -> Option<u32> {
    read(p).and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok())
}

fn dirs(p: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(p)
        .map(|it| it.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn real(p: &Path) -> PathBuf {
    fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn driver(p: &Path) -> Option<String> {
    fs::read_link(p.join("driver")).ok().map(|l| name_of(&l))
}

/// "16.0 GT/s PCIe" → generation 4.
fn pcie_gen(s: &str) -> Option<u8> {
    let gts: f32 = s.split_whitespace().next()?.parse().ok()?;
    Some(match gts {
        x if x < 3.0 => 1,
        x if x < 6.0 => 2,
        x if x < 10.0 => 3,
        x if x < 20.0 => 4,
        x if x < 40.0 => 5,
        _ => 6,
    })
}

fn pcie_link(dir: &Path, which: &str) -> Option<Speed> {
    let generation = pcie_gen(&read(dir.join(format!("{which}_link_speed")))?)?;
    let width: u8 = read(dir.join(format!("{which}_link_width")))?
        .parse()
        .ok()?;
    (width > 0).then_some(Speed::Pcie { generation, width })
}

/// The upstream port of the switch a Radeon card carries, for the device at
/// `path` (its real path in sysfs), when it sits behind one.
fn card_switch(path: &Path) -> Option<PathBuf> {
    let down = path.parent()?;
    let up = down.parent()?;
    let ids = |p: &Path| Some((hex(p.join("vendor"))? as u16, hex(p.join("device"))? as u16));
    plugged_core::board::is_card_switch(ids(down)?, ids(up)?).then(|| up.to_path_buf())
}

/// "0000:01:00.0" → "bus 1".
fn pci_bus(addr: &str) -> String {
    addr.split(':')
        .nth(1)
        .and_then(|b| u8::from_str_radix(b, 16).ok())
        .map(|b| msg!("bus-number", number = b))
        .unwrap_or_else(|| tr("unnamed-slot").into())
}

fn usb_speed(s: &str) -> Option<Speed> {
    let mbps: f32 = s.parse().ok()?;
    Some(Speed::Usb {
        mbps: if mbps < 2.0 { 1 } else { mbps as u32 },
    })
}

/// A USB device's interfaces: (class, subclass, protocol, has a driver, interrupt-IN interval in µs).
struct Iface {
    class: u8,
    sub: u8,
    proto: u8,
    bound: bool,
    driver: Option<String>,
    interval_us: Option<u32>,
}

fn interfaces(dev: &Path) -> Vec<Iface> {
    let base = name_of(dev);
    fs::read_dir(dev)
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter(|e| name_of(&e.path()).starts_with(&format!("{base}:")))
                .map(|e| {
                    let p = e.path();
                    let interval_us = fs::read_dir(&p).ok().and_then(|eps| {
                        eps.filter_map(|e| e.ok())
                            .map(|e| e.path())
                            .filter(|ep| name_of(ep).starts_with("ep_"))
                            .filter(|ep| {
                                read(ep.join("type")).as_deref() == Some("Interrupt")
                                    && read(ep.join("direction")).as_deref() == Some("in")
                            })
                            .filter_map(|ep| read(ep.join("interval")))
                            .filter_map(|i| {
                                if let Some(ms) = i.strip_suffix("ms") {
                                    ms.parse::<u32>().ok().map(|m| m * 1000)
                                } else {
                                    i.strip_suffix("us").and_then(|us| us.parse().ok())
                                }
                            })
                            .min()
                    });
                    Iface {
                        class: hex(p.join("bInterfaceClass")).unwrap_or(0xff) as u8,
                        sub: hex(p.join("bInterfaceSubClass")).unwrap_or(0) as u8,
                        proto: hex(p.join("bInterfaceProtocol")).unwrap_or(0) as u8,
                        bound: driver(&p).is_some(),
                        driver: driver(&p),
                        interval_us,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The USB device a disk belongs to, from the disk's path in sysfs. It's the
/// last one there: the hubs it's plugged into ("1-4" for "1-4.2") come first.
fn usb_device_of(path: &str, usb: &HashMap<String, usize>) -> Option<usize> {
    path.rsplit('/').find_map(|c| usb.get(c).copied())
}

/// What tells the drive at `block` ("/sys/block/sdb") from another one that
/// takes its name later: the kernel's disk number, never used twice until a
/// restart (Linux 5.15 and later), and its place in sysfs, where a USB drive
/// gets a new host number each time it's plugged in. None once it's gone.
fn drive_identity(block: &Path) -> Option<String> {
    let place = fs::canonicalize(block).ok()?;
    let seq = read(block.join("diskseq")).unwrap_or_default();
    Some(format!("{seq}:{}", place.display()))
}

/// What `eject` takes for the drive at `block`: "/dev/sdb@" and its identity.
fn eject_target(block: &Path) -> String {
    let id = drive_identity(block).unwrap_or_default();
    format!("/dev/{}@{id}", name_of(block))
}

/// Safe eject through udisks, as the file manager does: unmount each
/// mounted partition of the drive `target` names (`eject_target`), then
/// power it off. Before each step it makes sure the name is still that
/// drive's: "/dev/sdb" can be another one by now.
/// `udisksctl` asks polkit, which allows it for the person at the computer;
/// Plugged never elevates.
pub fn eject(target: &str) -> Result<(), String> {
    let (dev, identity) = target.split_once('@').unwrap_or((target, ""));
    let name = dev.strip_prefix("/dev/").unwrap_or("");
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(tr("not-ejectable-drive").into());
    }
    let block = Path::new("/sys/block").join(name);
    let run = |args: &[&str]| -> Result<(), String> {
        if drive_identity(&block).as_deref() != Some(identity) {
            return Err(tr("eject-disconnected").into());
        }
        let out = std::process::Command::new("udisksctl")
            .args(args)
            .output()
            .map_err(|_| tr("udisks-missing").to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(msg!(
                "eject-linux",
                error = String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    };
    // Bytes: one mount point that isn't UTF-8 must not empty the whole list.
    let mounts = std::fs::read("/proc/mounts").unwrap_or_default();
    let parts = partitions(&Path::new("/sys/class/block").join(name));
    let resolve = |d: &str| {
        fs::canonicalize(d)
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
    };
    for p in mounted_parts(name, &mounts, &parts, resolve) {
        run(&["unmount", "--no-user-interaction", "-b", &p])?;
    }
    run(&["power-off", "--no-user-interaction", "-b", dev])
}

/// The partitions of the drive at `block` ("/sys/class/block/sdb"): the
/// folders in it that hold a `partition` file. Empty if it can't be read.
fn partitions(block: &Path) -> Vec<String> {
    dirs(&block.to_string_lossy())
        .iter()
        .filter(|p| p.join("partition").is_file())
        .map(|p| name_of(p))
        .collect()
}

/// A /proc/mounts field as it was before the kernel escaped it: "\040" is a
/// space. A backslash without three octal digits after it stays as it is.
fn unescape(field: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(field.len());
    let mut rest = field;
    while let Some((&first, tail)) = rest.split_first() {
        match rest {
            [
                b'\\',
                a @ b'0'..=b'3',
                b @ b'0'..=b'7',
                c @ b'0'..=b'7',
                after @ ..,
            ] => {
                bytes.push((a - b'0') * 64 + (b - b'0') * 8 + (c - b'0'));
                rest = after;
            }
            _ => {
                bytes.push(first);
                rest = tail;
            }
        }
    }
    bytes
}

/// The /dev paths in `mounts` (the text of /proc/mounts) that are `disk`
/// ("sdb") or one of its partitions, once links are followed by `resolve`.
/// A source that isn't UTF-8 is skipped: a lossy copy could name another link.
fn mounted_parts(
    disk: &str,
    mounts: &[u8],
    parts: &[String],
    resolve: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut found: Vec<String> = mounts
        .split(|&b| b == b'\n')
        .filter_map(|l| l.split(u8::is_ascii_whitespace).find(|f| !f.is_empty()))
        .filter_map(|f| String::from_utf8(unescape(f)).ok())
        .filter(|d| d.starts_with('/'))
        .map(|d| resolve(&d).unwrap_or(d))
        .filter(|d| {
            d.strip_prefix("/dev/")
                .is_some_and(|n| n == disk || parts.iter().any(|p| p == n))
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// What a USB device may draw from its port, from its configuration
/// descriptor as the kernel read it (sysfs, read-only).
fn max_power(p: &Path) -> Option<u32> {
    read(p.join("bMaxPower"))?
        .trim_end_matches("mA")
        .parse()
        .ok()
}

pub fn snapshot() -> Snapshot {
    let mut snap = Snapshot::default();
    // A USB 3 device whose top speed had to be estimated (no access to its
    // descriptors without root).
    let mut usb_estimated = false;
    // The name lists are a few MB of text: read and parsed once per run,
    // not on every plug-in.
    static PCI_IDS: std::sync::OnceLock<Ids> = std::sync::OnceLock::new();
    static USB_IDS: std::sync::OnceLock<Ids> = std::sync::OnceLock::new();
    let pci_ids = PCI_IDS.get_or_init(|| {
        Ids::load(&[
            "/usr/share/hwdata/pci.ids",
            "/usr/share/misc/pci.ids",
            "/usr/share/pci.ids",
        ])
    });
    let usb_ids = USB_IDS.get_or_init(|| {
        Ids::load(&[
            "/usr/share/hwdata/usb.ids",
            "/usr/share/misc/usb.ids",
            "/usr/share/usb.ids",
        ])
    });

    // ---- USB ------------------------------------------------------------
    // Device directories are "usbN" (root hubs) and "B-P.P.P"; "B-P:C.I" are
    // interfaces.
    let usb: Vec<PathBuf> = dirs("/sys/bus/usb/devices")
        .into_iter()
        .filter(|p| {
            let n = name_of(p);
            !n.contains(':') && p.join("idVendor").exists()
        })
        .collect();
    let mut usb_by_name: HashMap<String, usize> = HashMap::new();
    let mut usb_devices: Vec<Device> = Vec::new();
    let mut bt_port: Option<String> = None;
    // Each hub's name, as its ports' heading (DESIGN.md › Port names). The
    // folders' order isn't fixed; the names' numbers must be.
    let mut hubs: Vec<(String, String)> = usb
        .iter()
        .filter(|p| hex(p.join("bDeviceClass")) == Some(9))
        .map(|p| {
            let n = name_of(p);
            let name = match n.strip_prefix("usb") {
                Some(bus) => msg!("usb-bus-number", number = bus),
                None => tr("usb-hub").into(),
            };
            (n, name)
        })
        .collect();
    hubs.sort();
    let hub_places = plugged_core::ports::number_places(&hubs);
    // What the devices on each hub may ask for (F23).
    let mut asked: HashMap<String, Vec<u32>> = HashMap::new();
    for p in &usb {
        let n = name_of(p);
        if let Some((hub, _)) = n.rsplit_once('.').or_else(|| n.split_once('-'))
            && let Some(ma) = max_power(p)
        {
            asked.entry(hub.to_string()).or_default().push(ma);
        }
    }
    for p in &usb {
        let n = name_of(p);
        if n.starts_with("usb") {
            continue; // root hub
        }
        let (vid, pid) = (
            hex(p.join("idVendor")).unwrap_or(0) as u16,
            hex(p.join("idProduct")).unwrap_or(0) as u16,
        );
        let product = read(p.join("product"))
            .or_else(|| usb_ids.name(vid, pid))
            .unwrap_or_else(|| msg!("unnamed-usb", id = format!("{vid:04x}:{pid:04x}")));
        let ifs = interfaces(p);
        let device_class = hex(p.join("bDeviceClass")).unwrap_or(0) as u8;
        let name = tidy(&product);
        let classes: Vec<(u8, u8, u8)> = ifs.iter().map(|i| (i.class, i.sub, i.proto)).collect();
        let kind = crate::common::usb_kind(&classes, device_class, &name);

        // The port: parent hub and port number from the name.
        let (parent, port_no) = match n.rsplit_once('.') {
            Some((parent, port)) => (parent.to_string(), port.to_string()),
            None => {
                let (bus, port) = n.split_once('-').unwrap_or((&n, "?"));
                (format!("usb{bus}"), port.to_string())
            }
        };
        let parent_dir = Path::new("/sys/bus/usb/devices").join(&parent);
        let parent_speed = read(parent_dir.join("speed"))
            .as_deref()
            .and_then(usb_speed);
        let port_id = format!("usb:{parent}:{port_no}");
        let running = read(p.join("speed")).as_deref().and_then(usb_speed);
        let bcd = read(p.join("version"))
            .and_then(|v| v.trim().parse::<f32>().ok())
            .unwrap_or(2.0);
        // The device's own top speed from its BOS descriptor when the node
        // can be read; otherwise estimated from the USB version it reports.
        let bos = match (
            read(p.join("busnum")).and_then(|v| v.parse::<u32>().ok()),
            read(p.join("devnum")).and_then(|v| v.parse::<u32>().ok()),
        ) {
            (Some(b), Some(d)) if bcd >= 3.0 => bos_top_speed(b, d),
            _ => None,
        };
        if bcd >= 3.0 && bos.is_none() {
            usb_estimated = true;
        }
        let capable = match (bos, running) {
            (Some(top), Some(r)) if top.mbps() > r.mbps() => Some(top),
            (Some(_), r) => r,
            (None, Some(r)) if bcd >= 3.0 && r.mbps() < 5_000 => Some(Speed::USB_5G),
            (None, r) => r,
        };
        if kind == Kind::BluetoothRadio {
            let id = format!("bt:{n}");
            snap.ports.push(Port {
                id: id.clone(),
                name: name.clone(),
                kind: PortKind::BluetoothRadio,
                bus: Bus::Bluetooth,
                capable: None,
                user_visible: false,
                on_usb2_hub: false,
                spec: msg!("radio-on", transport = "USB"),
                place: None,
                number: None,
            });
            bt_port.get_or_insert(id);
        }
        if !snap.ports.iter().any(|x| x.id == port_id) {
            let on_usb2_hub =
                !parent.starts_with("usb") && parent_speed.is_some_and(|s| s.mbps() <= 480);
            let mut port = Port {
                id: port_id.clone(),
                name: String::new(),
                kind: PortKind::UsbA,
                bus: Bus::Usb,
                capable: parent_speed,
                user_visible: true,
                on_usb2_hub,
                spec: format!(
                    "{} · {}",
                    parent_speed
                        .map(|s| s.standard())
                        .unwrap_or_else(|| "USB".into()),
                    if parent.starts_with("usb") {
                        msg!("bus-number", number = parent.trim_start_matches("usb"))
                    } else {
                        tr("hub").into()
                    }
                ),
                place: None,
                number: None,
            };
            // Straight on the computer: the kernel's bus. On a hub: the hub.
            let place = hub_places.get(&parent).map_or("USB", String::as_str);
            port.put(place, &port_no);
            snap.ports.push(port);
        }
        let mut d = Device::new(format!("usb:{n}"), name.clone(), kind, Bus::Usb);
        d.port = Some(port_id);
        d.running = running;
        d.capable = capable;
        d.vendor_id = Some(vid);
        d.product_id = Some(pid);
        d.manufacturer = read(p.join("manufacturer"))
            .or_else(|| usb_ids.vendor(vid).map(crate::ids::short_vendor));
        d.bus_label = running
            .map(|r| r.standard())
            .unwrap_or_else(|| "USB".into());
        d.power_ma = max_power(p);
        // A hub with no power supply of its own (bit 6 of bmAttributes is
        // clear) shares what its port gives.
        if kind == Kind::Hub && hex(p.join("bmAttributes")).is_some_and(|a| a & 0x40 == 0) {
            let gets = if running.is_some_and(|s| s.mbps() >= 5_000) {
                900
            } else {
                500
            };
            d.hub_power = asked
                .get(&n)
                .and_then(|a| plugged_core::ports::hub_overload(gets, a))
                .map(|asks| plugged_core::HubPower { gets, asks });
        }
        if let (Some(r), Some(c)) = (running, capable)
            && r.mbps() < c.mbps()
        {
            d.limit = Some(
                if parent_speed.is_some_and(|s| s.mbps() <= 480) && !parent.starts_with("usb") {
                    Limit::Hub
                } else if r.mbps() <= 480 {
                    Limit::CableOrAdapter
                } else {
                    Limit::Unknown
                },
            );
        }
        if matches!(
            kind,
            Kind::Mouse | Kind::Keyboard | Kind::Gamepad | Kind::Receiver
        ) {
            d.polling_hz = ifs
                .iter()
                .filter_map(|i| i.interval_us)
                .min()
                .filter(|&us| us > 0)
                .map(|us| 1_000_000 / us);
        }
        // Standard classes with no driver bound are a missing driver;
        // vendor-specific ones are often driven from user space.
        d.has_driver = !ifs
            .iter()
            .any(|i| !i.bound && matches!(i.class, 0x01 | 0x02 | 0x03 | 0x07 | 0x08 | 0x0e | 0xe0));
        d.driver = ifs
            .iter()
            .find_map(|i| i.driver.clone())
            .or_else(|| driver(p))
            .map(|s| Driver {
                service: Some(s),
                inf: None,
                version: None,
                date: None,
                provider: None,
            });
        d.hidden = matches!(kind, Kind::Hub | Kind::BluetoothRadio);
        d.search_query = format!("{name} USB VID_{vid:04X} PID_{pid:04X}");
        d.raw = vec![
            ("sysfs".into(), p.display().to_string()),
            ("bcdUSB".into(), format!("{bcd:.2}")),
            (
                "Interfaces".into(),
                ifs.iter()
                    .map(|i| format!("{:02x}/{:02x}/{:02x}", i.class, i.sub, i.proto))
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
        ];
        usb_by_name.insert(n.clone(), usb_devices.len());
        usb_devices.push(d);
    }

    // ---- PCI ------------------------------------------------------------
    let mut pci_slot: HashMap<String, String> = HashMap::new();
    // PCI address → (running link, best link, slot port).
    type Link = (Option<Speed>, Option<Speed>, Option<String>);
    let mut pci_link: HashMap<String, Link> = HashMap::new();
    for p in dirs("/sys/bus/pci/devices") {
        let addr = name_of(&p);
        let class = hex(p.join("class")).unwrap_or(0);
        let base = class >> 8;
        let (vid, did) = (
            hex(p.join("vendor")).unwrap_or(0) as u16,
            hex(p.join("device")).unwrap_or(0) as u16,
        );
        // A Radeon card with its own switch: the switch's link to the slot,
        // not the chip's link to the switch.
        let edge = card_switch(&real(&p)).unwrap_or_else(|| p.clone());
        let running = pcie_link(&edge, "current");
        let max = pcie_link(&edge, "max").map(|m| m.as_wired(Some(vid), Some(did), running));
        // The slot: the parent bridge, which on Linux reports its own limit.
        let parent = real(&edge)
            .parent()
            .map(name_of)
            .filter(|n| n.contains(':') && n.contains('.'));
        let slot_cap = parent
            .as_ref()
            .and_then(|b| pcie_link(&Path::new("/sys/bus/pci/devices").join(b), "max"));
        let port_id = parent.as_ref().filter(|_| running.is_some()).map(|b| {
            let id = format!("pcie:{b}");
            if !snap.ports.iter().any(|x| x.id == id) {
                let width = match slot_cap.or(max) {
                    Some(Speed::Pcie { width, .. }) => width,
                    _ => 1,
                };
                snap.ports.push(Port {
                    id: id.clone(),
                    name: format!("PCIe x{width} · {}", pci_bus(&addr)),
                    kind: PortKind::PcieSlot,
                    bus: Bus::Pcie,
                    capable: slot_cap.or(max),
                    user_visible: true,
                    on_usb2_hub: false,
                    spec: slot_cap.or(max).map(|c| c.standard()).unwrap_or_default(),
                    place: None,
                    number: None,
                });
            }
            id
        });
        if let Some(id) = &port_id {
            pci_slot.insert(addr.clone(), id.clone());
        }
        pci_link.insert(addr.clone(), (running, max, port_id.clone()));
        let kind = match base {
            0x0300 | 0x0302 | 0x0380 => Kind::Graphics,
            0x0200 | 0x0280 => Kind::Network,
            0x0403 => Kind::SoundCard,
            _ => continue, // controllers, bridges and plumbing (F54)
        };
        let name = pci_ids
            .name(vid, did)
            .unwrap_or_else(|| msg!("unnamed-pci", id = format!("{vid:04x}:{did:04x}")));
        let mut d = Device::new(
            format!("pci:{addr}"),
            name.clone(),
            kind,
            match kind {
                Kind::Network => Bus::Network,
                Kind::SoundCard => Bus::Audio,
                _ => Bus::Pcie,
            },
        );
        d.vendor_id = Some(vid);
        d.product_id = Some(did);
        d.manufacturer = pci_ids.vendor(vid).map(crate::ids::short_vendor);
        d.running = running;
        d.capable = max;
        d.idles_down = matches!(kind, Kind::Graphics | Kind::Network);
        // Known before is_slow: a narrow slot is no graphics card at rest.
        if let (Some(Speed::Pcie { width: sw, .. }), Some(Speed::Pcie { width: dw, .. })) =
            (slot_cap, max)
            && sw < dw
        {
            d.limit = Some(Limit::Port);
        }
        d.port = port_id;
        d.bus_label = if running.is_some() {
            "PCI Express".into()
        } else {
            "PCI".into()
        };
        if d.is_slow() {
            d.limit = Some(match (slot_cap, max) {
                (
                    Some(Speed::Pcie {
                        generation: sg,
                        width: sw,
                    }),
                    Some(Speed::Pcie {
                        generation: dg,
                        width: dw,
                    }),
                ) if sg < dg || sw < dw => Limit::Port,
                _ => Limit::Unknown,
            });
        }
        d.driver = driver(&p).map(|s| Driver {
            service: Some(s),
            inf: None,
            version: None,
            date: None,
            provider: None,
        });
        d.has_driver = d.driver.is_some();
        d.search_query = name;
        d.raw = vec![
            ("sysfs".into(), p.display().to_string()),
            ("Class".into(), format!("0x{class:06x}")),
        ];
        snap.devices.push(d);
    }

    // ---- Storage --------------------------------------------------------
    for b in dirs("/sys/block") {
        let bname = name_of(&b);
        if ["loop", "ram", "zram", "dm-", "md", "nbd", "fd"]
            .iter()
            .any(|x| bname.starts_with(x))
        {
            continue;
        }
        if bname.starts_with("nvme")
            && bname.contains('n')
            && bname.matches('n').count() > 1
            && !bname.ends_with("n1")
        {
            continue; // one entry per controller
        }
        let path = real(&b).display().to_string();
        let model = read(b.join("device/model")).or_else(|| read(b.join("device/name")));
        let name = tidy(&model.clone().unwrap_or_else(|| bname.clone()));
        let removable = read(b.join("removable")).as_deref() == Some("1");
        // USB drives: the USB device the disk sits behind becomes the drive.
        if let Some(u) = usb_device_of(&path, &usb_by_name) {
            let d = &mut usb_devices[u];
            d.kind = Kind::Storage;
            d.removable = true;
            d.eject = Some(eject_target(&b));
            d.name = name.clone();
            let uas = d.driver.as_ref().and_then(|x| x.service.as_deref()) == Some("uas");
            d.bus_label = format!(
                "{} · {}",
                d.running
                    .map(|r| r.standard())
                    .unwrap_or_else(|| "USB".into()),
                if uas { "UASP" } else { "BOT" }
            );
            d.search_query = name;
            continue;
        }
        let mut d = Device::new(
            format!("blk:{bname}"),
            name.clone(),
            Kind::Storage,
            Bus::Storage,
        );
        d.removable = removable;
        if removable {
            d.eject = Some(eject_target(&b));
        }
        if let Some(i) = path.find("/nvme/") {
            // The controller's PCI address is the path component before /nvme/.
            let pci = path[..i].rsplit('/').next().unwrap_or_default().to_string();
            if let Some((running, max, port)) = pci_link.get(&pci) {
                d.running = *running;
                d.capable = *max;
                d.port = port.clone();
                if d.is_slow() {
                    d.limit = Some(Limit::Unknown);
                }
            }
            d.bus_label = "NVMe · PCIe".into();
        } else if let Some(ata) = path
            .split('/')
            .find(|c| c.starts_with("ata") && c[3..].chars().all(|ch| ch.is_ascii_digit()))
        {
            let link = format!("/sys/class/ata_link/link{}", &ata[3..]);
            let sata = |f: &str| {
                read(format!("{link}/{f}")).and_then(|s| {
                    let g: f32 = s.split_whitespace().next()?.parse().ok()?;
                    Some(Speed::Sata {
                        generation: if g < 2.0 {
                            1
                        } else if g < 4.0 {
                            2
                        } else {
                            3
                        },
                    })
                })
            };
            d.running = sata("sata_spd");
            let host = sata("hw_sata_spd_limit");
            // hw_sata_spd_limit is the controller's limit, not the drive's:
            // an older SATA II drive on a SATA III port isn't slow. Linux
            // doesn't show the drive's own top speed without root, so it's
            // left unknown (the port card keeps the controller's limit).
            d.capable = None;
            if d.is_slow() {
                d.limit = Some(Limit::Unknown);
            }
            d.bus_label = "SATA · AHCI".into();
            let ctrl = path
                .split('/')
                .rfind(|c| c.contains(':') && c.contains('.'))
                .unwrap_or("sata")
                .to_string();
            let id = format!("sata:{ctrl}");
            if !snap.ports.iter().any(|x| x.id == id) {
                snap.ports.push(Port {
                    id: id.clone(),
                    name: tr("sata-controller").into(),
                    kind: PortKind::StorageController,
                    bus: Bus::Storage,
                    capable: host.or(Some(Speed::Sata { generation: 3 })),
                    user_visible: true,
                    on_usb2_hub: false,
                    spec: "SATA · AHCI".into(),
                    place: None,
                    number: None,
                });
            }
            d.port = Some(id);
        } else if path.contains("/mmc") {
            d.bus_label = "SD / eMMC".into();
        } else {
            d.hidden = bname.starts_with("sr") && model.is_none();
        }
        d.search_query = name;
        d.raw = vec![("sysfs".into(), path)];
        snap.devices.push(d);
    }
    snap.devices.extend(usb_devices);

    // ---- Displays -------------------------------------------------------
    let rates = xrandr_rates();
    let connected_outputs = dirs("/sys/class/drm")
        .iter()
        .filter(|c| read(c.join("status")).as_deref() == Some("connected"))
        .count();
    for c in dirs("/sys/class/drm") {
        let cname = name_of(&c);
        let Some((card, conn)) = cname.split_once('-') else {
            continue;
        };
        if read(c.join("status")).as_deref() != Some("connected") {
            continue;
        }
        let edid = fs::read(c.join("edid")).unwrap_or_default();
        let monitor = edid_name(&edid).unwrap_or_else(|| {
            if conn.starts_with("eDP") || conn.starts_with("LVDS") {
                tr("internal-display").into()
            } else {
                tr("display").into()
            }
        });
        let mode = read(c.join("modes")).and_then(|m| m.lines().next().map(str::to_string));
        let gpu_addr = real(&Path::new("/sys/class/drm").join(card).join("device"))
            .file_name()
            .map(|s| s.to_string_lossy().into_owned());
        let mut d = Device::new(
            format!("drm:{cname}"),
            monitor.clone(),
            Kind::Monitor,
            Bus::Display,
        );
        d.bus_label = match conn.split('-').next().unwrap_or("") {
            "DP" => "DisplayPort",
            "HDMI" => "HDMI",
            "eDP" | "LVDS" => tr("internal"),
            "DVI" => "DVI",
            "VGA" => "VGA",
            other => other,
        }
        .to_string();
        if let Some(m) = &mode {
            d.extra.push(("Mode".into(), m.clone()));
        }
        // X names outputs as the kernel does on most drivers ("DP-1");
        // with one display and one X output, they're the same one.
        let rate = rates.get(conn).or_else(|| {
            (connected_outputs == 1 && rates.len() == 1)
                .then(|| rates.values().next())
                .flatten()
        });
        if let Some(&(hz, best)) = rate {
            d.running = Some(Speed::Refresh { hz });
            d.capable = Some(Speed::Refresh { hz: best });
        }
        if let Some(a) = gpu_addr {
            let id = format!("gpu:{a}");
            if !snap.ports.iter().any(|x| x.id == id) {
                let gpu = snap
                    .devices
                    .iter()
                    .find(|x| x.id == format!("pci:{a}"))
                    .map(|x| x.name.clone())
                    .unwrap_or_else(|| "GPU".into());
                snap.ports.push(Port {
                    id: id.clone(),
                    name: msg!("gpu-outputs", gpu = gpu),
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
        d.search_query = monitor;
        snap.devices.push(d);
    }

    // ---- Bluetooth radio and devices, memory ---------------------------
    if bt_port.is_none()
        && Path::new("/sys/class/bluetooth").exists()
        && !dirs("/sys/class/bluetooth").is_empty()
    {
        snap.ports.push(Port {
            id: "bt:hci0".into(),
            name: tr("radio").into(),
            kind: PortKind::BluetoothRadio,
            bus: Bus::Bluetooth,
            capable: None,
            user_visible: false,
            on_usb2_hub: false,
            spec: tr("radio").into(),
            place: None,
            number: None,
        });
        bt_port = Some("bt:hci0".into());
    }
    if bt_port.is_some() {
        match crate::linux_bt::read() {
            Some(found) => {
                for (adapter, mut d) in found {
                    d.port = radio_port(&adapter, &snap.ports).or_else(|| bt_port.clone());
                    snap.devices.push(d);
                }
            }
            None => snap.notes.push(tr("bluez-note").into()),
        }
    }
    let mut board = None;
    let mut smbios_cpu = plugged_core::Cpu::default();
    let mut smbios_fw = plugged_core::Firmware::default();
    match fs::read("/sys/firmware/dmi/tables/DMI") {
        Ok(table) => {
            let firmware = crate::smbios::parse(&table);
            add_memory(&mut snap, &firmware);
            smbios_cpu = firmware.cpu;
            smbios_fw = firmware.firmware;
            board = Some(firmware.board);
        }
        Err(_) => {
            // The table is root-only on most distributions: show the total.
            if let Some(kb) = read("/proc/meminfo").and_then(|m| {
                m.lines()
                    .find(|l| l.starts_with("MemTotal:"))
                    .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
            }) {
                let gb = (kb as f64 / 1024.0 / 1024.0).round();
                let mut d = Device::new(
                    "mem:total",
                    msg!("memory-gb", size = format!("{gb:.0}")),
                    Kind::Memory,
                    Bus::Memory,
                );
                d.bus_label = "Memory".into();
                d.extra.push(("Modules".into(), tr("memory-root").into()));
                snap.devices.push(d);
            }
        }
    }

    // The board without root: the world-readable DMI files and cpuinfo.
    let board = board.unwrap_or_else(|| {
        let dmi = |f: &str| read(Path::new("/sys/class/dmi/id").join(f)).unwrap_or_default();
        let model = dmi("board_name");
        plugged_core::Board {
            portable: plugged_core::board::chassis_portable(
                dmi("chassis_type").trim().parse().unwrap_or(0),
            ),
            maker: dmi("board_vendor"),
            version: dmi("board_version"),
            chipset: plugged_core::board::chipset_from_model(&model),
            model,
            cpu: read("/proc/cpuinfo")
                .and_then(|c| {
                    c.lines()
                        .find(|l| l.starts_with("model name"))
                        .and_then(|l| l.split_once(':'))
                        .map(|(_, v)| v.trim().to_string())
                })
                .unwrap_or_default(),
            ..Default::default()
        }
    });
    let mut chains = crate::common::Chains::new();
    for d in &snap.devices {
        let p = match d.id.split_once(':') {
            Some(("usb", n)) => format!("/sys/bus/usb/devices/{n}"),
            Some(("pci", a)) => format!("/sys/bus/pci/devices/{a}"),
            Some(("blk", b)) => format!("/sys/class/block/{b}"),
            Some(("drm", c)) => format!("/sys/class/drm/{c}"),
            _ => continue,
        };
        let chain = pci_chain(&real(Path::new(&p)));
        if !chain.is_empty() {
            chains.insert(d.id.clone(), chain);
        }
    }
    let uplink = dirs("/sys/bus/pci/devices").into_iter().find_map(|dir| {
        let h = pci_hop(&name_of(&dir))?;
        plugged_core::board::is_chipset_uplink(&h).then(|| (h, pcie_link(&dir, "current")))
    });
    crate::common::finish_board(&mut snap, Some(board), &chains, uplink);
    // The CPU: the firmware's socket and clocks (root only), the kernel's
    // counts, caches and clocks (anyone).
    let processor = merge_cpu(smbios_cpu, cpu_from_sysfs());
    let fw = if smbios_fw.version.is_empty() {
        let dmi = |f: &str| read(Path::new("/sys/class/dmi/id").join(f)).unwrap_or_default();
        plugged_core::Firmware {
            label: "BIOS".into(),
            vendor: dmi("bios_vendor"),
            version: dmi("bios_version"),
            date: plugged_core::system::iso_date(&dmi("bios_date")),
        }
    } else {
        smbios_fw
    };
    plugged_core::system::add_system(&mut snap, Some(&processor), Some(&fw));
    let board = snap.board.clone();
    plugged_core::system::add_motherboard(&mut snap, board.as_ref());
    if usb_estimated {
        snap.notes.push(tr("usb-root").into());
    }
    // Network adapters: link speed, duplex, errors, Wi-Fi (F27).
    attach_net(&mut snap.devices);
    // Drives: temperature where the kernel shows it (F32).
    attach_health(&mut snap.devices);

    snap.devices.sort_by(|a, b| {
        a.bus
            .cmp(&b.bus)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    snap
}

/// The port of the USB radio behind a BlueZ adapter: "hci0" is a child of
/// an interface, "1-14:1.0", of the device "1-14".
fn radio_port(adapter: &str, ports: &[Port]) -> Option<String> {
    let interface = name_of(&real(
        &Path::new("/sys/class/bluetooth")
            .join(adapter)
            .join("device"),
    ));
    let (usb, _) = interface.split_once(':')?;
    let id = format!("bt:{usb}");
    ports.iter().any(|p| p.id == id).then_some(id)
}

/// "0000:00:02.1" → its IDs and address from sysfs.
fn pci_hop(addr: &str) -> Option<plugged_core::board::Hop> {
    let mut parts = addr.split([':', '.']);
    let (_domain, bus, dev, func) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let dir = Path::new("/sys/bus/pci/devices").join(addr);
    Some(plugged_core::board::Hop {
        vendor: u16::try_from(hex(dir.join("vendor"))?).ok()?,
        device: u16::try_from(hex(dir.join("device"))?).ok()?,
        loc: Some((
            u8::from_str_radix(bus, 16).ok()?,
            u8::from_str_radix(dev, 16).ok()?,
            u8::from_str_radix(func, 16).ok()?,
        )),
    })
}

/// The PCI functions in a sysfs path, device first, bus 0 last.
fn pci_chain(path: &Path) -> Vec<plugged_core::board::Hop> {
    let mut v: Vec<_> = path
        .components()
        .filter_map(|c| {
            let c = c.as_os_str().to_string_lossy();
            let b = c.as_bytes();
            (b.len() == 12 && b[4] == b':' && b[7] == b':' && b[10] == b'.')
                .then(|| pci_hop(&c))
                .flatten()
        })
        .collect();
    v.reverse();
    v
}

/// Each X output's refresh rate now and the best at its resolution, from
/// `xrandr --current` when X (or XWayland) and xrandr are there. A read:
/// `--current` reports the server's state without probing the outputs
/// again, and no option that sets a mode is ever passed.
fn xrandr_rates() -> HashMap<String, (u32, u32)> {
    if std::env::var_os("DISPLAY").is_none() {
        return HashMap::new();
    }
    std::process::Command::new("xrandr")
        .arg("--current")
        .output()
        .map(|o| parse_xrandr(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// Output name to (current Hz, best Hz at that resolution). The current
/// mode's line marks its rate with `*`:
/// `   2560x1440     59.95 +  143.97*`.
fn parse_xrandr(text: &str) -> HashMap<String, (u32, u32)> {
    let mut out = HashMap::new();
    let mut output: Option<String> = None;
    for line in text.lines() {
        if !line.starts_with(' ') {
            output = line
                .split_whitespace()
                .next()
                .filter(|_| line.contains(" connected"))
                .map(str::to_string);
            continue;
        }
        let Some(name) = &output else { continue };
        if !line.contains('*') {
            continue;
        }
        let mut now = None;
        let mut rates = Vec::new();
        for tok in line.split_whitespace().skip(1) {
            let num: String = tok
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let Ok(hz) = num.parse::<f64>() else { continue };
            let hz = hz.round() as u32;
            rates.push(hz);
            if tok.contains('*') {
                now = Some(hz);
            }
        }
        if let Some(hz) = now.filter(|h| *h > 0) {
            out.insert(name.clone(), (hz, crate::common::best_rate(hz, &rates)));
        }
    }
    out
}

/// The monitor's name from its EDID (descriptor tag 0xFC).
fn edid_name(edid: &[u8]) -> Option<String> {
    if edid.len() < 128 {
        return None;
    }
    (0..4)
        .find_map(|i| {
            let d = &edid[54 + i * 18..54 + i * 18 + 18];
            (d[0] == 0 && d[1] == 0 && d[3] == 0xfc).then(|| {
                String::from_utf8_lossy(&d[5..18])
                    .split('\n')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            })
        })
        .filter(|s| !s.is_empty())
}

// ---- Change notifications -------------------------------------------------

pub struct Watch;

/// Kernel uevents (device add and remove) from the NETLINK_KOBJECT_UEVENT
/// socket, the one udev listens on. Listening only.
#[allow(unsafe_code)]
pub fn watch(callback: Box<dyn Fn() + Send + Sync>) -> Option<Watch> {
    let callback: std::sync::Arc<dyn Fn() + Send + Sync> = callback.into();
    let bluez_changed = callback.clone();
    // SAFETY: plain socket calls with a zeroed, correctly sized address.
    let fd = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            libc::NETLINK_KOBJECT_UEVENT,
        )
    };
    if fd < 0 {
        return None;
    }
    // SAFETY: sockaddr_nl is plain data; zeroed is a valid value.
    let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    addr.nl_family = libc::AF_NETLINK as u16;
    addr.nl_groups = 1; // kernel uevents
    // SAFETY: `addr` lives for the call and its size is passed.
    let ok = unsafe {
        libc::bind(
            fd,
            (&addr as *const libc::sockaddr_nl).cast(),
            std::mem::size_of::<libc::sockaddr_nl>() as u32,
        )
    };
    if ok < 0 {
        // SAFETY: closing the socket this function opened.
        unsafe { libc::close(fd) };
        return None;
    }
    std::thread::Builder::new()
        .name("plugged-uevents".into())
        .spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                // SAFETY: `buf` is a live buffer of the length passed.
                let n = unsafe { libc::recv(fd, buf.as_mut_ptr().cast(), buf.len(), 0) };
                if n <= 0 {
                    break;
                }
                let msg = String::from_utf8_lossy(&buf[..n as usize]);
                if interesting(&msg) {
                    callback();
                }
            }
        })
        .ok()?;
    crate::linux_bt::watch(move || bluez_changed());
    Some(Watch)
}

/// `struct usbdevfs_ctrltransfer` from <linux/usbdevice_fs.h>.
#[repr(C)]
struct CtrlTransfer {
    request_type: u8,
    request: u8,
    value: u16,
    index: u16,
    length: u16,
    timeout: u32,
    data: *mut libc::c_void,
}

/// USBDEVFS_CONTROL: _IOWR('U', 0, struct usbdevfs_ctrltransfer).
/// (glibc takes the request as an unsigned long, musl as an int: cast at the call.)
const USBDEVFS_CONTROL: u32 = 0xc018_5500;

/// A USB device's top speed from its BOS descriptor: GET_DESCRIPTOR (a
/// standard read request, USB 3.2 §9.4.3) through usbfs. Needs write access
/// to /dev/bus/usb/BBB/DDD (root, or a udev rule); None without it.
#[allow(unsafe_code)]
fn bos_top_speed(bus: u32, dev: u32) -> Option<Speed> {
    let path = std::ffi::CString::new(format!("/dev/bus/usb/{bus:03}/{dev:03}")).ok()?;
    // SAFETY: a NUL-terminated path; the descriptor is closed below.
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    /// One GET_DESCRIPTOR(BOS) of `len` bytes into `buf`.
    fn get(fd: libc::c_int, buf: &mut [u8; 512], len: u16) -> Option<usize> {
        let mut t = CtrlTransfer {
            request_type: 0x80, // device to host, standard, device
            request: 6,         // GET_DESCRIPTOR
            value: 0x0f << 8,   // BOS
            index: 0,
            length: len,
            timeout: 1000,
            data: buf.as_mut_ptr().cast(),
        };
        // SAFETY: `t` points at `buf`, which holds at least `len` bytes.
        let n = unsafe { libc::ioctl(fd, USBDEVFS_CONTROL as _, &mut t as *mut CtrlTransfer) };
        (n >= 0).then_some(n as usize)
    }
    let mut buf = [0u8; 512];
    let total = get(fd, &mut buf, 5)
        .filter(|n| *n >= 5)
        .map(|_| u16::from_le_bytes([buf[2], buf[3]]).min(512));
    let got = total.and_then(|t| get(fd, &mut buf, t));
    // SAFETY: the descriptor opened above.
    unsafe { libc::close(fd) };
    parse_bos(&buf[..got?])
}

/// The fastest link a BOS descriptor promises: SuperSpeed (5 Gbps), or the
/// highest SuperSpeedPlus sublink rate (10 or 20 Gbps).
fn parse_bos(b: &[u8]) -> Option<Speed> {
    let mut best: Option<u32> = None;
    let mut i = 5;
    while i + 3 <= b.len() {
        let len = b[i] as usize;
        if len < 3 || i + len > b.len() {
            break;
        }
        if b[i + 1] == 0x10 {
            match b[i + 2] {
                0x03 => best = best.max(Some(5_000)),
                0x0a if len >= 12 => {
                    let count = (b[i + 4] & 0x1f) as usize + 1;
                    for k in 0..count {
                        let o = i + 12 + k * 4;
                        if o + 4 > i + len {
                            break;
                        }
                        let a = u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
                        let exp = (a >> 4) & 0x3;
                        let mantissa = a >> 16;
                        let mbps = match exp {
                            3 => mantissa * 1000,
                            2 => mantissa,
                            _ => 0,
                        };
                        best = best.max(Some(mbps));
                    }
                }
                _ => {}
            }
        }
        i += len;
    }
    best.filter(|m| *m >= 5_000).map(|mbps| Speed::Usb { mbps })
}

/// Drive health (F32) without root: the drive's temperature from its hwmon
/// sensor (NVMe drives, and SATA drives with the drivetemp module). The
/// health status itself needs root (smartctl), so it's left unknown.
fn attach_health(devices: &mut [Device]) {
    for d in devices.iter_mut().filter(|d| d.kind == Kind::Storage) {
        let Some(name) = d.id.strip_prefix("blk:") else {
            continue;
        };
        let dev = Path::new("/sys/block").join(name).join("device");
        let temp = dirs(&dev.join("hwmon").to_string_lossy())
            .into_iter()
            .chain(
                dirs(&dev.to_string_lossy())
                    .into_iter()
                    .filter(|p| name_of(p).starts_with("hwmon")),
            )
            .find_map(|h| read(h.join("temp1_input")))
            .and_then(|t| t.parse::<i64>().ok())
            .map(|milli| (milli / 1000) as i32);
        d.health = Some(plugged_core::health::DriveHealth {
            status: plugged_core::health::HealthStatus::Unknown,
            media: None,
            temperature_c: temp,
            wear_pct: None,
            power_on_hours: None,
            note: Some(tr("health-root").into()),
        });
    }
}

/// Network links (F27) from sysfs (`/sys/class/net/<if>`: speed, duplex,
/// carrier, statistics), `/proc/net/wireless` (signal) and, when installed,
/// `iw dev <if> link` (Wi-Fi rate and frequency). All reads.
fn attach_net(devices: &mut [Device]) {
    let wireless_proc = read("/proc/net/wireless").unwrap_or_default();
    for net in dirs("/sys/class/net") {
        let ifname = name_of(&net);
        let target = real(&net);
        if ifname == "lo" || target.to_string_lossy().contains("/virtual/") {
            continue;
        }
        // The hardware behind it: a PCI function ("0000:05:00.0") or a USB
        // interface ("1-2:1.0", whose device is "1-2").
        let dev = real(&net.join("device"));
        let comp = name_of(&dev);
        let id = if comp.contains(':') && comp.contains('.') && comp.len() == 12 {
            format!("pci:{comp}")
        } else if let Some((usb, _)) = comp.split_once(':') {
            format!("usb:{usb}")
        } else {
            continue;
        };
        let Some(d) = devices.iter_mut().find(|d| d.id == id) else {
            continue;
        };
        let num = |f: &str| {
            read(net.join(f))
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(-1)
        };
        let stat = |f: &str| num(&format!("statistics/{f}")).max(0) as u64;
        let wireless = net.join("wireless").exists() || net.join("phy80211").exists();
        let up = num("carrier") == 1 && read(net.join("operstate")).as_deref() != Some("down");
        let speed = num("speed");
        let mut link = plugged_core::NetLink {
            interface: ifname.clone(),
            wireless,
            up,
            mbps: (up && speed > 0).then_some(speed as u64),
            full_duplex: match read(net.join("duplex")).as_deref() {
                Some("full") if up => Some(true),
                Some("half") if up => Some(false),
                _ => None,
            },
            rx_packets: stat("rx_packets"),
            tx_packets: stat("tx_packets"),
            rx_errors: stat("rx_errors"),
            tx_errors: stat("tx_errors"),
            ..Default::default()
        };
        if wireless && up {
            // "wlp2s0: 0000   55.  -55.  -256 ..." : quality out of 70, level dBm.
            if let Some(line) = wireless_proc
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("{ifname}:")))
            {
                let f: Vec<&str> = line.split_whitespace().collect();
                let q = f
                    .get(2)
                    .and_then(|v| v.trim_end_matches('.').parse::<f64>().ok());
                let lvl = f
                    .get(3)
                    .and_then(|v| v.trim_end_matches('.').parse::<f64>().ok());
                link.signal = q.map(|q| (q / 70.0 * 100.0).clamp(0.0, 100.0) as u8);
                link.rssi_dbm = lvl.filter(|l| *l < 0.0).map(|l| l as i32);
            }
            wifi_from_iw(&ifname, &mut link);
        }
        d.link = Some(link);
    }
}

/// Rate, frequency and band from `iw dev <if> link`, if `iw` is installed.
/// A read: `link` only reports the current association.
fn wifi_from_iw(ifname: &str, link: &mut plugged_core::NetLink) {
    let Ok(out) = std::process::Command::new("iw")
        .args(["dev", ifname, "link"])
        .output()
    else {
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines().map(str::trim) {
        let rate = |l: &str| {
            l.split_whitespace()
                .nth(2)
                .and_then(|v| v.parse::<f64>().ok())
                .map(|v| v as u64)
        };
        if let Some(rest) = line.strip_prefix("freq:") {
            if let Ok(mhz) = rest.split_whitespace().next().unwrap_or("").parse::<f64>() {
                let mhz = mhz as u32;
                link.band = match mhz {
                    2400..=2500 => Some("2.4 GHz".into()),
                    4900..=5900 => Some("5 GHz".into()),
                    5925..=7125 => Some("6 GHz".into()),
                    _ => None,
                };
                link.channel = match mhz {
                    2484 => Some(14),
                    2412..=2472 => Some((mhz - 2407) / 5),
                    5000..=5900 => Some((mhz - 5000) / 5),
                    5955..=7115 => Some((mhz - 5950) / 5),
                    _ => None,
                };
            }
        } else if line.starts_with("rx bitrate:") {
            link.mbps = rate(line).or(link.mbps);
        } else if line.starts_with("tx bitrate:") {
            link.tx_mbps = rate(line);
            if line.contains("EHT-MCS") {
                link.standard = Some("Wi-Fi 7 (802.11be)".into());
            } else if line.contains("HE-MCS") {
                link.standard = Some("Wi-Fi 6 (802.11ax)".into());
            } else if line.contains("VHT-MCS") {
                link.standard = Some("Wi-Fi 5 (802.11ac)".into());
            } else if line.contains("MCS") {
                link.standard = Some("Wi-Fi 4 (802.11n)".into());
            }
        } else if let Some(sig) = line.strip_prefix("signal:") {
            link.rssi_dbm = sig
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .or(link.rssi_dbm);
        }
    }
}

/// Whether a kernel uevent can change what Plugged shows: hardware coming
/// or going on the buses it reads, or a display hotplug. Loop and RAM disks,
/// device-mapper volumes and virtual network interfaces (containers, VPNs)
/// come and go all the time and are skipped, so they don't cause re-scans.
fn interesting(msg: &str) -> bool {
    let mut fields = msg.split('\0');
    let head = fields.next().unwrap_or("");
    let (action, devpath) = head.split_once('@').unwrap_or(("", ""));
    let mut subsystem = "";
    let mut hotplug = false;
    for f in fields {
        if let Some(v) = f.strip_prefix("SUBSYSTEM=") {
            subsystem = v;
        } else if f == "HOTPLUG=1" {
            hotplug = true;
        }
    }
    if devpath.contains("/virtual/") {
        return false;
    }
    match action {
        "add" | "remove" => matches!(
            subsystem,
            "usb"
                | "block"
                | "pci"
                | "nvme"
                | "scsi"
                | "drm"
                | "bluetooth"
                | "sound"
                | "thunderbolt"
                | "power_supply"
                | "net"
        ),
        "change" => subsystem == "drm" && hotplug,
        _ => false,
    }
}

/// Whether process `pid` is running (the tray's MCP sessions). `kill` with
/// signal 0 only checks that the process exists: nothing is sent to it.
#[allow(unsafe_code)]
pub fn process_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 performs only the existence and permission checks.
    let r = unsafe { libc::kill(pid, 0) };
    // EPERM: it exists but belongs to someone else.
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// The firmware's name and socket; the kernel's counts, caches and clocks
/// where it has them (the firmware's counts are per socket and miss the
/// hybrid split), the firmware's where it doesn't.
fn merge_cpu(fw: plugged_core::Cpu, os: plugged_core::Cpu) -> plugged_core::Cpu {
    let pick = |a: u32, b: u32| if b > 0 { b } else { a };
    let text = |a: String, b: String| if a.is_empty() { b } else { a };
    plugged_core::Cpu {
        name: text(fw.name, os.name),
        maker: text(fw.maker, os.maker),
        socket: fw.socket,
        cores: pick(fw.cores, os.cores),
        threads: pick(fw.threads, os.threads),
        perf_cores: os.perf_cores,
        eff_cores: os.eff_cores,
        base_mhz: pick(fw.base_mhz, os.base_mhz),
        max_mhz: pick(fw.max_mhz, os.max_mhz),
        l1_kb: pick(fw.l1_kb, os.l1_kb),
        l2_kb: pick(fw.l2_kb, os.l2_kb),
        l3_kb: pick(fw.l3_kb, os.l3_kb),
        clock_note: None,
        temperature_c: os.temperature_c,
    }
}

/// "48K", "1M", "32768K" (sysfs cache sizes) in KB.
fn cache_kb(s: &str) -> u32 {
    let s = s.trim();
    let (n, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()));
    let n: u32 = n.parse().unwrap_or(0);
    match unit.trim() {
        "M" | "MB" => n * 1024,
        "G" | "GB" => n * 1024 * 1024,
        _ => n,
    }
}

/// Name and maker from /proc/cpuinfo ("model name", "vendor_id"; ARM
/// boards often give neither).
fn cpuinfo_name(text: &str) -> (String, String) {
    let field = |k: &str| {
        text.lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(key, _)| key.trim() == k)
            .map(|(_, v)| v.trim().to_string())
            .unwrap_or_default()
    };
    let maker = match field("vendor_id").as_str() {
        "AuthenticAMD" => "AMD".to_string(),
        "GenuineIntel" => "Intel".to_string(),
        other => other.to_string(),
    };
    (field("model name"), maker)
}

/// A sysfs CPU list ("0-15,24") as the CPU numbers.
fn cpu_list(s: &str) -> Vec<u32> {
    s.trim()
        .split(',')
        .filter(|p| !p.is_empty())
        .flat_map(|p| match p.split_once('-') {
            Some((a, b)) => {
                let (a, b) = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
                (a..=b).collect::<Vec<u32>>()
            }
            None => p.parse().ok().into_iter().collect(),
        })
        .collect()
}

/// Counts, caches and clocks from /sys/devices/system/cpu, readable by
/// anyone.
fn cpu_from_sysfs() -> plugged_core::Cpu {
    let (name, maker) = cpuinfo_name(&read("/proc/cpuinfo").unwrap_or_default());
    let mut cpu = plugged_core::Cpu {
        name,
        maker,
        ..Default::default()
    };
    let root = Path::new("/sys/devices/system/cpu");
    let online = cpu_list(&read(root.join("online")).unwrap_or_default());
    // A core is a (package, core id) pair; its threads share it.
    let core_of = |n: u32| {
        let t = root.join(format!("cpu{n}/topology"));
        (
            read(t.join("physical_package_id")).unwrap_or_default(),
            read(t.join("core_id")).unwrap_or_default(),
        )
    };
    let mut cores: Vec<(String, String)> = online.iter().map(|&n| core_of(n)).collect();
    cores.sort();
    cores.dedup();
    cpu.threads = online.len() as u32;
    cpu.cores = cores.len() as u32;
    // Intel hybrid: the kernel lists performance and efficiency CPUs apart.
    let kind_cores = |dev: &str| {
        let mut c: Vec<(String, String)> =
            cpu_list(&read(format!("/sys/devices/{dev}/cpus")).unwrap_or_default())
                .into_iter()
                .map(core_of)
                .collect();
        c.sort();
        c.dedup();
        c.len() as u32
    };
    let (p, e) = (kind_cores("cpu_core"), kind_cores("cpu_atom"));
    if p > 0 && e > 0 {
        cpu.perf_cores = p;
        cpu.eff_cores = e;
    }
    // Caches: each one once, however many CPUs share it.
    let mut seen = std::collections::HashSet::new();
    for &n in &online {
        for idx in dirs(&format!("/sys/devices/system/cpu/cpu{n}/cache")) {
            if !name_of(&idx).starts_with("index") {
                continue;
            }
            let level = read(idx.join("level")).unwrap_or_default();
            let ty = read(idx.join("type")).unwrap_or_default();
            let shared = read(idx.join("shared_cpu_list")).unwrap_or_default();
            if !seen.insert((level.clone(), ty, shared)) {
                continue;
            }
            let kb = cache_kb(&read(idx.join("size")).unwrap_or_default());
            match level.as_str() {
                "1" => cpu.l1_kb += kb,
                "2" => cpu.l2_kb += kb,
                "3" => cpu.l3_kb += kb,
                _ => {}
            }
        }
    }
    let khz = |f: &str| {
        read(root.join("cpu0/cpufreq").join(f))
            .and_then(|v| v.parse::<u32>().ok())
            .map(|k| k / 1000)
            .unwrap_or(0)
    };
    cpu.max_mhz = khz("cpuinfo_max_freq");
    cpu.base_mhz = khz("base_frequency");
    cpu.temperature_c = cpu_temperature("/sys/class/hwmon");
    cpu
}

/// The processor's temperature from the kernel's own sensor drivers, readable
/// by anyone: AMD's `k10temp` or `zenpower`, Intel's `coretemp`, and the
/// device tree's name on Arm boards. The die or package when it's labelled
/// (AMD's "Tctl" can have an offset added), else the hottest there is.
fn cpu_temperature(root: &str) -> Option<i32> {
    const CPU: [&str; 5] = [
        "k10temp",
        "zenpower",
        "coretemp",
        "cpu_thermal",
        "cpu-thermal",
    ];
    let mut all: Vec<(u8, i64)> = Vec::new();
    for dir in dirs(root) {
        if !read(dir.join("name")).is_some_and(|n| CPU.contains(&n.as_str())) {
            continue;
        }
        for file in dirs(&dir.to_string_lossy()) {
            let name = name_of(&file);
            let Some(stem) = name
                .strip_suffix("_input")
                .filter(|s| s.starts_with("temp"))
            else {
                continue;
            };
            let label = read(dir.join(format!("{stem}_label"))).unwrap_or_default();
            let rank = match label.as_str() {
                "Tdie" => 0,
                l if l.starts_with("Package") => 0,
                "Tctl" => 1,
                _ => 2,
            };
            if let Some(milli) = read(&file)
                .and_then(|t| t.parse::<i64>().ok())
                .filter(|m| (1_000..150_000).contains(m))
            {
                all.push((rank, milli));
            }
        }
    }
    let best = all.iter().map(|(rank, _)| *rank).min()?;
    let hottest = all.iter().filter(|(r, _)| *r == best).map(|(_, m)| *m);
    hottest.max().map(|m| ((m + 500) / 1000) as i32)
}

#[cfg(test)]
mod tests {
    #[test]
    fn cpu_temperature_from_hwmon() {
        let root = std::env::temp_dir().join(format!("plugged-hwmon-{}", std::process::id()));
        let set = |chip: &str, files: &[(&str, &str)]| {
            let _ = fs::remove_dir_all(&root);
            for (dir, name) in [("hwmon0", "nvme"), ("hwmon1", chip)] {
                fs::create_dir_all(root.join(dir)).unwrap();
                fs::write(root.join(dir).join("name"), format!("{name}\n")).unwrap();
            }
            fs::write(root.join("hwmon0/temp1_input"), "99000\n").unwrap();
            for (f, v) in files {
                fs::write(root.join("hwmon1").join(f), format!("{v}\n")).unwrap();
            }
            cpu_temperature(&root.to_string_lossy())
        };
        let tctl = [("temp1_label", "Tctl"), ("temp1_input", "81500")];
        let tdie = [("temp2_label", "Tdie"), ("temp2_input", "61500")];
        let tccd = [("temp3_label", "Tccd1"), ("temp3_input", "90000")];
        assert_eq!(set("k10temp", &[tctl, tccd].concat()), Some(82));
        assert_eq!(set("k10temp", &[tctl, tdie, tccd].concat()), Some(62));
        let package = [("temp1_label", "Package id 0"), ("temp1_input", "55000")];
        let core = [("temp2_label", "Core 0"), ("temp2_input", "58000")];
        assert_eq!(set("coretemp", &[package, core].concat()), Some(55));
        assert_eq!(set("coretemp", &core), Some(58));
        assert_eq!(set("cpu_thermal", &[("temp1_input", "47236")]), Some(47));
        assert_eq!(set("cpu_thermal", &[("temp1_input", "0")]), None);
        assert_eq!(set("amdgpu", &[("temp1_input", "47236")]), None);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(cpu_temperature(&root.to_string_lossy()), None);
    }

    #[test]
    fn cpu_text() {
        assert_eq!(super::cache_kb("48K"), 48);
        assert_eq!(super::cache_kb("32768K"), 32768);
        assert_eq!(super::cache_kb("1M"), 1024);
        assert_eq!(super::cpu_list("0-3,8"), vec![0, 1, 2, 3, 8]);
        let (name, maker) = super::cpuinfo_name(
            "processor\t: 0\nvendor_id\t: AuthenticAMD\nmodel name\t: AMD Ryzen 9 9900X 12-Core Processor\n",
        );
        assert_eq!(name, "AMD Ryzen 9 9900X 12-Core Processor");
        assert_eq!(maker, "AMD");
    }

    #[test]
    fn firmware_cpu_wins_except_counts() {
        let fw = plugged_core::Cpu {
            name: "Intel(R) Core(TM) i7-12700K".into(),
            socket: "LGA1700".into(),
            cores: 12,
            max_mhz: 5000,
            ..Default::default()
        };
        let os = plugged_core::Cpu {
            cores: 12,
            threads: 20,
            perf_cores: 8,
            eff_cores: 4,
            max_mhz: 4900,
            l3_kb: 25600,
            ..Default::default()
        };
        let c = super::merge_cpu(fw, os);
        assert_eq!(c.socket, "LGA1700");
        assert_eq!((c.threads, c.perf_cores, c.eff_cores), (20, 8, 4));
        assert_eq!(c.max_mhz, 4900);
        assert_eq!(c.l3_kb, 25600);
    }

    use super::*;

    const MOUNTS: &str = "\
proc /proc proc rw 0 0
tmpfs /run tmpfs rw 0 0
/dev/mmcblk1p1 /media/a vfat rw 0 0
/dev/mmcblk10p1 /media/b vfat rw 0 0
/dev/nvme0n1p1 /media/c ext4 rw 0 0
/dev/nvme0n10p1 /media/d ext4 rw 0 0
/dev/sdb1 /media/e vfat rw 0 0
/dev/sdc /media/f vfat rw 0 0
/dev/disk/by-uuid/1234-ABCD /media/g vfat rw 0 0
";

    fn link(d: &str) -> Option<String> {
        (d == "/dev/disk/by-uuid/1234-ABCD").then(|| "/dev/mmcblk1p1".to_string())
    }

    fn picked(disk: &str, parts: &[&str]) -> Vec<String> {
        let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        mounted_parts(disk, MOUNTS.as_bytes(), &parts, link)
    }

    #[test]
    fn eject_picks_only_the_drives_partitions() {
        assert_eq!(picked("mmcblk1", &["mmcblk1p1"]), ["/dev/mmcblk1p1"]);
        assert_eq!(picked("nvme0n1", &["nvme0n1p1"]), ["/dev/nvme0n1p1"]);
        assert_eq!(picked("sdb", &["sdb1"]), ["/dev/sdb1"]);
        assert_eq!(picked("sdc", &[]), ["/dev/sdc"]);
        assert!(picked("sdd", &["sdd1"]).is_empty());
        // Without a partition list, nothing is matched by name.
        assert!(picked("mmcblk1", &[]).is_empty());
    }

    #[test]
    fn eject_knows_a_drive_from_the_next_one() {
        let dir = std::env::temp_dir().join(format!("plugged-identity-{}", std::process::id()));
        let block = dir.join("block");
        fs::create_dir_all(&block).unwrap();
        // As in sysfs: /sys/block/sdb is a link to where the drive sits.
        let plug = |host: &str, seq: Option<&str>| {
            let place = dir.join(host).join("sdb");
            fs::create_dir_all(&place).unwrap();
            if let Some(n) = seq {
                fs::write(place.join("diskseq"), format!("{n}\n")).unwrap();
            }
            let _ = fs::remove_file(block.join("sdb"));
            std::os::unix::fs::symlink(&place, block.join("sdb")).unwrap();
            drive_identity(&block.join("sdb"))
        };
        let first = plug("host6", Some("12"));
        assert_eq!(first, plug("host6", Some("12")));
        // Another card in the same reader: same place, new number.
        assert_ne!(first, plug("host6", Some("13")));
        // Before Linux 5.15 there's only the place.
        let old = plug("host7", None);
        assert_ne!(old, plug("host8", None));
        assert!(eject_target(&block.join("sdb")).starts_with("/dev/sdb@:/"));
        assert_eq!(drive_identity(&block.join("sdc")), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Refused before udisks is asked for anything.
    #[test]
    fn eject_refuses_a_drive_that_is_gone() {
        for target in [
            "/dev/pluggednone",
            "/dev/pluggednone@",
            "/dev/pluggednone@9:/sys/devices/x/block/pluggednone",
        ] {
            assert_eq!(eject(target), Err(tr("eject-disconnected").into()));
        }
        assert_eq!(
            eject("/dev/../sda@1:/x"),
            Err(tr("not-ejectable-drive").into())
        );
    }

    #[test]
    fn eject_follows_links() {
        let found = mounted_parts(
            "mmcblk1",
            b"/dev/disk/by-uuid/1234-ABCD /media/g vfat rw 0 0\n",
            &["mmcblk1p1".to_string()],
            link,
        );
        assert_eq!(found, ["/dev/mmcblk1p1"]);
    }

    #[test]
    fn eject_decodes_escaped_sources() {
        let card =
            |d: &str| (d == "/dev/disk/by-label/My Card").then(|| "/dev/mmcblk1p1".to_string());
        let parts = ["mmcblk1p1".to_string()];
        let found = mounted_parts(
            "mmcblk1",
            b"/dev/disk/by-label/My\\040Card /media/a vfat rw 0 0\n",
            &parts,
            card,
        );
        assert_eq!(found, ["/dev/mmcblk1p1"]);
        let found = mounted_parts(
            "mmcblk1",
            b"/dev/disk/by-label/My\\x20Card /media/a vfat rw 0 0\n",
            &parts,
            card,
        );
        assert!(found.is_empty());
    }

    #[test]
    fn eject_skips_sources_that_are_not_utf8() {
        // Would take a lossy copy of either bad source to the second partition.
        let any = |d: &str| {
            d.starts_with("/dev/disk/by-label/")
                .then(|| "/dev/mmcblk1p2".to_string())
        };
        let found = mounted_parts(
            "mmcblk1",
            b"/dev/disk/by-label/\xff /media/a vfat rw 0 0
/dev/disk/by-label/\\377 /media/b vfat rw 0 0
/dev/mmcblk1p1 /media/\xff vfat rw 0 0
",
            &["mmcblk1p1".to_string(), "mmcblk1p2".to_string()],
            any,
        );
        assert_eq!(found, ["/dev/mmcblk1p1"]);
    }

    #[test]
    fn mount_escapes() {
        assert_eq!(unescape(br"a\040b\011c\012d\134e"), b"a b\tc\nd\\e");
        // One pass: an escaped backslash doesn't start another escape.
        assert_eq!(unescape(br"\134040"), br"\040");
        for kept in [r"\x20", r"\08", r"\04", r"\400", "end\\"] {
            assert_eq!(unescape(kept.as_bytes()), kept.as_bytes());
        }
    }

    #[test]
    fn partitions_from_a_folder() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("plugged-partitions-{}-{nanos}", std::process::id()));
        // Not recursive: a folder that's already there fails the test.
        std::os::unix::fs::DirBuilderExt::mode(&mut fs::DirBuilder::new(), 0o700)
            .create(&dir)
            .unwrap();
        for sub in ["mmcblk1p1", "holders", "queue"] {
            fs::create_dir(dir.join(sub)).unwrap();
        }
        fs::write(dir.join("mmcblk1p1/partition"), "1\n").unwrap();
        let found = partitions(&dir);
        let missing = partitions(&dir.join("missing"));
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, ["mmcblk1p1"]);
        assert!(missing.is_empty());
    }

    #[test]
    fn xrandr_refresh_rates() {
        let text = "Screen 0: minimum 320 x 200, current 4480 x 1440, maximum 16384 x 16384
DP-1 connected primary 2560x1440+0+0 (normal left inverted right x axis y axis) 597mm x 336mm
   2560x1440     59.95 +  143.97*
   1920x1080     60.00    50.00
HDMI-1 connected 1920x1080+2560+0 (normal left inverted right x axis y axis) 527mm x 296mm
   1920x1080     60.00*+  50.00    59.94
   1280x720      60.00
DP-2 disconnected (normal left inverted right x axis y axis)
eDP-1 connected 1920x1200+0+0 344mm x 215mm
   1920x1200     60.00*+ 120.00
";
        let r = parse_xrandr(text);
        assert_eq!(r.get("DP-1"), Some(&(144, 144)));
        assert_eq!(r.get("HDMI-1"), Some(&(60, 60)));
        assert_eq!(r.get("eDP-1"), Some(&(60, 120)));
        assert_eq!(r.get("DP-2"), None);
    }

    #[test]
    fn bos_speeds() {
        // BOS header, USB 2.0 extension, SuperSpeed, SuperSpeedPlus with one
        // 10 Gbps sublink pair (Gen 2x1).
        let mut b = vec![5, 0x0f, 0, 0, 3];
        b.extend([7, 0x10, 0x02, 0, 0, 0, 0]);
        b.extend([10, 0x10, 0x03, 0, 0x0e, 0, 1, 0x0a, 0xff, 0x07]);
        let ssp = [20u8, 0x10, 0x0a, 0, 0x01, 0, 0, 0, 0, 0, 0, 0];
        let mut ssp = ssp.to_vec();
        for attr in [0x000a_0030u32, 0x000a_00b0u32] {
            ssp.extend(attr.to_le_bytes());
        }
        b.extend(ssp);
        let total = b.len() as u16;
        b[2..4].copy_from_slice(&total.to_le_bytes());
        assert_eq!(parse_bos(&b), Some(Speed::USB_10G));
        assert_eq!(parse_bos(&b[..17 + 5]), Some(Speed::USB_5G));
        assert_eq!(parse_bos(&[5, 0x0f, 5, 0, 0]), None);
    }

    #[test]
    fn only_hardware_uevents_rescan() {
        let ev = |head: &str, sub: &str| format!("{head}\0ACTION=x\0SUBSYSTEM={sub}\0");
        assert!(interesting(&ev(
            "add@/devices/pci0000:00/0000:00:14.0/usb1/1-2",
            "usb"
        )));
        assert!(interesting(&ev(
            "remove@/devices/pci0000:00/0000:00:14.0/usb1/1-2/1-2:1.0/host6/target6:0:0/6:0:0:0/block/sdb",
            "block"
        )));
        assert!(!interesting(&ev(
            "add@/devices/virtual/block/loop7",
            "block"
        )));
        assert!(!interesting(&ev(
            "add@/devices/virtual/net/veth12ab",
            "net"
        )));
        assert!(!interesting(&ev(
            "bind@/devices/pci0000:00/0000:00:14.0/usb1/1-2",
            "usb"
        )));
        assert!(!interesting(&ev("add@/devices/system/cpu/cpu3", "cpu")));
        assert!(interesting(
            "change@/devices/pci0000:00/0000:00:02.0/drm/card0\0SUBSYSTEM=drm\0HOTPLUG=1\0"
        ));
        assert!(!interesting(
            "change@/devices/pci0000:00/0000:00:02.0/drm/card0\0SUBSYSTEM=drm\0"
        ));
    }

    #[test]
    fn a_disk_behind_a_hub_is_not_the_hub() {
        let usb = ["1-2", "1-4", "1-4.2", "1-4.2.3"];
        let usb: HashMap<String, usize> = usb.iter().map(|n| n.to_string()).zip(0..).collect();
        let disk = |usb_path: &str| {
            let path = format!(
                "/sys/devices/pci0000:00/0000:00:14.0/usb1/{usb_path}/host6/target6:0:0/6:0:0:0/block/sdb"
            );
            usb_device_of(&path, &usb)
        };
        assert_eq!(disk("1-2/1-2:1.0"), Some(0));
        assert_eq!(disk("1-4/1-4.2/1-4.2:1.0"), Some(2));
        assert_eq!(disk("1-4/1-4.2/1-4.2.3/1-4.2.3:1.0"), Some(3));
        let sata = "/sys/devices/pci0000:00/0000:00:17.0/ata1/host0/target0:0:0/0:0:0:0/block/sda";
        assert_eq!(usb_device_of(sata, &usb), None);
    }

    #[test]
    fn parses_link_strings() {
        assert_eq!(pcie_gen("16.0 GT/s PCIe"), Some(4));
        assert_eq!(pcie_gen("2.5 GT/s PCIe"), Some(1));
        assert_eq!(usb_speed("480"), Some(Speed::USB_HIGH));
        assert_eq!(usb_speed("1.5"), Some(Speed::USB_LOW));
        assert_eq!(pci_bus("0000:0a:00.0"), "bus 10");
    }
}
