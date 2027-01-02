// SPDX-License-Identifier: AGPL-3.0-or-later

//! Adding and removing the sensor, with administrator rights. Folders are
//! asked of Windows, never taken from the environment, which a program
//! without those rights can change.

use crate::answer::{Answer, ENTRY, MEMORY, READ_NOW, REVISION, REVISION_IN, SERVICE, unpack};
use crate::service::rules;
use crate::{code, pawn};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_SERVICE_EXISTS, ERROR_SERVICE_MARKED_FOR_DELETE,
};
use windows::Win32::Security::DACL_SECURITY_INFORMATION;
use windows::Win32::Storage::FileSystem::{MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
};
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, REG_DWORD, REG_SZ, RegDeleteKeyW, RegSetKeyValueW,
};
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, ControlService,
    CreateServiceW, DeleteService, ENUM_SERVICE_TYPE, OpenSCManagerW, OpenServiceW,
    QueryServiceStatus, QueryServiceStatusEx, SC_HANDLE, SC_MANAGER_ALL_ACCESS,
    SC_STATUS_PROCESS_INFO, SERVICE_ALL_ACCESS, SERVICE_CONFIG_DESCRIPTION,
    SERVICE_CONFIG_REQUIRED_PRIVILEGES_INFO, SERVICE_CONTROL_STOP, SERVICE_DEMAND_START,
    SERVICE_DESCRIPTIONW, SERVICE_DISABLED, SERVICE_ERROR, SERVICE_ERROR_NORMAL, SERVICE_NO_CHANGE,
    SERVICE_REQUIRED_PRIVILEGES_INFOW, SERVICE_RUNNING, SERVICE_START_TYPE, SERVICE_STATUS,
    SERVICE_STATUS_PROCESS, SERVICE_STOPPED, SERVICE_WIN32_OWN_PROCESS, SetServiceObjectSecurity,
    StartServiceW,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, FOLDERID_System, FOLDERID_Windows, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::{GUID, HSTRING, PCWSTR, PWSTR, w};

/// The driver's own installer, from its author's releases.
const DRIVER_URL: &str =
    "https://github.com/namazso/PawnIO.Setup/releases/download/2.2.0/PawnIO_setup.exe";
const DRIVER_SHA256: &str = "1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[allow(unsafe_code)]
fn folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: Windows gives text of its own, freed after it's copied.
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        text.map(PathBuf::from)
    }
}

pub fn install() -> i32 {
    match add() {
        Ok(()) => code::DONE,
        Err(c) => c,
    }
}

/// A file may stay in use for a moment after its program ended.
fn patiently(mut done: impl FnMut() -> bool) -> bool {
    (0..30).any(|_| {
        done() || {
            std::thread::sleep(Duration::from_millis(100));
            false
        }
    })
}

