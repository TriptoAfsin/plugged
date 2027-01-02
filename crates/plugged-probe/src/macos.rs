// SPDX-License-Identifier: AGPL-3.0-or-later

//! macOS: the IOKit registry for USB, PCIe and storage, CoreGraphics for
//! displays, sysctl for the CPU, system_profiler for memory modules and the
//! firmware (once per run) and for Bluetooth devices, and IOKit match
//! notifications for changes. Every IOKit call here reads a property
//! or walks the registry; nothing is set or reset. Only macos_temps.rs opens
//! a user client, to read a temperature.

use crate::common::{add_memory, tidy, usb_kind};
#[path = "macos_bt.rs"]
mod bt;
#[path = "macos_temps.rs"]
mod temps;
use crate::smbios::{Memory, Module};
use core_foundation::base::{CFType, CFTypeRef, TCFType, kCFAllocatorDefault};
use core_foundation::data::CFData;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_foundation_sys::base::{CFAllocatorRef, CFGetTypeID};
use core_foundation_sys::dictionary::{
    CFDictionaryGetTypeID, CFDictionaryGetValue, CFDictionaryRef, CFMutableDictionaryRef,
};
use core_foundation_sys::runloop::{
    CFRunLoopAddSource, CFRunLoopGetCurrent, CFRunLoopRun, CFRunLoopSourceRef,
    kCFRunLoopDefaultMode,
};
use core_foundation_sys::string::CFStringRef;
use plugged_core::{Bus, Device, Kind, Limit, Port, PortKind, Snapshot, Speed, i18n::tr, msg};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_void};

type IoObject = u32;
type KernReturn = i32;
const MAIN_PORT: u32 = 0; // kIOMainPortDefault
const PLANE: &CStr = c"IOService";

#[allow(unsafe_code)]
#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingServices(
        main: u32,
        matching: CFDictionaryRef,
        iter: *mut IoObject,
    ) -> KernReturn;
    fn IOIteratorNext(iter: IoObject) -> IoObject;
    fn IOObjectRelease(obj: IoObject) -> KernReturn;
    fn IOObjectConformsTo(obj: IoObject, class: *const c_char) -> u32;
    fn IORegistryEntryCreateCFProperty(
        entry: IoObject,
        key: CFStringRef,
        alloc: CFAllocatorRef,
        options: u32,
    ) -> CFTypeRef;
    fn IORegistryEntryGetParentEntry(
        entry: IoObject,
        plane: *const c_char,
        parent: *mut IoObject,
    ) -> KernReturn;
    fn IORegistryEntryGetChildIterator(
        entry: IoObject,
        plane: *const c_char,
        iter: *mut IoObject,
    ) -> KernReturn;
    fn IORegistryEntryGetName(entry: IoObject, name: *mut c_char) -> KernReturn;
    fn IORegistryEntryGetRegistryEntryID(entry: IoObject, id: *mut u64) -> KernReturn;
    fn IONotificationPortCreate(main: u32) -> *mut c_void;
    fn IONotificationPortGetRunLoopSource(port: *mut c_void) -> CFRunLoopSourceRef;
    fn IOServiceAddMatchingNotification(
        port: *mut c_void,
        kind: *const c_char,
        matching: CFDictionaryRef,
        callback: extern "C" fn(*mut c_void, IoObject),
        refcon: *mut c_void,
        iter: *mut IoObject,
    ) -> KernReturn;
}

/// An IOKit object this module owns and releases.
struct Obj(IoObject);

impl Drop for Obj {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: releasing a reference this module took.
        unsafe { IOObjectRelease(self.0) };
    }
}

