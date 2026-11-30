// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether a process is still running, for the MCP sessions the tray lists.
//! `OpenProcess` with PROCESS_QUERY_LIMITED_INFORMATION (the least access
//! there is: it can't read memory, signal or end the process) and
//! `GetExitCodeProcess`, a query. The handle is closed at once.

use windows::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

#[allow(unsafe_code)]
pub fn alive(pid: u32) -> bool {
    // SAFETY: OpenProcess takes plain values; a failure (no such process,
    // or no access) returns an error and no handle.
    let Ok(h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return false;
    };
    let mut code = 0u32;
    // SAFETY: `h` is the open handle from above and `code` a valid u32 to
    // write the exit code into.
    let running =
        unsafe { GetExitCodeProcess(h, &mut code) }.is_ok() && code == STILL_ACTIVE.0 as u32;
    // SAFETY: `h` is ours and closed once.
    let _ = unsafe { CloseHandle(h) };
    running
}
