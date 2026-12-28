// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where Plugged keeps its settings, shared by the app and the `plugged`
//! command (which reads Settings › AI agents before serving MCP). Only
//! environment variables: no OS calls.

use std::path::{Path, PathBuf};

/// The app's ID, as macOS names its folder.
pub const APP_ID: &str = "io.github.TriptoAfsin.Plugged";

/// The portable build's own folder for settings, beside `plugged.exe`.
const PORTABLE_DATA: &str = "data";

/// Where Plugged keeps its settings: the portable zip's own `data` folder
/// once the app has made it (F64), otherwise the user's folder.
pub fn settings_dir() -> Option<PathBuf> {
    if let Some(data) = portable_data().filter(|d| d.is_dir()) {
        return Some(data.to_path_buf());
    }
    user_dir()
}

/// The unpacked portable zip's `data` folder, whether or not it's there yet.
/// Worked out once.
fn portable_data() -> Option<&'static Path> {
    static DATA: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        if !cfg!(windows) {
            return None;
        }
        let exe = std::env::current_exe().ok()?;
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
        portable_root(&exe, local.as_deref()).map(|r| r.join(PORTABLE_DATA))
    })
    .as_deref()
}

/// The folder a portable zip was unpacked to, from the app's or the
/// command's path. `None` for copies something else manages and replaces as
/// a whole, which keep their settings in the user's folder: the installer's,
/// Scoop's, and `install.ps1`'s (under %LOCALAPPDATA%\Programs).
fn portable_root(exe: &Path, local_appdata: Option<&Path>) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let root = if dir.file_name().is_some_and(|n| n == "bin") {
        dir.parent()?
    } else {
        dir
    };
    let has = |f: &str| root.join(f).is_file();
    let unpacked =
        has("plugged.exe") && root.join("bin").join("plugged.exe").is_file() && has("LICENSE.txt");
    // Inno Setup's uninstaller; Scoop's two records of what it installed.
    let managed = has("unins000.exe") || has("install.json") || has("manifest.json");
    let scripted = local_appdata.is_some_and(|l| root.starts_with(l.join("Programs")));
    (unpacked && !managed && !scripted).then(|| root.to_path_buf())
}

/// Give a portable copy its own settings folder, the first time the app
/// opens: made beside the exe, with a copy of the settings and log this user
/// already had. Those stay where they were, for any other copy of Plugged. A
/// folder that can't be written (a read-only drive) keeps the user's folder.
pub fn set_up_portable() {
    if let Some(data) = portable_data() {
        make_portable(data, user_dir().as_deref());
    }
}

fn make_portable(data: &Path, from: Option<&Path>) {
    if data.is_dir() {
        return;
    }
    // Filled under another name first, so a copy cut short is never used.
    let part = data.with_extension("part");
    let filled = std::fs::create_dir_all(&part).and_then(|()| {
        for f in ["settings.json", "events.json"] {
            if let Some(old) = from.map(|d| d.join(f)).filter(|p| p.is_file()) {
                std::fs::copy(old, part.join(f))?;
            }
        }
        std::fs::rename(&part, data)
    });
    if filled.is_err() {
        let _ = std::fs::remove_dir_all(&part);
    }
}

/// The user's folder: %APPDATA%\Plugged, ~/Library/Application Support/<id>,
/// or $XDG_CONFIG_HOME/plugged (~/.config/plugged).
fn user_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Plugged"))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library/Application Support")
                .join(APP_ID)
        })
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|d| d.join("plugged"))
    }
}

/// A running `plugged mcp`, as it describes itself in
/// `<settings>/mcp-sessions/<pid>.json`. A `<pid>.stop` file beside it asks
/// it to end at its next request (the tray's End AI sessions).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpSession {
    pub pid: u32,
    /// The AI app, from its handshake ("Claude Code"); empty before it.
    pub client: String,
    /// Unix seconds.
    pub started: u64,
}