impl Obj {
    #[allow(unsafe_code)]
    fn prop(&self, key: &str) -> Option<CFType> {
        let k = CFString::new(key);
        // SAFETY: a property read; the result follows the create rule.
        let r = unsafe {
            IORegistryEntryCreateCFProperty(self.0, k.as_concrete_TypeRef(), kCFAllocatorDefault, 0)
        };
        // SAFETY: a non-null CF object we now own.
        (!r.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(r) })
    }

    fn num(&self, key: &str) -> Option<i64> {
        self.prop(key)?.downcast::<CFNumber>()?.to_i64()
    }

    fn data(&self, key: &str) -> Option<Vec<u8>> {
        Some(self.prop(key)?.downcast::<CFData>()?.bytes().to_vec())
    }

    /// A string property, stored either as a CFString or as NUL-ended data.
    fn string(&self, key: &str) -> Option<String> {
        let p = self.prop(key)?;
        let s = match p.downcast::<CFString>() {
            Some(s) => s.to_string(),
            None => {
                let d = p.downcast::<CFData>()?;
                let b = d.bytes();
                String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
                    .into_owned()
            }
        };
        Some(s.trim().to_string()).filter(|s| !s.is_empty())
    }

    fn u32_data(&self, key: &str) -> Option<u32> {
        let d = self.data(key)?;
        (d.len() >= 4).then(|| u32::from_le_bytes([d[0], d[1], d[2], d[3]]))
    }

    #[allow(unsafe_code)]
    fn name(&self) -> String {
        let mut buf = [0 as c_char; 128];
        // SAFETY: io_name_t is 128 bytes.
        unsafe { IORegistryEntryGetName(self.0, buf.as_mut_ptr()) };
        // SAFETY: IOKit NUL-terminates the name.
        unsafe { CStr::from_ptr(buf.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    #[allow(unsafe_code)]
    fn id(&self) -> u64 {
        let mut id = 0u64;
        // SAFETY: a read into a local.
        unsafe { IORegistryEntryGetRegistryEntryID(self.0, &mut id) };
        id
    }

    #[allow(unsafe_code)]
    fn is(&self, class: &CStr) -> bool {
        // SAFETY: a class check on an object we hold.
        unsafe { IOObjectConformsTo(self.0, class.as_ptr()) != 0 }
    }

    #[allow(unsafe_code)]
    fn parent(&self) -> Option<Obj> {
        let mut p = 0;
        // SAFETY: a registry walk; the parent is retained for us.
        let kr = unsafe { IORegistryEntryGetParentEntry(self.0, PLANE.as_ptr(), &mut p) };
        (kr == 0 && p != 0).then_some(Obj(p))
    }

    #[allow(unsafe_code)]
    fn children(&self) -> Vec<Obj> {
        let mut it = 0;
        // SAFETY: a registry walk into a local iterator.
        if unsafe { IORegistryEntryGetChildIterator(self.0, PLANE.as_ptr(), &mut it) } != 0 {
            return Vec::new();
        }
        drain(Obj(it))
    }

    /// The nearest ancestor of `class`, within a few levels.
    fn ancestor(&self, class: &CStr) -> Option<Obj> {
        let mut cur = self.parent()?;
        for _ in 0..24 {
            if cur.is(class) {
                return Some(cur);
            }
            cur = cur.parent()?;
        }
        None
    }
}

#[allow(unsafe_code)]
fn drain(it: Obj) -> Vec<Obj> {
    let mut v = Vec::new();
    loop {
        // SAFETY: stepping an iterator we own; each object is retained.
        let o = unsafe { IOIteratorNext(it.0) };
        if o == 0 {
            break;
        }
        v.push(Obj(o));
    }
    v
}

/// Counters, speed and state of every interface, by BSD name ("en0"), from
/// `getifaddrs` (the AF_LINK entries carry `if_data`). A read.
#[allow(unsafe_code)]
fn if_stats() -> std::collections::HashMap<String, (bool, u64, u64, u64, u64, u64)> {
    let mut out = std::collections::HashMap::new();
    let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs allocates the list into our local; freed below.
    if unsafe { libc::getifaddrs(&mut list) } != 0 {
        return out;
    }
    let mut cur = list;
    while !cur.is_null() {
        // SAFETY: `cur` walks the list getifaddrs returned.
        let ifa = unsafe { &*cur };
        cur = ifa.ifa_next;
        if ifa.ifa_addr.is_null() || ifa.ifa_data.is_null() {
            continue;
        }
        // SAFETY: ifa_addr is a valid sockaddr for this entry.
        if i32::from(unsafe { (*ifa.ifa_addr).sa_family }) != libc::AF_LINK {
            continue;
        }
        // SAFETY: ifa_name is a NUL-terminated C string owned by the list.
        let name = unsafe { std::ffi::CStr::from_ptr(ifa.ifa_name) }
            .to_string_lossy()
            .into_owned();
        // SAFETY: for AF_LINK entries ifa_data points at an if_data.
        let d = unsafe { &*(ifa.ifa_data as *const libc::if_data) };
        let flags = ifa.ifa_flags as i32;
        let up = flags & libc::IFF_UP != 0 && flags & libc::IFF_RUNNING != 0;
        out.insert(
            name,
            (
                up,
                u64::from(d.ifi_baudrate),
                u64::from(d.ifi_ipackets),
                u64::from(d.ifi_opackets),
                u64::from(d.ifi_ierrors),
                u64::from(d.ifi_oerrors),
            ),
        );
    }
    // SAFETY: the list getifaddrs gave us, freed once.
    unsafe { libc::freeifaddrs(list) };
    out
}

/// `struct ifmediareq` from <net/if.h> (packed to 4 bytes there).
#[repr(C, packed(4))]
struct IfMediaReq {
    name: [u8; 16],
    current: i32,
    mask: i32,
    status: i32,
    active: i32,
    count: i32,
    ulist: *mut i32,
}

/// `SIOCGIFMEDIA`: _IOWR('i', 56, struct ifmediareq), a query.
const SIOCGIFMEDIA: libc::c_ulong = 0xc02c_6938;
const IFM_AVALID: i32 = 0x1;
const IFM_ACTIVE: i32 = 0x2;
const IFM_FDX: i32 = 0x0010_0000;
const IFM_HDX: i32 = 0x0020_0000;

/// Wired duplex from the interface's active media: SIOCGIFMEDIA on a
/// datagram socket only reads it (ifconfig's "media:" line).
#[allow(unsafe_code)]
fn duplex(bsd: &str) -> Option<bool> {
    let mut req = IfMediaReq {
        name: [0; 16],
        current: 0,
        mask: 0,
        status: 0,
        active: 0,
        count: 0,
        ulist: std::ptr::null_mut(),
    };
    let b = bsd.as_bytes();
    if b.len() >= 16 {
        return None;
    }
    req.name[..b.len()].copy_from_slice(b);
    // SAFETY: a plain datagram socket, closed below.
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0) };
    if fd < 0 {
        return None;
    }
    // SAFETY: `req` is a correctly sized ifmediareq that lives for the call.
    let r = unsafe { libc::ioctl(fd, SIOCGIFMEDIA, &mut req as *mut IfMediaReq) };
    // SAFETY: the socket opened above.
    unsafe { libc::close(fd) };
    let (status, active) = (req.status, req.active);
    if r != 0 || status & IFM_AVALID == 0 || status & IFM_ACTIVE == 0 {
        return None;
    }
    if active & IFM_FDX != 0 {
        Some(true)
    } else if active & IFM_HDX != 0 {
        Some(false)
    } else {
        None
    }
}

