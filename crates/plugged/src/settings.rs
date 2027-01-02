// SPDX-License-Identifier: AGPL-3.0-or-later

//! What Plugged remembers between runs: where its window was, the Board
//! view's mode, where the user says devices are plugged in and the update
//! check. Kept in a small JSON file in the per-user app data folder
//! (SPECIFICATION.md §7), with the 30-day event log beside it.

use gpui::{App, Bounds, DisplayId, Window, WindowBounds, px, size};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximized: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub window: Option<WindowPlace>,
    /// Where the user says devices are plugged in, by port (or device) ID.
    #[serde(default)]
    pub placements: std::collections::BTreeMap<String, plugged_core::Placement>,
    /// The Board view's last mode: "lanes", "placement" or "drawing".
    #[serde(default)]
    pub board_mode: Option<String>,
    /// About › Check for updates once a day. On unless turned off.
    #[serde(default = "yes")]
    pub update_check: bool,
    /// When the last update check got an answer (Unix seconds), so a restart
    /// doesn't ask again the same day.
    #[serde(default)]
    pub update_checked_at: u64,
    /// What that check found, shown until the next one.
    #[serde(default)]
    pub latest: Option<crate::update::Release>,
    /// Settings › Updates › Install updates automatically: a new version the
    /// check finds downloads in the background and installs when Plugged
    /// quits (install.rs). On unless turned off.
    #[serde(default = "yes")]
    pub update_install: bool,
    /// A version the user said Skip to: its title bar pill stays hidden.
    #[serde(default)]
    pub skipped_update: Option<String>,
    /// "dark" or "light"; none follows the system.
    #[serde(default)]
    pub theme: Option<String>,
    /// A bundled language tag. None follows the system's display language.
    #[serde(default)]
    pub language: Option<String>,
    /// The accent colour's key ("blue", "violet"…); none is blue.
    #[serde(default)]
    pub accent: Option<String>,
    /// Settings › Appearance › UI scale, in percent; none is 100.
    #[serde(default)]
    pub ui_scale: Option<u16>,
    /// Settings › AI agents: `plugged mcp` serves AI apps. Off by default;
    /// the command reads this key itself (plugged_core::paths).
    #[serde(default)]
    pub mcp: bool,
    /// The Search online engine, by name.
    #[serde(default)]
    pub engine: Option<String>,
    /// The detail panel is hidden.
    #[serde(default)]
    pub panel_hidden: bool,
    /// Names the user gave devices, by device ID (F42). Kept here only.
    #[serde(default)]
    pub names: std::collections::BTreeMap<String, String>,
    /// The Fleet folder (F44), and whether this computer puts its report there.
    #[serde(default)]
    pub fleet_dir: Option<String>,
    #[serde(default)]
    pub fleet_share: bool,
    /// System notifications for dropouts and new problems (F31).
    #[serde(default = "yes")]
    pub notifications: bool,
    /// No notifications between these times, in minutes since midnight
    /// (F31). From 22:00 to 08:00 unless changed.
    #[serde(default)]
    pub quiet: bool,
    #[serde(default = "quiet_from")]
    pub quiet_from: u16,
    #[serde(default = "quiet_to")]
    pub quiet_to: u16,
    /// Settings › Appearance › Animations: on or off; none follows the
    /// system (DESIGN.md › Motion).
    #[serde(default)]
    pub animations: Option<bool>,
    /// Settings › Appearance › Density (F62): "dense" or "standard"; none
    /// is compact.
    #[serde(default)]
    pub density: Option<String>,
    /// The cards' USB ports under a heading for each place (F03). On unless
    /// turned off.
    #[serde(default = "yes")]
    pub group_ports: bool,
    /// Save the event log (F30, F43). On unless turned off.
    #[serde(default = "yes")]
    pub keep_history: bool,
    /// Show virtual and software devices too (F54).
    #[serde(default)]
    pub show_hidden: bool,
    /// Settings › Live stats (F66): the strip in the Windows taskbar.
    #[serde(default)]
    pub live_stats: plugged_core::stats::Options,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            window: None,
            placements: Default::default(),
            board_mode: None,
            update_check: true,
            update_install: true,
            update_checked_at: 0,
            latest: None,
            skipped_update: None,
            theme: None,
            language: None,
            accent: None,
            ui_scale: None,
            mcp: false,
            engine: None,
            panel_hidden: false,
            names: Default::default(),
            fleet_dir: None,
            fleet_share: false,
            notifications: true,
            show_hidden: false,
            live_stats: Default::default(),
            quiet: false,
            quiet_from: quiet_from(),
            quiet_to: quiet_to(),
            animations: None,
            density: None,
            group_ports: true,
            keep_history: true,
        }
    }
}

fn yes() -> bool {
    true
}

fn quiet_from() -> u16 {
    22 * 60
}

fn quiet_to() -> u16 {
    8 * 60
}

/// Whether `now` (minutes since midnight) is in quiet hours `from`–`to`,
/// which may run past midnight. The same time twice is no quiet hours.
pub fn is_quiet(now: u16, from: u16, to: u16) -> bool {
    if from <= to {
        (from..to).contains(&now)
    } else {
        now >= from || now < to
    }
}

