// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon's menu (F06, DESIGN.md › Tray): a native menu on right
//! click, so it sits above the taskbar's overflow flyout like every other
//! tray menu. It lists the devices count, up to five issues (red or amber
//! dots), the devices connected last (blue dots for Bluetooth, green for
//! the rest), the MCP server (a green dot while an AI app uses it), and
//! Open, Scan, Settings and Quit. A left click opens the window.
//! `tray.rs` (Windows, macOS) and `tray_linux.rs` both build it from here.

use super::*;
use crate::theme::Dot;
use gpui::{AnyWindowHandle, Entity};

/// What the menu shows, read from the main window's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraySummary {
    /// A language change invalidates the native menu even if the counts stay the same.
    pub language: &'static str,
    pub devices: usize,
    /// (device ID, title, bad) of the issues worth a look (not Info),
    /// worst first. `bad`: broken (red); otherwise slower or worse (amber).
    pub issues: Vec<(String, String, bool)>,
    /// How many issues there are in all.
    pub issue_count: usize,
    /// (device ID, name, "19:55", Bluetooth) of the devices connected last.
    pub recent: Vec<(String, String, String, bool)>,
    /// (device ID, name) of the drives Safe eject can take out.
    pub drives: Vec<(String, String)>,
    /// Settings › AI agents: the MCP server may run.
    pub mcp_on: bool,
    /// The AI apps with a live `plugged mcp` session ("Claude Code").
    pub mcp_clients: Vec<String>,
}

/// What a menu item does.
#[derive(Clone, Debug, PartialEq)]
pub enum TrayCmd {
    Open,
    Scan,
    Settings,
    Issues,
    Select(String),
    /// Safe eject this drive (F33).
    Eject(String),
    Quit,
    /// Right click (macOS: click): refresh, then show the menu.
    ShowMenu,
    /// Settings › AI agents.
    McpSettings,
    /// End every live MCP session; its app starts a fresh one when it
    /// reconnects.
    RestartMcp,
    McpOn,
    McpOff,
}

/// What stands before a menu line: a coloured dot, one of Plugged's icons
/// (by name, drawn grey), or the app's own icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Dot(Dot),
    Icon(&'static str),
    App,
}

/// One line of the menu: text that does `cmd` (none: greyed out), with a
/// mark before it; or a separator.
pub enum Line {
    Item {
        text: String,
        cmd: Option<TrayCmd>,
        mark: Option<Mark>,
    },
    Separator,
}

fn item(text: impl Into<String>, cmd: Option<TrayCmd>, icon: &'static str) -> Line {
    Line::Item {
        text: text.into(),
        cmd,
        mark: Some(Mark::Icon(icon)),
    }
}

fn dotted(text: impl Into<String>, cmd: TrayCmd, dot: Dot) -> Line {
    Line::Item {
        text: text.into(),
        cmd: Some(cmd),
        mark: Some(Mark::Dot(dot)),
    }
}

