// SPDX-License-Identifier: AGPL-3.0-or-later

//! The main window (DESIGN.md § Layout): title bar with tabs, KPI strip,
//! cards / table / issues, detail panel, status bar.

use crate::assets::icon;
use crate::scrollbar::Bar;
use crate::state::{self, Card, Level, Tab};
use crate::theme::{Mode, Theme};
use crate::ui::{self, Moves, Press, menu_in, settle};
use gpui::{Animation, AnimationExt, ElementId};
use gpui::{
    AnyElement, AnyView, App, AppContext, ClickEvent, ClipboardItem, Context, FocusHandle,
    Focusable, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
    WindowAppearance, WindowControlArea, actions, div, prelude::FluentBuilder, px, svg,
};
use plugged_core::{
    Bus, Device, DropoutTracker, Event, EventKind, History, Issue, Snapshot,
    i18n::{self, tr},
    issues, msg,
};
use std::time::Duration;

actions!(
    plugged,
    [
        Scan,
        ShowCards,
        ShowTable,
        ShowBoard,
        ToggleTheme,
        ClearSelection,
        CopyId,
        CopyDetails,
        SearchOnline,
        FocusFind,
        ClearFind,
        FindBackspace,
        FindPaste,
        FindDeleteWord,
        SelectNext,
        SelectPrev,
        OpenSettings,
        OpenPalette,
        PaletteUp,
        PaletteDown,
        PaletteRun,
        PaletteClose,
        PaletteBackspace,
        ShowTree,
        RenameDone,
        RenameCancel,
        RenameBackspace,
        Quit,
        ShowAbout,
        TogglePanel,
        GoBack,
        GoForward,
        FocusNext,
        FocusPrev
    ]
);

/// A shortcut as this system writes it: "Ctrl+Shift+G", or "⇧⌘G" on macOS.
fn keys(s: &str) -> String {
    if cfg!(target_os = "macos") {
        s.replace("Ctrl+Shift+", "⇧⌘").replace("Ctrl+", "⌘")
    } else {
        s.to_string()
    }
}

/// The filter chips beside the find box. Connection chips widen each other
/// (USB or SATA); state chips narrow the result (and slow).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Filter {
    Usb,
    UsbC,
    Pcie,
    Nvme,
    Sata,
    Bluetooth,
    Display,
    Memory,
    System,
    Slow,
    Problems,
    /// Free ports and slots instead of devices.
    Free,
}

impl Filter {
    const CONNECTION: [Filter; 9] = [
        Filter::Usb,
        Filter::UsbC,
        Filter::Pcie,
        Filter::Nvme,
        Filter::Sata,
        Filter::Bluetooth,
        Filter::Display,
        Filter::Memory,
        Filter::System,
    ];
    const STATE: [Filter; 2] = [Filter::Slow, Filter::Problems];
    const EMPTY: [Filter; 1] = [Filter::Free];

    fn label(self) -> &'static str {
        match self {
            Filter::Usb => "USB",
            Filter::UsbC => "USB-C",
            Filter::Pcie => "PCIe",
            Filter::Nvme => "NVMe",
            Filter::Sata => "SATA",
            Filter::Bluetooth => "Bluetooth",
            Filter::Display => tr("display"),
            Filter::Memory => tr("memory"),
            Filter::System => tr("system"),
            Filter::Slow => tr("slow"),
            Filter::Problems => tr("problems"),
            Filter::Free => tr("free-ports"),
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Filter::Usb => tr("filter-usb"),
            Filter::UsbC => tr("filter-usbc"),
            Filter::Pcie => tr("filter-pcie"),
            Filter::Nvme => tr("filter-nvme"),
            Filter::Sata => tr("filter-sata"),
            Filter::Bluetooth => tr("filter-bluetooth"),
            Filter::Display => tr("filter-display"),
            Filter::Memory => tr("filter-memory"),
            Filter::System => tr("filter-system"),
            Filter::Slow => tr("filter-slow"),
            Filter::Problems => tr("filter-problems"),
            Filter::Free => tr("filter-free"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Filter::Usb => "usb",
            Filter::UsbC => "usbc",
            Filter::Pcie => "pcie",
            Filter::Nvme => "nvme",
            Filter::Sata => "sata",
            Filter::Bluetooth => "bluetooth",
            Filter::Display => "monitor",
            Filter::Memory => "ram",
            Filter::System => "cpu",
            Filter::Slow => "bolt",
            Filter::Problems => "warn",
            Filter::Free => "plug",
        }
    }

    fn test(self, d: &Device, snap: &Snapshot, issues: &[Issue]) -> bool {
        let port = d.port.as_deref().and_then(|p| snap.port(p));
        match self {
            Filter::Usb => d.bus == Bus::Usb,
            Filter::UsbC => port.is_some_and(|p| p.kind == plugged_core::PortKind::UsbC),
            Filter::Pcie => {
                d.bus == Bus::Pcie
                    || matches!(d.running, Some(plugged_core::Speed::Pcie { .. }))
                    || port.is_some_and(|p| p.kind == plugged_core::PortKind::PcieSlot)
            }
            Filter::Nvme => d.bus_label.contains("NVMe"),
            Filter::Sata => d.bus_label.contains("SATA"),
            Filter::Bluetooth => d.bus == Bus::Bluetooth,
            Filter::Display => matches!(
                d.kind,
                plugged_core::Kind::Monitor | plugged_core::Kind::Graphics
            ),
            Filter::Memory => d.bus == Bus::Memory,
            Filter::System => d.bus == Bus::System,
            Filter::Slow => d.is_slow(),
            Filter::Problems => {
                !d.has_driver
                    || d.problem != 0
                    || issues.iter().any(|i| {
                        // Info items (a 5 GbE card on a 1 Gbps router) aren't problems.
                        i.device == d.id
                            && i.kind != plugged_core::IssueKind::Speed
                            && i.severity != plugged_core::Severity::Info
                    })
            }
            Filter::Free => false,
        }
    }
}

/// The monospace face each system ships.
const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(windows) {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};
const PANEL_W: f32 = 290.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    Cards,
    Table,
    Board,
    /// Controller › port › device (F56).
    Tree,
}

/// The Board view's three ways of looking at the board.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BoardMode {
    Lanes,
    Placement,
    Drawing,
}

impl BoardMode {
    fn key(self) -> &'static str {
        match self {
            BoardMode::Lanes => "lanes",
            BoardMode::Placement => "placement",
            BoardMode::Drawing => "drawing",
        }
    }

    fn from_key(k: &str) -> Self {
        match k {
            "placement" => BoardMode::Placement,
            "drawing" => BoardMode::Drawing,
            _ => BoardMode::Lanes,
        }
    }
}

#[path = "board_view.rs"]
mod board_view;

#[path = "device_view.rs"]
mod device_view;

#[path = "about_view.rs"]
mod about_view;

#[path = "log_view.rs"]
mod log_view;

#[path = "leftovers_view.rs"]
mod leftovers_view;

#[path = "fleet_view.rs"]
mod fleet_view;

#[path = "settings_view.rs"]
mod settings_view;

#[cfg(windows)]
#[path = "live_stats.rs"]
mod live_stats;
#[cfg(windows)]
#[path = "stats_view.rs"]
mod stats_view;

#[path = "palette_view.rs"]
mod palette_view;

#[path = "tree_view.rs"]
mod tree_view;

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
#[path = "tray_view.rs"]
mod tray_view;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub use tray_view::{Line, TrayCmd, TraySummary, mark_image as tray_mark_image, run as tray_run};
// The Linux tray names the mark type; Windows and macOS only draw it.
#[cfg(target_os = "linux")]
pub use tray_view::Mark;

/// Search online: name, site, query URL and the site's own icon
/// (assets/search).
const ENGINES: [(&str, &str, &str, &str); 4] = [
    (
        "Google",
        "google.com",
        "https://www.google.com/search?q=",
        "search/google.png",
    ),
    (
        "DuckDuckGo",
        "duckduckgo.com",
        "https://duckduckgo.com/?q=",
        "search/duckduckgo.png",
    ),
    (
        "Bing",
        "bing.com",
        "https://www.bing.com/search?q=",
        "search/bing.png",
    ),
    (
        "Hardware ID",
        "devicehunt.com",
        "https://devicehunt.com/search/type/usb/vendor/any/device/any?q=",
        "search/devicehunt.png",
    ),
];

/// A search engine's icon, in its own colours.
fn engine_icon(path: &'static str, size: f32) -> impl IntoElement {
    gpui::img(path).size(px(size)).flex_none()
}

pub struct Main {
    snap: Option<Snapshot>,
    issues: Vec<Issue>,
    /// Connects, disconnects, dropouts, speed changes and scans, 30 days
    /// (F05, F30; events.json).
    history: History,
    /// The local time's offset from UTC, for the log's times.
    utc_offset: i64,
    tracker: DropoutTracker,
    tab: Tab,
    view: ViewMode,
    board_mode: BoardMode,
    /// The About card is showing.
    /// Where the user says devices are plugged in (settings.json).
    placements: std::collections::BTreeMap<String, plugged_core::Placement>,
    /// Names the user gave devices (F42), by device ID.
    names: std::collections::BTreeMap<String, String>,
    /// Renaming the selected device: the text so far, and its focus.
    renaming: Option<String>,
    rename_focus: FocusHandle,
    selected: Option<String>,
    theme_pref: Option<Mode>,
    /// Settings › Appearance › Accent.
    pub(crate) accent: crate::theme::Accent,
    /// Settings › Appearance › UI scale, in percent (one of UI_SCALES).
    pub(crate) ui_scale: u16,
    language: Option<String>,
    /// The language list in Settings is open, and was when last pressed.
    language_open: bool,
    language_pressed_open: bool,
    refresh: smol::channel::Sender<()>,
    /// Settings › AI agents: `plugged mcp` may serve AI apps.
    mcp: bool,
    /// Settings › AI agents' list of connected apps, read at most once a
    /// second (the sheet redraws every frame while it animates).
    mcp_live: std::cell::RefCell<Option<(std::time::Instant, Vec<String>)>>,
    engine: usize,
    engines_open: bool,
    /// The Issues list's right-click menu: where it opened, and for which issue.
    issue_menu: Option<(gpui::Point<gpui::Pixels>, Issue)>,
    /// The filter dropdown is open.
    filter_open: bool,
    /// "Copied" shows on Copy ID for a moment.
    id_copied: bool,
    /// The detail panel's Raw properties section is open (F55).
    raw_open: bool,
    /// The detail panel is hidden (Ctrl+D); remembered.
    panel_hidden: bool,
    /// The panel is sliding away (Ctrl+D, Details).
    panel_closing: bool,
    /// Bumped each time the panel is shown or hidden, to restart its motion.
    panel_gen: u64,
    /// Bumped whenever the snapshot changes, so the filtered copy below is
    /// rebuilt only when the devices, the find box or the filters change,
    /// not on every frame.
    snap_gen: u64,
    filtered: std::cell::RefCell<Option<(u64, std::rc::Rc<Snapshot>)>>,
    /// The Leftovers tab's list, read when it first shows (Windows).
    leftovers: Option<plugged_core::Leftovers>,
    leftovers_loading: bool,
    /// Which Copy command button says Copied.
    copied_cmd: Option<String>,
    /// Fleet (F44): the shared folder, whether this computer writes its
    /// report there, the reports read from it, and which host is open.
    fleet_dir: Option<String>,
    fleet_share: bool,
    fleet: Option<Vec<plugged_core::fleet::Host>>,
    fleet_loading: bool,
    fleet_open: Option<String>,
    /// Safe eject: the device being ejected, or the last result for it
    /// (device ID, message, worked).
    ejecting: Option<String>,
    eject_note: Option<(String, String, bool)>,
    /// "Safe to unplug" shows in the detail panel.
    unplug: Option<device_view::Unplug>,
    /// Settings › Appearance › Animations: on, off, or as the system asks.
    animations: Option<bool>,
    /// The system asks apps for less motion.
    reduce_motion: bool,
    pub(crate) density: ui::Density,
    /// Tab was pressed last, not the mouse: controls show their focus.
    keys_used: bool,
    /// Settings › Notifications › Quiet hours: on, from, to (minutes).
    quiet: (bool, u16, u16),
    /// Settings › Log and data › Keep the device history.
    keep_history: bool,
    /// Settings › Startup: Plugged starts at sign-in; none until it's read.
    at_login: Option<bool>,
    login_error: Option<String>,
    /// The keyboard shortcuts show.
    shortcuts_open: bool,
    /// A device's right-click menu: where it opened, and for which device.
    device_menu: Option<(gpui::Point<gpui::Pixels>, String)>,
    /// The column the table is sorted by, and whether it's reversed.
    sort: Option<(state::SortBy, bool)>,
    /// Devices that have just connected (their rows flash) or gone (their
    /// rows fade), and what's drawn while they fade.
    arrived: std::collections::HashSet<String>,
    gone: std::collections::HashSet<String>,
    going: Option<std::rc::Rc<Snapshot>>,
    motion_gen: u64,
    /// The status bar's Export menu is open.
    export_open: bool,
    /// "Include serial numbers" is ticked in it (F51). Off again each time
    /// the menu opens, so it's always a choice made for that one file.
    export_ids: bool,
    /// "Saved …" or why a save failed, shown in the status bar for a moment.
    export_note: Option<String>,
    /// The title bar's More menu (connection tabs that don't fit) is open.
    more_open: bool,
    /// The find row's ⋯ menu: views that don't fit beside the find box.
    views_open: bool,
    scanning: bool,
    last_scan: Option<(u8, u8)>,
    changes: Option<usize>,
    live: bool,
    /// Width of the list area, set each frame from the window.
    list_w: f32,
    /// Each scrolling area's position, by its element ID.
    bars: std::cell::RefCell<std::collections::HashMap<&'static str, Bar>>,
    focus: FocusHandle,
    /// The find box: its text and focus (Ctrl+F).
    find: String,
    /// The filter chips that are on.
    filters: Vec<Filter>,
    find_focus: FocusHandle,
    _watch: Option<plugged_probe::Watcher>,
    _appearance: Subscription,
    _moved: Subscription,
    _activation: Subscription,
    _focus_lost: Subscription,
    /// The window is the one in front: no notifications then (F31).
    window_active: bool,
    /// System notifications on (Settings, F31).
    notifications: bool,
    /// The Settings sheet, and the section it shows.
    /// The connection tab (All or a bus) a view like Issues returns to.
    device_tab: Tab,
    /// Where Back and Forward go (Alt+←/→, ⌘[/], mouse side buttons): the
    /// tabs and views visited, as in a browser.
    nav_back: Vec<Tab>,
    nav_forward: Vec<Tab>,
    /// The tab last drawn, to notice a move however it happened.
    nav_seen: Tab,
    settings_open: bool,
    /// The sheet is fading out (Settings › close).
    settings_closing: bool,
    /// Bumped each time the sheet opens, to restart its entrance.
    settings_gen: u64,
    settings_section: settings_view::Section,
    /// The section before this one: the rail highlight slides from it.
    settings_prev: settings_view::Section,
    /// Virtual and software devices shown too (Settings, F54).
    show_hidden: bool,
    /// The cards' USB ports under a heading for each place (F03).
    group_ports: bool,
    /// Settings › Live stats, and the strip they're for (F66).
    #[cfg(windows)]
    live_stats: live_stats::LiveStats,
    #[cfg(windows)]
    stats_ui: stats_view::StatsUi,
    #[cfg(windows)]
    stats: plugged_core::stats::Options,
    /// Closing the window hid it instead (live_stats.rs).
    #[cfg(windows)]
    in_tray: bool,
    /// The command palette (F52): open, what's typed, the highlighted row.
    palette_open: bool,
    palette_query: String,
    palette_sel: usize,
    palette_focus: FocusHandle,
    /// Tree view: the controllers folded shut.
    tree_folded: std::collections::HashSet<String>,
    /// Bumped on every move or resize; the save waits until it settles.
    place_gen: u64,
    /// The update check (About card, title bar pill).
    update: UpdateState,
    update_auto: bool,
    /// Settings › Updates › Install updates automatically.
    update_install: bool,
    skipped_update: Option<String>,
    /// "Copied" shows on the update command button for a moment.
    update_copied: bool,
}

/// Where the update check is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum UpdateState {
    /// Not checked yet this run, and nothing remembered.
    Idle,
    Checking,
    UpToDate,
    Available(crate::update::Release),
    /// Install pressed, or installing automatically: downloading and checking.
    Downloading(crate::update::Release),
    /// Downloaded and checked: goes in when Plugged quits, or Restart now.
    Ready(crate::update::Release),
    Failed(String),
}

/// What a placement is remembered by: the port, else the device.
fn placement_key(d: &Device) -> String {
    d.port.clone().unwrap_or_else(|| d.id.clone())
}

