// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings › Live stats › Only the live stats (F66), Windows: Plugged
//! without its window, tray icon or history, which take most of its memory.
//! It starts this way at sign-in, and again when the window closes; opening
//! Plugged from the strip goes on to the ordinary start in the same process.

use crate::settings::{self, Settings};
use crate::theme::{Mode, stats_colours};
use plugged_core::stats::{Item, Options, Preset};
use plugged_core::{Severity, Snapshot, events, i18n::tr, issues};
use plugged_probe::strip::{self, Config, Event, Notice, Strip, Texts};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

/// Start with only the live stats, after the Plugged that said so has gone.
pub const ARG: &str = "--monitor";

/// What the strip was asked for when it opened the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Window,
    Problems,
    Settings,
}

static GOAL: Mutex<Option<Goal>> = Mutex::new(None);

/// The strip stays up while the window is made: it's what says that Plugged
/// runs, so a second double click doesn't start another one.
static KEPT: Mutex<Option<Strip>> = Mutex::new(None);

/// The strip that `run` left for the window, if it did.
pub fn kept() -> Option<Strip> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// What to show first, once the window is there.
pub fn goal() -> Option<Goal> {
    GOAL.lock().unwrap_or_else(|e| e.into_inner()).take()
}

pub fn item_name(i: Item) -> &'static str {
    tr(match i {
        Item::Upload => "stats-upload",
        Item::Download => "stats-download",
        Item::Network => "stats-network",
        Item::Cpu => "stats-cpu",
        Item::CpuTemp => "stats-cpu-temp",
        Item::Memory => "memory",
        Item::Gpu => "stats-gpu",
        Item::GpuTemp => "stats-gpu-temp",
        Item::GpuMemory => "stats-vram",
        Item::Disk => "stats-disk",
        Item::Bluetooth => "stats-bluetooth",
        Item::DriveTemp => "stats-drive-temp",
        Item::FreeSpace => "stats-free",
        Item::Problems => "issues",
        Item::Arrived => "stats-arrived",
        Item::Ping => "stats-ping",
    })
}

pub fn preset_name(p: Preset) -> &'static str {
    tr(match p {
        Preset::Classic => "preset-classic",
        Preset::Quiet => "preset-quiet",
        Preset::Meters => "preset-meters",
        Preset::Network => "preset-network",
        Preset::ClassicPlus => "preset-classic-plus",
        Preset::ClassicMono => "preset-classic-mono",
        Preset::ColourValues => "preset-colour-values",
        Preset::ClassicMini => "preset-classic-mini",
        Preset::Columns => "preset-columns",
        Preset::ColourColumns => "preset-colour-columns",
        Preset::JustBars => "preset-just-bars",
        Preset::HistoryBars => "preset-history-bars",
        Preset::CpuGpu => "preset-cpu-gpu",
        Preset::UpDown => "preset-up-down",
        Preset::TwoColumns => "preset-two-columns",
        Preset::GpuCare => "preset-gpu-care",
        Preset::Temperatures => "preset-temperatures",
        Preset::Bluetooth => "preset-bluetooth",
        Preset::ClassicBluetooth => "preset-classic-bluetooth",
        Preset::Batteries => "preset-batteries",
    })
}

/// The strip's settings, with its colours and words.
pub fn config(options: &Options) -> Config {
    Config {
        options: options.clone(),
        dark: stats_colours(Mode::Dark),
        light: stats_colours(Mode::Light),
        texts: Texts {
            items: Item::ALL.map(|i| item_name(i).into()).into(),
            presets: Preset::ALL.map(|p| preset_name(p).into()).into(),
            router: tr("ping-router").into(),
            lost: tr("ping-lost").into(),
            connected: tr("connected").into(),
            open: tr("open-plugged").into(),
            preset: tr("stats-preset").into(),
            settings: tr("stats-settings").into(),
            task_manager: tr("stats-task-manager-name").into(),
            hide: tr("stats-hide").into(),
            quit: tr("quit").into(),
        },
    }
}

/// How many issues the strip counts: not the ones that are only for
/// information, as in the tray.
pub fn problems(issues: &[plugged_core::Issue]) -> u32 {
    let n = issues.iter().filter(|i| i.severity != Severity::Info);
    n.count() as u32
}

/// Plugged's temperature sensor (F68) beside this program, if this copy may
/// add it: never the Microsoft Store's, which has no such file either.
pub fn sensor_exe() -> Option<std::path::PathBuf> {
    // It reads Intel and AMD processors only.
    if crate::login::packaged() || cfg!(not(target_arch = "x86_64")) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let sensor = exe.with_file_name("plugged-sensor.exe");
    sensor.is_file().then_some(sensor)
}

