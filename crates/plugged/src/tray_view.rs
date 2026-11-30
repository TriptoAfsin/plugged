// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon's menu (F06, DESIGN.md › Tray): a native menu on right
//! click, so it sits above the taskbar's overflow flyout like every other
//! tray menu. It lists the devices count, up to five issues, the devices
//! connected last, and Open, Scan, Settings and Quit. A left click opens
//! the window. `tray.rs` (Windows, macOS) and `tray_linux.rs` both build
//! it from here.

use super::*;
use gpui::{AnyWindowHandle, Entity};

/// What the menu shows, read from the main window's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraySummary {
    pub devices: usize,
    /// (device ID, title) of the issues worth a look (not Info), worst first.
    pub issues: Vec<(String, String)>,
    /// How many issues there are in all.
    pub issue_count: usize,
    /// (device ID, name, "19:55") of the devices connected last.
    pub recent: Vec<(String, String, String)>,
}

/// What a menu item does.
#[derive(Clone, Debug, PartialEq)]
pub enum TrayCmd {
    Open,
    Scan,
    Settings,
    Issues,
    Select(String),
    Quit,
}

/// One line of the menu: a label that does `cmd` (none: greyed out), or a
/// separator.
pub enum Line {
    Item(String, Option<TrayCmd>),
    Separator,
}

/// Native menus don't truncate: keep each line short.
fn short(s: &str) -> String {
    const MAX: usize = 56;
    if s.chars().count() <= MAX {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(MAX - 1).collect::<String>().trim_end()
        )
    }
}

impl TraySummary {
    pub fn lines(&self) -> Vec<Line> {
        let mut l = vec![
            Line::Item(
                format!(
                    "Plugged · {} device{}",
                    self.devices,
                    if self.devices == 1 { "" } else { "s" }
                ),
                None,
            ),
            Line::Separator,
        ];
        if self.issues.is_empty() {
            l.push(Line::Item("No issues".into(), None));
        } else {
            l.push(Line::Item(format!("Issues · {}", self.issue_count), None));
            for (id, title) in &self.issues {
                l.push(Line::Item(
                    format!("    {}", short(title)),
                    Some(TrayCmd::Select(id.clone())),
                ));
            }
            if self.issue_count > self.issues.len() {
                l.push(Line::Item(
                    format!("    All {} issues…", self.issue_count),
                    Some(TrayCmd::Issues),
                ));
            }
        }
        if !self.recent.is_empty() {
            l.push(Line::Separator);
            l.push(Line::Item("Recently connected".into(), None));
            for (id, name, at) in &self.recent {
                l.push(Line::Item(
                    format!("    {}  ·  {at}", short(name)),
                    Some(TrayCmd::Select(id.clone())),
                ));
            }
        }
        l.extend([
            Line::Separator,
            Line::Item("Open Plugged".into(), Some(TrayCmd::Open)),
            Line::Item("Scan for hardware changes".into(), Some(TrayCmd::Scan)),
            Line::Item("Settings…".into(), Some(TrayCmd::Settings)),
            Line::Separator,
            Line::Item("Quit Plugged".into(), Some(TrayCmd::Quit)),
        ]);
        l
    }
}

impl Main {
    /// The tray menu's contents, now.
    pub(crate) fn tray_summary(&self) -> TraySummary {
        let worth: Vec<&Issue> = self
            .issues
            .iter()
            .filter(|i| i.severity != plugged_core::Severity::Info)
            .collect();
        TraySummary {
            devices: self
                .snap
                .as_ref()
                .map(|s| s.connected().count())
                .unwrap_or(0),
            issue_count: worth.len(),
            issues: worth
                .iter()
                .take(5)
                .map(|i| (i.device.clone(), i.title.clone()))
                .collect(),
            recent: self
                .history
                .events
                .iter()
                .rev()
                .filter(|e| e.kind == EventKind::Connected)
                .take(3)
                .map(|e| {
                    let (_, _, _, h, mi) = plugged_core::events::civil(e.at, self.utc_offset);
                    (e.device.clone(), e.name.clone(), format!("{h:02}:{mi:02}"))
                })
                .collect(),
        }
    }
}

/// Do what a menu item (or a left click: Open) asks.
pub fn run(cmd: TrayCmd, main: &Entity<Main>, main_window: AnyWindowHandle, cx: &mut App) {
    if cmd == TrayCmd::Quit {
        cx.quit();
        return;
    }
    let main = main.clone();
    let _ = main_window.update(cx, |_, window, cx| {
        // Scan runs without bringing the window forward.
        if cmd != TrayCmd::Scan {
            window.activate_window();
        }
        main.update(cx, |m, cx| {
            match cmd {
                TrayCmd::Scan => m.scan(cx),
                TrayCmd::Settings => m.open_settings(None, cx),
                TrayCmd::Issues => m.tab = Tab::Issues,
                TrayCmd::Select(id) => m.select(id, cx),
                TrayCmd::Open | TrayCmd::Quit => {}
            }
            cx.notify();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_lines() {
        let s = TraySummary {
            devices: 37,
            issues: vec![(
                "usb:1".into(),
                "Sound Blaster G3 reports a problem (code 10), a long title that runs on".into(),
            )],
            issue_count: 6,
            recent: vec![(
                "bt:1".into(),
                "realme Buds Wireless 5 ANC".into(),
                "19:55".into(),
            )],
        };
        let labels: Vec<String> = s
            .lines()
            .into_iter()
            .filter_map(|l| match l {
                Line::Item(t, _) => Some(t),
                Line::Separator => None,
            })
            .collect();
        assert_eq!(labels[0], "Plugged · 37 devices");
        assert_eq!(labels[1], "Issues · 6");
        assert!(labels[2].ends_with('…') && labels[2].chars().count() <= 60);
        assert_eq!(labels[3], "    All 6 issues…");
        assert_eq!(labels[5], "    realme Buds Wireless 5 ANC  ·  19:55");
        assert_eq!(labels.last().map(String::as_str), Some("Quit Plugged"));
    }
}