/// The local time's offset from UTC in seconds, from the OS clock.
fn utc_offset() -> i64 {
    let now = unix_now() as i64;
    let (h, m, s) = plugged_probe::local_clock();
    let local = i64::from(h) * 3600 + i64::from(m) * 60 + i64::from(s);
    // Within half a day either way (UTC-12 to UTC+14), to the quarter hour.
    let mut d = local - now.rem_euclid(86_400);
    if d > 14 * 3600 {
        d -= 86_400;
    } else if d < -12 * 3600 {
        d += 86_400;
    }
    (d as f64 / 900.0).round() as i64 * 900
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Main {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        saved: crate::settings::Settings,
        hidden: bool,
    ) -> Self {
        // Plug events arrive on an OS thread; a channel wakes the UI, which
        // re-reads off the UI thread. Bursts (a dock with five devices) are
        // read once, 400 ms after the last event.
        let (tx, rx) = smol::channel::unbounded::<()>();
        let refresh = tx.clone();
        let watch = plugged_probe::watch(move || {
            let _ = tx.try_send(());
        });
        let live = watch.is_some();
        cx.spawn(async move |this, cx| {
            loop {
                let snap = cx
                    .background_executor()
                    .spawn(async { plugged_probe::snapshot() })
                    .await;
                if this.update(cx, |m, cx| m.apply(snap, cx)).is_err() {
                    break;
                }
                if rx.recv().await.is_err() {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                while rx.try_recv().is_ok() {}
            }
        })
        .detach();
        let appearance = cx.observe_window_appearance(window, |_, _, cx| cx.notify());
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            this.window_active = window.is_window_active();
            // The system's reduced-motion setting may have changed meanwhile.
            if this.window_active {
                this.read_motion(cx);
            }
        });
        // A control that had the focus is gone (a menu closed): back to the
        // window, so its shortcuts keep working.
        let focus_lost = cx.on_focus_lost(window, |this, window, _| window.focus(&this.focus));
        cx.spawn(async move |this, cx| {
            let (reduce, login) = cx
                .background_executor()
                .spawn(async {
                    (
                        plugged_probe::desktop::reduce_motion(),
                        crate::login::available().then(crate::login::is_on),
                    )
                })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.reduce_motion = reduce;
                m.at_login = login;
                cx.notify();
            });
        })
        .detach();
        // Remember where the window is, 600 ms after it stops moving.
        let moved = cx.observe_window_bounds(window, |this, window, cx| {
            this.place_gen += 1;
            let seq = this.place_gen;
            let place = crate::settings::place(window);
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(600))
                    .await;
                let settled = this.update(cx, |m, _| m.place_gen == seq).unwrap_or(false);
                if settled {
                    cx.background_executor()
                        .spawn(async move {
                            crate::settings::change(|s| s.window = Some(place));
                        })
                        .await;
                }
            })
            .detach();
        });
        // The daily update check: 10 s after start if the last answer is a
        // day old, then a day after each answer (SPECIFICATION.md F60).
        if crate::update::Channel::current().checks() {
            let due = saved.update_checked_at + crate::update::EVERY_SECS;
            let first = due.saturating_sub(unix_now()).max(10);
            cx.spawn(async move |this, cx| {
                // A new version an earlier check remembered downloads now,
                // not at the next check a day later (install.rs).
                cx.background_executor()
                    .timer(Duration::from_secs(10))
                    .await;
                if this
                    .update(cx, |m, cx| m.install_automatically(false, cx))
                    .is_err()
                {
                    return;
                }
                let mut wait = first - 10;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_secs(wait))
                        .await;
                    let Ok(on) = this.update(cx, |m, _| m.update_auto) else {
                        break;
                    };
                    if on
                        && this
                            .update(cx, |m, cx| m.check_for_updates(false, cx))
                            .is_err()
                    {
                        break;
                    }
                    wait = crate::update::EVERY_SECS;
                }
            })
            .detach();
        }
        Main {
            language: saved.language,
            language_open: std::env::var("PLUGGED_SETTINGS").is_ok_and(|s| s == "language"),
            language_pressed_open: false,
            refresh,
            // PLUGGED_BOARD: start the Board view in a mode (screenshots).
            board_mode: BoardMode::from_key(
                &std::env::var("PLUGGED_BOARD")
                    .ok()
                    .or(saved.board_mode.clone())
                    .unwrap_or_default(),
            ),
            placements: saved.placements,
            names: saved.names,
            renaming: None,
            rename_focus: cx.focus_handle(),
            snap: None,
            issues: Vec::new(),
            history: crate::settings::load_history(),
            utc_offset: utc_offset(),
            tracker: DropoutTracker::default(),
            // PLUGGED_TAB: start on a tab by name ("memory", "issues").
            tab: match std::env::var("PLUGGED_TAB")
                .map(|t| t.to_lowercase())
                .as_deref()
            {
                Ok("issues") => Tab::Issues,
                Ok("log") => Tab::Log,
                Ok("leftovers") => Tab::Leftovers,
                Ok("fleet") => Tab::Fleet,
                Ok(name) => Bus::ALL
                    .into_iter()
                    .find(|b| b.label().to_lowercase() == name)
                    .map(Tab::Bus)
                    .unwrap_or(Tab::All),
                Err(_) => Tab::All,
            },
            // PLUGGED_VIEW / PLUGGED_THEME: start in a given view or theme
            // (screenshots, testing).
            view: match std::env::var("PLUGGED_VIEW").as_deref() {
                Ok("table") => ViewMode::Table,
                Ok("board") => ViewMode::Board,
                Ok("tree") => ViewMode::Tree,
                _ => ViewMode::Cards,
            },
            selected: None,
            mcp: saved.mcp,
            mcp_live: Default::default(),
            accent: crate::theme::Accent::from_key(
                &std::env::var("PLUGGED_ACCENT")
                    .ok()
                    .or(saved.accent.clone())
                    .unwrap_or_default(),
            ),
            // PLUGGED_SCALE: start at a UI scale in percent (screenshots).
            ui_scale: crate::settings::ui_scale(
                std::env::var("PLUGGED_SCALE")
                    .ok()
                    .and_then(|s| s.trim().trim_end_matches('%').parse().ok())
                    .or(saved.ui_scale),
            ),
            theme_pref: match std::env::var("PLUGGED_THEME")
                .ok()
                .or(saved.theme.clone())
                .as_deref()
            {
                Some("light") => Some(Mode::Light),
                Some("dark") => Some(Mode::Dark),
                _ => None,
            },
            engine: saved
                .engine
                .as_deref()
                .and_then(|n| ENGINES.iter().position(|e| e.0 == n))
                .unwrap_or(0),
            id_copied: false,
            raw_open: false,
            panel_hidden: saved.panel_hidden,
            panel_closing: false,
            panel_gen: 0,
            snap_gen: 0,
            filtered: Default::default(),
            leftovers: None,
            leftovers_loading: false,
            copied_cmd: None,
            fleet_dir: saved.fleet_dir.clone(),
            fleet_share: saved.fleet_share,
            fleet: None,
            fleet_loading: false,
            fleet_open: None,
            ejecting: None,
            eject_note: None,
            // PLUGGED_UNPLUG=name: start with "Safe to unplug" (screenshots).
            unplug: std::env::var("PLUGGED_UNPLUG")
                .ok()
                .map(|name| device_view::Unplug {
                    id: String::new(),
                    name,
                    port: None,
                }),
            animations: saved.animations,
            reduce_motion: false,
            density: ui::Density::from_key(
                // PLUGGED_DENSITY=dense|standard (screenshots, testing).
                std::env::var("PLUGGED_DENSITY")
                    .ok()
                    .or(saved.density.clone())
                    .as_deref(),
            ),
            keys_used: false,
            quiet: (saved.quiet, saved.quiet_from, saved.quiet_to),
            keep_history: saved.keep_history,
            at_login: None,
            login_error: None,
            // PLUGGED_SHORTCUTS: start with the list open (screenshots).
            shortcuts_open: std::env::var("PLUGGED_SHORTCUTS").is_ok(),
            device_menu: None,
            sort: None,
            arrived: Default::default(),
            gone: Default::default(),
            going: None,
            motion_gen: 0,
            export_open: false,
            export_ids: false,
            export_note: None,
            engines_open: false,
            issue_menu: None,
            filter_open: std::env::var("PLUGGED_FILTER_OPEN").is_ok(),
            more_open: false,
            views_open: false,
            scanning: true,
            last_scan: None,
            changes: None,
            live,
            list_w: 790.0,
            bars: Default::default(),
            focus: cx.focus_handle(),
            // PLUGGED_FIND: start with this in the find box (screenshots, testing).
            find: std::env::var("PLUGGED_FIND").unwrap_or_default(),
            // PLUGGED_FILTER=Usb,Slow: start with chips on (screenshots, testing).
            filters: std::env::var("PLUGGED_FILTER")
                .unwrap_or_default()
                .split(',')
                .filter_map(|n| {
                    Filter::CONNECTION
                        .into_iter()
                        .chain(Filter::STATE)
                        .find(|f| {
                            f.label().eq_ignore_ascii_case(n.trim())
                                || format!("{f:?}").eq_ignore_ascii_case(n.trim())
                        })
                })
                .collect(),
            find_focus: cx.focus_handle(),
            _watch: watch,
            _appearance: appearance,
            _moved: moved,
            _activation: activation,
            _focus_lost: focus_lost,
            window_active: !hidden,
            notifications: saved.notifications,
            // PLUGGED_SETTINGS / PLUGGED_ABOUT: start with Settings open.
            settings_open: std::env::var("PLUGGED_SETTINGS").is_ok()
                || std::env::var("PLUGGED_ABOUT").is_ok(),
            settings_closing: false,
            device_tab: Tab::All,
            nav_back: Vec::new(),
            nav_forward: Vec::new(),
            nav_seen: Tab::All,
            settings_gen: 0,
            settings_section: start_section(),
            settings_prev: start_section(),
            show_hidden: saved.show_hidden,
            group_ports: saved.group_ports,
            #[cfg(windows)]
            live_stats: live_stats::LiveStats::new(&saved.live_stats, window, cx),
            #[cfg(windows)]
            stats_ui: stats_view::StatsUi::new(cx),
            #[cfg(windows)]
            stats: saved.live_stats,
            #[cfg(windows)]
            in_tray: false,
            // PLUGGED_PALETTE=text: start with the palette open (screenshots).
            palette_open: std::env::var("PLUGGED_PALETTE").is_ok(),
            palette_query: std::env::var("PLUGGED_PALETTE").unwrap_or_default(),
            palette_sel: 0,
            palette_focus: cx.focus_handle(),
            tree_folded: Default::default(),
            place_gen: 0,
            update: match saved.latest {
                Some(r) if crate::update::is_newer(&r) => UpdateState::Available(r),
                _ => UpdateState::Idle,
            },
            update_auto: saved.update_check,
            update_install: saved.update_install,
            skipped_update: saved.skipped_update,
            update_copied: false,
        }
    }

    fn apply(&mut self, mut snap: Snapshot, cx: &mut Context<Self>) {
        if self.show_hidden {
            for d in &mut snap.devices {
                d.hidden = false;
            }
        }
        for d in &mut snap.devices {
            // A name the user gave; the model name stays for searches.
            if let Some(n) = self.names.get(&d.id) {
                d.extra.insert(0, ("Model".into(), d.name.clone()));
                d.name = n.clone();
            }
            // The motherboard, CPU and firmware aren't plugged in anywhere.
            if d.bus != Bus::System
                && let Some(p) = self.placements.get(&placement_key(d))
            {
                d.placement = Some(*p);
            }
        }
        plugged_core::ports::apply_placements(&mut snap, &self.placements);
        let now = unix_now();
        let (h, m, s) = plugged_probe::local_clock();
        let today = now.saturating_sub(u64::from(h) * 3600 + u64::from(m) * 60 + u64::from(s));
        let before = self.history.events.len();
        if let Some(old) = &self.snap {
            for e in plugged_core::events::diff(old, &snap, now) {
                self.record(e);
            }
        }
        for id in self.tracker.observe(&snap, now, &mut self.history.dropouts) {
            let e = plugged_core::events::dropout_event(&snap, &id, &self.history.dropouts, now);
            self.record(e);
        }
        self.history.prune(now);
        if self.history.events.len() != before {
            self.save_history(cx);
        }
        self.changes = self.snap.as_ref().map(|old| {
            let a: std::collections::HashSet<&str> =
                old.connected().map(|d| d.id.as_str()).collect();
            let b: std::collections::HashSet<&str> =
                snap.connected().map(|d| d.id.as_str()).collect();
            a.symmetric_difference(&b).count()
        });
        let old_issues: std::collections::HashSet<String> = self
            .issues
            .iter()
            .map(|i| format!("{}|{:?}", i.device, i.kind))
            .collect();
        let had_snapshot = self.snap.is_some();
        self.issues = issues(&snap, &self.history.dropouts, today);
        #[cfg(windows)]
        self.live_stats.tell(plugged_probe::strip::Notice {
            problems: Some(crate::monitor::problems(&self.issues)),
            arrived: self
                .snap
                .as_ref()
                .and_then(|old| plugged_core::events::arrival(old, &snap)),
        });
        // New problems while the window isn't in front: a notification (F31).
        let quiet = self.quiet.0
            && crate::settings::is_quiet(
                u16::from(h) * 60 + u16::from(m),
                self.quiet.1,
                self.quiet.2,
            );
        if had_snapshot && self.notifications && !quiet && !self.window_active {
            let new: Vec<&Issue> = self
                .issues
                .iter()
                .filter(|i| i.severity != plugged_core::Severity::Info)
                .filter(|i| !old_issues.contains(&format!("{}|{:?}", i.device, i.kind)))
                .collect();
            match new.as_slice() {
                [] => {}
                [one] => crate::notify::show(&one.title, &one.advice),
                many => crate::notify::show(
                    &msg!("new-issues", count = many.len()),
                    &many
                        .iter()
                        .take(3)
                        .map(|i| i.title.as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
            }
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|id| snap.device(id).is_none())
        {
            self.selected = None;
        }
        if self.selected.is_none() {
            self.selected = match self.tab {
                Tab::Bus(_) => snap
                    .visible()
                    .find(|d| self.tab.shows(d))
                    .map(|d| d.id.clone()),
                _ => None,
            }
            .or_else(|| self.issues.first().map(|i| i.device.clone()));
        }
        self.start_motion(&snap, cx);
        // The drive is back: "Safe to unplug" no longer holds.
        if self
            .unplug
            .as_ref()
            .is_some_and(|u| self.arrived_since(&snap, &u.id))
        {
            self.unplug = None;
        }
        self.snap = Some(snap);
        self.snap_gen += 1;
        // The tray icon: its dot (problems or warnings exist) and its menu.
        #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
        self.refresh_tray();
        // Fleet: this computer's report in the shared folder, when that's on.
        self.share_fleet_report(cx);
        self.scanning = false;
        self.last_scan = Some((h, m));
        cx.notify();
    }

    /// A device is connected now and wasn't before.
    fn arrived_since(&self, new: &Snapshot, id: &str) -> bool {
        let on = |s: &Snapshot| s.device(id).is_some_and(|d| d.connected);
        on(new) && self.snap.as_ref().is_some_and(|old| !on(old))
    }

    /// Rows of devices that have just connected flash, rows of removed ones
    /// fade (DESIGN.md › Motion). `new` is about to replace the snapshot.
    fn start_motion(&mut self, new: &Snapshot, cx: &mut Context<Self>) {
        let Some(old) = self.snap.as_ref().filter(|_| self.motion()) else {
            return;
        };
        let arrived: std::collections::HashSet<String> = new
            .visible()
            .filter(|d| d.connected && !old.device(&d.id).is_some_and(|o| o.connected))
            .map(|d| d.id.clone())
            .collect();
        let gone: Vec<&Device> = old
            .visible()
            .filter(|d| new.device(&d.id).is_none())
            .collect();
        if arrived.is_empty() && gone.is_empty() {
            return;
        }
        let gone_ids = gone.iter().map(|d| d.id.clone()).collect();
        let going = (!gone.is_empty()).then(|| {
            let mut both = new.clone();
            both.devices.extend(gone.into_iter().cloned());
            // A hub that went took its ports along.
            for p in &old.ports {
                if new.port(&p.id).is_none() {
                    both.ports.push(p.clone());
                }
            }
            std::rc::Rc::new(both)
        });
        self.arrived = arrived;
        self.gone = gone_ids;
        self.going = going;
        self.motion_gen += 1;
        let seq = self.motion_gen;
        cx.spawn(async move |this, cx| {
            for ms in [200, 100] {
                cx.background_executor()
                    .timer(Duration::from_millis(ms))
                    .await;
                let _ = this.update(cx, |m, cx| {
                    if m.motion_gen == seq {
                        m.gone.clear();
                        m.going = None;
                        if ms == 100 {
                            m.arrived.clear();
                        }
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// The user says where a device is plugged in; remembered by port.
    fn set_placement(&mut self, id: &str, p: plugged_core::Placement, cx: &mut Context<Self>) {
        let Some(snap) = self.snap.as_mut() else {
            return;
        };
        let Some(key) = snap.device(id).map(placement_key) else {
            return;
        };
        // Everything on the same port moves with it.
        for d in &mut snap.devices {
            if placement_key(d) == key {
                d.placement = Some(p);
                self.snap_gen += 1;
            }
        }
        self.placements.insert(key, p);
        let placements = self.placements.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.placements = placements) })
            .detach();
        // The port's name says where it is: read it again.
        let _ = self.refresh.try_send(());
        cx.notify();
    }

    fn set_board_mode(&mut self, m: BoardMode, cx: &mut Context<Self>) {
        self.board_mode = m;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.board_mode = Some(m.key().to_string())) })
            .detach();
        cx.notify();
    }

    fn scan(&mut self, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.record(Event {
            at: unix_now(),
            kind: EventKind::Scan,
            device: String::new(),
            name: tr("scan-event-name").into(),
            detail: String::new(),
        });
        self.save_history(cx);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let snap = cx
                .background_executor()
                .spawn(async { plugged_probe::snapshot() })
                .await;
            let _ = this.update(cx, |m, cx| m.apply(snap, cx));
        })
        .detach();
    }

    fn theme(&self, window: &Window) -> Theme {
        let dark = match self.theme_pref {
            Some(m) => m == Mode::Dark,
            None => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        if dark { Theme::dark() } else { Theme::light() }.with_accent(self.accent)
    }

    pub fn focus_handle_clone(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// The scrollbar of the area with this element ID.
    fn bar(&self, id: &'static str) -> Bar {
        self.bars.borrow_mut().entry(id).or_default().clone()
    }

    /// A scrolling area in its own frame, with its scrollbar. The frame
    /// fills what's left of a column.
    fn scrolls(
        &self,
        t: &Theme,
        id: &'static str,
        area: impl FnOnce(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div>,
    ) -> gpui::Div {
        let bar = self.bar(id);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(area(
                div()
                    .id(id)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&bar.handle),
            ))
            .child(bar.draw(t))
    }

    fn select(&mut self, id: String, cx: &mut Context<Self>) {
        self.renaming = None;
        self.unplug = None;
        self.selected = Some(id);
        self.engines_open = false;
        // Picking a device shows its details.
        self.set_panel_hidden(false, cx);
        cx.notify();
    }

    /// Start renaming the selected device.
    fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.selected_device() else {
            return;
        };
        self.renaming = Some(d.name.clone());
        window.focus(&self.rename_focus);
        cx.notify();
    }

    /// Save the new name (empty: back to the model's name) and re-read, so
    /// every view shows it.
    fn finish_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(text), Some(id)) = (self.renaming.take(), self.selected.clone()) else {
            return;
        };
        let text = text.trim().to_string();
        let model = self.selected_device().map(|d| {
            d.extra
                .iter()
                .find(|(k, _)| k == "Model")
                .map(|(_, v)| v.clone())
                .unwrap_or_else(|| d.name.clone())
        });
        if text.is_empty() || Some(&text) == model.as_ref() {
            self.names.remove(&id);
        } else {
            self.names.insert(id, text);
        }
        let names = self.names.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.names = names) })
            .detach();
        window.focus(&self.focus);
        if let Some(snap) = self.snap.clone() {
            // Undo the old name first, then apply the new ones.
            let mut snap = snap;
            for d in &mut snap.devices {
                if let Some(i) = d.extra.iter().position(|(k, _)| k == "Model") {
                    d.name = d.extra.remove(i).1;
                }
            }
            self.snap = None;
            self.apply(snap, cx);
        }
        cx.notify();
    }

    /// Up and Down: the previous or next device in this tab, in the
    /// table's order, within the find box and filters.
    fn step_selection(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(snap) = self.snap.as_ref() else {
            return;
        };
        let devs: Vec<&Device> = if self.tab == Tab::Issues {
            // The issues' own order, each device once.
            let mut seen = std::collections::HashSet::new();
            self.issues
                .iter()
                .filter(|i| seen.insert(i.device.as_str()))
                .filter_map(|i| snap.device(&i.device))
                .filter(|d| !self.narrowed() || self.matches(d, snap))
                .collect()
        } else {
            let mut devs: Vec<&Device> = snap
                .visible()
                .filter(|d| self.tab.shows(d) && (!self.narrowed() || self.matches(d, snap)))
                .collect();
            let by = self.sort.filter(|_| self.view == ViewMode::Table);
            state::sort_devices(&mut devs, snap, by);
            devs
        };
        if devs.is_empty() {
            return;
        }
        let at = self
            .selected
            .as_deref()
            .and_then(|s| devs.iter().position(|d| d.id == s));
        let next = match at {
            Some(i) => (i as isize + by).clamp(0, devs.len() as isize - 1) as usize,
            None if by > 0 => 0,
            None => devs.len() - 1,
        };
        let id = devs[next].id.clone();
        self.select(id, cx);
    }

    /// A desktop board with a back panel, front panel and slots: not a Mac,
    /// laptop or tablet (DESIGN.md: the Board view's placement and drawing).
    fn desktop_board(&self) -> bool {
        !cfg!(target_os = "macos")
            && !self
                .snap
                .as_ref()
                .and_then(|s| s.board.as_ref())
                .is_some_and(|b| b.portable)
    }

    fn selected_device(&self) -> Option<&Device> {
        let id = self.selected.as_deref()?;
        self.snap.as_ref()?.device(id)
    }

    fn search(&self, cx: &mut App) {
        if let Some(d) = self.selected_device() {
            cx.open_url(&format!(
                "{}{}",
                ENGINES[self.engine].2,
                state::url_encode(&d.search_query)
            ));
        }
    }

    /// Flip between dark and light. Landing on what the system shows goes
    /// back to following the system. Remembered.
    fn toggle_theme(&mut self, window: &Window, cx: &mut Context<Self>) {
        let system = if matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ) {
            Mode::Dark
        } else {
            Mode::Light
        };
        let next = if self.theme(window).mode == Mode::Dark {
            Mode::Light
        } else {
            Mode::Dark
        };
        self.theme_pref = (next != system).then_some(next);
        let saved = self
            .theme_pref
            .map(|m| if m == Mode::Dark { "dark" } else { "light" }.to_string());
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.theme = saved) })
            .detach();
        cx.notify();
    }

    /// What Copy copies for a device, and what to call it: the hardware
    /// ID, a memory module's part number, or the OS instance ID.
    fn copy_target(d: &Device) -> Option<(&'static str, String)> {
        // The motherboard, CPU and firmware have no device ID: their name,
        // or the firmware's version.
        if d.bus == Bus::System {
            return Some(match d.kind {
                plugged_core::Kind::Firmware => (
                    tr("copy-version-tip"),
                    d.extra
                        .iter()
                        .find(|(k, _)| k == "Version")
                        .map_or_else(|| d.name.clone(), |(_, v)| v.clone()),
                ),
                _ => (tr("copy-name-tip"), d.name.clone()),
            });
        }
        if let Some((_, v)) = d.raw.iter().find(|(k, _)| k == "Hardware ID") {
            return Some((tr("copy-hardware-id-tip"), v.clone()));
        }
        if let Some((_, v)) = d.extra.iter().find(|(k, _)| k == "Part number") {
            return Some((tr("copy-part-tip"), v.clone()));
        }
        d.instance_ids
            .first()
            .map(|v| (tr("copy-device-id-tip"), v.clone()))
    }

    /// Safe eject (F33) through the system's own eject. Its absence
    /// afterwards isn't a dropout.
    fn eject(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.selected.clone() {
            self.eject_device(&id, false, cx);
        }
    }

    /// Eject one drive. From the tray (`tell`) the window may be out of
    /// sight: the answer comes as a notification then.
    fn eject_device(&mut self, id: &str, tell: bool, cx: &mut Context<Self>) {
        let Some((d, snap)) = self.snap.as_ref().and_then(|s| Some((s.device(id)?, s))) else {
            return;
        };
        let (Some(target), id, name) = (d.eject.clone(), d.id.clone(), d.name.clone()) else {
            return;
        };
        let port = d
            .port
            .as_deref()
            .and_then(|p| snap.port(p))
            .map(|p| p.name.clone());
        if self.ejecting.is_some() {
            return;
        }
        self.tracker.ejected(&id);
        self.ejecting = Some(id.clone());
        self.eject_note = None;
        self.unplug = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_executor()
                .spawn(async move { plugged_probe::eject(&target) })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.ejecting = None;
                let text = match &r {
                    Ok(()) => msg!("safe-to-unplug", name = &name),
                    Err(e) => e.clone(),
                };
                if tell && !m.window_active {
                    crate::notify::show(&name, &text);
                }
                match r {
                    Ok(()) => {
                        m.record(Event {
                            at: unix_now(),
                            kind: EventKind::Ejected,
                            device: id.clone(),
                            name: name.clone(),
                            detail: port.clone().unwrap_or_default(),
                        });
                        m.save_history(cx);
                        m.unplug = Some(device_view::Unplug { id, name, port });
                        m.set_panel_hidden(false, cx);
                    }
                    Err(_) => {
                        m.tracker.eject_failed(&id);
                        m.selected = Some(id.clone());
                        m.eject_note = Some((id, text, false));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn copy_id(&mut self, cx: &mut Context<Self>) {
        let Some((_, text)) = self.selected_device().and_then(Self::copy_target) else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.id_copied = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |m, cx| {
                m.id_copied = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Focusable for Main {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

// ---- Small pieces ---------------------------------------------------------

fn level_colors(t: &Theme, l: Level) -> (Hsla, Hsla) {
    match l {
        Level::Bad => (t.bad_bg, t.bad),
        Level::Warn => (t.warn_bg, t.warn),
        Level::Ok => (t.ok_bg, t.ok),
        Level::Neutral => (t.neutral_bg, t.muted),
    }
}

/// Busy: the refresh icon turning once every 0.9 s, while a scan, a read or
/// an update check runs (DESIGN.md › Motion).
fn spinner(size: f32, color: Hsla) -> AnyElement {
    if !ui::motion() {
        return ico("refresh", size, color).into_any_element();
    }
    svg()
        .path(icon("refresh"))
        .size(px(size))
        .flex_none()
        .text_color(color)
        .with_animation(
            "spin",
            Animation::new(Duration::from_millis(900)).repeat(),
            |s, d| s.with_transformation(gpui::Transformation::rotate(gpui::percentage(d))),
        )
        .into_any_element()
}

/// Nothing to show yet: the logo fills with the accent colour from its plug
/// down to its three devices, over and over. It fades in after 150 ms, so a
/// quick read doesn't flash it. With animations off, the still logo and
/// `text` (DESIGN.md › Motion).
fn loader(id: &'static str, t: &Theme, text: impl Into<SharedString>) -> AnyElement {
    const SIZE: f32 = 56.0;
    let glyph = |color: Hsla| {
        svg()
            .path("brand/glyph.svg")
            .size(px(SIZE))
            .flex_none()
            .text_color(color)
    };
    if !ui::motion() {
        return div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .text_color(t.faint)
            .child(glyph(t.faint))
            .child(text.into())
            .into_any_element();
    }
    let fill = div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(SIZE))
        .overflow_hidden()
        .child(glyph(t.accent))
        .with_animation(
            "fill",
            Animation::new(Duration::from_millis(1400)).repeat(),
            |e, d| {
                let (filled, opacity) = loader_step(d);
                e.h(px(SIZE * filled)).opacity(opacity)
            },
        );
    div()
        .id(id)
        .relative()
        .size(px(SIZE))
        .flex_none()
        .child(glyph(t.faint).opacity(0.45))
        .child(fill)
        .with_animation("in", Animation::new(Duration::from_millis(400)), |e, d| {
            e.opacity(((d - 0.375) / 0.625).clamp(0.0, 1.0))
        })
        .into_any_element()
}

/// Where the loader is at `d` (0 to 1) of its loop: how much of the logo is
/// filled, and how opaque the fill is. It fills, holds, then fades.
fn loader_step(d: f32) -> (f32, f32) {
    let filled = gpui::ease_in_out((d / 0.65).clamp(0.0, 1.0));
    let opacity = 1.0 - ((d - 0.78) / 0.22).clamp(0.0, 1.0);
    (filled, opacity)
}

/// The heading over a place's ports (DESIGN.md › Port names).
fn place_heading(t: &Theme, name: String, w: f32) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(7.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.muted)
        .child(ico("usb", 14.0, t.faint))
        .child(cut_w(name, w - 21.0))
}

fn ico(name: &str, size: f32, color: Hsla) -> impl IntoElement {
    svg()
        .path(icon(name))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

struct Tip {
    text: SharedString,
    theme: Theme,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(420.0))
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(7.0))
            .bg(self.theme.raised)
            .shadow(self.theme.float())
            .text_size(px(12.0))
            .text_color(self.theme.text)
            .child(self.text.clone())
    }
}

fn tip(
    t: &Theme,
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    let theme = t.clone();
    move |_, cx| {
        let (text, theme) = (text.clone(), theme.clone());
        cx.new(|_| Tip { text, theme }).into()
    }
}

/// One line of text that truncates with an ellipsis (DESIGN.md: never wrap).
/// The text sits in a row so it always gets a real width to truncate to,
/// in rows and in columns alike.
/// A truncating line `w` pixels wide. GPUI's text element keeps the size of
/// its first measurement, so text only ends in "…" when its width is known
/// in pixels up front: callers work it out from the window size.
fn line_w(text: impl Into<SharedString>, w: f32) -> gpui::Stateful<gpui::Div> {
    let text: SharedString = text.into();
    let w = w.max(8.0);
    let id = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        (w as u32).hash(&mut h);
        h.finish()
    };
    let el = cut_w(text.clone(), w).id(SharedString::from(format!("line-{id:x}")));
    // Text that may not fit shows in full on hover (estimated generously:
    // a tooltip on text that just fits does no harm).
    match TIP_THEME.with(|c| c.borrow().clone()) {
        Some(t) if text_w(&text, 13.0, false) > w => el.tooltip(tip(&t, text)),
        _ => el,
    }
}

/// One line of text cut to `w` px, without a tooltip.
fn cut_w(text: impl Into<SharedString>, w: f32) -> gpui::Div {
    let w = w.max(8.0);
    div().w(px(w)).flex_none().overflow_hidden().child(
        div()
            .w(px(w))
            .whitespace_nowrap()
            .truncate()
            .child(text.into()),
    )
}

thread_local! {
    /// The theme of the frame being drawn, for tooltips made deep in helpers.
    static TIP_THEME: std::cell::RefCell<Option<Theme>> = const { std::cell::RefCell::new(None) };
}

/// A small battery gauge: a bar and the percentage.
fn battery(t: &Theme, pct: u8, dim: bool, w: f32) -> gpui::Div {
    let fg = if dim {
        t.faint
    } else if pct <= 15 {
        t.bad
    } else if pct <= 30 {
        t.warn
    } else {
        t.ok
    };
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .w(px(w))
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(t.lane_off)
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(f32::from(pct.min(100)) / 100.0))
                        .rounded(px(3.0))
                        .bg(fg),
                ),
        )
        .child(
            div()
                .font_family(MONO)
                .text_size(px(11.0))
                .text_color(if dim { t.faint } else { t.text })
                .child(format!("{pct} %")),
        )
}

