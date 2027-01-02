// SPDX-License-Identifier: AGPL-3.0-or-later

//! The processor's temperature on a Mac, without extra rights. Neither way
//! is documented by Apple, so each step may find nothing, and then there's
//! simply no temperature. Both only read:
//!
//! - Apple silicon: the temperature sensors among the HID services
//!   (`IOHIDServiceClientCopyEvent`). Looked up when needed (`dlsym`), so a
//!   macOS without these functions still starts Plugged.
//! - Intel: the system management controller, AppleSMC, asked with its "key
//!   info" (9) and "read key" (5) commands. Its write command isn't here.

use super::{IoObject, KernReturn, services};
use core_foundation::array::CFArray;
use core_foundation::base::{CFType, CFTypeRef, TCFType, kCFAllocatorDefault};
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_foundation_sys::array::CFArrayRef;
use core_foundation_sys::base::CFAllocatorRef;
use core_foundation_sys::dictionary::CFDictionaryRef;
use core_foundation_sys::string::CFStringRef;
use std::ffi::{CStr, c_char, c_void};

/// °C.
pub fn cpu(apple: bool) -> Option<i32> {
    if apple { hid() } else { smc() }
}

/// A temperature a processor can really have.
fn sane(c: f64) -> Option<f64> {
    (5.0..130.0).contains(&c).then_some(c)
}

/// The hottest of the processor's sensors. The first Macs with Apple silicon
/// name their core clusters; later ones have several "PMU tdie" on the chip.
fn hottest(all: &[(String, f64)]) -> Option<i32> {
    let of = |names: &[&str]| {
        all.iter()
            .filter(|(n, _)| names.iter().any(|p| n.starts_with(p)))
            .filter_map(|(_, c)| sane(*c))
            .reduce(f64::max)
    };
    of(&["pACC MTR Temp", "eACC MTR Temp"])
        .or_else(|| of(&["PMU tdie"]))
        .map(|c| c.round() as i32)
}

#[allow(unsafe_code)]
unsafe extern "C" {
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Search every library that's loaded; IOKit is.
const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

type Create = unsafe extern "C" fn(CFAllocatorRef) -> CFTypeRef;
type Match = unsafe extern "C" fn(CFTypeRef, CFDictionaryRef) -> i32;
type Services = unsafe extern "C" fn(CFTypeRef) -> CFArrayRef;
type Property = unsafe extern "C" fn(CFTypeRef, CFStringRef) -> CFTypeRef;
type Event = unsafe extern "C" fn(CFTypeRef, i64, i32, i64) -> CFTypeRef;
type Float = unsafe extern "C" fn(CFTypeRef, i32) -> f64;

/// One of IOKit's functions, as the type it's known to have.
///
/// # Safety
/// `F` must be that function's pointer type.
#[allow(unsafe_code)]
unsafe fn find<F: Copy>(name: &CStr) -> Option<F> {
    const { assert!(size_of::<F>() == size_of::<*mut c_void>()) };
    // SAFETY: a name that ends in NUL; the pointer is checked before it
    // becomes a function pointer, which is as large (above).
    unsafe {
        let p = dlsym(RTLD_DEFAULT, name.as_ptr());
        (!p.is_null()).then(|| std::mem::transmute_copy::<*mut c_void, F>(&p))
    }
}

#[allow(unsafe_code)]
fn hid() -> Option<i32> {
    const TEMPERATURE: i64 = 15;
    // kHIDPage_AppleVendor, kHIDUsage_AppleVendor_TemperatureSensor
    let wanted = CFDictionary::from_CFType_pairs(&[
        (CFString::new("PrimaryUsagePage"), CFNumber::from(0xff00)),
        (CFString::new("PrimaryUsage"), CFNumber::from(5)),
    ]);
    let product = CFString::new("Product");
    // SAFETY: the types are these functions' own. What "Create" and "Copy"
    // return is ours to release, which the wrappers do; nulls are checked
    // first. The services live as long as `services`. Matching only says
    // which services this client of ours lists.
    unsafe {
        let create: Create = find(c"IOHIDEventSystemClientCreate")?;
        let matching: Match = find(c"IOHIDEventSystemClientSetMatching")?;
        let list: Services = find(c"IOHIDEventSystemClientCopyServices")?;
        let property: Property = find(c"IOHIDServiceClientCopyProperty")?;
        let event: Event = find(c"IOHIDServiceClientCopyEvent")?;
        let float: Float = find(c"IOHIDEventGetFloatValue")?;

        let owned = |r: CFTypeRef| (!r.is_null()).then(|| CFType::wrap_under_create_rule(r));
        let client = owned(create(kCFAllocatorDefault))?;
        matching(client.as_CFTypeRef(), wanted.as_concrete_TypeRef());
        let services = list(client.as_CFTypeRef());
        if services.is_null() {
            return None;
        }
        let services = CFArray::<CFType>::wrap_under_create_rule(services);
        let all: Vec<(String, f64)> = services
            .iter()
            .filter_map(|s| {
                let s = s.as_CFTypeRef();
                let name = owned(property(s, product.as_concrete_TypeRef()))?;
                let name = name.downcast::<CFString>()?.to_string();
                let e = owned(event(s, TEMPERATURE, 0, 0))?;
                Some((name, float(e.as_CFTypeRef(), (TEMPERATURE as i32) << 16)))
            })
            .collect();
        hottest(&all)
    }
}

#[allow(unsafe_code)]
#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceOpen(service: IoObject, task: u32, kind: u32, out: *mut u32) -> KernReturn;
    fn IOServiceClose(connection: u32) -> KernReturn;
    fn IOConnectCallStructMethod(
        connection: u32,
        selector: u32,
        input: *const c_void,
        input_size: usize,
        output: *mut c_void,
        output_size: *mut usize,
    ) -> KernReturn;
    static mach_task_self_: u32;
}