/// The connected Wi-Fi network's channel, band, standard, rate and signal,
/// by interface, from `system_profiler SPAirPortDataType -json` (macOS has
/// no command-line Wi-Fi tool any more). Read only.
fn wifi_details() -> std::collections::HashMap<String, plugged_core::NetLink> {
    let out = std::process::Command::new("/usr/sbin/system_profiler")
        .args(["SPAirPortDataType", "-json"])
        .output();
    out.ok()
        .map(|o| parse_airport(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

fn parse_airport(json: &str) -> std::collections::HashMap<String, plugged_core::NetLink> {
    let mut map = std::collections::HashMap::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return map;
    };
    let ifaces = v["SPAirPortDataType"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| {
            e["spairport_airport_interfaces"]
                .as_array()
                .into_iter()
                .flatten()
        });
    for i in ifaces {
        let (Some(name), Some(net)) = (
            i["_name"].as_str(),
            i.get("spairport_current_network_information"),
        ) else {
            continue;
        };
        let mut l = plugged_core::NetLink::default();
        // "149 (5GHz, 80MHz)", or a number with "spairport_network_channel_band".
        let ch = &net["spairport_network_channel"];
        let ch_text = ch
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| ch.to_string());
        l.channel = ch_text
            .split(|c: char| !c.is_ascii_digit())
            .find(|p| !p.is_empty())
            .and_then(|n| n.parse().ok());
        let band_text = format!(
            "{ch_text} {}",
            net["spairport_network_channel_band"].as_str().unwrap_or("")
        );
        l.band = if band_text.contains("6GHz") || band_text.contains("6 GHz") {
            Some("6 GHz".into())
        } else if band_text.contains("5GHz") || band_text.contains("5 GHz") {
            Some("5 GHz".into())
        } else if band_text.contains("2GHz") || band_text.contains("2.4") {
            Some("2.4 GHz".into())
        } else {
            None
        };
        l.standard = net["spairport_network_phymode"].as_str().map(|m| {
            match m {
                m if m.contains("be") => "Wi-Fi 7 (802.11be)",
                m if m.contains("ax") => "Wi-Fi 6 (802.11ax)",
                m if m.contains("ac") => "Wi-Fi 5 (802.11ac)",
                m if m.ends_with('n') => "Wi-Fi 4 (802.11n)",
                _ => m,
            }
            .to_string()
        });
        l.mbps = net["spairport_network_rate"].as_u64();
        // "-55 dBm / -92 dBm"
        l.rssi_dbm = net["spairport_signal_noise"]
            .as_str()
            .and_then(|s| s.split_whitespace().next())
            .and_then(|n| n.parse().ok());
        l.signal = l
            .rssi_dbm
            .map(|r: i32| ((r + 100).clamp(0, 70) * 100 / 70) as u8);
        map.insert(name.to_string(), l);
    }
    map
}

/// SMART status by drive name ("APPLE SSD AP0512Z" -> "Verified"), from
/// System Information's NVMe and SATA reports. Read only; kept for ten
/// minutes, since producing it takes a moment.
fn smart_status() -> std::collections::HashMap<String, String> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    type Cache = Option<(Instant, std::collections::HashMap<String, String>)>;
    static CACHE: Mutex<Cache> = Mutex::new(None);
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, m)) = c.as_ref()
        && at.elapsed() < Duration::from_secs(600)
    {
        return m.clone();
    }
    let mut m = std::collections::HashMap::new();
    for kind in ["SPNVMeDataType", "SPSerialATADataType"] {
        let Ok(o) = std::process::Command::new("/usr/sbin/system_profiler")
            .args([kind, "-json"])
            .output()
        else {
            continue;
        };
        m.extend(parse_smart(&String::from_utf8_lossy(&o.stdout), kind));
    }
    *c = Some((Instant::now(), m.clone()));
    m
}

fn parse_smart(json: &str, kind: &str) -> std::collections::HashMap<String, String> {
    let mut m = std::collections::HashMap::new();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return m;
    };
    let mut stack: Vec<&serde_json::Value> = v[kind].as_array().into_iter().flatten().collect();
    while let Some(item) = stack.pop() {
        if let (Some(n), Some(s)) = (item["_name"].as_str(), item["smart_status"].as_str()) {
            m.insert(n.to_string(), s.to_string());
        }
        stack.extend(item["_items"].as_array().into_iter().flatten());
    }
    m
}

fn attach_health(devices: &mut [Device]) {
    if !devices.iter().any(|d| d.kind == Kind::Storage) {
        return;
    }
    let smart = smart_status();
    for d in devices.iter_mut().filter(|d| d.kind == Kind::Storage) {
        let Some(s) = smart.get(&d.name) else {
            continue;
        };
        let status = match s.as_str() {
            "Verified" => plugged_core::health::HealthStatus::Healthy,
            "Failing" => plugged_core::health::HealthStatus::Failing,
            _ => plugged_core::health::HealthStatus::Unknown,
        };
        d.health = Some(plugged_core::health::DriveHealth {
            status,
            media: None,
            temperature_c: None,
            wear_pct: None,
            power_on_hours: None,
            note: None,
        });
    }
}

/// Network links (F27): each Ethernet and Wi-Fi interface in the IOKit
/// registry, matched to its PCI or USB device by ancestry, with speed and
/// counters from `if_stats`. Duplex and Wi-Fi channel and signal aren't read
/// on macOS yet. Registry and getifaddrs reads only.
fn attach_net(devices: &mut Vec<Device>) {
    let stats = if_stats();
    let mut wifi: Option<std::collections::HashMap<String, plugged_core::NetLink>> = None;
    let mut seen = std::collections::HashSet::new();
    // Apple silicon's Wi-Fi and newer Ethernet drivers are Skywalk classes
    // that don't all descend from IOEthernetInterface.
    let all = [
        c"IOEthernetInterface",
        c"IOSkywalkEthernetInterface",
        c"IO80211SkywalkInterface",
    ]
    .into_iter()
    .flat_map(services);
    for o in all {
        let Some(bsd) = o.string("BSD Name") else {
            continue;
        };
        if !seen.insert(bsd.clone()) {
            continue;
        }
        let Some(&(up, baud, rxp, txp, rxe, txe)) = stats.get(&bsd) else {
            continue;
        };
        let wireless = o.is(c"IO80211Interface") || o.is(c"IO80211SkywalkInterface");
        let mut link = plugged_core::NetLink {
            interface: bsd.clone(),
            wireless,
            up,
            mbps: (up && baud > 0).then_some(baud / 1_000_000),
            rx_packets: rxp,
            tx_packets: txp,
            rx_errors: rxe,
            tx_errors: txe,
            ..Default::default()
        };
        if up && !wireless {
            link.full_duplex = duplex(&bsd);
        }
        if up && wireless {
            // Only asked for when a Wi-Fi interface is up: it takes a second.
            let w = wifi.get_or_insert_with(wifi_details);
            if let Some(x) = w.get(&bsd) {
                link.channel = x.channel;
                link.band = x.band.clone();
                link.standard = x.standard.clone();
                link.rssi_dbm = x.rssi_dbm;
                link.signal = x.signal;
                link.mbps = x.mbps.or(link.mbps);
            }
        }
        let id = if let Some(u) = o.ancestor(c"IOUSBHostDevice") {
            u.num("locationID")
                .map(|loc| format!("usb:{:08x}", loc as u32))
        } else {
            o.ancestor(c"IOPCIDevice")
                .map(|p| format!("pci:{}", p.id()))
        };
        if let Some(d) = id
            .as_ref()
            .and_then(|id| devices.iter_mut().find(|d| &d.id == id))
        {
            d.link = Some(link);
        } else {
            // The built-in adapter on some Macs isn't a listed PCI device:
            // show it on its own.
            let name = if wireless { "Wi-Fi" } else { "Ethernet" };
            let mut d = Device::new(
                format!("net:{bsd}"),
                format!("{name} ({bsd})"),
                Kind::Network,
                Bus::Network,
            );
            d.bus_label = if wireless {
                "Wi-Fi".into()
            } else {
                "Ethernet".into()
            };
            d.link = Some(link);
            devices.push(d);
        }
    }
}

