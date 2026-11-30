// SPDX-License-Identifier: AGPL-3.0-or-later

//! Each monitor's refresh rate: what it runs at now, and the highest rate
//! Windows offers at the same resolution. Only queries:
//! `EnumDisplayDevicesW` lists adapters and their monitors, and
//! `EnumDisplaySettingsExW` reads the current mode and the list of modes.
//! Nothing here sets a mode (that's `ChangeDisplaySettingsEx`, never used).

use std::collections::HashMap;
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS,
    ENUM_DISPLAY_SETTINGS_FLAGS, ENUM_DISPLAY_SETTINGS_MODE, EnumDisplayDevicesW,
    EnumDisplaySettingsExW,
};
use windows::core::PCWSTR;

/// A monitor's mode: resolution, the rate it runs at, and the best rate at
/// that resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub hz: u32,
    pub best_hz: u32,
}

// EnumDisplayDevicesW's flag that returns the monitor's device interface
// path in DeviceID (EDD_GET_DEVICE_INTERFACE_NAME).
const EDD_GET_DEVICE_INTERFACE_NAME: u32 = 1;

/// Every active monitor's mode, keyed by its device instance ID in upper
/// case ("DISPLAY\GSM5B7F\5&2C03A83E&0&UID4352").
#[allow(unsafe_code)]
pub fn modes() -> HashMap<String, Mode> {
    let mut out = HashMap::new();
    for a in 0.. {
        let mut adapter = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        // SAFETY: `adapter` is a valid DISPLAY_DEVICEW with cb set; a null
        // device name enumerates adapters. EnumDisplayDevicesW only fills
        // the struct in.
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), a, &mut adapter, 0) }.as_bool() {
            break;
        }
        if adapter.StateFlags.0 & DISPLAY_DEVICE_ACTIVE.0 == 0 {
            continue;
        }
        let Some(mode) = current(&adapter.DeviceName) else {
            continue;
        };
        for m in 0.. {
            let mut monitor = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: the adapter's DeviceName is NUL-terminated (Windows
            // filled it in above) and `monitor` is valid with cb set. A
            // query: it fills the struct in.
            let ok = unsafe {
                EnumDisplayDevicesW(
                    PCWSTR(adapter.DeviceName.as_ptr()),
                    m,
                    &mut monitor,
                    EDD_GET_DEVICE_INTERFACE_NAME,
                )
            };
            if !ok.as_bool() {
                break;
            }
            if monitor.StateFlags.0 & DISPLAY_DEVICE_ACTIVE.0 == 0 {
                continue;
            }
            if let Some(id) = instance_from_interface(&wide_str(&monitor.DeviceID)) {
                out.insert(id, mode);
            }
        }
    }
    out
}

/// The adapter output's current mode and the best rate at its resolution.
#[allow(unsafe_code)]
fn current(device_name: &[u16; 32]) -> Option<Mode> {
    let read = |n: ENUM_DISPLAY_SETTINGS_MODE| -> Option<DEVMODEW> {
        let mut dm = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        // SAFETY: the name is NUL-terminated and `dm` is a valid DEVMODEW
        // with dmSize set. EnumDisplaySettingsExW reads a mode into it;
        // flags 0 lists only the modes the monitor accepts.
        unsafe {
            EnumDisplaySettingsExW(
                PCWSTR(device_name.as_ptr()),
                n,
                &mut dm,
                ENUM_DISPLAY_SETTINGS_FLAGS(0),
            )
        }
        .as_bool()
        .then_some(dm)
    };
    let now = read(ENUM_CURRENT_SETTINGS)?;
    let (width, height, hz) = (now.dmPelsWidth, now.dmPelsHeight, now.dmDisplayFrequency);
    // 0 and 1 mean "the hardware's default rate".
    if hz <= 1 {
        return None;
    }
    let mut rates = Vec::new();
    for i in 0..10_000u32 {
        let Some(m) = read(ENUM_DISPLAY_SETTINGS_MODE(i)) else {
            break;
        };
        if m.dmPelsWidth == width && m.dmPelsHeight == height {
            rates.push(m.dmDisplayFrequency);
        }
    }
    Some(Mode {
        width,
        height,
        hz,
        best_hz: crate::common::best_rate(hz, &rates),
    })
}

/// `\\?\DISPLAY#GSM5B7F#5&2c03a83e&0&UID4352#{e6f07b5f-…}` to the
/// instance ID `DISPLAY\GSM5B7F\5&2C03A83E&0&UID4352`.
pub fn instance_from_interface(path: &str) -> Option<String> {
    let rest = path.strip_prefix(r"\\?\")?;
    let body = rest.rsplit_once("#{").map_or(rest, |(b, _)| b);
    let parts: Vec<&str> = body.split('#').collect();
    (parts.len() == 3 && parts.iter().all(|p| !p.is_empty()))
        .then(|| parts.join("\\").to_uppercase())
}

fn wide_str(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_path_to_instance_id() {
        assert_eq!(
            instance_from_interface(
                r"\\?\DISPLAY#GSM5B7F#5&2c03a83e&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}"
            )
            .as_deref(),
            Some(r"DISPLAY\GSM5B7F\5&2C03A83E&0&UID4352")
        );
        assert_eq!(instance_from_interface(r"MONITOR\Default_Monitor"), None);
    }

    /// This computer's monitors: `cargo test -p plugged-probe -- --ignored`.
    #[test]
    #[ignore = "reads this computer"]
    fn this_computer() {
        for (id, m) in modes() {
            println!("{id}: {m:?}");
        }
    }
}
