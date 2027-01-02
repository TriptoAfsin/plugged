// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings › Startup › Start when I sign in (F61): one file of Plugged's
//! own in the place the system starts apps from. Off unless turned on, and
//! turning it off deletes the file. It starts hidden, in the tray.
//!
//! - Windows: `Plugged.lnk` in the user's Startup folder (no registry); the
//!   Store's copy has a startup task in its package instead
//! - macOS: `~/Library/LaunchAgents/<app ID>.plist`
//! - Linux: `~/.config/autostart/<app ID>.desktop`

use std::path::{Path, PathBuf};

/// Start without showing the window.
pub const TRAY_ARG: &str = "--tray";

/// The Store's copy can't write to the Startup folder (its files are kept
/// apart from the system's): Windows starts it from its package.
#[cfg(windows)]
pub fn packaged() -> bool {
    crate::update::Channel::current() == crate::update::Channel::Store
}

/// Whether Windows started the Store's copy at sign-in: it takes no `--tray`.
pub fn started_at_sign_in() -> bool {
    #[cfg(windows)]
    {
        packaged() && plugged_probe::startup_task::started_by_it()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Whether this copy can offer it: Flatpak's can't write there (its files
/// are kept apart from the system's).
pub fn available() -> bool {
    #[cfg(windows)]
    if packaged() {
        return plugged_probe::startup_task::state().is_some();
    }
    crate::update::Channel::current().checks() && file().is_some()
}

fn file() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        Some(plugged_probe::desktop::startup_folder()?.join("Plugged.lnk"))
    }
    #[cfg(target_os = "macos")]
    {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        Some(home.join(format!("Library/LaunchAgents/{}.plist", crate::APP_ID)))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
        Some(config.join(format!("autostart/{}.desktop", crate::APP_ID)))
    }
}

/// What to start: the AppImage file itself, not the copy it runs from.
fn program() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(p) = std::env::var_os("APPIMAGE") {
        return Some(p.into());
    }
    std::env::current_exe().ok()
}

pub fn is_on() -> bool {
    #[cfg(windows)]
    if packaged() {
        use plugged_probe::startup_task::{State, state};
        return state() == Some(State::On);
    }
    file().is_some_and(|f| f.exists())
}

/// Turn it on or off. Blocks on the disk: call it off the UI thread.
pub fn set(on: bool) -> Result<(), String> {
    #[cfg(windows)]
    if packaged() {
        use plugged_probe::startup_task::{State, set};
        return match set(on)? {
            State::Blocked if on => Err(plugged_core::i18n::tr("startup-blocked").into()),
            _ => Ok(()),
        };
    }
    let f = file().ok_or("no startup folder")?;
    if !on {
        return match std::fs::remove_file(&f) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let exe = program().ok_or("no program path")?;
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    write(&f, &exe)
}

#[cfg(windows)]
fn write(f: &Path, exe: &Path) -> Result<(), String> {
    plugged_probe::desktop::startup_shortcut(f, exe, TRAY_ARG)
}

#[cfg(not(windows))]
fn write(f: &Path, exe: &Path) -> Result<(), String> {
    let exe = exe.to_str().ok_or("the program's path isn't text")?;
    #[cfg(target_os = "macos")]
    let text = launch_agent(exe);
    #[cfg(not(target_os = "macos"))]
    let text = desktop_entry(exe);
    std::fs::write(f, text).map_err(|e| e.to_string())
}

/// A launchd agent that runs `exe --tray` once at sign-in.
#[cfg(any(target_os = "macos", test))]
fn launch_agent(exe: &str) -> String {
    let exe = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{}</string>
  <key>ProgramArguments</key><array><string>{exe}</string><string>{TRAY_ARG}</string></array>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#,
        crate::APP_ID
    )
}

/// An autostart entry that runs `exe --tray`. The path is quoted the way
/// the Desktop Entry Specification asks: its Exec quoting, then the
/// string's own backslashes; `%` starts a field code, so it's doubled.
/// TryExec, a plain string, has the desktop skip the entry once Plugged is
/// uninstalled.
#[cfg(any(not(any(windows, target_os = "macos")), test))]
fn desktop_entry(exe: &str) -> String {
    let mut quoted = String::new();
    for c in exe.chars() {
        match c {
            '\\' => quoted.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str(r"\\");
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            // A line break would end the key.
            c if c.is_control() => {}
            c => quoted.push(c),
        }
    }
    let plain: String = exe.chars().filter(|c| !c.is_control()).collect();
    let plain = plain.replace('\\', r"\\");
    format!(
        "[Desktop Entry]\nType=Application\nName=Plugged\nTryExec={plain}\nExec=\"{quoted}\" {TRAY_ARG}\nIcon={}\nX-GNOME-Autostart-enabled=true\n",
        crate::APP_ID
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_cant_add_anything_to_the_entry() {
        let e = desktop_entry("/home/a b/50% \"x\" $HOME/plugged\nHidden=true");
        assert_eq!(
            e.lines().find(|l| l.starts_with("Exec=")),
            Some(r#"Exec="/home/a b/50%% \\"x\\" \\$HOME/pluggedHidden=true" --tray"#)
        );
        assert!(
            e.lines()
                .any(|l| l == r#"TryExec=/home/a b/50% "x" $HOME/pluggedHidden=true"#)
        );
        assert!(desktop_entry(r"/a\b").contains("TryExec=/a\\\\b\n"));
        assert!(!e.lines().any(|l| l == "Hidden=true"));
        let p = launch_agent("/Applications/<A&B>.app/x");
        assert!(p.contains("<string>/Applications/&lt;A&amp;B&gt;.app/x</string>"));
        assert!(p.contains("<string>--tray</string>"));
    }
}
