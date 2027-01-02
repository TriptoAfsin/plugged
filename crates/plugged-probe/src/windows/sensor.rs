// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged's own temperature sensor (F68, crates/plugged-sensor), when the
//! user added it: a service that's asked "read now" and answers in memory
//! it shares. `OpenServiceW`, `StartServiceW` and `ControlService` with the
//! rights everyone signed in has on it; nothing here elevates, except
//! `change`, which opens the sensor's own set-up after a click.

use super::temps;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_SERVICE_DISABLED, ERROR_SERVICE_MARKED_FOR_DELETE, ERROR_SERVICE_NOT_ACTIVE,
    WAIT_OBJECT_0,
};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, SC_HANDLE,
    SC_MANAGER_CONNECT, SERVICE_QUERY_STATUS, SERVICE_START, SERVICE_STATUS,
    SERVICE_USER_DEFINED_CONTROL, StartServiceW,
};
use windows::Win32::System::SystemInformation::{GetSystemDirectoryW, GetTickCount64};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR};

#[path = "../../../plugged-sensor/src/answer.rs"]
#[allow(dead_code)]
mod answer;
use answer::{Answer, ENTRY, MEMORY, READ_NOW, REVISION, REVISION_IN, SERVICE, unpack};

struct Handle(SC_HANDLE);

impl Drop for Handle {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// °C.
    Degrees(u32),
    /// It's starting, or missed once: ask again.
    Soon,
    /// It was never added, or is being removed.
    Absent,
}

/// Ask for the temperature. The service is opened each time: a handle that's
/// kept would hold it back when it's removed.
#[allow(unsafe_code)]
pub fn read() -> Reading {
    let rights = SERVICE_QUERY_STATUS | SERVICE_START | SERVICE_USER_DEFINED_CONTROL;
    let Some(s) = open(rights) else {
        return Reading::Absent;
    };
    let mut status = SERVICE_STATUS::default();
    // SAFETY: our own handle, and a struct of ours.
    if let Err(e) = unsafe { ControlService(s.0, READ_NOW, &mut status) } {
        if e.code() != ERROR_SERVICE_NOT_ACTIVE.to_hresult() {
            // Between starting and running.
            return Reading::Soon;
        }
        // SAFETY: as above; without arguments.
        return match unsafe { StartServiceW(s.0, None) } {
            Err(e)
                if e.code() == ERROR_SERVICE_MARKED_FOR_DELETE.to_hresult()
                    || e.code() == ERROR_SERVICE_DISABLED.to_hresult() =>
            {
                Reading::Absent
            }
            // Somebody else may have started it just now.
            _ => Reading::Soon,
        };
    }
    let name = HSTRING::from(MEMORY);
    // SAFETY: no arguments.
    let now = unsafe { GetTickCount64() } / 1000;
    let value = temps::view(PCWSTR(name.as_ptr()), |b| {
        b.get(..8)
            .and_then(|b| b.try_into().ok())
            .map(u64::from_le_bytes)
    });
    match value.flatten().and_then(|v| unpack(v, now as u32)) {
        Some(Answer::Tenths(t)) => Reading::Degrees((u32::from(t) + 5) / 10),
        _ => Reading::Soon,
    }
}

#[allow(unsafe_code)]
fn open(rights: u32) -> Option<Handle> {
    // SAFETY: this computer's service manager, with the least rights, and a
    // name that outlives the call.
    unsafe {
        let manager = Handle(OpenSCManagerW(None, None, SC_MANAGER_CONNECT).ok()?);
        OpenServiceW(manager.0, &HSTRING::from(SERVICE), rights)
            .ok()
            .map(Handle)
    }
}

/// Plugged's sensor on this computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Installed {
    /// This version of Plugged brings a newer one.
    pub outdated: bool,
}

/// Whether the sensor was added. Reads the service manager and the sensor's
/// entry under Installed apps (`RegGetValueW`).
#[allow(unsafe_code)]
pub fn installed() -> Option<Installed> {
    open(SERVICE_QUERY_STATUS)?;
    let (mut revision, mut size) = (0u32, 4u32);
    // SAFETY: names that outlive the call, a number of ours and its size.
    let got = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(ENTRY),
            &HSTRING::from(REVISION_IN),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut revision).cast()),
            Some(&mut size),
        )
    };
    Some(Installed {
        outdated: got.is_err() || revision < REVISION,
    })
}

/// How adding or removing the sensor ended (its exit codes, lib.rs there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// The user said no to Windows' question.
    Cancelled,
    Unsupported,
    Download,
    Restart,
    /// It's there, but no temperature came.
    Silent,
    Failed,
}

/// More than its set-up allows itself, in milliseconds.
const LONGEST: u32 = 10 * 60 * 1000;

/// Run the sensor's own set-up, which asks for administrator rights. Only
/// ever after a click that says so. Blocks until it's done.
#[allow(unsafe_code)]
pub fn change(exe: &std::path::Path, add: bool) -> Outcome {
    let file = HSTRING::from(exe);
    let what = HSTRING::from(if add { "install" } else { "uninstall" });
    // Not Plugged's own folder: libraries could come from it.
    let from = HSTRING::from(system_folder());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(what.as_ptr()),
        lpDirectory: PCWSTR(from.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: strings that end in NUL and outlive the call; the process
    // handle is ours and closed once.
    let code = unsafe {
        if ShellExecuteExW(&mut info).is_err() || info.hProcess.is_invalid() {
            return Outcome::Cancelled;
        }
        let mut code = 1;
        let ended = WaitForSingleObject(info.hProcess, LONGEST) == WAIT_OBJECT_0;
        let known = ended && GetExitCodeProcess(info.hProcess, &mut code).is_ok();
        let _ = CloseHandle(info.hProcess);
        if known { code } else { 1 }
    };
    match code {
        0 => Outcome::Done,
        2 => Outcome::Unsupported,
        3 => Outcome::Download,
        4 => Outcome::Restart,
        5 => Outcome::Silent,
        _ => Outcome::Failed,
    }
}

#[allow(unsafe_code)]
fn system_folder() -> String {
    let mut path = [0u16; 260];
    // SAFETY: a buffer of ours with its length.
    let n = unsafe { GetSystemDirectoryW(Some(&mut path)) } as usize;
    String::from_utf16_lossy(path.get(..n).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the sensor: `cargo test sensor_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn sensor_here() {
        let r = (0..30)
            .map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                read()
            })
            .find(|r| *r != Reading::Soon);
        println!(
            "{r:?}, Argus says {:?}",
            temps::Reader::default().read_others()
        );
        assert!(matches!(r, Some(Reading::Degrees(_))));
    }
}
