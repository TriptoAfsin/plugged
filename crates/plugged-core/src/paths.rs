// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where Plugged keeps its settings, shared by the app and the `plugged`
//! command (which reads Settings › AI agents before serving MCP). Only
//! environment variables: no OS calls.

use std::path::PathBuf;

/// The app's ID, as macOS names its folder.
pub const APP_ID: &str = "io.github.TriptoAfsin.Plugged";

/// The folder: %APPDATA%\Plugged, ~/Library/Application Support/<id>, or
/// $XDG_CONFIG_HOME/plugged (~/.config/plugged).
pub fn settings_dir() -> Option<PathBuf> {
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
    settings_dir()
        .map(|d| d.join("settings.json"))
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("mcp").and_then(serde_json::Value::as_bool))
        .unwrap_or(false)
}