pub fn mcp_sessions_dir() -> Option<PathBuf> {
    settings_dir().map(|d| d.join("mcp-sessions"))
}

/// Every session file, alive or not; the caller checks the process.
pub fn mcp_sessions() -> Vec<McpSession> {
    let Some(dir) = mcp_sessions_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect()
}

/// Whether the user turned on the MCP server (Settings › AI agents). Off
/// unless settings.json says `"mcp": true`. `PLUGGED_MCP=on` turns it on for
/// one run (tests, or a client set up by someone who manages the machine).
pub fn mcp_enabled() -> bool {
    if std::env::var("PLUGGED_MCP").is_ok_and(|v| matches!(v.as_str(), "on" | "1" | "true")) {
        return true;
    }
    settings()
        .and_then(|v| v.get("mcp").and_then(serde_json::Value::as_bool))
        .unwrap_or(false)
}

/// Read the desktop settings needed by terminal commands without changing them.
pub fn settings() -> Option<serde_json::Value> {
    let path = settings_dir()?.join("settings.json");
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder laid out like the unpacked zip.
    fn unpacked(name: &str) -> std::io::Result<PathBuf> {
        let base =
            std::env::temp_dir().join(format!("plugged-paths-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("Plugged");
        std::fs::create_dir_all(root.join("bin"))?;
        for f in ["plugged.exe", "bin/plugged.exe", "LICENSE.txt"] {
            std::fs::write(root.join(f), b"")?;
        }
        Ok(root)
    }

    #[test]
    fn only_a_portable_copy_nobody_manages() -> std::io::Result<()> {
        let root = unpacked("layout")?;
        let app = root.join("plugged.exe");
        // The app and the command agree on the folder.
        assert_eq!(portable_root(&app, None), Some(root.clone()));
        assert_eq!(
            portable_root(&root.join("bin/plugged.exe"), None),
            Some(root.clone())
        );
        for managed in ["unins000.exe", "manifest.json", "install.json"] {
            std::fs::write(root.join(managed), b"")?;
            assert_eq!(portable_root(&app, None), None, "{managed}");
            std::fs::remove_file(root.join(managed))?;
        }
        // install.ps1's place.
        let local = unpacked("local")?;
        let inside = local.join("Programs").join("Plugged-portable");
        std::fs::create_dir_all(inside.join("bin"))?;
        for f in ["plugged.exe", "bin/plugged.exe", "LICENSE.txt"] {
            std::fs::write(inside.join(f), b"")?;
        }
        let exe = inside.join("plugged.exe");
        assert_eq!(portable_root(&exe, Some(&local)), None);
        assert!(portable_root(&exe, None).is_some());
        // A build in target\.
        std::fs::remove_file(root.join("LICENSE.txt"))?;
        assert_eq!(portable_root(&app, None), None);
        for r in [&root, &local] {
            if let Some(base) = r.parent() {
                std::fs::remove_dir_all(base)?;
            }
        }
        Ok(())
    }

    #[test]
    fn first_run_copies_the_settings_once() -> std::io::Result<()> {
        let root = unpacked("copy")?;
        let user = root.join("user");
        std::fs::create_dir_all(&user)?;
        std::fs::write(user.join("settings.json"), "old")?;
        let data = root.join(PORTABLE_DATA);
        make_portable(&data, Some(&user));
        let read = |d: &Path| std::fs::read_to_string(d.join("settings.json"));
        assert_eq!(read(&data)?, "old");
        assert_eq!(read(&user)?, "old");
        // From then on it's the portable copy's own.
        std::fs::write(data.join("settings.json"), "new")?;
        make_portable(&data, Some(&user));
        assert_eq!(read(&data)?, "new");
        assert!(!data.with_extension("part").exists());
        if let Some(base) = root.parent() {
            std::fs::remove_dir_all(base)?;
        }
        Ok(())
    }
}
