// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the devices the OS knows about and watches for changes.
//!
//! Read-only by design (SPECIFICATION.md §3, AGENTS.md §1): every OS call in
//! here is a query, and each one says which API it is and why it can't
//! change anything. No call re-enumerates, resets or configures a device.

use plugged_core::Snapshot;

#[cfg(windows)]
mod windows;

/// Everything the OS reports right now. Never fails: values that can't be
/// read are left out and named in `Snapshot::notes`.
pub fn snapshot() -> Snapshot {
    #[cfg(windows)]
    {
        windows::snapshot()
    }
    #[cfg(not(windows))]
    {
        Snapshot {
            notes: vec![
                "Plugged reads devices on Windows today. macOS and Linux support is on the way: follow github.com/TriptoAfsin/plugged for updates.".into(),
            ],
            ..Default::default()
        }
    }
}

/// Calls `on_change` (from an OS thread) whenever a device arrives or leaves.
/// Keep the returned watcher alive; dropping it stops the notifications.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) -> Option<Watcher> {
    #[cfg(windows)]
    {
        windows::watch(Box::new(on_change)).map(|w| Watcher { _inner: w })
    }
    #[cfg(not(windows))]
    {
        let _ = on_change;
        None
    }
}

pub struct Watcher {
    #[cfg(windows)]
    _inner: windows::Watch,
}

/// The local wall-clock time as (hour, minute, second), for "last scan 14:06"
/// and for counting today's dropouts.
#[allow(unsafe_code)]
pub fn local_clock() -> (u8, u8, u8) {
    #[cfg(windows)]
    {
        // SAFETY: GetLocalTime only fills in the returned struct.
        let t = unsafe { ::windows::Win32::System::SystemInformation::GetLocalTime() };
        (t.wHour as u8, t.wMinute as u8, t.wSecond as u8)
    }
    #[cfg(not(windows))]
    {
        let s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            % 86_400;
        ((s / 3600) as u8, (s / 60 % 60) as u8, (s % 60) as u8)
    }
}
