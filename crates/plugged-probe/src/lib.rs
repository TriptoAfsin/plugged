// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the devices the OS knows about and watches for changes.
//!
//! Read-only by design (SPECIFICATION.md §3, AGENTS.md §1): every OS call in
//! here is a query, and each one says which API it is and why it can't
//! change anything. No call re-enumerates, resets or configures a device.
//!
//! Windows: CfgMgr32, USB hub IOCTLs, SMBIOS. Linux: sysfs, uevents and
//! BlueZ.
//! macOS: the IOKit registry, CoreGraphics and system_profiler (memory).

use plugged_core::Snapshot;

#[cfg_attr(windows, allow(dead_code))]
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod bt_common;
mod common;
pub mod desktop;
mod ids;
mod locale;
mod smbios;

pub use locale::ui_languages;

/// What Settings › Live stats asks before the strip does (F66, F67).
#[cfg(windows)]
pub use windows::{background::temperature_source, echo::nearest, echo::places};
/// The live stats strip over the Windows taskbar (F66).
#[cfg(windows)]
pub use windows::{sensor, strip};

/// The Store copy's "start when I sign in" (F61).
#[cfg(windows)]
pub use windows::startup_task;

#[cfg(target_os = "linux")]
mod linux;
// Also built for tests on macOS, where its parsing can be checked.
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod linux_bt;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as os;
#[cfg(target_os = "macos")]
use macos as os;
#[cfg(windows)]
use windows as os;

/// Everything the OS reports right now. Never fails: values that can't be
/// read are left out and named in `Snapshot::notes`.
pub fn snapshot() -> Snapshot {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        os::snapshot()
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        Snapshot {
            notes: vec![plugged_core::i18n::tr("unsupported-system").into()],
            ..Default::default()
        }
    }
}

/// Devices Windows remembers that aren't connected, and the driver packages
/// in its driver store, with how safe removing each one is. Read-only, and
/// slower than a snapshot (it reads every device Windows ever saw): call it
/// off the UI thread, when the user asks. Empty elsewhere.
pub fn leftovers() -> plugged_core::Leftovers {
    #[cfg(windows)]
    {
        windows::leftovers::leftovers()
    }
    #[cfg(not(windows))]
    {
        plugged_core::Leftovers::default()
    }
}

/// Whether process `pid` is still running: the tray lists live MCP
/// sessions. A read-only query (windows/process.rs; kill(pid, 0) elsewhere).
pub fn process_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        windows::process::alive(pid)
    }
    #[cfg(target_os = "linux")]
    {
        linux::process_alive(pid)
    }
    #[cfg(target_os = "macos")]
    {
        macos::process_alive(pid)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = pid;
        false
    }
}

/// This computer's name ("DESKTOP-7K2", "nas-01"), for Fleet reports.
pub fn host_name() -> String {
    #[cfg(windows)]
    {
        std::env::var("COMPUTERNAME").unwrap_or_default()
    }
    #[cfg(unix)]
    {
        // Linux's kernel file; elsewhere the hostname command.
        std::fs::read_to_string("/proc/sys/kernel/hostname")
            .ok()
            .or_else(|| {
                std::process::Command::new("hostname")
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            })
            .map(|h| h.trim().to_string())
            .unwrap_or_default()
    }
    #[cfg(not(any(windows, unix)))]
    {
        String::new()
    }
}

/// Safe eject (F33), the only state-changing call in Plugged (AGENTS.md §1),
/// always through the system's own eject: `CM_Request_Device_EjectW` on
/// Windows (as the taskbar does), `diskutil eject` on macOS (as Finder
/// does), and `udisksctl unmount` then `power-off` on Linux (as the file
/// manager does). `target` is a device's `eject`. Blocks while the system
/// flushes and asks apps: call it off the UI thread. Never elevates: a
/// system that wants a password says so in the error.
pub fn eject(target: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::eject(target)
    }
    #[cfg(target_os = "macos")]
    {
        let (disk, id) = target.split_once('@').unwrap_or((target, ""));
        let ok = disk
            .strip_prefix("disk")
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if !ok {
            return Err(plugged_core::i18n::tr("not-ejectable-disk").into());
        }
        // "disk4" can be another drive by now: macOS uses a free name again.
        if !macos::is_still(disk, id) {
            return Err(plugged_core::i18n::tr("eject-disconnected").into());
        }
        let out = std::process::Command::new("/usr/sbin/diskutil")
            .args(["eject", disk])
            .output()
            .map_err(|_| plugged_core::i18n::tr("diskutil-missing").to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(plugged_core::msg!(
                "eject-mac",
                error = String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
    #[cfg(target_os = "linux")]
    {
        linux::eject(target)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = target;
        Err(plugged_core::i18n::tr("eject-unsupported").into())
    }
}

/// Calls `on_change` (from an OS thread) whenever a device arrives or leaves.
/// Keep the returned watcher alive; dropping it stops the notifications.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) -> Option<Watcher> {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        os::watch(Box::new(on_change)).map(|w| Watcher { _inner: w })
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = on_change;
        None
    }
}

pub struct Watcher {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    _inner: os::Watch,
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
    #[cfg(unix)]
    {
        // SAFETY: time() and localtime_r() only read the clock and fill the
        // zeroed struct passed to them.
        unsafe {
            let now = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&now, &mut tm);
            (tm.tm_hour as u8, tm.tm_min as u8, tm.tm_sec as u8)
        }
    }
    #[cfg(not(any(windows, unix)))]
    {
        (0, 0, 0)
    }
}
