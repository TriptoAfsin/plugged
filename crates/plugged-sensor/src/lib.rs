// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged's own CPU temperature sensor (F68), Windows on Intel and AMD.
//!
//! Only a kernel driver can read that temperature. Plugged itself never
//! elevates and has no driver; this separate program is added when the user
//! asks for it, and is never in the Microsoft Store version. It is:
//!
//! - `install` / `uninstall` (setup.rs): with administrator rights, adds the
//!   PawnIO driver if it isn't there, and a service
//! - `--service` (service.rs): reads one temperature when asked, and ends
//!   itself when nobody has for a minute and a half
//!
//! It only reads. Nothing but "read now" can be asked of the service.
#![cfg(windows)]

pub mod answer;
mod pawn;
mod service;
mod setup;

/// Exit codes of `install` and `uninstall`, which Plugged tells apart.
pub mod code {
    pub const DONE: i32 = 0;
    pub const FAILED: i32 = 1;
    /// A processor it can't read.
    pub const UNSUPPORTED: i32 = 2;
    /// The driver couldn't be downloaded, or isn't the one expected.
    pub const DOWNLOAD: i32 = 3;
    /// Windows has to restart before the driver works.
    pub const RESTART: i32 = 4;
    /// It's there, but no temperature came: something may block the driver.
    pub const SILENT: i32 = 5;
}

#[allow(unsafe_code)]
pub fn main() -> i32 {
    use windows::Win32::System::LibraryLoader as dll;
    // SAFETY: a flag. Libraries come from Windows' folder only, never from
    // the one this program was started in.
    let _ = unsafe { dll::SetDefaultDllDirectories(dll::LOAD_LIBRARY_SEARCH_SYSTEM32) };
    match std::env::args().nth(1).as_deref() {
        Some("install") => setup::install(),
        Some("uninstall") => setup::uninstall(),
        Some("--service") => service::run(),
        _ => code::FAILED,
    }
}
