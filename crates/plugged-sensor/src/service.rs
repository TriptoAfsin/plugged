// SPDX-License-Identifier: AGPL-3.0-or-later

//! The service. It reads only when somebody asks ("read now"), at most five
//! times a second however often that is, and ends after a minute
//! and a half without.

use crate::answer::{Answer, MEMORY, READ_NOW, SERVICE, pack};
use crate::code;
use crate::pawn::{self, Pawn};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_CALL_NOT_IMPLEMENTED, GetLastError, HANDLE, HLOCAL,
    INVALID_HANDLE_VALUE, LocalFree, NO_ERROR,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READWRITE,
};
use windows::Win32::System::Services::{
    RegisterServiceCtrlHandlerExW, SERVICE_ACCEPT_STOP, SERVICE_CONTROL_INTERROGATE,
    SERVICE_CONTROL_STOP, SERVICE_RUNNING, SERVICE_STATUS, SERVICE_STATUS_CURRENT_STATE,
    SERVICE_STATUS_HANDLE, SERVICE_STOPPED, SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS,
    SetServiceStatus, StartServiceCtrlDispatcherW,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// Longer than the slowest refresh there is (a minute).
const IDLE: Duration = Duration::from_secs(90);
const SOONEST: Duration = Duration::from_millis(200);

#[derive(Default)]
struct State {
    stop: bool,
    asked: Option<Instant>,
    read: Option<Instant>,
    /// When the page last changed.
    told: Option<Instant>,
    pawn: Option<Pawn>,
    /// Look for the driver again only now and then.
    tried: Option<Instant>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static WAKE: Condvar = Condvar::new();
/// Where the answer goes: the mapped memory, for as long as we run.
static ANSWER: AtomicU64 = AtomicU64::new(0);

fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Called by Windows' service manager; anything else gets an error.
#[allow(unsafe_code)]
pub fn run() -> i32 {
    let mut name: Vec<u16> = SERVICE.encode_utf16().chain([0]).collect();
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: PWSTR(name.as_mut_ptr()),
            lpServiceProc: Some(main),
        },
        SERVICE_TABLE_ENTRYW::default(),
    ];
    // SAFETY: a table that ends with an empty entry; both outlive the call,
    // which returns when the service has stopped.
    match unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) } {
        Ok(()) => code::DONE,
        Err(_) => code::FAILED,
    }
}

#[allow(unsafe_code)]
unsafe extern "system" fn main(_: u32, _: *mut PWSTR) {
    *state() = Some(State::default());
    let name = HSTRING::from(SERVICE);
    // SAFETY: our own name and handler, which lives as long as the program.
    let Ok(status) = (unsafe { RegisterServiceCtrlHandlerExW(&name, Some(control), None) }) else {
        return;
    };
    let memory = share();
    if let Some((_, at)) = &memory {
        ANSWER.store(at.Value as u64, Ordering::Release);
        say(status, SERVICE_RUNNING);
        let started = Instant::now();
        let mut s = state();
        while let Some(now) = s.as_ref() {
            let last = now.asked.unwrap_or(started);
            let left = IDLE.saturating_sub(last.elapsed());
            if now.stop || left.is_zero() {
                break;
            }
            s = WAKE
                .wait_timeout(s, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        // No reading after this: the memory goes with the program.
        *s = None;
    }
    say(status, SERVICE_STOPPED);
    if let Some((h, _)) = memory {
        // SAFETY: our own handle, closed once. The view stays until the
        // program ends, so nothing can write to memory that's gone.
        let _ = unsafe { CloseHandle(h) };
    }
}

#[allow(unsafe_code)]
fn say(h: SERVICE_STATUS_HANDLE, now: SERVICE_STATUS_CURRENT_STATE) {
    let status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: now,
        dwControlsAccepted: if now == SERVICE_RUNNING {
            SERVICE_ACCEPT_STOP
        } else {
            0
        },
        ..Default::default()
    };
    // SAFETY: the handle Windows gave this service, and a struct of ours.
    let _ = unsafe { SetServiceStatus(h, &status) };
}

#[allow(unsafe_code)]
unsafe extern "system" fn control(what: u32, _: u32, _: *mut c_void, _: *mut c_void) -> u32 {
    match what {
        READ_NOW => {
            if let Some(s) = state().as_mut() {
                read(s);
            }
        }
        SERVICE_CONTROL_STOP => {
            if let Some(s) = state().as_mut() {
                s.stop = true;
            }
            WAKE.notify_all();
        }
        SERVICE_CONTROL_INTERROGATE => {}
        _ => return ERROR_CALL_NOT_IMPLEMENTED.0,
    }
    NO_ERROR.0
}

#[allow(unsafe_code)]
fn read(s: &mut State) {
    let now = Instant::now();
    s.asked = Some(now);
    if s.read.is_some_and(|t| now - t < SOONEST) {
        return;
    }
    s.read = Some(now);
    if s.pawn.is_none() && s.tried.is_none_or(|t| now - t > Duration::from_secs(10)) {
        s.tried = Some(now);
        s.pawn = pawn::cpu().and_then(Pawn::open);
    }
    let a = s.pawn.as_ref().map_or(Answer::NoDriver, Pawn::read);
    if a == Answer::NoDriver {
        s.pawn = None;
    }
    if a == Answer::Busy && s.told.is_some_and(|t| now - t < Duration::from_secs(4)) {
        return;
    }
    s.told = Some(now);
    let at = ANSWER.load(Ordering::Acquire) as *const AtomicU64;
    if at.is_null() {
        return;
    }
    // SAFETY: `at` is the start of our own mapped page, aligned, writable and
    // mapped until the program ends; others can only read it.
    unsafe {
        let seconds = (GetTickCount64() / 1000) as u32;
        (*at).store(pack(a, seconds), Ordering::Release);
    }
}

/// Who may do what.
pub struct Rules(pub PSECURITY_DESCRIPTOR);

impl Drop for Rules {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: from `rules`, where Windows allocated it; freed once.
        unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
    }
}

/// From Windows' own notation.
#[allow(unsafe_code)]
pub fn rules(text: PCWSTR) -> Option<Rules> {
    let mut sd = PSECURITY_DESCRIPTOR::default();
    // SAFETY: static text in, a descriptor of Windows' out.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(text, SDDL_REVISION_1, &mut sd, None)
    }
    .ok()?;
    Some(Rules(sd))
}

/// A page that people signed in here may read, and only the system write.
#[allow(unsafe_code)]
fn share() -> Option<(HANDLE, MEMORY_MAPPED_VIEW_ADDRESS)> {
    let name = HSTRING::from(MEMORY);
    let sd = rules(w!("D:P(A;;GA;;;SY)(A;;GR;;;BA)(A;;GR;;;IU)"))?;
    let rights = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.0.0,
        bInheritHandle: false.into(),
    };
    // SAFETY: the name and rights outlive the calls. Memory that was there
    // before isn't ours: it's let go.
    unsafe {
        let h = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            Some(&rights),
            PAGE_READWRITE,
            0,
            4096,
            PCWSTR(name.as_ptr()),
        )
        .ok()?;
        let taken = GetLastError() == ERROR_ALREADY_EXISTS;
        let view = MapViewOfFile(h, FILE_MAP_WRITE, 0, 0, 0);
        if taken || view.Value.is_null() {
            let _ = CloseHandle(h);
            return None;
        }
        Some((h, view))
    }
}
