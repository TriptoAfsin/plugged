// SPDX-License-Identifier: AGPL-3.0-or-later

//! Device properties through CfgMgr32, the API Device Manager itself uses.
//! Only `CM_Get_*` and `CM_Locate_DevNodeW` (query) calls; nothing here
//! sets a property or changes a device's state.

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_GETIDLIST_FILTER_NONE, CM_GETIDLIST_FILTER_PRESENT,
    CM_Get_DevNode_PropertyW, CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW,
    CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW,
    CM_Get_Device_Interface_PropertyW, CM_LOCATE_DEVNODE_NORMAL, CM_LOCATE_DEVNODE_PHANTOM,
    CM_Locate_DevNodeW, CR_BUFFER_SMALL, CR_SUCCESS,
};
use windows::Win32::Devices::Properties::DEVPROPTYPE;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR};

pub const fn key(fmtid: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY {
        fmtid: GUID::from_u128(fmtid),
        pid,
    }
}

// devpkey.h
const DEV: u128 = 0xa45c254e_df1c_4efd_8020_67d146a850e0;
pub const DEVICE_DESC: DEVPROPKEY = key(DEV, 2);
pub const HARDWARE_IDS: DEVPROPKEY = key(DEV, 3);
pub const SERVICE: DEVPROPKEY = key(DEV, 6);
pub const CLASS: DEVPROPKEY = key(DEV, 9);
pub const DRIVER_KEY: DEVPROPKEY = key(DEV, 11);
pub const MANUFACTURER: DEVPROPKEY = key(DEV, 13);
pub const FRIENDLY_NAME: DEVPROPKEY = key(DEV, 14);
pub const LOCATION_INFO: DEVPROPKEY = key(DEV, 15);
pub const CAPABILITIES: DEVPROPKEY = key(DEV, 17);
pub const ENUMERATOR: DEVPROPKEY = key(DEV, 24);
const NODE: u128 = 0x4340a6c5_93fa_4706_972c_7b648008a5a7;
pub const PROBLEM_CODE: DEVPROPKEY = key(NODE, 3);
pub const PARENT: DEVPROPKEY = key(NODE, 8);
const BUS: u128 = 0x540b947e_8b40_45bc_a8a2_6a0b894cbda2;
pub const BUS_REPORTED_DESC: DEVPROPKEY = key(BUS, 4);
pub const CONTAINER_ID: DEVPROPKEY = key(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 2);
pub const INSTANCE_ID: DEVPROPKEY = key(0x78c34fc8_104a_4aca_9ea4_524d52996e57, 256);
const DRV: u128 = 0xa8b865dd_2e3d_4094_ad97_e593a70c75d6;
pub const DRIVER_DATE: DEVPROPKEY = key(DRV, 2);
pub const DRIVER_VERSION: DEVPROPKEY = key(DRV, 3);
pub const DRIVER_INF: DEVPROPKEY = key(DRV, 5);
pub const DRIVER_PROVIDER: DEVPROPKEY = key(DRV, 9);
// pciprop.h: link speed is the generation (1 = 2.5 GT/s), width the lanes.
const PCI: u128 = 0x3ab22e31_8264_4b4e_9af5_a8d2d8e33e62;
pub const PCI_CUR_SPEED: DEVPROPKEY = key(PCI, 9);
pub const PCI_CUR_WIDTH: DEVPROPKEY = key(PCI, 10);
pub const PCI_MAX_SPEED: DEVPROPKEY = key(PCI, 11);
pub const PCI_MAX_WIDTH: DEVPROPKEY = key(PCI, 12);
// When the device last arrived and was last removed (FILETIME).
pub const LAST_ARRIVAL: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 102);
pub const LAST_REMOVAL: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 103);
// Whether a paired device is connected right now (Bluetooth).
pub const IS_CONNECTED: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
// A paired Bluetooth device's class of device and when it last connected
// (DEVPKEY_Bluetooth_ClassOfDevice, DEVPKEY_Bluetooth_LastConnectedTime).
const BT: u128 = 0x2bd67d8b_8beb_48d5_87e0_6cda3428040a;
pub const BT_CLASS_OF_DEVICE: DEVPROPKEY = key(BT, 10);
pub const BT_LAST_CONNECTED: DEVPROPKEY = key(BT, 11);
// Bluetooth battery level, 0–100 (Windows 10 2004 and later).
pub const BT_BATTERY: DEVPROPKEY = key(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);