/// This program's own file, held so that nobody can change it meanwhile.
fn myself() -> std::io::Result<Vec<u8>> {
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(std::env::current_exe()?)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn add() -> Result<(), i32> {
    let failed = |_: std::io::Error| code::FAILED;
    // First of all: a portable copy may be where others can write.
    let me = myself().map_err(failed)?;
    // Nothing is installed for a processor it can't read.
    pawn::cpu().ok_or(code::UNSUPPORTED)?;
    let dir = folder(&FOLDERID_ProgramFiles)
        .ok_or(code::FAILED)?
        .join("Plugged Sensor");
    let manager = Manager::open().ok_or(code::FAILED)?;
    // Only administrators can write in Program Files.
    std::fs::create_dir_all(&dir).map_err(failed)?;
    if !pawn::driver() {
        driver(&dir)?;
    }
    let exe = dir.join("plugged-sensor.exe");
    if std::env::current_exe().map_err(failed)? != exe {
        // Nobody can start it again while it's replaced.
        if let Some(s) = manager.service() {
            s.starts(SERVICE_DISABLED);
            s.stop();
        }
        if !patiently(|| std::fs::write(&exe, &me).is_ok()) {
            if let Some(s) = manager.service() {
                s.starts(SERVICE_DEMAND_START);
            }
            return Err(code::FAILED);
        }
    }
    let Some(service) = manager.create(&exe) else {
        if let Some(s) = manager.service() {
            s.starts(SERVICE_DEMAND_START);
        }
        return Err(code::FAILED);
    };
    if !service.protect() {
        // Without its rules it stays out.
        service.delete();
        return Err(code::FAILED);
    }
    entry(&exe);
    service.works().then_some(()).ok_or(code::SILENT)
}

/// Download the driver's installer, make sure it's the one this version was
/// made with, and run it.
fn driver(dir: &Path) -> Result<(), i32> {
    let file = dir.join("PawnIO_setup.exe");
    let result = (|| {
        let system = folder(&FOLDERID_System).ok_or(code::FAILED)?;
        let windows = folder(&FOLDERID_Windows).ok_or(code::FAILED)?;
        let got = Command::new(system.join("curl.exe"))
            // Without the user's .curlrc and environment: this has rights
            // that a program which can change those doesn't. Has to be first.
            .arg("--disable")
            .env_clear()
            .env("SystemRoot", windows)
            .current_dir(&system)
            .args(["--silent", "--show-error", "--fail", "--location"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--max-time", "120", "--max-filesize", "20000000"])
            .arg("--output")
            .arg(&file)
            .arg(DRIVER_URL)
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        if !got.is_ok_and(|s| s.success()) {
            return Err(code::DOWNLOAD);
        }
        // Held open until it has run: nobody can change it meanwhile.
        let _held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&file)
            .map_err(|_| code::DOWNLOAD)?;
        let bytes = std::fs::read(&file).map_err(|_| code::DOWNLOAD)?;
        if format!("{:x}", Sha256::digest(&bytes)) != DRIVER_SHA256 {
            return Err(code::DOWNLOAD);
        }
        let mut setup = Command::new(&file)
            .args(["-install", "-silent"])
            .current_dir(&system)
            .spawn()
            .map_err(|_| code::FAILED)?;
        let end = Instant::now() + Duration::from_secs(180);
        let ran = loop {
            match setup.try_wait() {
                Ok(Some(ran)) => break ran,
                // It isn't ended: that could leave half a driver.
                _ if Instant::now() > end => return Err(code::FAILED),
                _ => std::thread::sleep(Duration::from_millis(100)),
            }
        };
        match ran.code() {
            Some(0) => Ok(()),
            // ERROR_SUCCESS_REBOOT_REQUIRED
            Some(3010) => Err(code::RESTART),
            _ => Err(code::FAILED),
        }
    })();
    let _ = std::fs::remove_file(&file);
    result
}

/// The service, its files and its entry under Installed apps. The driver
/// stays: other programs may use it, and it has an entry of its own.
#[allow(unsafe_code)]
pub fn uninstall() -> i32 {
    let (Some(manager), Some(programs)) = (Manager::open(), folder(&FOLDERID_ProgramFiles)) else {
        return code::FAILED;
    };
    if let Some(s) = manager.service() {
        // In this order, so that nobody can start it in between.
        if !s.delete() {
            return code::FAILED;
        }
        s.stop();
    }
    let dir = programs.join("Plugged Sensor");
    let exe = dir.join("plugged-sensor.exe");
    let started_here = std::env::current_exe().is_ok_and(|me| me == exe);
    if started_here {
        // It can't delete itself, but Windows can when it restarts. Under
        // another name, so that a sensor added before then stays.
        let old = dir.join(format!("removed-{}.exe", std::process::id()));
        if std::fs::rename(&exe, &old).is_ok() {
            for p in [&old, &dir] {
                // SAFETY: a path of ours that outlives the call.
                let _ = unsafe {
                    MoveFileExW(
                        &HSTRING::from(p.as_path()),
                        PCWSTR::null(),
                        MOVEFILE_DELAY_UNTIL_REBOOT,
                    )
                };
            }
        }
    } else if exe.exists() && !patiently(|| std::fs::remove_file(&exe).is_ok()) {
        return code::FAILED;
    }
    let _ = std::fs::remove_dir(&dir);
    // SAFETY: a static key, which has no keys below it.
    let _ = unsafe { RegDeleteKeyW(HKEY_LOCAL_MACHINE, &HSTRING::from(ENTRY)) };
    code::DONE
}

/// So that it can be removed without Plugged, too.
#[allow(unsafe_code)]
fn entry(exe: &Path) {
    let key = HSTRING::from(ENTRY);
    let text = |name: PCWSTR, value: &str| {
        let v: Vec<u16> = value.encode_utf16().chain([0]).collect();
        // SAFETY: text that ends in zero, with its length in bytes.
        let _ = unsafe {
            RegSetKeyValueW(
                HKEY_LOCAL_MACHINE,
                &key,
                name,
                REG_SZ.0,
                Some(v.as_ptr().cast()),
                (v.len() * 2) as u32,
            )
        };
    };
    text(w!("DisplayName"), "Plugged temperature sensor");
    text(w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    text(w!("Publisher"), "Plugged contributors");
    text(w!("DisplayIcon"), &exe.display().to_string());
    text(
        w!("UninstallString"),
        &format!("\"{}\" uninstall", exe.display()),
    );
    let revision = HSTRING::from(REVISION_IN);
    let numbers = [
        (w!("NoModify"), 1),
        (w!("NoRepair"), 1),
        (PCWSTR(revision.as_ptr()), REVISION),
    ];
    for (name, value) in numbers {
        // SAFETY: a number of ours and its size.
        let _ = unsafe {
            RegSetKeyValueW(
                HKEY_LOCAL_MACHINE,
                &key,
                name,
                REG_DWORD.0,
                Some((&raw const value).cast()),
                4,
            )
        };
    }
}

struct Manager(SC_HANDLE);
struct Service(SC_HANDLE);

impl Drop for Manager {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

impl Drop for Service {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

#[allow(unsafe_code)]
impl Manager {
    fn open() -> Option<Manager> {
        // SAFETY: this computer's own service manager.
        let h = unsafe { OpenSCManagerW(None, None, SC_MANAGER_ALL_ACCESS) };
        h.ok().map(Manager)
    }

    fn service(&self) -> Option<Service> {
        // SAFETY: a name that outlives the call.
        let h = unsafe { OpenServiceW(self.0, &HSTRING::from(SERVICE), SERVICE_ALL_ACCESS) };
        h.ok().map(Service)
    }

    /// One that was just removed may take a moment to go.
    fn create(&self, exe: &Path) -> Option<Service> {
        let mut made = None;
        patiently(|| {
            made = self.try_create(exe);
            made.is_some()
        });
        made
    }

    fn try_create(&self, exe: &Path) -> Option<Service> {
        let name = HSTRING::from(SERVICE);
        let shown = w!("Plugged temperature sensor");
        let run = HSTRING::from(format!("\"{}\" --service", exe.display()));
        // SAFETY: text that outlives the calls. As the system's account,
        // which is the default and the only one the driver lets in besides
        // administrators.
        let made = unsafe {
            CreateServiceW(
                self.0,
                &name,
                shown,
                SERVICE_ALL_ACCESS,
                SERVICE_WIN32_OWN_PROCESS,
                SERVICE_DEMAND_START,
                SERVICE_ERROR_NORMAL,
                &run,
                None,
                None,
                None,
                None,
                None,
            )
        };
        match made {
            Ok(h) => Some(Service(h)),
            Err(e) if e.code() == ERROR_SERVICE_EXISTS.to_hresult() => {
                let s = self.service()?;
                // SAFETY: as above.
                unsafe {
                    ChangeServiceConfigW(
                        s.0,
                        ENUM_SERVICE_TYPE(SERVICE_WIN32_OWN_PROCESS.0),
                        SERVICE_DEMAND_START,
                        SERVICE_ERROR_NORMAL,
                        &run,
                        None,
                        None,
                        None,
                        None,
                        None,
                        shown,
                    )
                }
                .ok()?;
                Some(s)
            }
            Err(_) => None,
        }
    }
}

#[allow(unsafe_code)]
impl Service {
    fn state(&self) -> SERVICE_STATUS {
        let mut s = SERVICE_STATUS::default();
        // SAFETY: a struct of ours.
        let _ = unsafe { QueryServiceStatus(self.0, &mut s) };
        s
    }

    fn until(&self, done: impl Fn(&SERVICE_STATUS) -> bool) -> bool {
        (0..100).any(|_| {
            done(&self.state()) || {
                std::thread::sleep(Duration::from_millis(100));
                false
            }
        })
    }

    /// Stop it, and wait until its program has ended and let go of its file.
    fn stop(&self) {
        let mut s = SERVICE_STATUS::default();
        let mut more = SERVICE_STATUS_PROCESS::default();
        // SAFETY: structs of ours with their sizes; the process handle is
        // ours and closed once. Each step fails when it isn't running.
        unsafe {
            let bytes = std::slice::from_raw_parts_mut(
                (&raw mut more).cast::<u8>(),
                size_of::<SERVICE_STATUS_PROCESS>(),
            );
            let mut needed = 0;
            let _ = QueryServiceStatusEx(self.0, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed);
            let program = (more.dwProcessId != 0)
                .then(|| OpenProcess(PROCESS_SYNCHRONIZE, false, more.dwProcessId).ok())
                .flatten();
            if ControlService(self.0, SERVICE_CONTROL_STOP, &mut s).is_ok() {
                self.until(|s| s.dwCurrentState == SERVICE_STOPPED);
            }
            if let Some(p) = program {
                WaitForSingleObject(p, 5000);
                let _ = CloseHandle(p);
            }
        }
    }

    /// When it may be started.
    fn starts(&self, when: SERVICE_START_TYPE) {
        // SAFETY: our own service; everything else stays as it is.
        let _ = unsafe {
            ChangeServiceConfigW(
                self.0,
                ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
                when,
                SERVICE_ERROR(SERVICE_NO_CHANGE),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
        };
    }

    fn delete(&self) -> bool {
        // SAFETY: our own service. It may be on its way out already.
        match unsafe { DeleteService(self.0) } {
            Ok(()) => true,
            Err(e) => e.code() == ERROR_SERVICE_MARKED_FOR_DELETE.to_hresult(),
        }
    }

    /// People signed in here may start it, see its state (LC, RP) and send
    /// it "read now" (CR); nothing else. It keeps one privilege: to make
    /// memory that all of them can see.
    fn protect(&self) -> bool {
        let mut about: Vec<u16> =
            "Reads the processor's temperature for Plugged's live stats, when asked."
                .encode_utf16()
                .chain([0])
                .collect();
        let about = SERVICE_DESCRIPTIONW {
            lpDescription: PWSTR(about.as_mut_ptr()),
        };
        let mut keep: Vec<u16> = "SeCreateGlobalPrivilege\0\0".encode_utf16().collect();
        let keep = SERVICE_REQUIRED_PRIVILEGES_INFOW {
            pmszRequiredPrivileges: PWSTR(keep.as_mut_ptr()),
        };
        let Some(sd) = rules(w!("D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;LCRPCR;;;IU)")) else {
            return false;
        };
        // SAFETY: structs, text and a descriptor that outlive the calls.
        unsafe {
            let _ = ChangeServiceConfig2W(
                self.0,
                SERVICE_CONFIG_DESCRIPTION,
                Some((&raw const about).cast()),
            );
            ChangeServiceConfig2W(
                self.0,
                SERVICE_CONFIG_REQUIRED_PRIVILEGES_INFO,
                Some((&raw const keep).cast()),
            )
            .is_ok()
                && SetServiceObjectSecurity(self.0, DACL_SECURITY_INFORMATION, sd.0).is_ok()
        }
    }

    /// Start it, and see whether a temperature comes.
    fn works(&self) -> bool {
        let mut s = SERVICE_STATUS::default();
        // SAFETY: our own service, and a struct of ours. Starting fails when
        // it runs already.
        let _ = unsafe { StartServiceW(self.0, None) };
        self.until(|s| s.dwCurrentState == SERVICE_RUNNING)
            && patiently(|| {
                // SAFETY: as above.
                let asked = unsafe { ControlService(self.0, READ_NOW, &mut s) };
                asked.is_ok() && matches!(told(), Some(Answer::Tenths(_)))
            })
    }
}

/// What the service wrote last.
#[allow(unsafe_code)]
fn told() -> Option<Answer> {
    // SAFETY: a page of at least eight bytes, aligned, mapped while it's
    // read; handle and view are ours and given back once.
    unsafe {
        let h = OpenFileMappingW(FILE_MAP_READ.0, false, &HSTRING::from(MEMORY)).ok()?;
        let view = MapViewOfFile(h, FILE_MAP_READ, 0, 0, 8);
        let value = (!view.Value.is_null()).then(|| {
            let v = (*view.Value.cast::<AtomicU64>()).load(Ordering::Acquire);
            let _ = UnmapViewOfFile(view);
            v
        });
        let _ = CloseHandle(h);
        unpack(value?, (GetTickCount64() / 1000) as u32)
    }
}