/// The whole disk's BSD name ("disk4") under a block storage device: its
/// IOMedia, a level or two down. A registry read.
fn bsd_name(o: &Obj) -> Option<String> {
    let mut level = o.children();
    for _ in 0..3 {
        let mut next = Vec::new();
        for c in level {
            if c.is(c"IOMedia")
                && let Some(n) = c.string("BSD Name")
            {
                return Some(n);
            }
            next.extend(c.children());
        }
        level = next;
    }
    None
}

/// What Safe eject takes: "disk4@" and the drive's registry entry ID, which
/// macOS never uses twice until a restart.
fn eject_target(o: &Obj) -> Option<String> {
    bsd_name(o).map(|disk| format!("{disk}@{}", o.id()))
}

/// Whether `disk` ("disk4") is still the drive with registry entry `id`.
pub fn is_still(disk: &str, id: &str) -> bool {
    services(c"IOBlockStorageDevice")
        .iter()
        .any(|o| o.id().to_string() == id && bsd_name(o).as_deref() == Some(disk))
}

#[allow(unsafe_code)]
fn services(class: &CStr) -> Vec<Obj> {
    let mut it = 0;
    // SAFETY: IOServiceMatching's dictionary is consumed by the lookup.
    let kr = unsafe {
        IOServiceGetMatchingServices(
            MAIN_PORT,
            IOServiceMatching(class.as_ptr()) as CFDictionaryRef,
            &mut it,
        )
    };
    if kr != 0 {
        return Vec::new();
    }
    drain(Obj(it))
}

/// A value from a CF dictionary property ("Protocol Characteristics").
#[allow(unsafe_code)]
fn dict_string(d: &CFType, key: &str) -> Option<String> {
    // SAFETY: type check before treating it as a dictionary.
    if unsafe { CFGetTypeID(d.as_CFTypeRef()) != CFDictionaryGetTypeID() } {
        return None;
    }
    let k = CFString::new(key);
    // SAFETY: a lookup in a live dictionary; the value follows the get rule.
    let v = unsafe { CFDictionaryGetValue(d.as_CFTypeRef() as CFDictionaryRef, k.as_CFTypeRef()) };
    if v.is_null() {
        return None;
    }
    // SAFETY: retained by the dictionary we hold.
    let t = unsafe { CFType::wrap_under_get_rule(v) };
    t.downcast::<CFString>().map(|s| s.to_string())
}

fn usb_speed(code: i64) -> Speed {
    match code {
        0 => Speed::USB_LOW,
        1 => Speed::USB_FULL,
        2 => Speed::USB_HIGH,
        3 => Speed::USB_5G,
        4 => Speed::USB_10G,
        _ => Speed::USB_20G,
    }
}

/// IOPCIExpressLinkStatus / Capabilities: speed in bits 0–3, width 4–9.
fn pcie(v: i64) -> Option<Speed> {
    let generation = (v & 0xf) as u8;
    let width = ((v >> 4) & 0x3f) as u8;
    (generation > 0 && width > 0).then_some(Speed::Pcie { generation, width })
}

/// Refresh rates, rounded to whole Hz, of the modes display `id` offers at
/// `w` × `h` pixels.
///
/// Calls CGDisplayCopyAllDisplayModes directly instead of
/// `CGDisplayMode::all_display_modes`: core-graphics 0.24/0.25 wraps the
/// array's borrowed modes as owned without retaining them, so every mode is
/// released twice. That over-releases SkyLight's cached modes, and the next
/// scan crashes inside SLDisplayCopyAllDisplayModes (issue #2). Here the
/// modes are only read as borrowed pointers while our array holds them.
#[allow(unsafe_code)]
fn display_rates(id: u32, w: u64, h: u64) -> Vec<u32> {
    use core_foundation::array::CFArray;
    use core_graphics::display::{
        CGDisplayCopyAllDisplayModes, CGDisplayModeGetPixelHeight, CGDisplayModeGetPixelWidth,
        CGDisplayModeGetRefreshRate,
    };
    // SAFETY: CGDisplayCopyAllDisplayModes is a read-only query of the modes
    // a display supports; nothing switches modes. A null options dictionary
    // is allowed. The result follows the create rule, or is null.
    let array_ref = unsafe { CGDisplayCopyAllDisplayModes(id, std::ptr::null()) };
    if array_ref.is_null() {
        return Vec::new();
    }
    // SAFETY: a non-null CFArray we now own; dropping it releases it once.
    let modes: CFArray<*const c_void> = unsafe { CFArray::wrap_under_create_rule(array_ref) };
    modes
        .iter()
        .filter_map(|m| {
            let m = *m as core_graphics::sys::CGDisplayModeRef;
            if m.is_null() {
                return None;
            }
            // SAFETY: getters on a CGDisplayMode borrowed from `modes`, which
            // keeps it alive for this closure. Nothing is retained or released.
            let (mw, mh, hz) = unsafe {
                (
                    CGDisplayModeGetPixelWidth(m) as u64,
                    CGDisplayModeGetPixelHeight(m) as u64,
                    CGDisplayModeGetRefreshRate(m),
                )
            };
            (mw == w && mh == h).then(|| hz.round() as u32)
        })
        .collect()
}

