// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the desktop asks of apps, and Plugged's own "start when I sign in"
//! shortcut on Windows. Reading only, except `startup_shortcut`, which
//! writes one file of Plugged's own; no registry (AGENTS.md §1).

/// The system asks apps for less motion: Windows' "Animation effects" off,
/// macOS' "Reduce motion" on, GNOME's or KDE's animations off. False when
/// the system doesn't say. May wait on D-Bus: call it off the UI thread.
pub fn reduce_motion() -> bool {
    #[cfg(windows)]
    {
        windows_reduce_motion()
    }
    #[cfg(target_os = "macos")]
    {
        // `defaults read com.apple.universalaccess reduceMotion`, through
        // CFPreferences: a read of a user preference, nothing is written.
        use core_foundation::base::TCFType;
        use core_foundation::string::CFString;
        use core_foundation_sys::preferences::CFPreferencesGetAppBooleanValue;
        let key = CFString::from_static_string("reduceMotion");
        let app = CFString::from_static_string("com.apple.universalaccess");
        // SAFETY: both strings live across the call; a null third argument
        // is allowed ("doesn't matter whether the key exists").
        #[allow(unsafe_code)]
        unsafe {
            CFPreferencesGetAppBooleanValue(
                key.as_concrete_TypeRef(),
                app.as_concrete_TypeRef(),
                std::ptr::null_mut(),
            ) != 0
        }
    }
    #[cfg(target_os = "linux")]
    {
        // The desktop portal's Settings.Read, a read-only method that also
        // works inside Flatpak.
        let ask = || -> zbus::Result<bool> {
            use zbus::zvariant::{OwnedValue, Value};
            let bus = zbus::blocking::connection::Builder::session()?
                .method_timeout(std::time::Duration::from_secs(2))
                .build()?;
            let reply = bus.call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.Settings"),
                "Read",
                &("org.gnome.desktop.interface", "enable-animations"),
            )?;
            let v: OwnedValue = reply.body().deserialize()?;
            // Read wraps the value in a second variant.
            let mut v: &Value<'_> = &v;
            while let Value::Value(inner) = v {
                v = inner;
            }
            Ok(matches!(v, Value::Bool(false)))
        };
        ask().unwrap_or(false)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn windows_reduce_motion() -> bool {
    use ::windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let mut on = ::windows::core::BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION only reads the "Animation effects"
    // setting into the BOOL given; the flags ask for no change.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_ok() && !on.as_bool()
}

/// Hide Plugged's own window (`hwnd`), which stays open in the tray, or show
/// it again as it was.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn set_window_shown(hwnd: isize, shown: bool) {
    use ::windows::Win32::Foundation::HWND;
    use ::windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNA, ShowWindowAsync};
    let how = if shown { SW_SHOWNA } else { SW_HIDE };
    // SAFETY: shows or hides a window, by handle; one that has gone fails.
    let _ = unsafe { ShowWindowAsync(HWND(hwnd as *mut _), how) };
}

/// Open one of Windows' own programs, as a click in Explorer would: Task
/// Manager asks for its rights itself. `ShellExecuteW`.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn open_program(path: &std::path::Path) {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, w};
    let path = HSTRING::from(path);
    // SAFETY: strings that end in NUL and outlive the call.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
}

/// The signed-in user's Startup folder: Windows starts what's in it at
/// sign-in, and lists it under Settings › Apps › Startup.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn startup_folder() -> Option<std::path::PathBuf> {
    use ::windows::Win32::System::Com::CoTaskMemFree;
    use ::windows::Win32::UI::Shell::{FOLDERID_Startup, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    // SAFETY: looks up a folder's path; the string it returns is copied,
    // then freed the way the API asks.
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None).ok()?;
        let path = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        path.map(Into::into)
    }
}

/// Write a shortcut to `target` with `args` at `link`: one ordinary file,
/// what "Create shortcut" makes. Nothing in the registry changes.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn startup_shortcut(
    link: &std::path::Path,
    target: &std::path::Path,
    args: &str,
) -> Result<(), String> {
    use ::windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize, IPersistFile,
    };
    use ::windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use ::windows::core::{HSTRING, Interface};
    let make = || -> ::windows::core::Result<()> {
        // SAFETY: the shell's own shortcut object, used on this thread only;
        // every string outlives its call. Save writes the file at `link`.
        unsafe {
            let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            s.SetPath(&HSTRING::from(target))?;
            s.SetArguments(&HSTRING::from(args))?;
            if let Some(dir) = target.parent() {
                s.SetWorkingDirectory(&HSTRING::from(dir))?;
            }
            s.cast::<IPersistFile>()?.Save(&HSTRING::from(link), true)
        }
    };
    // SAFETY: COM is set up for this thread and, when that worked, taken
    // down again after `make` has let go of its objects.
    unsafe {
        let ready = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let made = make();
        if ready.is_ok() {
            CoUninitialize();
        }
        made.map_err(|e| e.message())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_without_failing() {
        let _ = super::reduce_motion();
    }

    #[cfg(windows)]
    #[test]
    fn makes_a_shortcut_file() {
        let dir = std::env::temp_dir().join(format!("plugged-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("Plugged.lnk");
        super::startup_shortcut(&link, &std::env::current_exe().unwrap(), "--tray").unwrap();
        let bytes = std::fs::read(&link).unwrap();
        // A shell link's header size and the arguments, in UTF-16.
        assert_eq!(&bytes[..4], &[0x4c, 0, 0, 0]);
        let args: Vec<u8> = "--tray".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(bytes.windows(args.len()).any(|w| w == args));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(super::startup_folder().is_some_and(|p| p.is_dir()));
    }
}