/// A mark as a `size` × `size` RGBA image, for the native menu.
pub fn mark_image(mark: Mark, size: u32) -> Option<Vec<u8>> {
    match mark {
        Mark::Dot(d) => Some(d.image(size)),
        Mark::App => {
            let png = include_bytes!("../../../assets/brand/png/plugged-32.png");
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            Some(
                image::imageops::resize(&img, size, size, image::imageops::FilterType::Triangle)
                    .into_raw(),
            )
        }
        Mark::Icon(name) => {
            let svg = std::str::from_utf8(crate::assets::svg_bytes(name)?).ok()?;
            // The icons are drawn in black: give them the menu's grey.
            let svg = svg.replace("\"black\"", &format!("\"{}\"", Dot::ICON_STROKE));
            let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).ok()?;
            let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
            let scale = size as f32 / tree.size().width().max(1.0);
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            // tiny-skia keeps premultiplied alpha; menus want it straight.
            Some(
                pixmap
                    .pixels()
                    .iter()
                    .flat_map(|p| {
                        let c = p.demultiply();
                        [c.red(), c.green(), c.blue(), c.alpha()]
                    })
                    .collect(),
            )
        }
    }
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
            Line::Item {
                text: msg!("tray-devices", count = self.devices),
                cmd: None,
                mark: Some(Mark::App),
            },
            Line::Separator,
        ];
        if self.issues.is_empty() {
            l.push(item(tr("no-issues"), None, "check"));
        } else {
            l.push(item(
                msg!("tray-issues", count = self.issue_count),
                None,
                "warn",
            ));
            for (id, title, bad) in &self.issues {
                l.push(dotted(
                    short(title),
                    TrayCmd::Select(id.clone()),
                    if *bad { Dot::Red } else { Dot::Amber },
                ));
            }
            if self.issue_count > self.issues.len() {
                l.push(item(
                    msg!("tray-all-issues", count = self.issue_count),
                    Some(TrayCmd::Issues),
                    "chevron",
                ));
            }
        }
        if !self.recent.is_empty() {
            l.push(Line::Separator);
            l.push(item(tr("recently-connected"), None, "plug"));
            for (id, name, at, bluetooth) in &self.recent {
                l.push(dotted(
                    format!("{}  ·  {at}", short(name)),
                    TrayCmd::Select(id.clone()),
                    if *bluetooth { Dot::Blue } else { Dot::Green },
                ));
            }
        }
        if !self.drives.is_empty() {
            l.push(Line::Separator);
            l.push(item(tr("safe-eject"), None, "eject"));
            for (id, name) in &self.drives {
                l.push(item(short(name), Some(TrayCmd::Eject(id.clone())), "ssd"));
            }
        }
        l.push(Line::Separator);
        if !self.mcp_clients.is_empty() {
            l.push(dotted(
                tr("tray-mcp-running"),
                TrayCmd::McpSettings,
                Dot::Green,
            ));
            for c in &self.mcp_clients {
                l.push(item(msg!("tray-used-by", app = short(c)), None, "robot"));
            }
            l.push(item(
                tr("mcp-restart"),
                Some(TrayCmd::RestartMcp),
                "refresh",
            ));
        } else if self.mcp_on {
            l.push(item(
                tr("tray-mcp-waiting"),
                Some(TrayCmd::McpSettings),
                "robot",
            ));
        }
        // Running counts as on, even before Settings says so (a session
        // started with PLUGGED_MCP=on): never offer to turn on what runs.
        if self.mcp_on || !self.mcp_clients.is_empty() {
            l.push(item(tr("tray-mcp-off"), Some(TrayCmd::McpOff), "power"));
        } else {
            l.push(item(tr("tray-mcp-on"), Some(TrayCmd::McpOn), "power"));
        }
        l.extend([
            Line::Separator,
            item(tr("open-plugged"), Some(TrayCmd::Open), "maximise"),
            item(tr("scan-hardware"), Some(TrayCmd::Scan), "refresh"),
            item(tr("tray-settings"), Some(TrayCmd::Settings), "settings"),
            Line::Separator,
            item(tr("quit"), Some(TrayCmd::Quit), "close"),
        ]);
        l
    }
}

/// The `plugged mcp` sessions still running. Files left by a session that
/// ended without tidying up (its app killed it) are removed.
pub fn live_mcp_sessions() -> Vec<plugged_core::paths::McpSession> {
    let dir = plugged_core::paths::mcp_sessions_dir();
    plugged_core::paths::mcp_sessions()
        .into_iter()
        .filter(|s| {
            let alive = plugged_probe::process_alive(s.pid);
            if !alive && let Some(d) = &dir {
                let _ = std::fs::remove_file(d.join(format!("{}.json", s.pid)));
                let _ = std::fs::remove_file(d.join(format!("{}.stop", s.pid)));
            }
            alive
        })
        .collect()
}

/// Ask every live session to end at its next request.
pub fn end_mcp_sessions() {
    if let Some(d) = plugged_core::paths::mcp_sessions_dir() {
        for s in live_mcp_sessions() {
            let _ = std::fs::write(d.join(format!("{}.stop", s.pid)), "");
        }
    }
}