/// Rough width of `text` at `size` px (Segoe UI or Consolas), for sizing
/// what sits next to a truncating line.
/// Room for one character, in ems, when an ordinary letter takes `letter`.
fn char_w(c: char, letter: f32) -> f32 {
    match c {
        // Direction marks, and vowel signs written over or under a letter
        // (Arabic, Hindi, Bengali).
        '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => 0.0,
        '\u{064B}'..='\u{0652}' | '\u{0941}'..='\u{0948}' | '\u{094D}' => 0.0,
        '\u{09C1}'..='\u{09C4}' | '\u{09CD}' => 0.0,
        // Hindi and Bengali letters are wider than Latin ones.
        '\u{0900}'..='\u{09FF}' => letter.max(0.7),
        // Chinese and Japanese characters, and full-width punctuation.
        '\u{2E80}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FF60}' => 1.0,
        _ => letter,
    }
}

fn text_w(text: &str, size: f32, mono: bool) -> f32 {
    let letter = if mono { 0.56 } else { 0.55 };
    text.chars().map(|c| char_w(c, letter)).sum::<f32>() * size
}

fn line(text: impl Into<SharedString>) -> gpui::Div {
    div().min_w_0().overflow_hidden().child(
        div()
            .w_full()
            .whitespace_nowrap()
            .truncate()
            .child(text.into()),
    )
}

/// Open Device Manager. Through the shell, as the Run box does: `mmc`
/// asks for the highest rights the user has, so starting it directly
/// fails for administrators. Plugged itself stays unelevated.
pub(crate) fn open_device_manager(cx: &mut App) {
    let dir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    cx.open_url(&format!(r"{dir}\System32\devmgmt.msc"));
}

/// One of Windows' own programs, by full path: a bare name would also be
/// looked for beside `plugged.exe`, where a portable copy's folder is
/// writable (often Downloads).
fn system32(exe: &str) -> std::path::PathBuf {
    let dir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    std::path::Path::new(&dir).join("System32").join(exe)
}

/// The Settings section to start on (PLUGGED_ABOUT opens About).
fn start_section() -> settings_view::Section {
    if std::env::var("PLUGGED_ABOUT").is_ok() {
        return settings_view::Section::About;
    }
    // PLUGGED_SETTINGS=agents (or updates, fleet…): open at that section.
    let want = std::env::var("PLUGGED_SETTINGS")
        .unwrap_or_default()
        .to_lowercase();
    settings_view::Section::every()
        .into_iter()
        .find(|s| {
            !want.is_empty()
                && (s.label().to_lowercase().starts_with(&want)
                    || format!("{s:?}").to_lowercase().starts_with(&want))
        })
        .unwrap_or(settings_view::Section::Appearance)
}

/// How long the detail panel takes to slide away.
const PANEL_OUT_MS: u64 = 160;

/// An element ID for a transition that restarts whenever `key` changes.
pub(super) fn motion_id(kind: &'static str, key: &str) -> ElementId {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    ElementId::Name(format!("{kind}-{:x}", h.finish()).into())
}

/// The tooltip of a device row: what it is, how it's connected, its issue.
fn device_tip(d: &Device, issues: &[Issue]) -> String {
    let mut parts = vec![d.name.clone(), i18n::label(&d.bus_label).to_string()];
    match (d.running, d.capable) {
        (Some(r), Some(c)) if r != c => {
            parts.push(msg!("running-of", running = r.short(), capable = c.short()))
        }
        (Some(r), _) => parts.push(msg!("running", speed = r.short())),
        _ => {}
    }
    if !d.connected {
        parts.push(tr("disconnected-tip").into());
    }
    if let Some(i) = issues.iter().find(|i| i.device == d.id) {
        parts.push(i.title.clone());
    } else if let Some(n) = plugged_core::notes(d).into_iter().next() {
        // A note's first sentence: the panel has the rest.
        parts.push(
            n.split(". ")
                .next()
                .unwrap_or(&n)
                .trim_end_matches('.')
                .to_string(),
        );
    }
    parts.push(tr("click-details").into());
    parts.join(" · ")
}

/// The tooltip of a port card: the port, how many devices, the worst issue.
fn card_tip(card: &Card, issues: &[Issue]) -> String {
    let n = card.devices.len();
    let mut s = if card.spec.is_empty() {
        card.name.clone()
    } else {
        format!("{} · {}", card.name, card.spec)
    };
    if card.id == "free" {
        return msg!("reachable-ports", port = s);
    }
    s.push_str(&format!(" · {}", msg!("count-devices", count = n)));
    match card
        .devices
        .iter()
        .find_map(|d| issues.iter().find(|i| i.device == d.id))
    {
        Some(i) => s.push_str(&format!(" · {}", msg!("click-issue", title = &i.title))),
        None => s.push_str(&format!(" · {}", tr("click-details"))),
    }
    s
}

/// What a KPI tile counts, for its tooltip.
fn kpi_tip(label: &str, issues: &[Issue]) -> String {
    let first = kpi_device(label, issues).is_some();
    match label {
        "devices" => tr("kpi-devices").into(),
        "full-speed" => tr("kpi-full").into(),
        "slow-links" if first => tr("kpi-slow").into(),
        "slow-links" => tr("kpi-no-slow").into(),
        "dropouts" if first => tr("kpi-dropout").into(),
        "dropouts" => tr("kpi-no-dropouts").into(),
        _ if first => tr("kpi-driver").into(),
        _ => tr("kpi-no-drivers").into(),
    }
}

/// The device a KPI tile selects when clicked: the first one it counts.
fn kpi_device(label: &str, issues: &[Issue]) -> Option<String> {
    use plugged_core::IssueKind as K;
    let want: &[K] = match label {
        "slow-links" => &[K::Speed],
        "dropouts" => &[K::Dropout],
        "drivers" => &[K::Driver, K::Problem],
        _ => return None,
    };
    issues
        .iter()
        .find(|i| want.contains(&i.kind))
        .map(|i| i.device.clone())
}

// ---- Render ---------------------------------------------------------------