/// A decoded property value.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Str(String),
    List(Vec<String>),
    Num(u64),
    Bool(bool),
    Guid(String),
    /// FILETIME as YYYY-MM-DD.
    Date(String),
}

impl Val {
    pub fn str(self) -> Option<String> {
        match self {
            Val::Str(s) | Val::Guid(s) | Val::Date(s) => Some(s),
            Val::List(v) => v.into_iter().next(),
            _ => None,
        }
    }
    pub fn num(self) -> Option<u64> {
        match self {
            Val::Num(n) => Some(n),
            _ => None,
        }
    }
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn utf16_until_nul(b: &[u16]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf16_lossy(&b[..end])
}

/// A REG_MULTI_SZ-style list: strings separated by NULs, ended by two.
pub fn multi_sz(b: &[u16]) -> Vec<String> {
    b.split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

fn decode(ty: u32, buf: &[u8]) -> Option<Val> {
    let words = || -> Vec<u16> {
        buf.as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect()
    };
    let le = |n: usize| -> u64 {
        let mut v = 0u64;
        for (i, b) in buf.iter().take(n).enumerate() {
            v |= u64::from(*b) << (8 * i);
        }
        v
    };
    Some(match ty {
        0x12 => Val::Str(utf16_until_nul(&words())),
        0x2012 => Val::List(multi_sz(&words())),
        0x03 => Val::Num(le(1)),
        0x05 => Val::Num(le(2)),
        0x07 => Val::Num(le(4)),
        0x09 => Val::Num(le(8)),
        0x11 => Val::Bool(buf.first().is_some_and(|&b| b != 0)),
        0x0d if buf.len() >= 16 => {
            let g = GUID::from_values(
                le(4) as u32,
                u16::from_le_bytes([buf[4], buf[5]]),
                u16::from_le_bytes([buf[6], buf[7]]),
                [
                    buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15],
                ],
            );
            Val::Guid(format!("{g:?}").to_lowercase())
        }
        0x10 => Val::Date(filetime_date(le(8))),
        _ => return None,
    })
}

/// FILETIME (100 ns since 1601) to a civil date.
fn filetime_date(ft: u64) -> String {
    let days_1601 = (ft / 10_000_000 / 86_400) as i64;
    // Days from 1601-01-01 to 1970-01-01.
    let z = days_1601 - 134_774 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// One property of a device node. `CM_Get_DevNode_PropertyW`: a query.
#[allow(unsafe_code)]
pub fn prop(devinst: u32, k: &DEVPROPKEY) -> Option<Val> {
    let mut ty = DEVPROPTYPE(0);
    let mut size = 0u32;
    // SAFETY: a size query with no buffer; the key and outputs are locals.
    let cr = unsafe { CM_Get_DevNode_PropertyW(devinst, k, &mut ty, None, &mut size, 0) };
    if cr != CR_BUFFER_SMALL || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    // SAFETY: `buf` holds `size` bytes, as the call above asked for.
    let cr = unsafe {
        CM_Get_DevNode_PropertyW(devinst, k, &mut ty, Some(buf.as_mut_ptr()), &mut size, 0)
    };
    if cr != CR_SUCCESS {
        return None;
    }
    buf.truncate(size as usize);
    decode(ty.0, &buf)
}

/// A property of a device interface (by its symbolic link). A query.
#[allow(unsafe_code)]
pub fn interface_prop(path: &str, k: &DEVPROPKEY) -> Option<Val> {
    let w = wide(path);
    let mut ty = DEVPROPTYPE(0);
    let mut size = 0u32;
    // SAFETY: `w` is NUL-terminated and outlives the call; size query only.
    let cr = unsafe {
        CM_Get_Device_Interface_PropertyW(PCWSTR(w.as_ptr()), k, &mut ty, None, &mut size, 0)
    };
    if cr != CR_BUFFER_SMALL || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    // SAFETY: `buf` holds `size` bytes.
    let cr = unsafe {
        CM_Get_Device_Interface_PropertyW(
            PCWSTR(w.as_ptr()),
            k,
            &mut ty,
            Some(buf.as_mut_ptr()),
            &mut size,
            0,
        )
    };
    if cr != CR_SUCCESS {
        return None;
    }
    buf.truncate(size as usize);
    decode(ty.0, &buf)
}

/// Instance IDs of every device that is present now. A query.
pub fn present_ids() -> Vec<String> {
    id_list(CM_GETIDLIST_FILTER_PRESENT)
}

/// Instance IDs of every device Windows knows, connected or not (Device
/// Manager's "Show hidden devices"). A query.
pub fn all_ids() -> Vec<String> {
    id_list(CM_GETIDLIST_FILTER_NONE)
}

/// `CM_Get_Device_ID_ListW` with a filter. A query.
#[allow(unsafe_code)]
fn id_list(filter: u32) -> Vec<String> {
    let mut len = 0u32;
    // SAFETY: size query into a local.
    let cr = unsafe { CM_Get_Device_ID_List_SizeW(&mut len, PCWSTR::null(), filter) };
    if cr != CR_SUCCESS || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: `buf` has the length the size query returned.
    let cr = unsafe { CM_Get_Device_ID_ListW(PCWSTR::null(), &mut buf, filter) };
    if cr != CR_SUCCESS {
        return Vec::new();
    }
    multi_sz(&buf)
}

/// The device node of a device that isn't connected (a phantom), to read
/// its properties. `CM_LOCATE_DEVNODE_PHANTOM` only lets the lookup find
/// non-present nodes; it changes nothing.
#[allow(unsafe_code)]
pub fn locate_phantom(id: &str) -> Option<u32> {
    let w = wide(id);
    let mut inst = 0u32;
    // SAFETY: `w` is NUL-terminated and outlives the call.
    let cr =
        unsafe { CM_Locate_DevNodeW(&mut inst, PCWSTR(w.as_ptr()), CM_LOCATE_DEVNODE_PHANTOM) };
    (cr == CR_SUCCESS).then_some(inst)
}

/// The device node handle for an instance ID. A lookup, not a change.
#[allow(unsafe_code)]
pub fn locate(id: &str) -> Option<u32> {
    let w = wide(id);
    let mut inst = 0u32;
    // SAFETY: `w` is NUL-terminated and outlives the call.
    let cr = unsafe { CM_Locate_DevNodeW(&mut inst, PCWSTR(w.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) };
    (cr == CR_SUCCESS).then_some(inst)
}

/// Safe eject (SPECIFICATION.md F33), the one state-changing call Plugged
/// makes (AGENTS.md §1): `CM_Request_Device_EjectW`, the request the
/// taskbar's "Safely remove hardware" sends. Windows asks the drivers and
/// apps using the device first and refuses (a veto) if any is busy, so
/// nothing is cut off mid-write.
#[allow(unsafe_code)]
pub fn eject(id: &str) -> Result<(), String> {
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Request_Device_EjectW, PNP_VETO_TYPE,
    };
    let inst = locate(id).ok_or("The device isn't connected any more")?;
    let mut veto = PNP_VETO_TYPE(0);
    let mut name = vec![0u16; 512];
    // SAFETY: `veto` and `name` are locals that outlive the call; the
    // length passed is the buffer's.
    let cr = unsafe { CM_Request_Device_EjectW(inst, Some(&mut veto), Some(&mut name), 0) };
    if cr == CR_SUCCESS && veto.0 == 0 {
        return Ok(());
    }
    let who = utf16_until_nul(&name);
    Err(if veto.0 != 0 {
        if who.is_empty() {
            "Windows couldn't eject it: something is still using it. Close any files or windows on it and try again.".into()
        } else {
            format!(
                "Windows couldn't eject it: it's in use ({who}). Close any files or windows on it and try again."
            )
        }
    } else {
        format!("Windows couldn't eject it (error {})", cr.0)
    })
}

/// Symbolic links of every present interface of a class. A query.
#[allow(unsafe_code)]
pub fn interfaces(class: &GUID) -> Vec<String> {
    let mut len = 0u32;
    // SAFETY: size query into a local.
    let cr = unsafe {
        CM_Get_Device_Interface_List_SizeW(
            &mut len,
            class,
            PCWSTR::null(),
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        )
    };
    if cr != CR_SUCCESS || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: `buf` has the length the size query returned.
    let cr = unsafe {
        CM_Get_Device_Interface_ListW(
            class,
            PCWSTR::null(),
            &mut buf,
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        )
    };
    if cr != CR_SUCCESS {
        return Vec::new();
    }
    multi_sz(&buf)
}

#[cfg(test)]
mod tests {
    #[test]
    fn filetime_dates() {
        // 2024-03-15 00:00 UTC.
        assert_eq!(super::filetime_date(133_549_344_000_000_000), "2024-03-15");
    }
}