/// A session's app, for people ("an AI app" before its handshake).
pub fn client_name(s: &plugged_core::paths::McpSession) -> String {
    if s.client.trim().is_empty() {
        tr("an-ai-app").into()
    } else {
        s.client.clone()
    }
}

impl Main {
    /// Show what's current in the tray: its dot and its menu.
    pub(crate) fn refresh_tray(&self) {
        crate::tray::update(
            self.issues
                .iter()
                .any(|i| i.severity != plugged_core::Severity::Info),
            self.tray_summary(),
        );
    }

    /// The tray menu's contents, now.
    pub(crate) fn tray_summary(&self) -> TraySummary {
        let worth: Vec<&Issue> = self
            .issues
            .iter()
            .filter(|i| i.severity != plugged_core::Severity::Info)
            .collect();
        let bluetooth = |id: &str, detail: &str| {
            self.snap
                .as_ref()
                .and_then(|s| s.device(id))
                .map_or(detail.starts_with("Bluetooth"), |d| d.bus == Bus::Bluetooth)
        };
        TraySummary {
            language: plugged_core::i18n::MESSAGES.language(),
            devices: self
                .snap
                .as_ref()
                .map(|s| s.connected().count())
                .unwrap_or(0),
            issue_count: worth.len(),
            issues: worth
                .iter()
                .take(5)
                .map(|i| {
                    (
                        i.device.clone(),
                        i.title.clone(),
                        i.severity == plugged_core::Severity::Bad,
                    )
                })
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
                    (
                        e.device.clone(),
                        e.name.clone(),
                        format!("{h:02}:{mi:02}"),
                        bluetooth(&e.device, &e.detail),
                    )
                })
                .collect(),
            drives: self
                .snap
                .iter()
                .flat_map(|s| s.visible())
                .filter(|d| Self::can_eject(d))
                .map(|d| (d.id.clone(), d.name.clone()))
                .collect(),
            mcp_on: self.mcp,
            mcp_clients: live_mcp_sessions().iter().map(client_name).collect(),
        }
    }
}