pub fn snapshot() -> Snapshot {
    let mut snap = Snapshot::default();

    // ---- USB ------------------------------------------------------------
    let mut usb_index: HashMap<u64, usize> = HashMap::new();
    let mut devices: Vec<Device> = Vec::new();
    let mut bt_port: Option<String> = None;
    for o in services(c"IOUSBHostDevice") {
        let (vid, pid) = (
            o.num("idVendor").unwrap_or(0) as u16,
            o.num("idProduct").unwrap_or(0) as u16,
        );
        let product = o
            .string("USB Product Name")
            .or_else(|| o.string("kUSBProductString"))
            .unwrap_or_else(|| o.name());
        let name = tidy(&product);
        let classes: Vec<(u8, u8, u8)> = o
            .children()
            .iter()
            .filter(|c| c.is(c"IOUSBHostInterface"))
            .map(|c| {
                (
                    c.num("bInterfaceClass").unwrap_or(0xff) as u8,
                    c.num("bInterfaceSubClass").unwrap_or(0) as u8,
                    c.num("bInterfaceProtocol").unwrap_or(0) as u8,
                )
            })
            .collect();
        let kind = usb_kind(&classes, o.num("bDeviceClass").unwrap_or(0) as u8, &name);
        let running = o.num("Device Speed").map(usb_speed);
        let bcd = o.num("bcdUSB").unwrap_or(0x200);
        let capable = match running {
            Some(r) if bcd >= 0x300 && r.mbps() < 5_000 => Some(Speed::USB_5G),
            r => r,
        };
        // locationID: bus in the top byte, then one nibble per hub tier.
        let loc = o.num("locationID").unwrap_or(0) as u32;
        let bus = loc >> 24;
        let path: Vec<String> = (0..6)
            .map(|i| (loc >> (20 - 4 * i)) & 0xf)
            .take_while(|&n| n != 0)
            .map(|n| n.to_string())
            .collect();
        let port_id = format!("usb:{bus}:{}", path.join("."));
        if kind == Kind::BluetoothRadio {
            let id = format!("bt:{}", o.id());
            snap.ports.push(Port {
                id: id.clone(),
                name: name.clone(),
                kind: PortKind::BluetoothRadio,
                bus: Bus::Bluetooth,
                capable: None,
                user_visible: false,
                on_usb2_hub: false,
                spec: tr("radio").into(),
                place: None,
                number: None,
            });
            bt_port.get_or_insert(id);
        }
        if !snap.ports.iter().any(|p| p.id == port_id) {
            let mut port = Port {
                id: port_id.clone(),
                name: String::new(),
                kind: PortKind::UsbA,
                bus: Bus::Usb,
                capable: None,
                user_visible: true,
                on_usb2_hub: false,
                spec: msg!("usb-bus-number", number = bus),
                place: None,
                number: None,
            };
            // Straight on the Mac: the USB bus. On a hub: that hub.
            let hub = path[..path.len().saturating_sub(1)].join(".");
            let place = if hub.is_empty() {
                msg!("usb-bus-number", number = bus)
            } else {
                format!("{} {bus}-{hub}", tr("usb-hub"))
            };
            port.put(&place, path.last().map_or("1", String::as_str));
            snap.ports.push(port);
        }
        let mut d = Device::new(format!("usb:{loc:08x}"), name.clone(), kind, Bus::Usb);
        d.port = Some(port_id);
        d.running = running;
        d.capable = capable;
        if let (Some(r), Some(c)) = (running, capable)
            && r.mbps() < c.mbps()
        {
            d.limit = Some(if r.mbps() <= 480 {
                Limit::CableOrAdapter
            } else {
                Limit::Unknown
            });
        }
        d.vendor_id = Some(vid);
        d.product_id = Some(pid);
        d.manufacturer = o
            .string("USB Vendor Name")
            .or_else(|| o.string("kUSBVendorString"));
        d.bus_label = running
            .map(|r| r.standard())
            .unwrap_or_else(|| "USB".into());
        d.hidden = matches!(kind, Kind::Hub | Kind::BluetoothRadio);
        d.search_query = format!("{name} USB VID_{vid:04X} PID_{pid:04X}");
        d.raw = vec![
            ("Location".into(), format!("0x{loc:08x}")),
            ("bcdUSB".into(), format!("0x{bcd:04x}")),
        ];
        usb_index.insert(o.id(), devices.len());
        devices.push(d);
    }

    // ---- PCIe -----------------------------------------------------------
    // Registry ID → (running link, best link, slot port).
    type Link = (Option<Speed>, Option<Speed>, Option<String>);
    let mut pci_link: HashMap<u64, Link> = HashMap::new();
    for o in services(c"IOPCIDevice") {
        let running = o.num("IOPCIExpressLinkStatus").and_then(pcie);
        let max = o.num("IOPCIExpressLinkCapabilities").and_then(pcie);
        let parent = o.parent().filter(|p| p.is(c"IOPCIDevice"));
        let slot_cap = parent
            .as_ref()
            .and_then(|p| p.num("IOPCIExpressLinkCapabilities"))
            .and_then(pcie);
        let port_id = parent.as_ref().filter(|_| running.is_some()).map(|p| {
            let id = format!("pcie:{}", p.id());
            if !snap.ports.iter().any(|x| x.id == id) {
                let width = match slot_cap.or(max) {
                    Some(Speed::Pcie { width, .. }) => width,
                    _ => 1,
                };
                snap.ports.push(Port {
                    id: id.clone(),
                    name: format!("PCIe x{width} · {}", p.name()),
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
        pci_link.insert(o.id(), (running, max, port_id.clone()));
        let class = o.u32_data("class-code").unwrap_or(0) >> 8;
        let kind = match class {
            0x0300 | 0x0302 | 0x0380 => Kind::Graphics,
            0x0200 | 0x0280 => Kind::Network,
            _ => continue,
        };
        let name = o.string("model").unwrap_or_else(|| match kind {
            Kind::Graphics => tr("graphics").into(),
            _ => tr("network-adapter").into(),
        });
        let mut d = Device::new(
            format!("pci:{}", o.id()),
            tidy(&name),
            kind,
            if kind == Kind::Network {
                Bus::Network
            } else {
                Bus::Pcie
            },
        );
        d.vendor_id = o.u32_data("vendor-id").map(|v| v as u16);
        d.product_id = o.u32_data("device-id").map(|v| v as u16);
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
            tr("built-in-label").into()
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
        d.search_query = d.name.clone();
        snap.devices.push(d);
    }

    // ---- Storage --------------------------------------------------------
    for o in services(c"IOBlockStorageDevice") {
        let dev = o.prop("Device Characteristics");
        let proto = o.prop("Protocol Characteristics");
        let interconnect = proto
            .as_ref()
            .and_then(|p| dict_string(p, "Physical Interconnect"))
            .unwrap_or_default();
        if interconnect.contains("Virtual") {
            continue; // disk images
        }
        let product = dev
            .as_ref()
            .and_then(|d| dict_string(d, "Product Name"))
            .unwrap_or_else(|| match interconnect.as_str() {
                "Apple Fabric" | "PCI-Express" => tr("internal-drive").into(),
                "" => tr("drive").into(),
                other => msg!("drive-on", bus = other),
            });
        let name = tidy(&product);
        let external = proto
            .as_ref()
            .and_then(|p| dict_string(p, "Physical Interconnect Location"))
            .is_some_and(|l| l == "External");
        if let Some(u) = o
            .ancestor(c"IOUSBHostDevice")
            .and_then(|u| usb_index.get(&u.id()).copied())
        {
            let d = &mut devices[u];
            d.kind = Kind::Storage;
            d.removable = true;
            d.eject = eject_target(&o);
            d.name = name.clone();
            d.bus_label = msg!(
                "usb-storage",
                speed = d
                    .running
                    .map(|r| r.standard())
                    .unwrap_or_else(|| "USB".into())
            );
            d.search_query = name;
            continue;
        }
        let mut d = Device::new(
            format!("blk:{}", o.id()),
            name.clone(),
            Kind::Storage,
            Bus::Storage,
        );
        d.removable = external;
        if external {
            d.eject = eject_target(&o);
        }
        // A SATA drive: the PCI device above it is its controller, whose
        // PCIe link says nothing about the drive (issue #15).
        let sata = interconnect == "SATA" || o.ancestor(c"IOAHCIDevice").is_some();
        if !sata
            && let Some(pci) = o.ancestor(c"IOPCIDevice")
            && let Some((running, max, port)) = pci_link.get(&pci.id())
        {
            d.running = *running;
            d.capable = *max;
            d.port = port.clone();
            if d.is_slow() {
                d.limit = Some(Limit::Unknown);
            }
        }
        d.bus_label = match interconnect.as_str() {
            _ if sata => "SATA".into(),
            "PCI-Express" => "NVMe · PCIe".into(),
            "Apple Fabric" => tr("internal-ssd").into(),
            "" => "Storage".into(),
            other => other.to_string(),
        };
        d.search_query = name;
        snap.devices.push(d);
    }
    snap.devices.extend(devices);

    // ---- Displays -------------------------------------------------------
    if let Ok(ids) = core_graphics::display::CGDisplay::active_displays() {
        for id in ids {
            let disp = core_graphics::display::CGDisplay::new(id);
            let builtin = disp.is_builtin();
            let name = if builtin {
                tr("internal-display").to_string()
            } else {
                tr("external-display").to_string()
            };
            let mut d = Device::new(
                format!("display:{id}"),
                name.clone(),
                Kind::Monitor,
                Bus::Display,
            );
            d.bus_label = if builtin {
                tr("internal").into()
            } else {
                "Display".into()
            };
            if let Some(mode) = disp.display_mode() {
                let hz = mode.refresh_rate();
                // The best rate at this resolution, from the modes the
                // display offers. CGDisplayCopyAllDisplayModes is a query;
                // nothing here switches modes. ProMotion and other variable
                // rate displays report 0: no rate to compare.
                if hz > 0.0 {
                    let (w, h) = (mode.pixel_width(), mode.pixel_height());
                    let rates = display_rates(id, w, h);
                    let now = hz.round() as u32;
                    d.running = Some(Speed::Refresh { hz: now });
                    d.capable = Some(Speed::Refresh {
                        hz: crate::common::best_rate(now, &rates),
                    });
                }
                d.extra.push((
                    "Mode".into(),
                    if hz > 0.0 {
                        format!(
                            "{} × {} · {hz:.0} Hz",
                            mode.pixel_width(),
                            mode.pixel_height()
                        )
                    } else {
                        format!("{} × {}", mode.pixel_width(), mode.pixel_height())
                    },
                ));
            }
            d.vendor_id = Some(disp.vendor_number() as u16);
            d.product_id = Some(disp.model_number() as u16);
            d.search_query = name;
            snap.devices.push(d);
        }
    }

    // ---- Memory, Bluetooth ----------------------------------------------
    let mem = memory();
    add_memory(&mut snap, &mem);
    match bt::read() {
        Some(report) => {
            // Apple silicon's radio isn't on USB: the report names it.
            let port = bt_port.clone().or_else(|| {
                let radio = report.radio?;
                let id = radio.id.clone();
                snap.ports.push(radio);
                Some(id)
            });
            for mut d in report.devices {
                d.port = port.clone();
                snap.devices.push(d);
            }
        }
        None => snap.notes.push(tr("mac-no-bluetooth").into()),
    }

    // Network adapters: link speed, errors (F27).
    attach_net(&mut snap.devices);
    // Drives: SMART status from System Information (F32).
    attach_health(&mut snap.devices);

    // Macs have no separate chipset; placement guesses still apply.
    crate::common::finish_board(&mut snap, None, &crate::common::Chains::new(), None);
    plugged_core::system::add_system(&mut snap, Some(&cpu()), Some(&mem.firmware));
    // The Mac itself in the motherboard's place (not `snap.board`: Macs
    // have no slots or chipset for the Board view).
    plugged_core::system::add_motherboard(&mut snap, Some(&mem.board));
    snap.devices.sort_by(|a, b| {
        a.bus
            .cmp(&b.bus)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    snap
}

/// A sysctl value by name (sysctlbyname): a read of a kernel value; a null
/// new-value pointer means nothing is written.
#[allow(unsafe_code)]
fn sysctl_raw(name: &str) -> Option<Vec<u8>> {
    let cname = CString::new(name).ok()?;
    let mut len: libc::size_t = 0;
    // SAFETY: a size query: no output buffer, no new value.
    let rc = unsafe {
        libc::sysctlbyname(
            cname.as_ptr(),
            std::ptr::null_mut(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 || len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len];
    // SAFETY: `buf` holds `len` bytes, the size reported above; no new value.
    let rc = unsafe {
        libc::sysctlbyname(
            cname.as_ptr(),
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    (rc == 0).then(|| {
        buf.truncate(len);
        buf
    })
}

fn sysctl_str(name: &str) -> String {
    sysctl_raw(name)
        .map(|b| {
            String::from_utf8_lossy(&b)
                .trim_matches(char::from(0))
                .trim()
                .to_string()
        })
        .unwrap_or_default()
}

/// Integer sysctls are 4 or 8 bytes.
fn sysctl_u64(name: &str) -> u64 {
    match sysctl_raw(name).as_deref() {
        Some(&[a, b, c, d]) => u64::from(u32::from_ne_bytes([a, b, c, d])),
        Some(b) if b.len() == 8 => {
            u64::from_ne_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
        }
        _ => 0,
    }
}

/// The CPU from sysctl: Intel Macs report clocks and per-core caches;
/// Apple silicon reports its core types (perflevels) and no clock.
fn cpu() -> plugged_core::Cpu {
    let n = |k: &str| u32::try_from(sysctl_u64(k)).unwrap_or(0);
    let kb = |bytes: u64| u32::try_from(bytes / 1024).unwrap_or(0);
    let name = sysctl_str("machdep.cpu.brand_string");
    let mut c = plugged_core::Cpu {
        maker: match sysctl_str("machdep.cpu.vendor").as_str() {
            "GenuineIntel" => "Intel".into(),
            "" if name.starts_with("Apple") => "Apple".into(),
            v => v.to_string(),
        },
        name,
        cores: n("hw.physicalcpu"),
        threads: n("hw.logicalcpu"),
        base_mhz: u32::try_from(sysctl_u64("hw.cpufrequency") / 1_000_000).unwrap_or(0),
        max_mhz: u32::try_from(sysctl_u64("hw.cpufrequency_max") / 1_000_000).unwrap_or(0),
        ..Default::default()
    };
    let levels = n("hw.nperflevels");
    if levels >= 1 && sysctl_u64("hw.perflevel0.physicalcpu") > 0 {
        // Each core type: its cores, its per-core L1, and an L2 shared by
        // `cpusperl2` cores.
        for i in 0..levels {
            let k = |f: &str| sysctl_u64(&format!("hw.perflevel{i}.{f}"));
            let cores = k("physicalcpu");
            c.l1_kb += kb((k("l1icachesize") + k("l1dcachesize")) * cores);
            let per_l2 = k("cpusperl2").max(1);
            c.l2_kb += kb(k("l2cachesize") * cores.div_ceil(per_l2));
            c.l3_kb += kb(k("l3cachesize"));
        }
        if levels == 2 {
            c.perf_cores = n("hw.perflevel0.physicalcpu");
            c.eff_cores = n("hw.perflevel1.physicalcpu");
        }
    } else {
        let cores = u64::from(c.cores);
        c.l1_kb = kb((sysctl_u64("hw.l1icachesize") + sysctl_u64("hw.l1dcachesize")) * cores);
        c.l2_kb = kb(sysctl_u64("hw.l2cachesize") * cores);
        c.l3_kb = kb(sysctl_u64("hw.l3cachesize"));
    }
    if c.base_mhz == 0 && c.max_mhz == 0 {
        c.clock_note = Some(tr("mac-unreported").into());
    }
    c.temperature_c = temps::cpu(c.maker == "Apple");
    c
}

/// Memory modules from `system_profiler SPMemoryDataType -json` (a read-only
/// report; macOS has no public API for it). Run once per process.
fn memory() -> Memory {
    static CACHE: std::sync::OnceLock<Memory> = std::sync::OnceLock::new();
    CACHE.get_or_init(read_memory).clone()
}

fn read_memory() -> Memory {
    let out = std::process::Command::new("/usr/sbin/system_profiler")
        .args(["SPMemoryDataType", "SPHardwareDataType", "-json"])
        .output()
        .ok()
        .filter(|o| o.status.success());
    let Some(json) = out.and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
    else {
        return Memory::default();
    };
    let s = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let size_mb = |t: &str| {
        let mut it = t.split_whitespace();
        let n: f64 = it.next()?.parse().ok()?;
        Some(match it.next()? {
            "TB" => n * 1024.0 * 1024.0,
            "GB" => n * 1024.0,
            _ => n,
        } as u64)
    };
    let kind = |t: &str| -> &'static str {
        match t {
            "DDR3" => "DDR3",
            "DDR4" => "DDR4",
            "DDR5" => "DDR5",
            "LPDDR3" => "LPDDR3",
            "LPDDR4" | "LPDDR4X" => "LPDDR4",
            "LPDDR5" | "LPDDR5X" => "LPDDR5",
            _ => "RAM",
        }
    };
    // Part numbers on Intel Macs are hex-encoded ASCII ("0x4D3437...").
    let part = |p: String| {
        p.strip_prefix("0x")
            .and_then(|h| {
                let bytes: Option<Vec<u8>> = (0..h.len() / 2)
                    .map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok())
                    .collect();
                bytes.map(|b| {
                    String::from_utf8_lossy(&b)
                        .trim_matches(char::from(0))
                        .trim()
                        .to_string()
                })
            })
            .unwrap_or(p)
    };
    let mut mem = Memory::default();
    // The firmware: "System Firmware Version" in System Information.
    if let Some(hw) = json
        .get("SPHardwareDataType")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
    {
        // "MacBook Pro" and its model identifier ("Mac15,3").
        let machine = s(hw, "machine_name").unwrap_or_default();
        let id = s(hw, "machine_model").unwrap_or_default();
        mem.board = plugged_core::Board {
            maker: "Apple".into(),
            model: match (machine.is_empty(), id.is_empty()) {
                (false, false) => format!("{machine} ({id})"),
                (false, true) => machine.clone(),
                _ => id,
            },
            portable: machine.contains("Book"),
            ..Default::default()
        };
        mem.firmware = plugged_core::Firmware {
            label: tr("system-firmware").into(),
            vendor: "Apple".into(),
            version: s(hw, "boot_rom_version").unwrap_or_default(),
            date: String::new(),
        };
    }
    for top in json
        .get("SPMemoryDataType")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        if let Some(items) = top.get("_items").and_then(|v| v.as_array()) {
            // Intel Macs: one entry per slot.
            mem.slots += items.len();
            for m in items {
                let Some(mb) = s(m, "dimm_size").as_deref().and_then(size_mb) else {
                    continue;
                };
                let mts = s(m, "dimm_speed")
                    .and_then(|v| v.split_whitespace().next()?.parse().ok())
                    .unwrap_or(0);
                let p = part(s(m, "dimm_part_number").unwrap_or_default());
                mem.modules.push(Module {
                    slot: s(m, "_name").unwrap_or_default(),
                    bank: String::new(),
                    size_mb: mb,
                    kind: kind(&s(m, "dimm_type").unwrap_or_default()),
                    rated_mts: mts,
                    configured_mts: mts,
                    manufacturer: crate::smbios::maker(
                        &s(m, "dimm_manufacturer")
                            .filter(|x| !x.eq_ignore_ascii_case("unknown"))
                            .unwrap_or_default(),
                        &p,
                    ),
                    part: p,
                    form: "",
                });
            }
        } else if let Some(mb) = s(top, "SPMemoryDataType").as_deref().and_then(size_mb) {
            // Apple silicon: unified memory, one entry.
            mem.slots += 1;
            mem.modules.push(Module {
                slot: "Unified memory".into(),
                bank: String::new(),
                size_mb: mb,
                kind: kind(&s(top, "dimm_type").unwrap_or_default()),
                rated_mts: 0,
                configured_mts: 0,
                manufacturer: s(top, "dimm_manufacturer")
                    .filter(|x| !x.eq_ignore_ascii_case("unknown"))
                    .unwrap_or_default(),
                part: String::new(),
                form: "",
            });
        }
    }
    mem
}

// ---- Change notifications -------------------------------------------------

pub struct Watch;

type Callback = Box<dyn Fn() + Send + Sync>;

extern "C" fn on_match(refcon: *mut c_void, iter: IoObject) {
    // Re-arm the notification by draining its iterator, then report.
    let _ = drain_borrowed(iter);
    if !refcon.is_null() {
        // SAFETY: `refcon` is the leaked Callback, alive for the process.
        #[allow(unsafe_code)]
        let cb = unsafe { &*(refcon as *const Callback) };
        cb();
    }
}

#[allow(unsafe_code)]
fn drain_borrowed(it: IoObject) -> usize {
    let mut n = 0;
    loop {
        // SAFETY: stepping an iterator IOKit owns; release each object.
        let o = unsafe { IOIteratorNext(it) };
        if o == 0 {
            return n;
        }
        // SAFETY: releasing the reference IOIteratorNext gave us.
        unsafe { IOObjectRelease(o) };
        n += 1;
    }
}

/// USB, storage, PCIe (including Thunderbolt-attached devices) and display
/// arrivals and removals, through IOKit match notifications on a thread
/// with its own run loop. Listening only. A class a Mac doesn't have simply
/// never matches (IODisplayConnect on Intel Macs, DCPAVServiceProxy for
/// Apple silicon's display ports).
#[allow(unsafe_code)]
pub fn watch(callback: Callback) -> Option<Watch> {
    let refcon = Box::into_raw(Box::new(callback)) as usize;
    std::thread::Builder::new()
        .name("plugged-iokit".into())
        .spawn(move || {
            // SAFETY: a notification port and run loop for this thread only;
            // the matching dictionaries are consumed by each registration.
            unsafe {
                let port = IONotificationPortCreate(MAIN_PORT);
                if port.is_null() {
                    return;
                }
                CFRunLoopAddSource(
                    CFRunLoopGetCurrent(),
                    IONotificationPortGetRunLoopSource(port),
                    kCFRunLoopDefaultMode,
                );
                for class in [
                    c"IOUSBHostDevice",
                    c"IOBlockStorageDevice",
                    c"IOPCIDevice",
                    c"IODisplayConnect",
                    c"DCPAVServiceProxy",
                    // Bluetooth keyboards, mice and trackpads as they connect.
                    c"IOBluetoothHIDDriver",
                ] {
                    for kind in [c"IOServiceFirstMatch", c"IOServiceTerminate"] {
                        let mut it = 0;
                        let name = CString::from(class);
                        if IOServiceAddMatchingNotification(
                            port,
                            kind.as_ptr(),
                            IOServiceMatching(name.as_ptr()) as CFDictionaryRef,
                            on_match,
                            refcon as *mut c_void,
                            &mut it,
                        ) == 0
                        {
                            // Arm it: drain what already exists, without reporting.
                            drain_borrowed(it);
                        }
                    }
                }
                CFRunLoopRun();
            }
        })
        .ok()?;
    Some(Watch)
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

#[cfg(test)]
mod tests {
    #[test]
    fn smart_json() {
        let j = r#"{"SPNVMeDataType":[{"_name":"Apple SSD Controller","_items":[{"_name":"APPLE SSD AP0512Z","smart_status":"Verified"}]}]}"#;
        let m = super::parse_smart(j, "SPNVMeDataType");
        assert_eq!(
            m.get("APPLE SSD AP0512Z").map(String::as_str),
            Some("Verified")
        );
    }

    #[test]
    fn airport_json() {
        let j = r#"{"SPAirPortDataType":[{"spairport_airport_interfaces":[{"_name":"en0","spairport_current_network_information":{"_name":"Home","spairport_network_channel":"149 (5GHz, 80MHz)","spairport_network_phymode":"802.11ax","spairport_network_rate":1200,"spairport_signal_noise":"-55 dBm / -92 dBm"}},{"_name":"awdl0"}]}]}"#;
        let m = super::parse_airport(j);
        let l = &m["en0"];
        assert_eq!(l.channel, Some(149));
        assert_eq!(l.band.as_deref(), Some("5 GHz"));
        assert_eq!(l.standard.as_deref(), Some("Wi-Fi 6 (802.11ax)"));
        assert_eq!((l.mbps, l.rssi_dbm), (Some(1200), Some(-55)));
        assert_eq!(m.len(), 1);
    }

    use super::*;

    #[test]
    fn decodes_link_registers() {
        assert_eq!(
            pcie(0x44),
            Some(Speed::Pcie {
                generation: 4,
                width: 4
            })
        );
        assert_eq!(
            pcie(0x103),
            Some(Speed::Pcie {
                generation: 3,
                width: 16
            })
        );
        assert_eq!(usb_speed(2), Speed::USB_HIGH);
    }
}
