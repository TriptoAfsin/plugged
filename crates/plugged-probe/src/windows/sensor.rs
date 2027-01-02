// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged's own temperature sensor (F68, crates/plugged-sensor), when the
//! user added it: a service that's asked "read now" and answers in memory
//! it shares. `OpenServiceW`, `StartServiceW` and `ControlService` with the
//! rights everyone signed in has on it; nothing here elevates, except
//! `change`, which opens the sensor's own set-up after a click.

use super::temps;
use windows::Win32::Foundation::{CloseHandle, ERROR_SERVICE_NOT_ACTIVE, WAIT_OBJECT_0};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, SC_HANDLE,
    SC_MANAGER_CONNECT, SERVICE_QUERY_STATUS, SERVICE_START, SERVICE_STATUS,
    SERVICE_USER_DEFINED_CONTROL, StartServiceW,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR};

#[path = "../../../plugged-sensor/src/answer.rs"]
#[allow(dead_code)]
mod answer;
use answer::{Answer, MEMORY, READ_NOW, SERVICE, unpack};

struct Handle(SC_HANDLE);

// SAFETY: the service manager's handles aren't tied to a thread.
#[allow(unsafe_code)]
unsafe impl Send for Handle {}

impl Drop for Handle {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

pub struct Sensor(Handle);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// °C.
    Degrees(u32),
    /// It's starting: ask again.
    Soon,
    /// It's there, but its driver isn't, or makes no sense.
    Nothing,
}

impl Sensor {
    /// None when it was never added.
    #[allow(unsafe_code)]
    pub fn open() -> Option<Sensor> {
        // SAFETY: this computer's service manager, with the least rights,
        // and a name that outlives the call.
        unsafe {
            let manager = Handle(OpenSCManagerW(None, None, SC_MANAGER_CONNECT).ok()?);
            let rights = SERVICE_QUERY_STATUS | SERVICE_START | SERVICE_USER_DEFINED_CONTROL;
            let s = OpenServiceW(manager.0, &HSTRING::from(SERVICE), rights).ok()?;
            Some(Sensor(Handle(s)))
        }
    }

    #[allow(unsafe_code)]
    pub fn read(&self) -> Reading {
        let mut status = SERVICE_STATUS::default();
        // SAFETY: our own handle, and a struct of ours.
        match unsafe { ControlService(self.0.0, READ_NOW, &mut status) } {
            Ok(()) => {}
            Err(e) if e.code() == ERROR_SERVICE_NOT_ACTIVE.to_hresult() => {
                // SAFETY: as above; without arguments.
                let started = unsafe { StartServiceW(self.0.0, None) };
                return if started.is_ok() {
                    Reading::Soon
                } else {
                    Reading::Nothing
                };
            }
            // Between starting and running, or it was just removed.
            Err(_) => return Reading::Soon,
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
            _ => Reading::Nothing,
        }
    }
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
    Failed,
}

/// Run the sensor's own set-up, which asks for administrator rights. Only
/// ever after a click that says so. Blocks until it's done.
#[allow(unsafe_code)]
pub fn change(exe: &std::path::Path, add: bool) -> Outcome {
    let file = HSTRING::from(exe);
    let what = HSTRING::from(if add { "install" } else { "uninstall" });
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(what.as_ptr()),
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
        let ended = WaitForSingleObject(info.hProcess, INFINITE) == WAIT_OBJECT_0;
        let known = ended && GetExitCodeProcess(info.hProcess, &mut code).is_ok();
        let _ = CloseHandle(info.hProcess);
        if known { code } else { 1 }
    };
    match code {
        0 => Outcome::Done,
        2 => Outcome::Unsupported,
        3 => Outcome::Download,
        4 => Outcome::Restart,
        _ => Outcome::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the sensor: `cargo test sensor_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn sensor_here() {
        let s = Sensor::open().unwrap();
        let r = (0..30)
            .map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                s.read()
            })
            .find(|r| *r != Reading::Soon);
        println!(
            "{r:?}, Argus says {:?}",
            temps::Reader::default().read_others()
        );
        assert!(matches!(r, Some(Reading::Degrees(_))));
    }
}