/// Do what a menu item (or a left click: Open) asks.
pub fn run(cmd: TrayCmd, main: &Entity<Main>, main_window: AnyWindowHandle, cx: &mut App) {
    if cmd == TrayCmd::Quit {
        cx.quit();
        return;
    }
    // Ejecting answers with a notification; the window stays as it is.
    if let TrayCmd::Eject(id) = &cmd {
        main.update(cx, |m, cx| m.eject_device(id, true, cx));
        return;
    }
    // These work from the tray without bringing the window forward.
    if matches!(
        cmd,
        TrayCmd::ShowMenu | TrayCmd::RestartMcp | TrayCmd::McpOn | TrayCmd::McpOff
    ) {
        main.update(cx, |m, cx| {
            match cmd {
                TrayCmd::RestartMcp => end_mcp_sessions(),
                TrayCmd::McpOn => m.set_mcp(true, cx),
                // Off, and end what's running now, not at its next request.
                TrayCmd::McpOff => {
                    m.set_mcp(false, cx);
                    end_mcp_sessions();
                }
                _ => {}
            }
            m.refresh_tray();
        });
        if cmd == TrayCmd::ShowMenu {
            crate::tray::show_menu();
        }
        return;
    }
    let main = main.clone();
    let _ = main_window.update(cx, |_, window, cx| {
        // Scan runs without bringing the window forward.
        if cmd != TrayCmd::Scan {
            #[cfg(windows)]
            main.update(cx, |m, _| m.bring_forward(window));
            #[cfg(not(windows))]
            window.activate_window();
        }
        main.update(cx, |m, cx| {
            match cmd {
                TrayCmd::Scan => m.scan(cx),
                TrayCmd::Settings => m.open_settings(None, cx),
                TrayCmd::McpSettings => {
                    m.open_settings(Some(super::settings_view::Section::Agents), cx)
                }
                TrayCmd::Issues => {
                    m.tab = Tab::Issues;
                    if m.view == ViewMode::Board {
                        m.view = ViewMode::Cards;
                    }
                }
                TrayCmd::Select(id) => m.select(id, cx),
                TrayCmd::Open
                | TrayCmd::Eject(_)
                | TrayCmd::Quit
                | TrayCmd::ShowMenu
                | TrayCmd::RestartMcp
                | TrayCmd::McpOn
                | TrayCmd::McpOff => {}
            }
            cx.notify();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(s: &TraySummary) -> Vec<(String, Option<Dot>)> {
        s.lines()
            .into_iter()
            .filter_map(|l| match l {
                Line::Item { text, mark, .. } => Some((
                    text,
                    match mark {
                        Some(Mark::Dot(d)) => Some(d),
                        _ => None,
                    },
                )),
                Line::Separator => None,
            })
            .collect()
    }

    #[test]
    fn every_mark_draws() {
        let s = TraySummary {
            mcp_clients: vec!["Claude Code".into()],
            issues: vec![("a".into(), "b".into(), true)],
            issue_count: 9,
            recent: vec![("a".into(), "b".into(), "c".into(), false)],
            drives: vec![("a".into(), "b".into())],
            ..Default::default()
        };
        for l in s.lines() {
            if let Line::Item {
                mark: Some(m),
                text,
                ..
            } = l
            {
                let img = mark_image(m, 32).unwrap_or_default();
                assert_eq!(img.len(), 32 * 32 * 4, "{text}");
                assert!(img.chunks(4).any(|p| p[3] > 0), "{text} draws nothing");
            }
        }
    }

    #[test]
    fn menu_lines() {
        let mut s = TraySummary {
            language: "en",
            devices: 37,
            issues: vec![
                (
                    "usb:1".into(),
                    "Sound Blaster G3 reports a problem (code 10), a long title that runs on"
                        .into(),
                    true,
                ),
                (
                    "pci:2".into(),
                    "HP SSD EX900 1TB runs at PCIe 3.0 x1".into(),
                    false,
                ),
            ],
            issue_count: 6,
            recent: vec![(
                "bt:1".into(),
                "realme Buds Wireless 5 ANC".into(),
                "19:55".into(),
                true,
            )],
            drives: vec![("d".into(), "Samsung T7 (E:)".into())],
            mcp_on: true,
            mcp_clients: vec!["Claude Code".into()],
        };
        let l = labels(&s);
        assert_eq!(l[0].0, "Plugged · 37 devices");
        assert_eq!(l[1].0, "Issues · 6");
        assert!(l[2].0.ends_with('…') && l[2].0.chars().count() <= 60);
        assert_eq!(l[2].1, Some(Dot::Red));
        assert_eq!(l[3].1, Some(Dot::Amber));
        assert_eq!(l[4].0, "All 6 issues…");
        assert_eq!(
            l[6],
            (
                "realme Buds Wireless 5 ANC  ·  19:55".into(),
                Some(Dot::Blue)
            )
        );
        assert!(s.lines().iter().any(|l| matches!(l,
            Line::Item { text, cmd: Some(TrayCmd::Eject(id)), .. }
                if text == "Samsung T7 (E:)" && id == "d")));
        assert!(l.contains(&("MCP server · running".into(), Some(Dot::Green))));
        assert!(l.iter().any(|(t, _)| t == "Restart MCP server"));
        assert!(l.iter().any(|(t, _)| t == "Turn off MCP server"));
        assert_eq!(l.last().map(|(t, _)| t.as_str()), Some("Quit Plugged"));
        // Running while Settings says off: still "Turn off", never "Turn on".
        s.mcp_on = false;
        let l = labels(&s);
        assert!(l.iter().any(|(t, _)| t == "Turn off MCP server"));
        assert!(!l.iter().any(|(t, _)| t == "Turn on MCP server"));
        // Off, nothing connected: one line to turn it on.
        s.mcp_on = false;
        s.mcp_clients.clear();
        let l = labels(&s);
        assert!(l.iter().any(|(t, _)| t == "Turn on MCP server"));
        assert!(!l.iter().any(|(t, _)| t.starts_with("MCP server")));
    }
}