pub fn open_task_manager() {
    let dir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    plugged_probe::desktop::open_program(&std::path::Path::new(&dir).join(r"System32\Taskmgr.exe"));
}

static HANDED_OVER: AtomicBool = AtomicBool::new(false);

/// Another Plugged runs on, so its files can't be replaced now.
pub fn handed_over() -> bool {
    HANDED_OVER.load(Ordering::Relaxed)
}

/// Start Plugged again with only the live stats: this one is about to quit.
pub fn hand_over() {
    let started =
        std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg(ARG).spawn());
    match started {
        Ok(_) => HANDED_OVER.store(true, Ordering::Relaxed),
        Err(e) => eprintln!("{e}"),
    }
}

/// Wait for the strip of the Plugged that started this one to go.
pub fn wait_for_turn() -> bool {
    (0..50).any(|i| {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        !strip::already_running(false)
    })
}

enum Message {
    Strip(Event),
    Devices,
}

/// Show the strip until it's closed or Plugged is opened from it. Returns
/// whether to go on and open the window.
pub fn run(saved: &Settings) -> bool {
    let (tx, rx) = mpsc::channel();
    let mut options = saved.live_stats.clone();
    let clicks = tx.clone();
    let Some(shown) = Strip::start(config(&options), move |e| {
        let _ = clicks.send(Message::Strip(e));
    }) else {
        // No strip, nothing to click: the window, rather than nothing.
        return true;
    };
    let _watch = plugged_probe::watch(move || {
        let _ = tx.send(Message::Devices);
    });
    let mut last: Option<Snapshot> = None;
    look(&options, &shown, &mut last, saved);
    while let Ok(m) = rx.recv() {
        let goal = match m {
            Message::Devices => {
                // A dock's worth of devices is one change.
                std::thread::sleep(Duration::from_millis(400));
                let mut clicked = Vec::new();
                while let Ok(m) = rx.try_recv() {
                    if let Message::Strip(e) = m {
                        clicked.push(e);
                    }
                }
                shown.devices_changed();
                look(&options, &shown, &mut last, saved);
                // A click in that moment isn't lost.
                match clicked.pop() {
                    Some(e) => act(e, &mut options, &shown),
                    None => Next::Stay,
                }
            }
            Message::Strip(e) => act(e, &mut options, &shown),
        };
        match goal {
            Next::Stay => {}
            Next::Quit => return false,
            Next::Open(g) => {
                *GOAL.lock().unwrap_or_else(|e| e.into_inner()) = Some(g);
                *KEPT.lock().unwrap_or_else(|e| e.into_inner()) = Some(shown);
                return true;
            }
        }
    }
    false
}

enum Next {
    Stay,
    Open(Goal),
    Quit,
}

fn act(e: Event, options: &mut Options, shown: &Strip) -> Next {
    match e {
        Event::DoubleClick if !options.task_manager => return Next::Open(Goal::Window),
        Event::DoubleClick | Event::TaskManager => open_task_manager(),
        Event::Open => return Next::Open(Goal::Window),
        Event::Problems => return Next::Open(Goal::Problems),
        Event::Settings => return Next::Open(Goal::Settings),
        Event::Preset(p) => {
            *options = options.with(p);
            shown.set(config(options));
            let new = options.clone();
            settings::change(|s| s.live_stats = new);
        }
        // Nothing else of Plugged is running: hiding it is quitting.
        Event::Hide => {
            settings::change(|s| s.live_stats.on = false);
            return Next::Quit;
        }
        Event::Quit => return Next::Quit,
    }
    Next::Stay
}

/// Read the devices, if an item is about them.
fn look(options: &Options, shown: &Strip, last: &mut Option<Snapshot>, saved: &Settings) {
    if !options.has(Item::Problems) && !options.has(Item::Arrived) {
        return;
    }
    let mut snap = plugged_probe::snapshot();
    for d in &mut snap.devices {
        if let Some(n) = saved.names.get(&d.id) {
            d.name.clone_from(n);
        }
    }
    let (h, m, s) = plugged_probe::local_clock();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let today = now.saturating_sub(u64::from(h) * 3600 + u64::from(m) * 60 + u64::from(s));
    let dropouts = settings::load_history().dropouts;
    shown.tell(Notice {
        problems: Some(problems(&issues::issues(&snap, &dropouts, today))),
        arrived: last.as_ref().and_then(|old| events::arrival(old, &snap)),
    });
    *last = Some(snap);
}