/// AppleSMC's `SMCParamStruct`: 80 bytes, in and out.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Smc {
    key: u32,
    version: [u16; 3],
    limits: [u32; 4],
    size: u32,
    kind: u32,
    attributes: u8,
    /// C pads the "key info" struct these three are in.
    pad: [u8; 3],
    result: u8,
    status: u8,
    command: u8,
    data: u32,
    bytes: [u8; 32],
}

#[allow(unsafe_code)]
fn smc() -> Option<i32> {
    services(c"AppleSMC").iter().find_map(|service| {
        let mut connection = 0;
        // SAFETY: a service that's alive during the call, this process's own
        // task, and a number of ours. AppleSMC lets every user read.
        if unsafe { IOServiceOpen(service.0, mach_task_self_, 0, &mut connection) } != 0 {
            return None;
        }
        // The cores' hottest and the package, then the spot beside it.
        let found = ["TCXC", "TC0E", "TC0F", "TC0D", "TC0P"]
            .iter()
            .find_map(|k| key(connection, k.as_bytes()));
        // SAFETY: our own connection, closed once.
        unsafe { IOServiceClose(connection) };
        found
    })
}

#[allow(unsafe_code)]
fn ask(connection: u32, input: Smc) -> Option<Smc> {
    let (mut out, mut size) = (Smc::default(), size_of::<Smc>());
    // SAFETY: both structs are ours and as large as said. Selector 2 is
    // AppleSMC's only one; `key` is its only caller, with reading commands.
    let r = unsafe {
        IOConnectCallStructMethod(
            connection,
            2,
            (&raw const input).cast(),
            size_of::<Smc>(),
            (&raw mut out).cast(),
            &mut size,
        )
    };
    (r == 0 && out.result == 0).then_some(out)
}

fn key(connection: u32, name: &[u8]) -> Option<i32> {
    const READ: u8 = 5;
    const INFO: u8 = 9;
    let key = u32::from_be_bytes(name.try_into().ok()?);
    let question = |command, size| Smc {
        key,
        command,
        size,
        ..Default::default()
    };
    let info = ask(connection, question(INFO, 0))?;
    let value = ask(connection, question(READ, info.size))?;
    smc_degrees(info.kind, &value.bytes).map(|c| c.round() as i32)
}

/// "sp78": signed, in 256ths of a degree, high byte first. "flt ": a float.
fn smc_degrees(kind: u32, b: &[u8; 32]) -> Option<f64> {
    sane(match &kind.to_be_bytes() {
        b"sp78" => f64::from(i16::from_be_bytes([b[0], b[1]])) / 256.0,
        b"flt " => f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_processors_hottest_sensor() {
        let s = |v: &[(&str, f64)]| -> Vec<(String, f64)> {
            v.iter().map(|(n, c)| ((*n).into(), *c)).collect()
        };
        let m2 = s(&[
            ("PMU tdie1", 48.2),
            ("PMU tdie7", 53.6),
            ("PMU tcal", 51.8),
            ("NAND CH0 temp", 90.0),
            ("gas gauge battery", 31.0),
        ]);
        assert_eq!(hottest(&m2), Some(54));
        let m1 = s(&[
            ("pACC MTR Temp Sensor4", 61.0),
            ("eACC MTR Temp Sensor0", 44.0),
            ("PMU tdie1", 70.0),
            ("pACC MTR Temp Sensor5", -12.0),
        ]);
        assert_eq!(hottest(&m1), Some(61));
        assert_eq!(hottest(&[]), None);
    }

    #[test]
    fn reads_the_controllers_numbers() {
        assert_eq!(size_of::<Smc>(), 80);
        assert_eq!(std::mem::offset_of!(Smc, size), 28);
        assert_eq!(std::mem::offset_of!(Smc, command), 42);
        assert_eq!(std::mem::offset_of!(Smc, bytes), 48);
        let mut b = [0u8; 32];
        b[..2].copy_from_slice(&[0x3d, 0x80]);
        assert_eq!(smc_degrees(u32::from_be_bytes(*b"sp78"), &b), Some(61.5));
        b[..4].copy_from_slice(&58.25f32.to_le_bytes());
        assert_eq!(smc_degrees(u32::from_be_bytes(*b"flt "), &b), Some(58.25));
        assert_eq!(smc_degrees(0, &b), None);
        assert_eq!(smc_degrees(u32::from_be_bytes(*b"sp78"), &[0; 32]), None);
    }

    /// Both ways, on whatever Mac this is: no crash, and nothing absurd.
    #[test]
    fn reads_this_mac() {
        for (way, t) in [("HID", cpu(true)), ("SMC", cpu(false))] {
            println!("{way}: {t:?}");
            assert!(t.is_none_or(|c| (5..130).contains(&c)));
        }
    }
}