impl Render for Main {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(windows)]
        self.prepare_stats(window.scale_factor(), cx);
        // A move to another tab or view (a click, the palette, a KPI tile,
        // the tray) goes on the Back list and clears Forward, as in a
        // browser. Back and Forward themselves set nav_seen first.
        if self.tab != self.nav_seen {
            self.nav_back.push(self.nav_seen);
            if self.nav_back.len() > 50 {
                self.nav_back.remove(0);
            }
            self.nav_forward.clear();
            self.nav_seen = self.tab;
        }
        // The issue menu doesn't outlive its list or show over a sheet.
        if self.tab != Tab::Issues || self.settings_open || self.palette_open {
            self.issue_menu = None;
        }
        // Remember the connection tab, so Issues, Log, Leftovers and Fleet
        // can return to it.
        if matches!(self.tab, Tab::All | Tab::Bus(_)) {
            self.device_tab = self.tab;
        }
        // The Leftovers tab reads its list when it shows, and lets it go when
        // another tab does (it reads again in about 0.2 s).
        if self.tab == Tab::Leftovers {
            if self.leftovers.is_none() && !self.leftovers_loading {
                self.load_leftovers(cx);
            }
        } else if self.leftovers.is_some() {
            self.leftovers = None;
        }
        // The Fleet tab reads its folder when it shows.
        if self.tab == Tab::Fleet && self.fleet.is_none() && !self.fleet_loading {
            self.load_fleet(cx);
        }
        if self.tab == Tab::Issues || self.settings_open || self.palette_open {
            self.device_menu = None;
        }
        let t = self.theme(window);
        ui::begin(self.motion(), self.density, self.keys_used, &t, &self.focus);
        // Tab stays in what's on top: a sheet, or an open menu.
        let sheet = self.settings_open || self.palette_open || self.shortcuts_open;
        let menu = self.issue_menu.is_some()
            || self.device_menu.is_some()
            || self.filter_open
            || self.more_open
            || self.views_open
            || self.engines_open
            || self.export_open;
        ui::set_tabs(!sheet && !menu);
        TIP_THEME.with(|c| *c.borrow_mut() = Some(t.clone()));
        self.list_w = f32::from(window.viewport_size().width) - self.panel_w();
        let body: AnyElement = match &self.snap {
            None => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(loader("loading", &t, tr("reading-devices")))
                .into_any_element(),
            // A system the probe can't read yet (macOS, Linux before M3).
            Some(snap) if snap.devices.is_empty() && !snap.notes.is_empty() => div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(
                    svg()
                        .path("brand/glyph.svg")
                        .size(px(40.0))
                        .text_color(t.faint),
                )
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(tr("nothing-here")),
                )
                .child(
                    div()
                        .max_w(px(420.0))
                        .text_color(t.muted)
                        .text_center()
                        .child(snap.notes.join(" ")),
                )
                .into_any_element(),
            Some(_) => div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .when(self.view != ViewMode::Board, |e| {
                            e.child(self.kpi_strip(&t, cx))
                                .child(self.content(&t, window, cx))
                        })
                        .when(self.view == ViewMode::Board, |e| {
                            e.child(self.board_view(&t, cx))
                        }),
                )
                .when(self.shows_panel(), |e| e.child(self.panel(&t, cx)))
                .into_any_element(),
        };
        // The title bar sits outside the focus-tracking part: GPUI's focus
        // tracking prevents the default on every mouse-down inside it, and on
        // Windows a prevented press on the title bar cancels the native drag.
        let title = self.title_bar(&t, window, cx);
        let status = self.status_bar(&t, cx);
        let main = div()
            .id("main")
            .track_focus(&self.focus)
            // The mouse's side buttons.
            .on_mouse_down(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(|this, _, _, cx| this.go(false, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(|this, _, _, cx| this.go(true, cx)),
            )
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(body)
            .child(status);
        ui::set_tabs(true);
        div()
            .id("root")
            .key_context("Plugged")
            // The shortcuts work wherever the focus is: a button in the
            // title bar or on a sheet too.
            .on_action(cx.listener(|this, _: &Scan, _, cx| this.scan(cx)))
            .on_action(cx.listener(|this, _: &ShowCards, _, cx| {
                this.view = ViewMode::Cards;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ShowTable, _, cx| {
                this.view = ViewMode::Table;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ShowBoard, _, cx| {
                // Macs have no PCIe slots or chipset link to map.
                if !cfg!(target_os = "macos") {
                    this.view = ViewMode::Board;
                    cx.notify();
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleTheme, window, cx| this.toggle_theme(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ClearSelection, _, cx| {
                if std::mem::take(&mut this.shortcuts_open) {
                    cx.notify();
                    return;
                }
                if this.issue_menu.take().is_some() | this.device_menu.take().is_some() {
                    cx.notify();
                    return;
                }
                if this.more_open || this.views_open || this.engines_open || this.export_open {
                    this.more_open = false;
                    this.views_open = false;
                    this.engines_open = false;
                    this.export_open = false;
                    cx.notify();
                    return;
                }
                if this.language_open {
                    this.language_open = false;
                    cx.notify();
                    return;
                }
                if this.settings_open {
                    this.close_settings(cx);
                    return;
                }
                if this.filter_open {
                    this.filter_open = false;
                    cx.notify();
                    return;
                }
                // From Issues, Log, Leftovers or Fleet back to the devices.
                if this.in_view() {
                    this.tab = this.device_tab;
                    cx.notify();
                    return;
                }
                if this.unplug.take().is_none() {
                    this.selected = None;
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CopyId, _, cx| this.copy_id(cx)))
            .on_action(cx.listener(|this, _: &CopyDetails, _, cx| this.copy_details(cx)))
            .on_action(cx.listener(|this, _: &FocusNext, window, cx| {
                this.keys_used = true;
                window.focus_next();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FocusPrev, window, cx| {
                this.keys_used = true;
                window.focus_prev();
                cx.notify();
            }))
            // `?` shows the shortcuts, on any keyboard layout. The find box
            // and the rename box take their keys before it gets here.
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key_char.as_deref() == Some("?") && !this.palette_open {
                    this.shortcuts_open = true;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step_selection(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.step_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &TogglePanel, _, cx| {
                this.set_panel_hidden(!this.panel_hidden, cx)
            }))
            .on_action(
                cx.listener(|this, _: &OpenPalette, window, cx| this.open_palette(window, cx)),
            )
            .on_action(cx.listener(|this, _: &GoBack, _, cx| this.go(false, cx)))
            .on_action(cx.listener(|this, _: &GoForward, _, cx| this.go(true, cx)))
            .on_action(cx.listener(|this, _: &ShowTree, _, cx| {
                this.view = ViewMode::Tree;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.open_settings(None, cx)))
            .on_action(cx.listener(|this, _: &ShowAbout, _, cx| {
                this.open_settings(Some(settings_view::Section::About), cx)
            }))
            .on_action(cx.listener(|this, _: &FocusFind, window, cx| {
                window.focus(&this.find_focus);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SearchOnline, _, cx| this.search(cx)))
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| {
                if std::mem::take(&mut this.keys_used) {
                    cx.notify();
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.text)
            .text_size(px(12.5))
            .relative()
            .child(title)
            .child(main)
            .children(resize_edges(window))
            .children(self.device_menu(&t, cx))
            .when(self.settings_open, |e| e.child(self.settings_sheet(&t, cx)))
            .when(self.shortcuts_open, |e| {
                e.child(self.shortcuts_sheet(&t, cx))
            })
            .when(self.palette_open, |e| e.child(self.palette(&t, cx)))
    }
}

/// Edges and corners to resize the window by, on a Linux desktop that leaves
/// the window's frame to the app (GNOME on Wayland). Elsewhere the system's
/// own frame does it. Not along an edge that's against the screen's.
fn resize_edges(window: &Window) -> Vec<AnyElement> {
    use gpui::{CursorStyle, ResizeEdge};
    let gpui::Decorations::Client { tiling } = window.window_decorations() else {
        return Vec::new();
    };
    if !cfg!(target_os = "linux") || window.is_maximized() || window.is_fullscreen() {
        return Vec::new();
    }
    let (side, corner) = (px(5.0), px(12.0));
    // Which sides each one touches: top, right, bottom, left. Corners last,
    // so they lie over the ends of the edges.
    [
        ("n", ResizeEdge::Top, [true, false, false, false]),
        ("e", ResizeEdge::Right, [false, true, false, false]),
        ("s", ResizeEdge::Bottom, [false, false, true, false]),
        ("w", ResizeEdge::Left, [false, false, false, true]),
        ("ne", ResizeEdge::TopRight, [true, true, false, false]),
        ("se", ResizeEdge::BottomRight, [false, true, true, false]),
        ("sw", ResizeEdge::BottomLeft, [false, false, true, true]),
        ("nw", ResizeEdge::TopLeft, [true, false, false, true]),
    ]
    .into_iter()
    .filter(|(_, _, [n, e, s, w])| {
        !(*n && tiling.top || *e && tiling.right || *s && tiling.bottom || *w && tiling.left)
    })
    .map(|(id, edge, [n, e, s, w])| {
        let (vertical, horizontal) = (n || s, e || w);
        let cursor = match edge {
            ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
            ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
            ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
            ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
        };
        div()
            .id(SharedString::from(format!("resize-{id}")))
            .absolute()
            .when(n || !vertical, |d| d.top_0())
            .when(s || !vertical, |d| d.bottom_0())
            .when(w || !horizontal, |d| d.left_0())
            .when(e || !horizontal, |d| d.right_0())
            .map(|d| match (vertical, horizontal) {
                (true, true) => d.size(corner),
                (true, false) => d.h(side),
                _ => d.w(side),
            })
            .occlude()
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.start_window_resize(edge);
            })
            .into_any_element()
    })
    .collect()
}

impl Main {
    fn title_bar(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let snap = self.snap.as_ref();
        let count = |tab: Tab| -> usize {
            match tab {
                Tab::Issues => self.issues.len(),
                Tab::Log => self.history.events.len(),
                // Not known until the tab reads its list; a number that
                // appeared later would shift the tabs beside it.
                Tab::Leftovers => 0,
                Tab::Fleet => self.fleet.as_ref().map_or(0, Vec::len),
                _ => snap
                    .map(|s| s.connected().filter(|d| tab.shows(d)).count())
                    .unwrap_or(0),
            }
        };
        let mut tabs = vec![Tab::All];
        for b in Bus::ALL {
            if snap.is_some_and(|s| s.connected().any(|d| d.bus == b)) {
                tabs.push(Tab::Bus(b));
            }
        }
        // Issues, Log, Leftovers and Fleet are views in the find row, not
        // tabs: the title bar holds connections only.
        // What fits beside the brand and the buttons; connection tabs that
        // don't go into a More menu (All, Issues and Log always show).
        let tab_w = |tab: Tab| {
            18.0 + 6.0
                + 2.0
                + text_w(tab.label(), 12.5, false)
                + if tab == Tab::Leftovers {
                    0.0
                } else {
                    text_w(&count(tab).to_string(), 10.5, true)
                }
        };
        let right = if cfg!(target_os = "macos") {
            265.0
        } else {
            400.0
        } + if self.update_pill().is_some() {
            75.0
        } else {
            0.0
        };
        let left = if cfg!(target_os = "macos") {
            171.0
        } else {
            105.0
        };
        let avail = f32::from(window.viewport_size().width) - left - right - 40.0;
        let fixed: f32 = tabs
            .iter()
            .filter(|t| !matches!(t, Tab::Bus(_)))
            .map(|t| tab_w(*t))
            .sum();
        let buses: Vec<Tab> = tabs
            .iter()
            .copied()
            .filter(|t| matches!(t, Tab::Bus(_)))
            .collect();
        let all_fit = fixed + buses.iter().map(|t| tab_w(*t)).sum::<f32>() <= avail;
        let mut room = avail - fixed - 80.0;
        let mut more: Vec<Tab> = Vec::new();
        if !all_fit {
            for b in &buses {
                let w = tab_w(*b);
                if w <= room && more.is_empty() {
                    room -= w;
                } else {
                    more.push(*b);
                }
            }
        }
        tabs.retain(|t| !more.contains(t));

        // The whole bar drags the window; every control on it occludes the
        // bar, so a click on a tab is a click, not a drag. Windows finds the
        // area by hit testing; elsewhere a press starts the move.
        let mut bar = div()
            .id("titlebar")
            .window_control_area(WindowControlArea::Drag)
            .when(!cfg!(windows), |d| {
                d.on_mouse_down(MouseButton::Left, |e, window, _| {
                    if e.click_count >= 2 {
                        window.zoom_window();
                    } else {
                        window.start_window_move();
                    }
                })
            })
            .flex_none()
            .h(px(ui::density().title_bar()))
            .flex()
            .items_center()
            .gap(px(2.0))
            .pl(px(if cfg!(target_os = "macos") {
                78.0
            } else {
                12.0
            }))
            .border_b_1()
            .border_color(t.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .pr(px(10.0))
                    .child(
                        svg()
                            .path("brand/glyph.svg")
                            .size(px(16.0))
                            .text_color(t.accent),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Plugged")),
            );
        // The tabs take what's left and clip, so the buttons and window
        // controls on the right always stay on screen.
        let mut row = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(2.0))
            .overflow_hidden();
        let mut more_el = if more.is_empty() {
            None
        } else {
            let hidden_on = more.contains(&self.tab);
            let label = if hidden_on {
                format!("{} {}", self.tab.label(), count(self.tab))
            } else {
                tr("more").to_string()
            };
            let mut menu = div()
                .id("more-menu")
                .mt(px(6.0))
                .w(px(180.0))
                .p(px(4.0))
                .flex()
                .flex_col()
                .rounded(px(10.0))
                .bg(t.menu)
                .border_1()
                .border_color(t.menu_edge)
                .shadow(t.float())
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.more_open = false;
                    cx.notify();
                }));
            for tab in &more {
                let tab = *tab;
                let on = tab == self.tab;
                menu = menu.child(
                    div()
                        .id(SharedString::from(format!("more-{}", tab.label())))
                        .h(px(28.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .when(on, |e| e.bg(t.sel_bg))
                        .hover(|e| e.bg(t.hover))
                        .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.tab = tab;
                            // The Board view has no tabs: a tab opens its list.
                            if this.view == ViewMode::Board {
                                this.view = ViewMode::Cards;
                            }
                            this.more_open = false;
                            cx.notify();
                        }))
                        .child(tab.label())
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(t.faint)
                                .child(count(tab).to_string()),
                        ),
                );
            }
            Some(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(
                        div()
                            .id("tab-more")
                            .occlude()
                            .h(px(26.0))
                            .px(px(9.0))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .rounded(px(7.0))
                            .cursor_pointer()
                            .text_color(if hidden_on { t.text } else { t.muted })
                            .when(hidden_on, |d| d.bg(t.raised).shadow(t.elev()))
                            .when(!hidden_on, |d| d.hover(|d| d.bg(t.hover)))
                            .tooltip(tip(t, tr("more-connections")))
                            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.more_open = !this.more_open;
                                cx.notify();
                            }))
                            .child(label)
                            .child(ico("chevron-down", 12.0, t.faint)),
                    )
                    .when(self.more_open, |e| {
                        e.child(gpui::deferred(
                            gpui::anchored()
                                .snap_to_window()
                                .child(menu_in("more-in", menu)),
                        ))
                    })
                    .into_any_element(),
            )
        };
        let tabs_w: f32 =
            tabs.iter().map(|t| tab_w(*t)).sum::<f32>() + if more.is_empty() { 0.0 } else { 80.0 };
        for tab in tabs {
            // A view (Issues, Log…) opens inside the connection tab, which
            // stays lit: clicking it goes back.
            let on = tab == self.tab || (self.in_view() && tab == self.device_tab);
            let n = count(tab);
            row = row.child(
                div()
                    .id(SharedString::from(format!("tab-{}", tab.label())))
                    .occlude()
                    .flex_none()
                    .h(px(26.0))
                    .px(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.muted })
                    .when(on, |d| d.bg(t.raised).shadow(t.elev()))
                    .when(!on, |d| d.hover(|d| d.bg(t.hover)))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.tab = tab;
                        // The Board view has no tabs: a tab opens its list.
                        if this.view == ViewMode::Board {
                            this.view = ViewMode::Cards;
                        }
                        cx.notify();
                    }))
                    .child(tab.label())
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(10.5))
                            .text_color(if tab == Tab::Issues && n > 0 {
                                t.warn
                            } else {
                                t.faint
                            })
                            .child(if tab == Tab::Leftovers {
                                String::new()
                            } else {
                                n.to_string()
                            }),
                    ),
            );
        }
        // The More menu sits after the connection tabs.
        if let Some(m) = more_el.take() {
            row = row.child(m);
        }
        // Empty bar between the tabs and the buttons (part of the drag area).
        bar = bar
            .child(row.child(div().flex_1().min_w(px(24.0)).h_full()))
            .children(self.command_button(t, avail - tabs_w, cx))
            .child(div().w(px(16.0)).flex_none().h_full());

        let seg = |id: &'static str,
                   glyph: &'static str,
                   on: bool,
                   tipt: String,
                   mode: ViewMode,
                   cx: &mut Context<Self>| {
            div()
                .id(id)
                .occlude()
                .w(px(26.0))
                .h(px(22.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .when(on, |d| d.bg(t.raised).shadow(t.elev()))
                .tooltip(tip(t, tipt))
                .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.view = mode;
                    cx.notify();
                }))
                .child(ico(glyph, 13.0, if on { t.text } else { t.faint }))
        };
        bar = bar
            .child(
                div()
                    .flex()
                    .gap(px(2.0))
                    .p(px(2.0))
                    .mr(px(2.0))
                    .rounded(px(8.0))
                    .bg(t.well)
                    // Cards, Table and Board lay out devices; the Issues and
                    // Log tabs are lists, so the switch hides there.
                    .when(
                        matches!(
                            self.tab,
                            Tab::Issues | Tab::Log | Tab::Leftovers | Tab::Fleet
                        ),
                        |e| e.invisible(),
                    )
                    .child(seg(
                        "cards",
                        "cards",
                        self.view == ViewMode::Cards,
                        keys(tr("cards-tip")),
                        ViewMode::Cards,
                        cx,
                    ))
                    .child(seg(
                        "table",
                        "table",
                        self.view == ViewMode::Table,
                        keys(tr("table-tip")),
                        ViewMode::Table,
                        cx,
                    ))
                    // Macs have no PCIe slots or chipset link to map.
                    .when(!cfg!(target_os = "macos"), |e| {
                        e.child(seg(
                            "board",
                            "board",
                            self.view == ViewMode::Board,
                            keys(tr("board-tip")),
                            ViewMode::Board,
                            cx,
                        ))
                    })
                    .child(seg(
                        "tree",
                        "tree",
                        self.view == ViewMode::Tree,
                        keys(tr("tree-tip")),
                        ViewMode::Tree,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("scan")
                    .occlude()
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .text_color(if self.scanning { t.faint } else { t.muted })
                    .hover(|d| d.bg(t.hover))
                    .tooltip(tip(t, tr("scan-tip")))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| this.scan(cx)))
                    .child(if self.scanning {
                        spinner(14.0, t.muted).into_any_element()
                    } else {
                        ico("refresh", 14.0, t.muted).into_any_element()
                    })
                    .child(if self.scanning {
                        tr("scanning")
                    } else {
                        tr("scan")
                    }),
            )
            .when_some(self.update_pill().map(str::to_string), |bar, v| {
                let ready = self.update_ready();
                bar.child(
                    div()
                        .id("update-pill")
                        .occlude()
                        .h(px(24.0))
                        .px(px(9.0))
                        .ml(px(4.0))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .rounded(px(12.0))
                        .cursor_pointer()
                        .bg(t.sel_bg)
                        .text_color(t.accent)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .hover(|d| d.opacity(0.85))
                        .tooltip(tip(
                            t,
                            if ready {
                                msg!("update-ready-tip", version = &v)
                            } else {
                                msg!("update-out-tip", version = &v)
                            },
                        ))
                        .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if ready {
                                this.restart_to_update(cx)
                            } else {
                                this.open_settings(Some(settings_view::Section::Updates), cx)
                            }
                        }))
                        .child(ico("refresh", 12.0, t.accent))
                        .child(if ready {
                            tr("restart-update")
                        } else {
                            tr("update")
                        }),
                )
            })
            .child(
                div()
                    .id("settings-open")
                    .occlude()
                    .size(px(28.0))
                    .ml(px(2.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .hover(|d| d.bg(t.hover))
                    .tooltip(tip(t, keys(tr("settings-tip"))))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| this.open_settings(None, cx)))
                    .child(ico("settings", 15.0, t.muted)),
            )
            .child(
                div()
                    .id("theme")
                    .occlude()
                    .size(px(28.0))
                    .ml(px(2.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .hover(|d| d.bg(t.hover))
                    .tooltip(tip(
                        t,
                        keys(if self.theme_pref.is_none() {
                            tr("theme-system-tip")
                        } else {
                            tr("theme-tip")
                        }),
                    ))
                    .press(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.toggle_theme(window, cx)
                        }),
                    )
                    .child(ico(
                        if t.mode == Mode::Dark { "sun" } else { "moon" },
                        15.0,
                        t.muted,
                    )),
            );
        if !cfg!(target_os = "macos")
            && (cfg!(windows)
                || matches!(
                    window.window_decorations(),
                    gpui::Decorations::Client { .. }
                ))
        {
            for (id, glyph, area) in [
                ("min", "minimise", WindowControlArea::Min),
                ("max", "maximise", WindowControlArea::Max),
                ("close", "close", WindowControlArea::Close),
            ] {
                let close = area == WindowControlArea::Close;
                bar = bar.child(
                    div()
                        .id(id)
                        .w(px(46.0))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .window_control_area(area)
                        .occlude()
                        .hover(move |d| {
                            if close {
                                d.bg(t.close_hover)
                            } else {
                                d.bg(t.hover)
                            }
                        })
                        .when(!cfg!(windows), |d| {
                            d.on_click(move |_, window, _| match area {
                                WindowControlArea::Min => window.minimize_window(),
                                WindowControlArea::Max => window.zoom_window(),
                                _ => window.remove_window(),
                            })
                        })
                        .child(ico(glyph, 13.0, t.muted)),
                );
            }
        }
        bar.into_any_element()
    }

    /// "Find or run a command  Ctrl+K", in what room the tabs leave: the
    /// whole of it, the shortcut alone, or nothing.
    fn command_button(&self, t: &Theme, room: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let label = tr("find-or-run");
        let full = text_w(label, 12.0, false) + 95.0;
        let long = room > full + 40.0;
        if !long && room < 130.0 {
            return None;
        }
        Some(
            div()
                .id("commands")
                .occlude()
                .flex_none()
                .h(px(26.0))
                .px(px(9.0))
                .mr(px(8.0))
                .flex()
                .items_center()
                .gap(px(7.0))
                .rounded(px(7.0))
                .bg(t.well)
                .border_1()
                .border_color(t.line)
                .text_size(px(12.0))
                .text_color(t.faint)
                .cursor_pointer()
                .hover(|e| e.text_color(t.text))
                .tooltip(tip(t, label))
                .press(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.open_palette(window, cx)),
                )
                .child(ico("search", 12.0, t.faint))
                .when(long, |e| e.child(label))
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(10.5))
                        .child(keys("Ctrl+K")),
                )
                .into_any_element(),
        )
    }

    fn kpi_strip(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(snap) = &self.snap else {
            return div().into_any_element();
        };
        let k = state::kpis(snap, &self.issues);
        let pct = |a: usize, b: usize| if b == 0 { 0.0 } else { a as f32 / b as f32 };
        // Icon, label, value, note, colour, value colour, bar fill, tab it opens.
        type Tile = (
            &'static str,
            &'static str,
            String,
            String,
            Hsla,
            Hsla,
            f32,
            Tab,
        );
        let tiles: [Tile; 5] = [
            (
                "plug",
                "devices",
                k.devices.to_string(),
                msg!("count-ports", count = k.ports),
                t.accent,
                t.text,
                1.0,
                Tab::All,
            ),
            (
                "bolt",
                "full-speed",
                if k.linked == 0 {
                    "—".to_string()
                } else {
                    format!("{}/{}", k.full, k.linked)
                },
                if k.linked == 0 {
                    tr("no-speeds").to_string()
                } else {
                    format!("{} %", (pct(k.full, k.linked) * 100.0).round())
                },
                t.ok,
                t.text,
                pct(k.full, k.linked),
                Tab::All,
            ),
            (
                "warn",
                "slow-links",
                k.slow.len().to_string(),
                k.slow.first().cloned().unwrap_or_else(|| tr("none").into()),
                t.warn,
                if k.slow.is_empty() { t.text } else { t.warn },
                pct(k.slow.len(), k.linked.max(1)),
                Tab::Issues,
            ),
            (
                "dropout",
                "dropouts",
                k.dropouts.to_string(),
                tr("today-short").into(),
                t.bad,
                if k.dropouts == 0 { t.text } else { t.bad },
                if k.dropouts == 0 { 0.0 } else { 1.0 },
                Tab::Issues,
            ),
            (
                "unknown",
                "drivers",
                k.no_driver.to_string(),
                k.no_driver_first
                    .clone()
                    .unwrap_or_else(|| tr("all-fine").into()),
                t.bad,
                if k.no_driver == 0 { t.text } else { t.bad },
                pct(k.no_driver, k.devices.max(1)),
                Tab::Issues,
            ),
        ];
        // Five across while each tile gets 175 px; otherwise three per row,
        // then two, so values and notes stay readable.
        let inner = self.list_w - 28.0;
        let cols: f32 = if inner >= 5.0 * 175.0 + 4.0 * 8.0 {
            5.0
        } else if inner >= 3.0 * 175.0 + 2.0 * 8.0 {
            3.0
        } else {
            2.0
        };
        let tile_w = (inner - (cols - 1.0) * 8.0) / cols;
        let mut row = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .px(px(14.0))
            .pt(px(12.0))
            .pb(px(2.0));
        for (i, (glyph, label, value, sub, fg, value_fg, fill, tab)) in
            tiles.into_iter().enumerate()
        {
            row = row.child(
                div()
                    .id(("kpi", i))
                    .when(cols == 5.0, |e| e.flex_1())
                    .when(cols < 5.0, |e| e.flex_none().w(px(tile_w)))
                    .min_w_0()
                    .px(px(11.0))
                    .py(px(9.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .rounded(px(10.0))
                    .bg(t.raised)
                    .shadow(t.elev())
                    .border_1()
                    .border_color(t.none)
                    .hover(|s| {
                        s.bg(t.card_hover)
                            .border_color(t.hover_ring)
                            .shadow(t.float())
                    })
                    .tooltip(tip(t, kpi_tip(label, &self.issues)))
                    .cursor_pointer()
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.tab = tab;
                        // The Board view has no tabs: a tab opens its list.
                        if this.view == ViewMode::Board {
                            this.view = ViewMode::Cards;
                        }
                        if let Some(id) = kpi_device(label, &this.issues) {
                            this.selected = Some(id);
                            this.engines_open = false;
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_size(px(10.5))
                            .text_color(t.faint)
                            .child(ico(glyph, 12.0, fg))
                            .child(tr(label).to_uppercase()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_size(px(20.0))
                                    .text_color(value_fg)
                                    .child(value.clone()),
                            )
                            .child({
                                let tile = (self.list_w - 28.0 - 32.0) / 5.0 - 22.0;
                                let sub_w = tile - text_w(&value, 20.0, true) - 6.0;
                                line_w(sub, sub_w).text_size(px(11.0)).text_color(t.faint)
                            }),
                    )
                    .child(
                        div().h(px(3.0)).rounded(px(2.0)).bg(t.lane_off).child(
                            div()
                                .h_full()
                                .w(gpui::relative(fill.clamp(0.0, 1.0)))
                                .rounded(px(2.0))
                                .bg(fg),
                        ),
                    ),
            );
        }
        row.into_any_element()
    }

    fn content(&self, t: &Theme, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(full) = &self.snap else {
            return div().into_any_element();
        };
        // The find box narrows what's shown (cards, table, issues).
        let filtered;
        let snap = if !self.narrowed() {
            full
        } else {
            filtered = self.filtered_snapshot(full);
            &*filtered
        };
        // For 200 ms after a device goes, its row is still drawn, fading.
        let snap = match &self.going {
            Some(both) if !self.narrowed() => both,
            _ => snap,
        };
        let shown = snap.visible().filter(|d| self.tab.shows(d)).count();
        let total = full.visible().filter(|d| self.tab.shows(d)).count();
        let inner: AnyElement = if self.tab == Tab::Issues {
            self.issues_list(t, cx)
        } else if self.tab == Tab::Log {
            self.log_list(t, cx)
        } else if self.tab == Tab::Leftovers {
            self.leftovers_list(t, cx)
        } else if self.tab == Tab::Fleet {
            self.fleet_list(t, cx)
        } else if self.view == ViewMode::Table && !self.filters.contains(&Filter::Free) {
            self.table(t, snap, cx)
        } else if self.view == ViewMode::Tree && !self.filters.contains(&Filter::Free) {
            self.tree(t, snap, cx)
        } else {
            let width = f32::from(window.viewport_size().width) - self.panel_w() - 28.0;
            let cols = if width >= 900.0 {
                3
            } else if width >= 560.0 {
                2
            } else {
                1
            };
            let mut cards = state::cards(snap, self.tab);
            // Free ports: on All and USB as a card, and on PCIe and Storage
            // too when the Free ports filter asks for them.
            let free_only = self.filters.contains(&Filter::Free);
            let free = if free_only
                || (!self.narrowed() && matches!(self.tab, Tab::All | Tab::Bus(Bus::Usb)))
            {
                self.free_lines(full)
            } else {
                Vec::new()
            };
            if !free.is_empty() {
                cards.push(Card {
                    id: "free".into(),
                    name: tr("free-ports").into(),
                    icon: "plug",
                    spec: tr("nothing-connected").into(),
                    pill: Some((
                        format!("{}", free.iter().map(|f| f.n).sum::<usize>()),
                        Level::Neutral,
                    )),
                    lanes: None,
                    devices: Vec::new(),
                });
            }
            let col_w = (self.list_w - 28.0 - 10.0 * (cols as f32 - 1.0)) / cols as f32;
            let line = ui::density().card_line();
            let mut page = div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .px(px(14.0))
                .pt(px(12.0))
                .pb(px(12.0));
            let groups = if self.group_ports {
                state::grouped(snap, cards)
            } else {
                state::ungrouped(cards)
            };
            for group in groups {
                if let Some(h) = group.heading {
                    page = page.child(place_heading(t, h, self.list_w - 28.0).pt(px(4.0)));
                }
                let mut grid = div().flex().gap(px(10.0)).items_start();
                for col in state::masonry(group.cards, cols, line) {
                    let mut c = div().flex_1().min_w_0().flex().flex_col().gap(px(10.0));
                    for card in col {
                        c = c.child(self.card(t, &card, &free, col_w, cx));
                    }
                    grid = grid.child(c);
                }
                page = page.child(grid);
            }
            page.into_any_element()
        };
        // Issues, Log, Leftovers and Fleet list other things and filter
        // them themselves; the device count says nothing about them.
        let lists_devices = !matches!(
            self.tab,
            Tab::Issues | Tab::Log | Tab::Leftovers | Tab::Fleet
        );
        let free_shown = self.filters.contains(&Filter::Free) && !self.free_lines(full).is_empty();
        let inner: AnyElement = if lists_devices && shown == 0 && self.narrowed() && !free_shown {
            div()
                .p(px(24.0))
                .text_color(t.faint)
                .child(if self.find.trim().is_empty() {
                    tr("nothing-matches").to_string()
                } else {
                    msg!("nothing-found", query = self.find.trim())
                })
                .into_any_element()
        } else {
            inner
        };
        let table_view = matches!(self.view, ViewMode::Table | ViewMode::Tree)
            && matches!(self.tab, Tab::All | Tab::Bus(_))
            && self.snap.is_some();
        // A new tab or view settles in (DESIGN.md › Motion); a rescan of the
        // same one doesn't.
        let inner = div()
            .flex()
            .flex_col()
            .when(table_view, |e| e.flex_1().min_h_0())
            .child(inner)
            .moves(
                motion_id("list", &format!("{:?}{:?}", self.tab, self.view)),
                settle(140),
                |e, d| e.opacity(d).mt(px(4.0 * (1.0 - d))),
            );
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.find_bar(t, window, shown, total, cx))
            // The table scrolls its own rows under a fixed header.
            .child(if table_view {
                div().flex_1().min_h_0().flex().flex_col().child(inner)
            } else {
                self.scrolls(t, "content", |e| e.child(inner))
            })
            .into_any_element()
    }

    /// Does `d` match every word in the find box? Looks at the name, kind,
    /// bus, port, maker, part number, IDs and issue text.
    /// The snapshot narrowed by the find box and filters, reused until one
    /// of them or the devices change.
    fn filtered_snapshot(&self, full: &Snapshot) -> std::rc::Rc<Snapshot> {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.snap_gen.hash(&mut h);
        self.find.hash(&mut h);
        format!("{:?}", self.filters).hash(&mut h);
        let key = h.finish();
        if let Some((k, s)) = self.filtered.borrow().as_ref()
            && *k == key
        {
            return s.clone();
        }
        let q = plugged_core::query::Query::parse(&self.find);
        let s = std::rc::Rc::new(Snapshot {
            devices: full
                .devices
                .iter()
                .filter(|d| self.matches_query(&q, d, full))
                .cloned()
                .collect(),
            ports: full.ports.clone(),
            memory_slots: full.memory_slots,
            notes: full.notes.clone(),
            board: full.board.clone(),
        });
        *self.filtered.borrow_mut() = Some((key, s.clone()));
        s
    }

    fn matches(&self, d: &Device, snap: &Snapshot) -> bool {
        self.matches_query(&plugged_core::query::Query::parse(&self.find), d, snap)
    }

    /// Does `d` match the parsed find box `q` and the filter chips?
    fn matches_query(&self, q: &plugged_core::query::Query, d: &Device, snap: &Snapshot) -> bool {
        let mut hay = format!(
            "{} {} {} {} {:?} {} {}",
            d.name,
            d.kind.group(),
            d.bus_label,
            d.bus.label(),
            d.kind,
            i18n::label(d.kind.group()),
            i18n::label(d.bus.label())
        );
        if let Some(p) = d.port.as_deref().and_then(|p| snap.port(p)) {
            hay.push(' ');
            hay.push_str(&p.name);
        }
        if let Some(m) = &d.manufacturer {
            hay.push(' ');
            hay.push_str(m);
        }
        if let (Some(v), Some(p)) = (d.vendor_id, d.product_id) {
            hay.push_str(&format!(" {v:04x} {p:04x} {v:04x}:{p:04x}"));
        }
        for (_, v) in &d.extra {
            hay.push(' ');
            hay.push_str(v);
        }
        for i in self.issues.iter().filter(|i| i.device == d.id) {
            hay.push(' ');
            hay.push_str(&i.title);
            hay.push(' ');
            hay.push_str(i.kind.label());
        }
        let hay = hay.to_lowercase();
        // Words match the text; bus:, kind:, is: and speed: narrow by field
        // (F53).
        let words = q.words.iter().all(|w| hay.contains(w.as_str())) && q.keys_match(d);
        let connection: Vec<Filter> = self
            .filters
            .iter()
            .copied()
            .filter(|f| Filter::CONNECTION.contains(f))
            .collect();
        let by_connection =
            connection.is_empty() || connection.iter().any(|f| f.test(d, snap, &self.issues));
        let by_state = self
            .filters
            .iter()
            .filter(|f| Filter::STATE.contains(f))
            .all(|f| f.test(d, snap, &self.issues));
        words && by_connection && by_state && !self.filters.contains(&Filter::Free)
    }

    /// The Free ports card's lines for this tab, connection filters and
    /// find box.
    fn free_lines(&self, snap: &Snapshot) -> Vec<state::Free> {
        use state::FreeKind as K;
        let by_tab = |k: K| match self.tab {
            Tab::Bus(Bus::Usb) => matches!(k, K::Usb | K::UsbC),
            Tab::Bus(Bus::Pcie) => k == K::Slot,
            Tab::Bus(Bus::Storage) => matches!(k, K::Slot | K::Sata),
            _ => true,
        };
        let connection: Vec<Filter> = self
            .filters
            .iter()
            .copied()
            .filter(|f| Filter::CONNECTION.contains(f))
            .collect();
        let by_filter = |k: K| {
            connection.is_empty()
                || connection.iter().any(|f| match f {
                    Filter::Usb => matches!(k, K::Usb | K::UsbC),
                    Filter::UsbC => k == K::UsbC,
                    Filter::Pcie | Filter::Nvme => k == K::Slot,
                    Filter::Sata => k == K::Sata,
                    _ => false,
                })
        };
        let q = self.find.to_lowercase();
        state::free_all(snap)
            .into_iter()
            .filter(|f| by_tab(f.kind) && by_filter(f.kind))
            .filter(|f| {
                let hay = format!("{} {}", f.label, f.tip).to_lowercase();
                q.split_whitespace().all(|w| hay.contains(w))
            })
            .collect()
    }

    /// The find box or a chip narrows what's shown.
    fn narrowed(&self) -> bool {
        !self.find.trim().is_empty() || !self.filters.is_empty()
    }

    fn toggle(&mut self, f: Filter, cx: &mut Context<Self>) {
        match self.filters.iter().position(|x| *x == f) {
            Some(i) => {
                self.filters.remove(i);
            }
            None => self.filters.push(f),
        }
        cx.notify();
    }

    /// The find box above the list (Ctrl+F; Esc clears it).
    fn find_bar(
        &self,
        t: &Theme,
        window: &Window,
        shown: usize,
        total: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.find_focus.is_focused(window);
        let empty = self.find.is_empty();
        let field = div()
            .id("find")
            .key_context("Find")
            .tooltip(tip(t, tr("find-help")))
            .track_focus(&self.find_focus)
            .on_action(cx.listener(|this, _: &ClearFind, window, cx| {
                if this.find.is_empty() {
                    window.focus(&this.focus);
                }
                this.find.clear();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FindBackspace, _, cx| {
                this.find.pop();
                cx.notify();
            }))
            // Paste: the first line of the clipboard, without control
            // characters, up to the box's 80 characters.
            .on_action(cx.listener(|this, _: &FindPaste, _, cx| {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    let line = text.lines().next().unwrap_or("").trim();
                    let room = 80usize.saturating_sub(this.find.chars().count());
                    this.find
                        .extend(line.chars().filter(|c| !c.is_control()).take(room));
                    cx.notify();
                }
            }))
            // Delete the last word (and any spaces after it).
            .on_action(cx.listener(|this, _: &FindDeleteWord, _, cx| {
                let keep = plugged_core::query::delete_last_word(&this.find).len();
                this.find.truncate(keep);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                let m = &e.keystroke.modifiers;
                if m.control || m.alt || m.platform || m.function {
                    return;
                }
                if let Some(ch) = e.keystroke.key_char.as_deref()
                    && !ch.chars().any(char::is_control)
                    && this.find.chars().count() < 80
                {
                    this.find.push_str(ch);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.find_focus);
                cx.notify();
            }))
            .w(px(240.0))
            .flex_none()
            .h(px(28.0))
            .px(px(9.0))
            .flex()
            .items_center()
            .gap(px(7.0))
            .rounded(px(8.0))
            .bg(t.well)
            .border_1()
            .border_color(if focused { t.accent } else { t.line })
            .cursor_text()
            .child(ico(
                "search",
                13.0,
                if focused { t.accent } else { t.faint },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    // The caret while focused: a thin bar after the text,
                    // or before the placeholder when there's none.
                    .when(empty, |d| {
                        d.text_color(t.faint)
                            .when(focused, |d| {
                                d.child(div().w(px(1.5)).h(px(15.0)).mr(px(1.0)).bg(t.accent))
                            })
                            .child(tr("find-placeholder"))
                    })
                    .when(!empty, |d| {
                        d.text_color(t.text)
                            .child(self.find.clone())
                            .when(focused, |d| {
                                d.child(div().w(px(1.5)).h(px(15.0)).ml(px(1.0)).bg(t.accent))
                            })
                    }),
            )
            .when(!empty, |d| {
                d.child(
                    div()
                        .id("find-clear")
                        .size(px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .hover(|e| e.bg(t.hover))
                        .tooltip(tip(t, tr("clear-esc")))
                        .press(cx.listener(|this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            window.focus(&this.find_focus);
                            this.find.clear();
                            cx.notify();
                        }))
                        .child(ico("close", 11.0, t.muted)),
                )
            });
        // On a narrow window the Ctrl+F hint goes first, then the Details
        // label (its icon stays).
        // What's left for the views once the find box, Filter (and its
        // chosen filters) and Details have their room. On a narrow window
        // the Ctrl+F hint goes first, then the Details label, then views
        // move into the ⋯ menu.
        let filters_w: f32 = self
            .filters
            .iter()
            .map(|f| text_w(f.label(), 12.0, false) + 48.0)
            .sum();
        let group_w = if self.shows_cards() { 36.0 } else { 0.0 };
        let fixed = 28.0 + 240.0 + 110.0 + group_w + filters_w + 5.0 * 12.0;
        let all_views = self.views_w();
        let roomy = self.list_w >= fixed + all_views + 90.0 + 60.0;
        let details_label = self.list_w >= fixed + all_views + 90.0;
        let views_room = self.list_w - fixed - if details_label { 90.0 } else { 34.0 };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(14.0))
            .pt(px(12.0))
            .child(field)
            .child(self.chips(t, cx))
            .child(self.view_buttons(t, views_room, cx))
            .child(div().flex_1())
            .when(self.narrowed() || roomy, |row| {
                row.child(
                    div()
                        .flex_none()
                        .text_size(px(11.5))
                        .text_color(t.faint)
                        .child(if self.narrowed() {
                            msg!("range-count", shown = shown, total = total)
                        } else {
                            keys("Ctrl+F")
                        }),
                )
            })
            .when(!matches!(self.tab, Tab::Leftovers | Tab::Fleet), |row| {
                row.child(
                    div()
                        .id("panel-toggle")
                        .flex_none()
                        .h(px(28.0))
                        .px(px(8.0))
                        .ml(px(6.0))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .text_color(t.muted)
                        .hover(|e| e.bg(t.hover))
                        // Pressed while the panel shows.
                        .when(!self.panel_hidden && !self.panel_closing, |e| {
                            e.bg(t.raised).shadow(t.elev()).text_color(t.text)
                        })
                        .tooltip(tip(
                            t,
                            keys(if self.panel_hidden {
                                tr("show-panel")
                            } else {
                                tr("hide-panel")
                            }),
                        ))
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.set_panel_hidden(!this.panel_hidden, cx)
                        }))
                        .child(ico("info", 13.0, t.muted))
                        .when(details_label, |e| e.child(tr("details"))),
                )
            })
            .into_any_element()
    }

    /// Issues, Log, Leftovers (Windows) and Fleet: views of the main area,
    /// in the find row. The one showing is raised; clicking it again goes
    /// back to the connection tab it came from.
    fn views(&self) -> Vec<(Tab, Option<usize>)> {
        // They cover the whole computer, so they sit on the All tab only.
        if !self.in_view() && self.device_tab != Tab::All {
            return Vec::new();
        }
        let mut v = vec![
            (Tab::Issues, Some(self.issues.len())),
            (Tab::Log, Some(self.history.events.len())),
        ];
        // Windows keeps devices and drivers after they're unplugged. No
        // count: it isn't known until the list is read.
        if cfg!(windows) {
            v.push((Tab::Leftovers, None));
        }
        v.push((Tab::Fleet, Some(self.fleet.as_ref().map_or(0, Vec::len))));
        v
    }

    /// Back (or Forward, `forward`) to the tab or view visited before.
    fn go(&mut self, forward: bool, cx: &mut Context<Self>) {
        let next = if forward {
            self.nav_forward.pop()
        } else {
            self.nav_back.pop()
        };
        let Some(tab) = next else { return };
        if forward {
            self.nav_back.push(self.tab);
        } else {
            self.nav_forward.push(self.tab);
        }
        self.tab = tab;
        self.nav_seen = tab;
        if self.view == ViewMode::Board && tab != Tab::All {
            self.view = ViewMode::Cards;
        }
        cx.notify();
    }

    /// Issues, Log, Leftovers or Fleet is showing instead of the devices.
    fn in_view(&self) -> bool {
        matches!(
            self.tab,
            Tab::Issues | Tab::Log | Tab::Leftovers | Tab::Fleet
        )
    }

    /// One view button's width.
    fn view_w(&self, tab: Tab, n: Option<usize>) -> f32 {
        18.0 + 2.0
            + text_w(tab.label(), 12.5, false)
            + n.map_or(0.0, |n| 6.0 + text_w(&n.to_string(), 10.5, true))
            + if self.tab == tab { 16.0 } else { 0.0 }
    }

    /// Every view's width together, with the group's divider.
    fn views_w(&self) -> f32 {
        let views = self.views();
        if views.is_empty() {
            return 0.0;
        }
        11.0 + views
            .iter()
            .map(|(tab, n)| self.view_w(*tab, *n))
            .sum::<f32>()
    }

    /// Go to a view, or back to the devices if it's the one showing.
    fn toggle_view(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = if self.tab == tab {
            self.device_tab
        } else {
            tab
        };
        // The Board view has no lists: a view opens as cards.
        if self.view == ViewMode::Board {
            self.view = ViewMode::Cards;
        }
        self.views_open = false;
        cx.notify();
    }

    fn view_buttons(&self, t: &Theme, room: f32, cx: &mut Context<Self>) -> AnyElement {
        // The views that fit in `room`, in order; the rest go in ⋯ (which
        // takes 34 px itself).
        let views = self.views();
        if views.is_empty() {
            return div().into_any_element();
        }
        let fits_all = self.views_w() <= room;
        let mut used = 11.0 + if fits_all { 0.0 } else { 34.0 };
        let mut shown = Vec::new();
        let mut hidden = Vec::new();
        for (tab, n) in views {
            let w = self.view_w(tab, n);
            if hidden.is_empty() && used + w <= room {
                used += w;
                shown.push((tab, n));
            } else {
                hidden.push((tab, n));
            }
        }
        let mut group = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(2.0))
            .pl(px(10.0))
            .border_l_1()
            .border_color(t.line);
        for (tab, n) in shown {
            let on = self.tab == tab;
            group = group.child(
                div()
                    .id(SharedString::from(format!("view-{}", tab.label())))
                    .h(px(26.0))
                    .px(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.muted })
                    .when(on, |d| d.bg(t.raised).shadow(t.elev()))
                    .when(!on, |d| d.hover(|d| d.bg(t.hover)))
                    .tooltip(tip(
                        t,
                        if on {
                            keys(tr("back-to-devices"))
                        } else {
                            msg!("show-view", view = tab.label())
                        },
                    ))
                    .press(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_view(tab, cx)),
                    )
                    .child(tab.label())
                    .when_some(n, |d, n| {
                        d.child(
                            div()
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(if tab == Tab::Issues && n > 0 {
                                    t.warn
                                } else {
                                    t.faint
                                })
                                .child(n.to_string()),
                        )
                    })
                    .when(on, |d| d.child(ico("close", 10.0, t.muted))),
            );
        }
        if !hidden.is_empty() {
            let hidden_on = hidden.iter().any(|(tab, _)| *tab == self.tab);
            let mut menu = div()
                .id("views-menu")
                .mt(px(6.0))
                .w(px(180.0))
                .p(px(4.0))
                .flex()
                .flex_col()
                .rounded(px(10.0))
                .bg(t.menu)
                .border_1()
                .border_color(t.menu_edge)
                .shadow(t.float())
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.views_open = false;
                    cx.notify();
                }));
            for (tab, n) in hidden {
                let on = tab == self.tab;
                menu =
                    menu.child(
                        div()
                            .id(SharedString::from(format!("views-{}", tab.label())))
                            .h(px(28.0))
                            .px(px(8.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .when(on, |e| e.bg(t.sel_bg))
                            .hover(|e| e.bg(t.hover))
                            .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.toggle_view(tab, cx)
                            }))
                            .child(tab.label())
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_size(px(10.5))
                                    .text_color(if tab == Tab::Issues && n.unwrap_or(0) > 0 {
                                        t.warn
                                    } else {
                                        t.faint
                                    })
                                    .child(n.map(|n| n.to_string()).unwrap_or_default()),
                            ),
                    );
            }
            group = group.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(
                        div()
                            .id("views-more")
                            .size(px(26.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .cursor_pointer()
                            // Raised while the view showing is one of these.
                            .when(hidden_on, |d| d.bg(t.raised).shadow(t.elev()))
                            .when(!hidden_on, |d| d.hover(|d| d.bg(t.hover)))
                            .tooltip(tip(t, tr("more-views")))
                            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.views_open = !this.views_open;
                                cx.notify();
                            }))
                            .child(ico("dots", 14.0, if hidden_on { t.text } else { t.muted })),
                    )
                    .when(self.views_open, |e| {
                        e.child(gpui::deferred(
                            gpui::anchored()
                                .snap_to_window()
                                .child(menu_in("views-in", menu)),
                        ))
                    }),
            );
        }
        group.into_any_element()
    }

    /// The detail panel's width, 0 while hidden.
    fn panel_w(&self) -> f32 {
        if self.shows_panel() { PANEL_W } else { 0.0 }
    }

    /// The detail panel shows on tabs about devices. Leftovers and Fleet
    /// list other things, so a device's details there would be stale.
    fn shows_panel(&self) -> bool {
        !self.panel_hidden && !matches!(self.tab, Tab::Leftovers | Tab::Fleet)
    }

    /// Hide or show the detail panel; remembered.
    fn set_panel_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.panel_hidden = hidden) })
            .detach();
        if !hidden {
            // Showing (also mid-slide away): slide in.
            if self.panel_hidden || self.panel_closing {
                self.panel_hidden = false;
                self.panel_closing = false;
                self.panel_gen += 1;
                cx.notify();
            }
            return;
        }
        if self.panel_hidden || self.panel_closing {
            return;
        }
        // Slide away, then hide.
        self.panel_closing = true;
        self.panel_gen += 1;
        let generation = self.panel_gen;
        let out_ms = if self.motion() { PANEL_OUT_MS } else { 0 };
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(out_ms))
                .await;
            let _ = this.update(cx, |m, cx| {
                if m.panel_closing && m.panel_gen == generation {
                    m.panel_closing = false;
                    m.panel_hidden = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Whether the cards are what's listed now.
    fn shows_cards(&self) -> bool {
        self.view == ViewMode::Cards
            && matches!(self.tab, Tab::All | Tab::Bus(_))
            && !self.filters.contains(&Filter::Free)
    }

    /// Beside Filter, over the cards only: ports under headings or one list.
    fn group_switch(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let on = self.group_ports;
        div()
            .id("group-ports")
            .flex_none()
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.0))
            .cursor_pointer()
            .border_1()
            .border_color(t.line)
            .when(on, |e| e.bg(t.sel_bg))
            .when(!on, |e| e.bg(t.raised).hover(|e| e.bg(t.row_hover)))
            .tooltip(tip(
                t,
                tr(if on {
                    "ungroup-ports-tip"
                } else {
                    "group-ports-tip"
                }),
            ))
            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.set_group_ports(!this.group_ports, cx)
            }))
            .child(ico("back-panel", 14.0, if on { t.accent } else { t.faint }))
            .into_any_element()
    }

    /// The filter chips: connection, then state, then Clear when any is on.
    fn chips(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let n = self.filters.len();
        let on = n > 0;
        let button = div()
            .id("filter-button")
            .flex_none()
            .h(px(28.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .gap(px(7.0))
            .rounded(px(8.0))
            .cursor_pointer()
            .border_1()
            .border_color(if on || self.filter_open {
                t.accent
            } else {
                t.line
            })
            .when(on, |e| e.bg(t.sel_bg))
            .when(!on, |e| e.bg(t.raised).hover(|e| e.bg(t.row_hover)))
            .text_size(px(12.0))
            .text_color(if on { t.text } else { t.muted })
            .tooltip(tip(t, tr("filter-tip")))
            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.filter_open = !this.filter_open;
                cx.notify();
            }))
            .child(ico("filter", 13.0, if on { t.accent } else { t.faint }))
            .child(tr("filter"))
            .when(on, |e| {
                e.child(
                    div()
                        .px(px(5.0))
                        .rounded_full()
                        .bg(t.accent)
                        .text_color(t.bg)
                        .font_family(MONO)
                        .text_size(px(10.5))
                        .child(n.to_string()),
                )
            })
            .child(ico("chevron-down", 11.0, t.faint));

        // The menu: connection filters widen each other, state filters narrow.
        let row = |f: Filter, cx: &mut Context<Self>| {
            let checked = self.filters.contains(&f);
            div()
                .id(SharedString::from(format!("filter-{}", f.label())))
                .h(px(30.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(|e| e.bg(t.row_hover))
                .pick(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(f, cx)))
                .child(
                    div()
                        .size(px(16.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if checked { t.accent } else { t.line })
                        .when(checked, |e| e.bg(t.accent))
                        .when(checked, |e| e.child(ico("check", 12.0, t.bg))),
                )
                .child(ico(
                    f.icon(),
                    14.0,
                    if checked { t.accent } else { t.muted },
                ))
                .child(
                    div()
                        .flex_none()
                        .w(px(78.0))
                        .text_color(t.text)
                        .child(f.label()),
                )
                .child(
                    line_w(f.tip(), 200.0)
                        .text_size(px(11.0))
                        .text_color(t.faint),
                )
        };
        let heading = |text: &'static str| {
            div()
                .px(px(8.0))
                .pt(px(6.0))
                .pb(px(2.0))
                .text_size(px(11.0))
                .text_color(t.faint)
                .child(text)
        };
        let mut menu = div()
            .id("filter-menu")
            .occlude()
            .mt(px(4.0))
            .w(px(360.0))
            .p(px(4.0))
            .flex()
            .flex_col()
            .rounded(px(10.0))
            .bg(t.menu)
            .border_1()
            .border_color(t.menu_edge)
            .shadow(t.float())
            .text_size(px(12.0))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.filter_open = false;
                cx.notify();
            }))
            .child(heading(tr("connection-filter")));
        for f in Filter::CONNECTION {
            menu = menu.child(row(f, cx));
        }
        menu = menu
            .child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(t.line))
            .child(heading(tr("state-filter")));
        for f in Filter::STATE {
            menu = menu.child(row(f, cx));
        }
        menu = menu
            .child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(t.line))
            .child(heading(tr("instead-of-devices")));
        for f in Filter::EMPTY {
            menu = menu.child(row(f, cx));
        }
        menu = menu
            .child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(t.line))
            .child(
                div()
                    .id("filter-clear")
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_color(if on { t.accent } else { t.faint })
                    .when(on, |e| e.hover(|e| e.bg(t.row_hover)))
                    .pick(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.filters.clear();
                        cx.notify();
                    }))
                    .child(tr("clear-filters")),
            );

        // The filters that are on, each with a remove button.
        let mut active = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.0))
            .overflow_hidden();
        for f in self.filters.iter().copied() {
            active = active.child(
                div()
                    .id(SharedString::from(format!("active-{}", f.label())))
                    .flex_none()
                    .h(px(24.0))
                    .pl(px(8.0))
                    .pr(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .rounded_full()
                    .bg(t.sel_bg)
                    .text_size(px(11.5))
                    .child(ico(f.icon(), 11.0, t.accent))
                    .child(f.label())
                    .child(
                        div()
                            .id(SharedString::from(format!("active-x-{}", f.label())))
                            .size(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .hover(|e| e.bg(t.row_hover))
                            .tooltip(tip(t, msg!("remove-filter", filter = f.label())))
                            .press(
                                cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle(f, cx)),
                            )
                            .child(ico("close", 9.0, t.muted)),
                    ),
            );
        }
        // Only as wide as the button and the chosen filters, so the views
        // (Issues, Log…) sit right after it. It never shrinks: the views
        // give way instead.
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(div().flex_none().child(button).when(self.filter_open, |e| {
                e.child(
                    gpui::deferred(gpui::anchored().child(menu_in("filter-in", menu)))
                        .with_priority(1),
                )
            }))
            .when(self.shows_cards(), |e| e.child(self.group_switch(t, cx)))
            .child(active)
            .into_any_element()
    }

    fn card(
        &self,
        t: &Theme,
        card: &Card,
        free: &[state::Free],
        col_w: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let inner = col_w - 24.0;
        // The device a click on the card selects: its worst one, else the first.
        let target = card
            .devices
            .iter()
            .filter(|d| d.connected)
            .min_by_key(|d| state::level(d))
            .or_else(|| card.devices.first())
            .map(|d| d.id.clone());
        let mut el = div()
            .id(SharedString::from(format!("card-{}", card.id)))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .px(px(12.0))
            .py(px(11.0))
            .rounded(px(11.0))
            .bg(t.raised)
            .shadow(t.elev())
            .border_1()
            .border_color(t.none)
            .hover(|s| {
                s.bg(t.card_hover)
                    .border_color(t.hover_ring)
                    .shadow(t.float())
            })
            .when_some(target, |e, id| {
                e.cursor_pointer().on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)),
                )
            });
        // The card's summary shows over its heading only, so it never sits
        // on top of a device row's own tooltip.
        let mut head = div()
            .id(SharedString::from(format!("card-head-{}", card.id)))
            .flex()
            .items_center()
            .gap(px(8.0))
            .tooltip(tip(t, card_tip(card, &self.issues)))
            .child(ico(card.icon, 15.0, t.muted))
            .child({
                let pill = card
                    .pill
                    .as_ref()
                    .map(|p| text_w(&p.0, 10.5, true) + 22.0)
                    .unwrap_or(0.0);
                line_w(card.name.clone(), inner - 23.0 - pill)
                    .flex_1()
                    .font_weight(FontWeight::SEMIBOLD)
            });
        if let Some((text, lvl)) = &card.pill {
            let (bg, fg) = level_colors(t, *lvl);
            head = head.child(
                div()
                    .flex_none()
                    .px(px(7.0))
                    .py(px(1.0))
                    .rounded_full()
                    .bg(bg)
                    .text_color(fg)
                    .font_family(MONO)
                    .text_size(px(10.5))
                    .child(text.clone()),
            );
        }
        el = el.child(head);
        if let Some((filled, total, lvl)) = card.lanes {
            let on = level_colors(t, lvl).1;
            let mut lanes = div().flex().gap(px(3.0));
            for i in 0..total {
                lanes = lanes.child(
                    div()
                        .flex_1()
                        .h(px(5.0))
                        .rounded(px(3.0))
                        .bg(if i < filled { on } else { t.lane_off }),
                );
            }
            el = el.child(lanes);
        }
        if !card.spec.is_empty() {
            el = el.child(
                line_w(card.spec.clone(), inner)
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .text_color(t.faint),
            );
        }
        if card.id == "free" {
            let mut list = div().flex().flex_col().gap(px(4.0));
            for (i, f) in free.iter().enumerate() {
                list = list.child(
                    div()
                        .id(SharedString::from(format!("free-{i}")))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_color(t.muted)
                        .tooltip(tip(t, f.tip.clone()))
                        .child(ico(f.icon, 13.0, t.faint))
                        .child(div().flex_1().min_w_0().child(line(f.label.clone())))
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(11.0))
                                .child(format!("× {}", f.n)),
                        ),
                );
            }
            return el.child(list).into_any_element();
        }
        let mut rows = div().flex().flex_col().gap(px(1.0)).mx(px(-6.0));
        for d in &card.devices {
            let on = self.selected.as_deref() == Some(d.id.as_str());
            let lvl = state::level(d);
            let speed_fg = match lvl {
                Level::Warn => t.warn,
                Level::Bad => t.bad,
                _ => t.muted,
            };
            // Something to read about it: a note, or an Info item.
            let noted = d.connected
                && (!plugged_core::notes(d).is_empty()
                    || self
                        .issues
                        .iter()
                        .any(|i| i.device == d.id && i.severity == plugged_core::Severity::Info));
            let id = d.id.clone();
            let menu_id = d.id.clone();
            let row = div()
                .id(SharedString::from(format!("dev-{}", d.id)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                        this.open_device_menu(menu_id.clone(), e.position, cx)
                    }),
                )
                .h(px(ui::density().card_line()))
                .px(px(6.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(7.0))
                .cursor_pointer()
                .border_1()
                .border_color(t.none)
                .when(on, |e| e.bg(t.sel_bg).border_color(t.sel_ring))
                .when(!on, |e| {
                    e.hover(|e| e.bg(t.row_hover).border_color(t.hover_ring))
                })
                .tooltip(tip(t, device_tip(d, &self.issues)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.select(id.clone(), cx);
                }))
                .child(ico(
                    d.kind.icon(),
                    15.0,
                    if on { t.accent } else { t.muted },
                ))
                .child({
                    let right = match d.battery {
                        Some(_) => {
                            22.0 + 6.0
                                + text_w("100 %", 11.0, true)
                                + if d.connected { 0.0 } else { 34.0 }
                        }
                        None => {
                            text_w(&state::speed_text(d), 11.0, true)
                                + if noted { 16.0 } else { 0.0 }
                        }
                    };
                    line_w(d.name.clone(), inner - 31.0 - right - 8.0)
                        .flex_1()
                        .text_color(if d.connected { t.text } else { t.faint })
                })
                .child(match d.battery {
                    Some(b) => div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(battery(t, b, !d.connected, 22.0))
                        .when(!d.connected, |e| {
                            e.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.faint)
                                    .child(tr("off-short")),
                            )
                        }),
                    None => div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(if d.connected { speed_fg } else { t.faint })
                        // A note on the speed (DESIGN.md: info, not an issue).
                        .when(noted, |e| e.child(ico("info", 11.0, t.faint)))
                        .child(state::speed_text(d)),
                });
            rows = rows.child(self.row_motion(t, &d.id, row));
        }
        let el = el.child(rows);
        // Everything on it has gone: the card fades with its rows.
        if !card.devices.is_empty() && card.devices.iter().all(|d| self.gone.contains(&d.id)) {
            return el.moves(motion_id("gone-card", &card.id), settle(200), |e, d| {
                e.opacity(1.0 - d)
            });
        }
        el.into_any_element()
    }

    fn table(&self, t: &Theme, snap: &Snapshot, cx: &mut Context<Self>) -> AnyElement {
        use state::SortBy as S;
        const PORT_W: f32 = 168.0;
        let cols: [(&str, f32, S); 5] = [
            (tr("bus"), 104.0, S::Bus),
            (tr("running-at"), 112.0, S::Running),
            (tr("capable-of"), 104.0, S::Capable),
            (tr("port"), PORT_W, S::Port),
            (tr("status"), 86.0, S::Status),
        ];
        // List width less the fixed columns, gaps, padding, icon, scrollbar.
        let name_w = self.list_w - 406.0 - PORT_W - 50.0 - 28.0 - 23.0 - 10.0;
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .h(px(28.0))
            .px(px(14.0))
            .border_b_1()
            .border_color(t.line)
            .text_size(px(10.5))
            .child(
                self.table_head(t, tr("device"), name_w, S::Device, cx)
                    .flex_1(),
            );
        for (name, w, by) in cols {
            head = head.child(self.table_head(t, name, w, by, cx));
        }
        let mut devs: Vec<&Device> = snap.visible().filter(|d| self.tab.shows(d)).collect();
        state::sort_devices(&mut devs, snap, self.sort);
        // Sorted by port, the ports sit under their places' headings.
        let by_place = matches!(self.sort, Some((S::Port, _)));
        let mut place: Option<String> = None;
        let mut body = div().flex().flex_col();
        let row_h = ui::density().row();
        for d in devs {
            let on = self.selected.as_deref() == Some(d.id.as_str());
            let lvl = state::level(d);
            let (status, status_fg) = match lvl {
                Level::Bad if !d.has_driver => (tr("no-driver").to_string(), t.bad),
                Level::Bad => (msg!("problem-code", code = d.problem), t.bad),
                Level::Warn => (tr("slow").to_string(), t.warn),
                _ if !d.connected => (tr("off").to_string(), t.faint),
                _ => (tr("ok").to_string(), t.ok),
            };
            let on_port = d.port.as_deref().and_then(|p| snap.port(p));
            if by_place {
                let here = on_port
                    .and_then(|p| p.place.clone())
                    .unwrap_or_else(|| tr("other-ports").into());
                if place.as_ref() != Some(&here) {
                    body = body.child(
                        place_heading(t, here.clone(), self.list_w - 28.0)
                            .h(px(row_h))
                            .px(px(14.0))
                            .border_b_1()
                            .border_color(t.line),
                    );
                    place = Some(here);
                }
            }
            let port = on_port
                .map(|p| {
                    if by_place {
                        p.short_name()
                    } else {
                        p.name.clone()
                    }
                })
                .unwrap_or_else(|| "—".into());
            let id = d.id.clone();
            let menu_id = d.id.clone();
            let speed =
                |s: Option<plugged_core::Speed>| s.map(|s| s.short()).unwrap_or_else(|| "—".into());
            let running = if d.connected {
                speed(d.running)
            } else {
                "—".into()
            };
            let row = div()
                .id(SharedString::from(format!("row-{}", d.id)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                        this.open_device_menu(menu_id.clone(), e.position, cx)
                    }),
                )
                .flex()
                .items_center()
                .gap(px(10.0))
                .h(px(row_h))
                .px(px(14.0))
                .border_b_1()
                .border_color(t.line)
                .cursor_pointer()
                .when(on, |e| e.bg(t.sel_bg))
                .when(!on, |e| e.hover(|e| e.bg(t.hover)))
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("name-{}", d.id)))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .tooltip(tip(t, d.name.clone()))
                        .child(ico(
                            d.kind.icon(),
                            15.0,
                            if on { t.accent } else { t.muted },
                        ))
                        .child(line_w(d.name.clone(), name_w).text_color(if d.connected {
                            t.text
                        } else {
                            t.faint
                        })),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("bus-{}", d.id)))
                        .w(px(104.0))
                        .flex_none()
                        .tooltip(tip(t, i18n::label(&d.bus_label).to_string()))
                        .child(
                            line_w(i18n::label(&d.bus_short()).to_string(), 104.0)
                                .text_color(t.muted),
                        ),
                )
                .child(
                    line_w(running, 112.0)
                        .flex_none()
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(if lvl == Level::Warn { t.warn } else { t.text }),
                )
                .child(
                    line_w(speed(d.capable), 104.0)
                        .flex_none()
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(t.faint),
                )
                .child(line_w(port, PORT_W).flex_none().text_color(t.muted))
                .child(line_w(status, 86.0).flex_none().text_color(status_fg));
            body = body.child(self.row_motion(t, &d.id, row));
        }
        // The header stays put; only the rows scroll.
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(head)
            .child(self.scrolls(t, "table-rows", |e| e.child(body)))
            .into_any_element()
    }

    /// A column's head: a click sorts by it, a second one reverses that, a
    /// third goes back to what needs a look first.
    fn table_head(
        &self,
        t: &Theme,
        name: &'static str,
        w: f32,
        by: state::SortBy,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let on = self.sort.filter(|s| s.0 == by).map(|s| s.1);
        div()
            .id(SharedString::from(format!("sort-{by:?}")))
            .w(px(w))
            .flex_none()
            .h(px(22.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .text_color(if on.is_some() { t.text } else { t.faint })
            .hover(|e| e.text_color(t.text))
            .tooltip(tip(t, tr("sort-tip")))
            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.sort = match this.sort {
                    Some((s, false)) if s == by => Some((by, true)),
                    Some((s, true)) if s == by => None,
                    _ => Some((by, false)),
                };
                cx.notify();
            }))
            .child(
                div()
                    .min_w_0()
                    .whitespace_nowrap()
                    .truncate()
                    .child(name.to_uppercase()),
            )
            .children(on.map(|down| div().flex_none().child(if down { "↓" } else { "↑" })))
    }

    fn issues_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if self.issues.is_empty() {
            return div()
                .p(px(24.0))
                .text_color(t.faint)
                .child(tr("everything-ok"))
                .into_any_element();
        }
        let mut list = div().flex().flex_col().px(px(14.0)).py(px(10.0));
        let shown = self
            .snap
            .as_ref()
            .filter(|_| self.narrowed())
            .map(|s| self.filtered_snapshot(s));
        let text_room = self.list_w - 28.0 - 16.0 - 34.0 - 80.0 - 10.0;
        // While the right-click menu is open, no tooltips: they'd cover it.
        let cell = |text: &str, w: f32| {
            if self.issue_menu.is_some() {
                cut_w(text.to_string(), w)
            } else {
                div().flex_none().child(line_w(text.to_string(), w))
            }
        };
        let mut any = false;
        for (i, issue) in self.issues.iter().enumerate().filter(|(_, issue)| {
            shown
                .as_ref()
                .is_none_or(|s| s.device(&issue.device).is_some())
        }) {
            let fg = match issue.severity {
                plugged_core::Severity::Bad => t.bad,
                plugged_core::Severity::Warn => t.warn,
                plugged_core::Severity::Info => t.muted,
            };
            any = true;
            let on = self.selected.as_deref() == Some(issue.device.as_str());
            let menu_on = self.issue_menu.as_ref().is_some_and(|(_, i)| i == issue);
            let id = issue.device.clone();
            let for_menu = issue.clone();
            list = list.child(
                div()
                    .id(("issue", i))
                    .h(px(ui::density().row() + 4.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    // Selected, it's one block with its advice below.
                    .when(!on, |e| e.border_b_1())
                    .border_color(t.line)
                    .cursor_pointer()
                    .when(on, |e| e.bg(t.sel_bg))
                    .when(!on && menu_on, |e| e.bg(t.hover))
                    .when(!on, |e| e.hover(|e| e.bg(t.hover)))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                            this.issue_menu = Some((e.position, for_menu.clone()));
                            cx.notify();
                        }),
                    )
                    .child(ico(issue.kind.icon(), 14.0, fg))
                    // What to try, beside the title (SPECIFICATION.md F04),
                    // or in full below it once it's selected.
                    .map(|e| {
                        if on {
                            return e.child(cell(&issue.title, text_room + 10.0));
                        }
                        e.child(cell(&issue.title, text_room * 0.45)).child(
                            cell(&issue.advice, text_room * 0.55)
                                .text_size(px(11.5))
                                .text_color(t.muted),
                        )
                    })
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child(issue.kind.label()),
                    ),
            );
            if on {
                list = list.child(self.issue_details(t, issue, cx));
            }
        }
        if !any {
            list = list.child(
                div()
                    .p(px(16.0))
                    .text_color(t.faint)
                    .child(tr("no-matching-issues")),
            );
        }
        if let Some((at, issue)) = &self.issue_menu {
            list = list.child(self.issue_menu(t, *at, issue, cx));
        }
        list.into_any_element()
    }

    /// An issue's right-click menu: copy its message, alone (to search for)
    /// or with what to try and the hardware ID (for an AI chat).
    fn issue_menu(
        &self,
        t: &Theme,
        at: gpui::Point<gpui::Pixels>,
        issue: &Issue,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut menu = div()
            .id("issue-menu")
            .w(px(200.0))
            .p(px(4.0))
            .flex()
            .flex_col()
            .rounded(px(10.0))
            .bg(t.menu)
            .border_1()
            .border_color(t.menu_edge)
            .shadow(t.float())
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.issue_menu = None;
                cx.notify();
            }));
        let device = self.snap.as_ref().and_then(|s| s.device(&issue.device));
        for (id, label, text) in [
            (
                "issue-copy",
                tr("copy-message"),
                plugged_core::issues::copy_title(issue, device),
            ),
            (
                "issue-copy-advice",
                tr("copy-advice"),
                plugged_core::issues::copy_text(issue, device),
            ),
        ] {
            menu = menu.child(
                div()
                    .id(id)
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                        this.issue_menu = None;
                        cx.notify();
                    }))
                    .child(ico("copy", 16.0, t.muted))
                    .child(label),
            );
        }
        gpui::deferred(
            gpui::anchored()
                .position(at)
                .snap_to_window()
                .child(menu_in("issue-in", menu)),
        )
        .with_priority(1)
        .into_any_element()
    }

    /// The detail panel: a fixed frame whose content settles in when the
    /// selection changes (DESIGN.md › Motion).
    fn panel(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let key = match &self.unplug {
            Some(u) => format!("unplug {}", u.id),
            None => self.selected.clone().unwrap_or_default(),
        };
        let closing = self.panel_closing;
        div()
            .w(px(PANEL_W))
            .flex_none()
            .h_full()
            .overflow_hidden()
            .border_l_1()
            .border_color(t.line)
            .bg(t.panel)
            // The frame takes its full width at once, so the device list
            // lays out once, not on every frame. Only the panel's own
            // content moves: it slides 24 px and fades in (out when closing).
            .child(
                div()
                    .w(px(PANEL_W))
                    .h_full()
                    .flex_none()
                    .relative()
                    .child(
                        div()
                            .w(px(PANEL_W))
                            .h_full()
                            .child(self.panel_content(t, cx))
                            .moves(motion_id("panel", &key), settle(160), |e, d| {
                                e.opacity(d).mt(px(6.0 * (1.0 - d)))
                            }),
                    )
                    .child(self.bar("panel").draw(t))
                    .moves(
                        motion_id("panel-slide", &format!("{}{closing}", self.panel_gen)),
                        settle(if closing { PANEL_OUT_MS } else { 200 }),
                        move |e, d| {
                            let shown = if closing { 1.0 - d } else { d };
                            e.ml(px(24.0 * (1.0 - shown))).opacity(shown)
                        },
                    ),
            )
            .into_any_element()
    }

    fn panel_content(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if let Some(u) = &self.unplug {
            return self.unplug_panel(t, u, cx);
        }
        let mut p = div()
            .id("panel")
            .size_full()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .overflow_y_scroll()
            .track_scroll(&self.bar("panel").handle);
        let (Some(d), Some(snap)) = (self.selected_device(), self.snap.as_ref()) else {
            return p
                .child(div().text_color(t.faint).child(tr("select-device")))
                .into_any_element();
        };
        p = p.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .size(px(36.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(9.0))
                        .bg(t.raised)
                        .shadow(t.elev())
                        .child(ico(d.kind.icon(), 20.0, t.text)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(match &self.renaming {
                            Some(text) => div()
                                .id("rename")
                                .key_context("Rename")
                                .track_focus(&self.rename_focus)
                                .on_action(cx.listener(|this, _: &RenameDone, window, cx| {
                                    this.finish_rename(window, cx)
                                }))
                                .on_action(cx.listener(|this, _: &RenameCancel, window, cx| {
                                    this.renaming = None;
                                    window.focus(&this.focus);
                                    cx.notify();
                                }))
                                .on_action(cx.listener(|this, _: &RenameBackspace, _, cx| {
                                    if let Some(t) = this.renaming.as_mut() {
                                        t.pop();
                                    }
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                                    let m = &e.keystroke.modifiers;
                                    if m.control || m.alt || m.platform || m.function {
                                        return;
                                    }
                                    if let (Some(ch), Some(t)) =
                                        (e.keystroke.key_char.as_deref(), this.renaming.as_mut())
                                        && !ch.chars().any(char::is_control)
                                        && t.chars().count() < 60
                                    {
                                        t.push_str(ch);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                }))
                                .h(px(24.0))
                                .px(px(6.0))
                                .flex()
                                .items_center()
                                .rounded(px(6.0))
                                .bg(t.well)
                                .border_1()
                                .border_color(t.accent)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("{text}▏"))
                                .tooltip(tip(t, tr("rename-help")))
                                .into_any_element(),
                            None => div()
                                .id("name")
                                .cursor_pointer()
                                .tooltip(tip(t, tr("rename-tip")))
                                .press(cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.start_rename(window, cx)
                                }))
                                .child(
                                    line_w(d.name.clone(), PANEL_W - 28.0 - 46.0)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(13.5)),
                                )
                                .into_any_element(),
                        })
                        .child(
                            line_w(i18n::label(&d.bus_label).to_string(), PANEL_W - 28.0 - 46.0)
                                .text_size(px(11.5))
                                .text_color(t.faint),
                        ),
                ),
        );
        for issue in self.issues.iter().filter(|i| i.device == d.id) {
            let (bg, fg) = match issue.severity {
                plugged_core::Severity::Bad => (t.bad_bg, t.bad),
                plugged_core::Severity::Warn => (t.warn_bg, t.warn),
                // Information, styled like a speed note.
                plugged_core::Severity::Info => (t.well, t.muted),
            };
            p = p.child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .px(px(10.0))
                    .py(px(9.0))
                    .rounded(px(9.0))
                    .bg(bg)
                    .child(ico(issue.kind.icon(), 14.0, fg))
                    .child(div().flex_1().min_w_0().child(issue.advice.clone())),
            );
        }
        for note in plugged_core::notes(d) {
            p = p.child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .px(px(10.0))
                    .py(px(9.0))
                    .rounded(px(9.0))
                    .bg(t.well)
                    .text_color(t.muted)
                    .child(ico("info", 14.0, t.muted))
                    .child(div().flex_1().min_w_0().child(note)),
            );
        }
        if !d.connected {
            p = p.child(div().text_color(t.faint).child(tr("paired-not-connected")));
        }

        let mut grid = div().flex().flex_col().gap(px(6.0)).text_size(px(12.0));
        for (k, v, mono) in self.facts(d, snap) {
            grid = grid.child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .child(line_w(k, 76.0).text_color(t.faint))
                    .child(line_w(v, PANEL_W - 28.0 - 86.0).when(mono, |e| e.font_family(MONO))),
            );
        }
        p = p.child(grid);
        if let Some(note) = d.health.as_ref().and_then(|h| h.note.clone()) {
            p = p.child(div().text_size(px(11.0)).text_color(t.faint).child(note));
        }
        if let Some(b) = d.battery {
            p = p.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_size(px(12.0))
                    .child(
                        div()
                            .w(px(76.0))
                            .flex_none()
                            .text_color(t.faint)
                            .child(tr("battery")),
                    )
                    .child(battery(
                        t,
                        b,
                        !d.connected,
                        if d.connected { 110.0 } else { 56.0 },
                    ))
                    .when(!d.connected, |e| {
                        e.child(
                            div()
                                .flex_none()
                                .whitespace_nowrap()
                                .text_color(t.faint)
                                .child(tr("last-known")),
                        )
                    }),
            );
        }
        if let Some(place) = d.placement
            && self.desktop_board()
        {
            p = p.child(self.placement_switch(t, &d.id, place, cx));
        }
        p = p.child(div().h(px(1.0)).flex_none().bg(t.line));

        // Search online: split button, engine menu, what it searches for.
        let engine = ENGINES[self.engine];
        p = p.child(
            div()
                .flex()
                .child(
                    div()
                        .id("search")
                        .flex_1()
                        .h(px(30.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .rounded_l(px(8.0))
                        .bg(t.raised)
                        .shadow(t.elev())
                        .cursor_pointer()
                        .hover(|e| e.bg(t.hover))
                        .tooltip(tip(t, keys(tr("search-online-tip"))))
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| this.search(cx)))
                        .child(engine_icon(engine.3, 15.0))
                        .child(line_w(
                            msg!("search-online", engine = i18n::label(engine.0)),
                            PANEL_W - 28.0 - 30.0 - 44.0,
                        )),
                )
                .child(
                    div()
                        .id("engines")
                        .w(px(30.0))
                        .h(px(30.0))
                        .ml(px(1.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_r(px(8.0))
                        .bg(t.raised)
                        .shadow(t.elev())
                        .cursor_pointer()
                        .hover(|e| e.bg(t.hover))
                        .tooltip(tip(t, tr("choose-engine")))
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.engines_open = !this.engines_open;
                            cx.notify();
                        }))
                        .child(ico("chevron", 12.0, t.muted)),
                ),
        );
        if self.engines_open {
            let mut menu = div()
                .id("engine-menu")
                .w(px(PANEL_W - 28.0))
                .mt(px(4.0))
                .flex()
                .flex_col()
                .p(px(4.0))
                .rounded(px(10.0))
                .bg(t.menu)
                .border_1()
                .border_color(t.menu_edge)
                .shadow(t.float())
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.engines_open = false;
                    cx.notify();
                }));
            for (i, (name, host, _, icon)) in ENGINES.iter().enumerate() {
                menu = menu.child(
                    div()
                        .id(("engine", i))
                        .h(px(28.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .when(i == self.engine, |e| e.bg(t.sel_bg))
                        .hover(|e| e.bg(t.hover))
                        .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.engine = i;
                            let name = ENGINES[i].0.to_string();
                            cx.background_executor()
                                .spawn(async move {
                                    crate::settings::change(|s| s.engine = Some(name))
                                })
                                .detach();
                            this.engines_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(engine_icon(icon, 14.0))
                                .child(i18n::label(name)),
                        )
                        .child(div().text_size(px(11.0)).text_color(t.faint).child(*host)),
                );
            }
            // Floats over the panel instead of pushing it down.
            p = p.child(
                div().h(px(0.0)).child(gpui::deferred(
                    gpui::anchored()
                        .snap_to_window()
                        .child(menu_in("engine-in", menu)),
                )),
            );
        }
        p = p.child(
            div()
                .text_size(px(11.0))
                .text_color(t.faint)
                .child(msg!("searches-for", query = &d.search_query)),
        );
        let button = |id: &'static str, glyph: &'static str, label: &'static str| {
            div()
                .id(id)
                .flex_1()
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .rounded(px(8.0))
                .bg(t.raised)
                .shadow(t.elev())
                .cursor_pointer()
                .hover(|e| e.bg(t.hover))
                .child(ico(glyph, 13.0, t.muted))
                .child(label)
        };
        if Self::can_eject(d) {
            let busy = self.ejecting.as_deref() == Some(d.id.as_str());
            p = p.child(
                div()
                    .id("eject")
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(7.0))
                    .rounded(px(8.0))
                    .bg(t.accent)
                    .text_color(t.bg)
                    .cursor_pointer()
                    .when(busy, |e| e.opacity(0.6))
                    .hover(|e| e.opacity(0.9))
                    .tooltip(tip(t, tr("eject-tip")))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| this.eject(cx)))
                    .child(ico("eject", 14.0, t.bg))
                    .child(if busy {
                        tr("ejecting")
                    } else {
                        tr("safe-eject")
                    }),
            );
        }
        if let Some((id, msg, ok)) = &self.eject_note
            && *id == d.id
        {
            p = p.child(
                div()
                    .text_size(px(12.0))
                    .text_color(if *ok { t.ok } else { t.warn })
                    .child(msg.clone()),
            );
        }
        let mut actions = div().flex().gap(px(6.0)).child(
            button(
                "copy",
                if self.id_copied { "check" } else { "copy" },
                if self.id_copied {
                    tr("copied")
                } else {
                    tr("copy-id")
                },
            )
            .tooltip(tip(
                t,
                keys(Self::copy_target(d).map_or(tr("copy-id-tip"), |c| c.0)),
            ))
            .press(cx.listener(|this, _: &ClickEvent, _, cx| this.copy_id(cx))),
        );
        // The system's own tool for this device. Plugged only opens it;
        // anything changed there is the user's doing in the OS's tool.
        if cfg!(windows) && d.bus == Bus::System {
            // The board, CPU and BIOS have no Device Manager entry of their
            // own: Windows' System Information lists all three.
            actions = actions.child(
                button("msinfo", "external", tr("system-information"))
                    .tooltip(tip(t, tr("windows-system-tip")))
                    .press(|_, _, _| {
                        let _ = std::process::Command::new(system32("msinfo32.exe")).spawn();
                    }),
            );
        } else if cfg!(windows) {
            let instance = d.instance_ids.first().cloned();
            actions = actions.child(
                button("devmgr", "external", tr("properties"))
                    .tooltip(tip(t, tr("device-properties-tip")))
                    .press(move |_, _, cx| Self::open_properties(instance.as_deref(), cx)),
            );
        } else if cfg!(target_os = "macos") {
            actions = actions.child(
                button("sysinfo", "external", tr("system-information"))
                    .tooltip(tip(t, tr("mac-system-tip")))
                    .press(|_, _, _| {
                        let _ = std::process::Command::new("/usr/bin/open")
                            .args(["-b", "com.apple.SystemProfiler"])
                            .spawn();
                    }),
            );
        }
        p = p.child(actions);
        let copied = self.copied_cmd.as_deref() == Some("details");
        p = p.child(
            div().flex().child(
                button(
                    "copy-details",
                    if copied { "check" } else { "copy" },
                    if copied {
                        tr("copied")
                    } else {
                        tr("copy-details")
                    },
                )
                .tooltip(tip(t, keys(tr("copy-details-tip"))))
                .press(cx.listener(|this, _: &ClickEvent, _, cx| this.copy_details(cx))),
            ),
        );
        p.children(self.history_section(t, d))
            .child(self.raw_section(t, d, cx))
            .into_any_element()
    }

    /// What's known about a device: label, value, and whether it's a number
    /// or ID (mono).
    fn facts(&self, d: &Device, snap: &Snapshot) -> Vec<(String, String, bool)> {
        let mut facts: Vec<(&str, String, bool)> = Vec::new();
        if let Some(port) = d.port.as_deref().and_then(|id| snap.port(id)) {
            facts.push((tr("port"), port.name.clone(), false));
        }
        if let Some(l) = d.lanes_from {
            facts.push((tr("lanes-from"), l.label().to_string(), false));
        }
        if let Some(slot) = &d.slot {
            facts.push((tr("slot"), slot.clone(), false));
        }
        if let Some(r) = d.running {
            facts.push((tr("running-at"), r.short(), true));
        }
        // A drive's own health report (F32).
        if let Some(h) = &d.health {
            facts.push((tr("health"), h.status.label().to_string(), false));
            if let Some(m) = &h.media {
                facts.push((tr("type"), m.clone(), false));
            }
            if let Some(t) = h.temperature_c {
                facts.push((tr("temperature"), format!("{t} °C"), true));
            }
            if let Some(w) = h.wear_pct {
                facts.push((tr("wear"), msg!("wear-percent", wear = w), true));
            }
            if let Some(hrs) = h.power_on_hours {
                facts.push((tr("used-for"), format!("{hrs} h"), true));
            }
        }
        // A network adapter's link (F27): speed, duplex, Wi-Fi, errors.
        if let Some(l) = &d.link {
            facts.push((tr("link"), l.summary(), false));
            facts.push((tr("interface"), l.interface.clone(), false));
            if let Some(sig) = l.signal {
                facts.push((tr("signal"), format!("{sig} %"), true));
            }
            if let Some(st) = &l.standard {
                facts.push(("Wi-Fi", st.clone(), false));
            }
            if l.up {
                facts.push((
                    tr("errors"),
                    msg!("link-errors", received = l.rx_errors, sent = l.tx_errors),
                    true,
                ));
            }
        }
        // A refresh rate has no standard beyond itself.
        if let Some(r) = d
            .running
            .filter(|r| !matches!(r, plugged_core::Speed::Refresh { .. }))
        {
            facts.push((tr("standard"), r.standard(), false));
        }
        if let Some(c) = d.capable {
            facts.push((tr("capable-of"), c.short(), true));
        }
        if let Some(hz) = d.polling_hz {
            facts.push((tr("polling"), format!("{hz} Hz"), true));
        }
        // What the device asks the port for (USB, F23).
        if let Some(ma) = d.power_ma.filter(|ma| *ma > 0) {
            facts.push((tr("power"), msg!("power-request", current = ma), true));
        }
        if d.removable {
            facts.push((tr("removable"), tr("yes").into(), false));
        }
        // Battery has its own gauge below the facts.
        if let (Some(v), Some(pid)) = (d.vendor_id, d.product_id) {
            facts.push((tr("vendor"), format!("0x{v:04X} : 0x{pid:04X}"), true));
        }
        if let Some(m) = &d.manufacturer {
            facts.push((tr("maker"), m.clone(), false));
        }
        for (k, v) in &d.extra {
            facts.push((i18n::label(k), v.clone(), k == "Part number"));
        }
        facts.push((tr("kind"), i18n::label(d.kind.group()).to_string(), false));
        if let Some(drv) = &d.driver {
            if let Some(s) = &drv.service {
                facts.push((tr("driver"), s.clone(), true));
            }
            if let Some(v) = &drv.version {
                facts.push((tr("version-label"), v.clone(), true));
            }
            if let Some(dt) = &drv.date {
                facts.push((tr("date"), dt.clone(), true));
            }
            if let Some(pr) = &drv.provider {
                facts.push((tr("provider"), pr.clone(), false));
            }
        } else if !d.has_driver {
            facts.push((tr("driver"), tr("none-installed").into(), false));
        }
        facts
            .into_iter()
            .map(|(k, v, mono)| (k.to_string(), v, mono))
            .collect()
    }

    /// Every property the system reported for the device (F55), folded
    /// away until asked for.
    fn raw_section(&self, t: &Theme, d: &Device, cx: &mut Context<Self>) -> AnyElement {
        if d.raw.is_empty() {
            return div().into_any_element();
        }
        let open = self.raw_open;
        let mut col = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .id("raw-toggle")
                .flex()
                .items_center()
                .gap(px(6.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(t.muted)
                .hover(|e| e.text_color(t.text))
                .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.raw_open = !this.raw_open;
                    cx.notify();
                }))
                .child(ico(
                    if open { "chevron-down" } else { "chevron" },
                    12.0,
                    t.faint,
                ))
                .child(msg!("raw-properties", count = d.raw.len())),
        );
        if open {
            let all = d
                .raw
                .iter()
                .map(|(k, v)| format!("{k}: {v}"))
                .collect::<Vec<_>>()
                .join("\n");
            for (k, v) in &d.raw {
                col = col.child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .text_size(px(11.5))
                        .child(line_w(i18n::label(k).to_owned(), 110.0).text_color(t.faint))
                        .child(line_w(v.clone(), PANEL_W - 28.0 - 120.0).font_family(MONO)),
                );
            }
            col = col.child(
                div()
                    .id("raw-copy")
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .rounded(px(7.0))
                    .bg(t.raised)
                    .shadow(t.elev())
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .press(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(all.clone()))
                    })
                    .child(ico("copy", 12.0, t.muted))
                    .child(tr("copy-all")),
            );
        }
        col.into_any_element()
    }

    /// Save a report (F51) where the user picks, in the format chosen.
    fn export(&mut self, format: &'static str, cx: &mut Context<Self>) {
        self.export_open = false;
        let Some(snap) = self.snap.clone() else {
            return;
        };
        let text = match format {
            "json" => plugged_core::fleet::report_json(
                &snap,
                &self.issues,
                &plugged_core::fleet::Meta {
                    host: plugged_probe::host_name(),
                    generated_at: unix_now(),
                    plugged: env!("CARGO_PKG_VERSION").to_string(),
                },
                self.export_ids,
            ),
            "csv" => plugged_core::report::csv(&snap),
            _ => plugged_core::report::markdown(&snap, &self.issues),
        };
        let dir = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(std::path::PathBuf::from)
            .map(|h| {
                let dl = h.join("Downloads");
                if dl.is_dir() { dl } else { h }
            })
            .unwrap_or_default();
        let name = format!("plugged-report.{format}");
        let pick = cx.prompt_for_new_path(&dir, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = pick.await else {
                return;
            };
            let shown = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let note = match cx
                .background_executor()
                .spawn(async move { std::fs::write(&path, text) })
                .await
            {
                Ok(()) => msg!("saved", path = shown),
                Err(e) => msg!("save-error", path = shown, error = e.to_string()),
            };
            let _ = this.update(cx, |m, cx| {
                m.export_note = Some(note);
                cx.notify();
            });
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = this.update(cx, |m, cx| {
                m.export_note = None;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Export in the status bar: Markdown, JSON or CSV.
    fn export_button(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut menu = div()
            .id("export-menu")
            .w(px(290.0))
            .p(px(4.0))
            .flex()
            .flex_col()
            .rounded(px(10.0))
            .bg(t.menu)
            .border_1()
            .border_color(t.menu_edge)
            .shadow(t.float())
            .text_size(px(12.0))
            .text_color(t.text)
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.export_open = false;
                cx.notify();
            }));
        for (fmt, label, note) in [
            ("md", "Markdown", tr("export-md-note")),
            ("json", "JSON", tr("export-json-note")),
            ("csv", "CSV", tr("export-csv-note")),
        ] {
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("export-{fmt}")))
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .pick(cx.listener(move |this, _: &ClickEvent, _, cx| this.export(fmt, cx)))
                    .child(label)
                    .child(div().text_size(px(11.0)).text_color(t.faint).child(note)),
            );
        }
        let ids = self.export_ids;
        menu = menu
            .child(div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(t.line))
            .child(
                div()
                    .id("export-ids")
                    .h(px(28.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .tooltip(tip(t, tr("export-ids-tip")))
                    .pick(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.export_ids = !this.export_ids;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .size(px(16.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(if ids { t.accent } else { t.line })
                            .when(ids, |e| e.bg(t.accent).child(ico("check", 12.0, t.bg))),
                    )
                    .child(cut_w(tr("export-ids"), 236.0)),
            );
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("export")
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .cursor_pointer()
                    .hover(|e| e.text_color(t.text))
                    .tooltip(tip(t, tr("export-tip")))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.export_open = !this.export_open;
                        this.export_ids = false;
                        cx.notify();
                    }))
                    .child(tr("export"))
                    .child(ico("chevron-down", 10.0, t.faint)),
            )
            .when(self.export_open, |e| {
                e.child(gpui::deferred(
                    gpui::anchored()
                        .anchor(gpui::Corner::BottomLeft)
                        .snap_to_window()
                        .child(menu_in("export-in", menu.mb(px(20.0)))),
                ))
            })
            .into_any_element()
    }

    fn status_bar(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let snap = self.snap.as_ref();
        let devices = snap.map(|s| s.connected().count()).unwrap_or(0);
        let scan = match (self.scanning, self.last_scan, self.changes) {
            (true, _, _) => tr("scanning-busy").to_string(),
            (_, Some((h, m)), Some(n)) if n > 0 => {
                msg!("scanned", time = format!("{h:02}:{m:02}"), count = n)
            }
            (_, Some((h, m)), _) => msg!("last-scan", time = format!("{h:02}:{m:02}")),
            _ => String::new(),
        };
        div()
            .flex_none()
            .h(px(24.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .px(px(12.0))
            .border_t_1()
            .border_color(t.line)
            .font_family(MONO)
            .text_size(px(10.5))
            .text_color(t.faint)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .id("live")
                    .tooltip(tip(
                        t,
                        if self.live {
                            tr("live-tip")
                        } else {
                            tr("manual-tip")
                        },
                    ))
                    .child(div().size(px(6.0)).rounded_full().bg(if self.live {
                        t.ok
                    } else {
                        t.faint
                    }))
                    .child(if self.live { tr("live") } else { tr("manual") }),
            )
            .child(msg!("count-devices", count = devices))
            .child(scan)
            // What the system didn't report ("Memory modules need root"…).
            .when_some(
                snap.filter(|s| !s.notes.is_empty())
                    .map(|s| s.notes.join("\n")),
                |e, notes| {
                    let n = notes.lines().count();
                    e.child(
                        div()
                            .id("notes")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_color(t.warn)
                            .tooltip(tip(t, notes))
                            .child(ico("info", 11.0, t.warn))
                            .child(msg!("not-reported-count", count = n)),
                    )
                },
            )
            .child(div().flex_1())
            .when_some(self.export_note.clone(), |e, n| {
                e.child(div().text_color(t.muted).child(n))
            })
            .child(self.export_button(t, cx))
            .child(
                div()
                    .id("shortcuts-open")
                    .cursor_pointer()
                    .hover(|e| e.text_color(t.text))
                    .tooltip(tip(t, tr("shortcuts-tip")))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.shortcuts_open = true;
                        cx.notify();
                    }))
                    .child(tr("shortcuts-short")),
            )
            .child(format!("Plugged {}", env!("CARGO_PKG_VERSION")))
            .into_any_element()
    }
}