/// Settings › Appearance › UI scale's steps, in percent (DESIGN.md › UI
/// scale). 100 is the default.
pub const UI_SCALES: [u16; 6] = [90, 100, 110, 125, 140, 150];

/// A saved or asked-for UI scale, if it's one of the steps; else 100.
pub fn ui_scale(percent: Option<u16>) -> u16 {
    percent.filter(|p| UI_SCALES.contains(p)).unwrap_or(100)
}

/// The per-user folder: %APPDATA%\Plugged, ~/Library/Application
/// Support/<id>, or $XDG_CONFIG_HOME/plugged.
pub fn dir() -> Option<PathBuf> {
    // Shared with the `plugged` command, which reads the MCP switch.
    plugged_core::paths::settings_dir()
}

fn file() -> Option<PathBuf> {
    dir().map(|d| d.join("settings.json"))
}

pub fn load() -> Settings {
    file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Load, change and save the file, one change at a time: two changes made
/// at once (a window move and a placement) can't undo each other. Blocks on
/// the disk: call it off the UI thread.
pub fn change(f: impl FnOnce(&mut Settings)) {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = load();
    f(&mut s);
    save(&s);
}

fn save(s: &Settings) {
    let Some(f) = file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(text) = serde_json::to_string_pretty(s) {
        // Write beside it, then rename: a crash mid-write can't leave half a file.
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

/// The event log and dropouts (F05, F30), kept beside the settings in
/// `events.json`.
fn history_file() -> Option<PathBuf> {
    dir().map(|d| d.join("events.json"))
}

pub fn load_history() -> plugged_core::History {
    history_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Save the event log (write beside it, then rename). Blocks on the disk:
/// call it off the UI thread. Saves run one at a time, so an older copy
/// can't land after a newer one.
pub fn save_history(h: &plugged_core::History) {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(f) = history_file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(text) = serde_json::to_string(h) {
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &f);
        }
    }
}

/// The window's place to save: its normal bounds (also while maximised)
/// and whether it's maximised.
pub fn place(window: &Window) -> WindowPlace {
    let (b, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(b) | WindowBounds::Fullscreen(b) => (b, false),
        WindowBounds::Maximized(b) => (b, true),
    };
    WindowPlace {
        x: f32::from(b.origin.x),
        y: f32::from(b.origin.y),
        w: f32::from(b.size.width),
        h: f32::from(b.size.height),
        maximized,
    }
}

/// Where to open the window: the saved place, if enough of its title bar is
/// still on a screen to grab (a monitor may have gone since).
pub fn restore(p: WindowPlace, cx: &App) -> Option<(WindowBounds, Option<DisplayId>)> {
    if !(p.x.is_finite() && p.y.is_finite() && p.w >= 400.0 && p.h >= 300.0) {
        return None;
    }
    // A window saved smaller than today's minimum opens at the minimum.
    let (w, h) = (p.w.max(crate::MIN_W), p.h.max(crate::MIN_H));
    let b = Bounds::new(gpui::point(px(p.x), px(p.y)), size(px(w), px(h)));
    let title = Bounds::new(b.origin, size(b.size.width, px(40.0)));
    let displays = cx.displays();
    let display = displays
        .iter()
        .find(|d| d.bounds().contains(&b.center()))
        .or_else(|| {
            displays.iter().find(|d| {
                let o = d.bounds().intersect(&title);
                f32::from(o.size.width) >= 120.0 && f32::from(o.size.height) >= 20.0
            })
        })?;
    let bounds = if p.maximized {
        WindowBounds::Maximized(b)
    } else {
        WindowBounds::Windowed(b)
    };
    Some((bounds, Some(display.id())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_hours_run_past_midnight() {
        let h = |h: u16| h * 60;
        assert!(is_quiet(h(23), h(22), h(8)));
        assert!(is_quiet(h(0), h(22), h(8)));
        assert!(!is_quiet(h(8), h(22), h(8)));
        assert!(!is_quiet(h(12), h(22), h(8)));
        assert!(is_quiet(h(13), h(12), h(14)));
        assert!(!is_quiet(h(14), h(12), h(14)));
        assert!(!is_quiet(h(9), h(9), h(9)));
    }

    #[test]
    fn older_settings_get_the_defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s, Settings::default());
        assert!(s.keep_history && !s.quiet && s.animations.is_none());
    }

    #[test]
    fn round_trips() {
        let s = Settings {
            language: Some("en".into()),
            window: Some(WindowPlace {
                x: 10.0,
                y: 20.0,
                w: 1080.0,
                h: 680.0,
                maximized: false,
            }),
            ..Default::default()
        };
        let text = serde_json::to_string(&s).unwrap_or_default();
        assert_eq!(serde_json::from_str::<Settings>(&text).ok(), Some(s));
        assert_eq!(
            serde_json::from_str::<Settings>("{}").ok(),
            Some(Settings::default())
        );
    }

    #[test]
    fn ui_scale_is_a_step() {
        assert_eq!(ui_scale(None), 100);
        assert_eq!(ui_scale(Some(125)), 125);
        assert_eq!(ui_scale(Some(130)), 100);
        assert_eq!(ui_scale(Some(0)), 100);
    }
}
