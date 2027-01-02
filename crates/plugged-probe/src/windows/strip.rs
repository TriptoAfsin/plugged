// SPDX-License-Identifier: AGPL-3.0-or-later

//! The live stats strip (F66): a small window of Plugged's own over the
//! taskbar, left of the notification area. It isn't put inside the taskbar
//! and doesn't change it: a stalled Plugged can't stall Explorer. Drawn with
//! GDI, so it takes no graphics memory.
//!
//! It runs on its own thread, asleep between readings. The timer only runs
//! while the strip can be seen: a full-screen app over the taskbar, a hidden
//! taskbar or a locked screen stops it, and a system event starts it again.
//! Every call about other windows is a query.

use super::background::Background;
use super::canvas::Canvas;
use super::face::{self, Face, Graphs, HISTORY};
use super::stats::Sampler;
use plugged_core::stats::{Colours, Item, Options, Preset, Sample};
use std::cell::RefCell;
use std::sync::{Arc, Mutex, mpsc};
use windows::Win32::Foundation::{
    COLORREF, ERROR_SUCCESS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TME_HOVER, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::Shell::{
    ABM_NEW, ABM_REMOVE, ABN_FULLSCREENAPP, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CS_DBLCLKS, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, FindWindowExW, FindWindowW, GA_ROOT,
    GetAncestor, GetCursorPos, GetMessageW, GetWindowRect, GetWindowThreadProcessId, HMENU,
    HWND_TOPMOST, IDC_ARROW, IsWindowVisible, KillTimer, LoadCursorW, MA_NOACTIVATE, MF_CHECKED,
    MF_POPUP, MF_SEPARATOR, MF_STRING, MSG, OBJID_WINDOW, PostMessageW, PostQuitMessage,
    RegisterClassW, RegisterWindowMessageW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_SHOWWINDOW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, TPM_BOTTOMALIGN,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, ULW_ALPHA, UpdateLayeredWindow,
    WINEVENT_OUTOFCONTEXT, WM_APP, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NULL, WM_RBUTTONUP,
    WM_SETTINGCHANGE, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK, WindowFromPoint,
};
use windows::core::{PCWSTR, w};

/// What the strip shows and its colours on a dark and a light taskbar.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub options: Options,
    pub dark: Colours,
    pub light: Colours,
    pub texts: Texts,
}

/// The strip's words in the user's language: this crate has no catalogs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Texts {
    /// One for each of `Item::ALL`, in its order.
    pub items: Vec<String>,
    /// One for each of `Preset::ALL`, in its order.
    pub presets: Vec<String>,
    pub router: String,
    pub lost: String,
    pub connected: String,
    // The menu.
    pub open: String,
    pub preset: String,
    pub settings: String,
    pub task_manager: String,
    pub hide: String,
    pub quit: String,
}

/// What Plugged's own device list has for the strip.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notice {
    pub problems: Option<u32>,
    /// A device that was just connected: shown for a few seconds.
    pub arrived: Option<String>,
}

pub use super::face::preview;

/// What the user did on the strip or chose in its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    DoubleClick,
    /// Show the window; also when Plugged was started again.
    Open,
    Problems,
    Settings,
    Preset(Preset),
    TaskManager,
    Hide,
    Quit,
}

const CLASS: PCWSTR = w!("PluggedLiveStats");

/// Ask the Plugged that already shows the strip to open its window (`open`),
/// if there is one: it stays in the tray when its window closes, and a second
/// copy would put a second strip over the first. Returns whether there is.
#[allow(unsafe_code)]
pub fn already_running(open: bool) -> bool {
    // SAFETY: finds a window by our own class name, then sends it a message
    // without pointers.
    unsafe {
        let Ok(h) = FindWindowW(CLASS, PCWSTR::null()) else {
            return false;
        };
        !open || PostMessageW(Some(h), WM_OPEN, WPARAM(0), LPARAM(0)).is_ok()
    }
}

/// New settings are in the shared config.
const WM_CONFIG: u32 = WM_APP + 1;
/// From a Plugged that was started while this one runs.
const WM_OPEN: u32 = WM_APP + 3;
/// From the taskbar: a full-screen app came or went (SHAppBarMessage).
const WM_APPBAR: u32 = WM_APP + 2;
/// The pointer rested on the strip, or left it (TrackMouseEvent): from
/// winuser.h, as the `windows` crate keeps them with the common controls.
const WM_MOUSEHOVER: u32 = 0x02a1;
const WM_MOUSELEAVE: u32 = 0x02a3;
/// A new notice is in the shared place.
const WM_NOTICE: u32 = WM_APP + 4;
/// A device came or went.
const WM_DEVICES: u32 = WM_APP + 5;
/// The next reading.
const TICK: usize = 1;
/// The arrived device has been shown long enough.
const ARRIVED: usize = 3;
const ARRIVED_MS: u32 = 8000;
/// A few looks after a window came forward or was minimised: windows are
/// still moving when the event arrives, and a game can take a second.
const LOOK: usize = 2;
const LOOK_MS: u32 = 500;
const LOOKS: u8 = 4;
/// Between the strip and the notification area, at 96 dpi.
const GAP: i32 = 12;

/// The running strip. Dropping it closes the window and ends its thread.
pub struct Strip {
    hwnd: isize,
    shared: Arc<Shared>,
}

/// Handed from the app to the strip's thread.
struct Shared {
    config: Mutex<Config>,
    notice: Mutex<Notice>,
    on_event: Mutex<Box<dyn Fn(Event) + Send>>,
}

impl Shared {
    fn event(&self, e: Event) {
        lock(&self.on_event)(e);
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Strip {
    /// Show the strip. `on_event` is called on the strip's own thread.
    pub fn start(config: Config, on_event: impl Fn(Event) + Send + 'static) -> Option<Strip> {
        let shared = Arc::new(Shared {
            config: Mutex::new(config),
            notice: Mutex::default(),
            on_event: Mutex::new(Box::new(on_event)),
        });
        let theirs = shared.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("live-stats".into())
            .spawn(move || run(theirs, &tx))
            .ok()?;
        let hwnd = rx.recv().ok()??;
        Some(Strip { hwnd, shared })
    }

    pub fn set(&self, config: Config) {
        *lock(&self.shared.config) = config;
        self.post(WM_CONFIG);
    }

    /// From now on, `on_event` is called instead of the one before.
    pub fn listen(&self, on_event: impl Fn(Event) + Send + 'static) {
        *lock(&self.shared.on_event) = Box::new(on_event);
    }

    pub fn tell(&self, notice: Notice) {
        *lock(&self.shared.notice) = notice;
        self.post(WM_NOTICE);
    }

    /// A device came or went: the Bluetooth ones may be others now.
    pub fn devices_changed(&self) {
        self.post(WM_DEVICES);
    }

    #[allow(unsafe_code)]
    fn post(&self, message: u32) {
        // SAFETY: a message without pointers to our own window; if it has
        // gone, the call fails and nothing happens.
        let _ = unsafe { PostMessageW(Some(hwnd(self.hwnd)), message, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for Strip {
    fn drop(&mut self) {
        self.post(WM_CLOSE);
    }
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

/// What the strip's thread keeps.
struct State {
    hwnd: HWND,
    /// The details' own window, made the first time they're shown.
    card: Option<HWND>,
    /// The pointer is over the strip, and for long enough for details.
    pointed: bool,
    hovered: bool,
    shared: Arc<Shared>,
    config: Config,
    sampler: Sampler,
    background: Background,
    sample: Sample,
    /// Who told the temperatures.
    source: Option<&'static str>,
    notice: Notice,
    graphs: Graphs,
    /// Where the issues are in the strip.
    problems: Option<(i32, i32)>,
    /// Where the strip is on the screen.
    at: RECT,
    shown: bool,
    /// Looks still to come after the last change.
    looks: u8,
    locked: bool,
    /// The taskbar whose moves are watched, and the hook that does.
    watched: Option<(HWND, HWINEVENTHOOK)>,
    /// PLUGGED_STATS_ASIDE=300: this many pixels further left, to compare it
    /// with another monitor in the same place (testing).
    aside: i32,
    /// Explorer's message after it (re)made the taskbar.
    taskbar_created: u32,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Run `f` on the thread's state. Nothing happens while it's in use: Windows
/// can call the window procedure again from inside one of our own calls.
fn with_state(f: impl FnOnce(&mut State)) {
    STATE.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut()
            && let Some(s) = s.as_mut()
        {
            f(s);
        }
    });
}

/// The strip's thread: make the window, then wait for messages.
#[allow(unsafe_code)]
fn run(shared: Arc<Shared>, ready: &mpsc::Sender<Option<isize>>) {
    let class = CLASS;
    // SAFETY: plain calls that make a window of our own on this thread. The
    // class name is static and `window_proc` matches WNDPROC. Registering
    // the class again (the strip was off and on) fails harmlessly.
    let made = unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(None).unwrap_or_default();
        RegisterClassW(&WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        });
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            class,
            w!("Plugged live stats"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )
    };
    let Ok(window) = made else {
        let _ = ready.send(None);
        return;
    };
    let config = lock(&shared.config).clone();
    let background = Background::default();
    background.set(&config.options);
    // SAFETY: the name is a static string.
    let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            hwnd: window,
            shared,
            config,
            card: None,
            pointed: false,
            hovered: false,
            sampler: Sampler::default(),
            background,
            sample: Sample::default(),
            source: None,
            notice: Notice::default(),
            graphs: Graphs::new(),
            problems: None,
            at: RECT::default(),
            shown: false,
            looks: 0,
            locked: false,
            watched: None,
            aside: std::env::var("PLUGGED_STATS_ASIDE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            taskbar_created,
        });
    });
    let mut bar = appbar(window);
    // SAFETY: both ask to be told about things, for our own window or on
    // this thread, and are undone below. An app bar that never asks for a
    // place takes none: it only hears of full-screen apps.
    let hooks = unsafe {
        SHAppBarMessage(ABM_NEW, &mut bar);
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        // Minimised too: a game on this screen can go while an app on
        // another has the focus, and then no window comes forward.
        [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        ]
        .map(|(from, to)| {
            SetWinEventHook(
                from,
                to,
                None,
                Some(on_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        })
    };
    let _ = ready.send(Some(window.0 as isize));
    with_state(State::look);
    let mut m = MSG::default();
    // SAFETY: the usual message loop over this thread's own queue.
    unsafe {
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
        for hook in hooks {
            let _ = UnhookWinEvent(hook);
        }
    }
    // Lets go of the graphics driver and the taskbar hook too.
    if let Some(s) = STATE.with(|s| s.borrow_mut().take())
        && let Some((_, hook)) = s.watched
    {
        // SAFETY: our own hook, removed once.
        let _ = unsafe { UnhookWinEvent(hook) };
    }
}

fn appbar(window: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: window,
        uCallbackMessage: WM_APPBAR,
        ..Default::default()
    }
}

/// A window came forward, or the taskbar moved. Called on our own thread.
#[allow(unsafe_code)]
unsafe extern "system" fn on_win_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if event != EVENT_OBJECT_LOCATIONCHANGE {
        with_state(|s| {
            s.look();
            s.look_soon();
        });
    } else if object == OBJID_WINDOW.0 {
        with_state(|s| {
            if s.watched.is_some_and(|(bar, _)| bar == window) {
                s.look();
            }
        });
    }
}

#[allow(unsafe_code)]
unsafe extern "system" fn window_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_TIMER if wp.0 == TICK => with_state(State::tick),
        WM_TIMER if wp.0 == ARRIVED => with_state(State::forget_arrived),
        WM_TIMER => with_state(State::look_again),
        WM_CONFIG => with_state(State::reload),
        WM_NOTICE => with_state(State::noticed),
        WM_DEVICES => with_state(|s| s.background.devices_changed()),
        WM_APPBAR if wp.0 as u32 == ABN_FULLSCREENAPP => with_state(State::look_soon),
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => with_state(State::look_soon),
        WM_WTSSESSION_CHANGE => match wp.0 as u32 {
            WTS_SESSION_LOCK => with_state(|s| {
                s.locked = true;
                s.look();
            }),
            WTS_SESSION_UNLOCK => with_state(|s| {
                s.locked = false;
                s.look();
            }),
            _ => {}
        },
        WM_LBUTTONDBLCLK => with_state(|s| s.shared.event(Event::DoubleClick)),
        WM_LBUTTONUP => with_state(|s| {
            let x = (lp.0 & 0xffff) as i32;
            if s.problems.is_some_and(|(l, r)| (l..r).contains(&x)) {
                s.shared.event(Event::Problems);
            }
        }),
        // Not inside with_state: the menu runs its own message loop.
        WM_RBUTTONUP => menu(h),
        WM_MOUSEMOVE => with_state(State::pointed),
        WM_MOUSEHOVER => with_state(|s| {
            s.hovered = true;
            s.details();
        }),
        WM_MOUSELEAVE => with_state(State::left),
        WM_OPEN => with_state(|s| s.shared.event(Event::Open)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // SAFETY: our own window, destroyed on its own thread; what was
        // asked for in `run` is taken back.
        WM_CLOSE => unsafe {
            SHAppBarMessage(ABM_REMOVE, &mut appbar(h));
            let _ = WTSUnRegisterSessionNotification(h);
            with_state(|s| {
                if let Some(card) = s.card.take() {
                    let _ = DestroyWindow(card);
                }
            });
            let _ = DestroyWindow(h);
        },
        // SAFETY: ends this thread's message loop.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => {
            with_state(|s| {
                if m == s.taskbar_created {
                    // Explorer restarted: its list of app bars is new.
                    // SAFETY: as in `run`.
                    unsafe { SHAppBarMessage(ABM_NEW, &mut appbar(h)) };
                    s.look_soon();
                }
            });
            // SAFETY: passes on exactly what we were given.
            return unsafe { DefWindowProcW(h, m, wp, lp) };
        }
    }
    LRESULT(0)
}

/// The right-click menu, at the pointer.
#[allow(unsafe_code)]
fn menu(h: HWND) {
    const OPEN: usize = 1;
    const SETTINGS: usize = 2;
    const TASK_MANAGER: usize = 3;
    const HIDE: usize = 4;
    const QUIT: usize = 5;
    const PRESETS: usize = 100;
    let mut config = None;
    with_state(|s| {
        s.left();
        config = Some(s.config.clone());
    });
    let Some(Config { options, texts, .. }) = config else {
        return;
    };
    let now = options.preset();
    let add = |menu: HMENU, id: usize, text: &str, on: bool| {
        // "&" would underline the next letter.
        let text: Vec<u16> = text.replace('&', "&&").encode_utf16().chain([0]).collect();
        let flags = if on {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        // SAFETY: our own menu; the text is copied.
        let _ = unsafe { AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr())) };
    };
    // SAFETY: menus of our own, destroyed below (the presets' with the one
    // it's in), and a menu loop on this thread. The window comes forward
    // first and gets an empty message after, as the API asks: otherwise a
    // click elsewhere wouldn't close the menu.
    let chosen = unsafe {
        let (Ok(all), Ok(presets)) = (CreatePopupMenu(), CreatePopupMenu()) else {
            return;
        };
        for (i, p) in Preset::ALL.iter().enumerate() {
            if let Some(name) = texts.presets.get(i) {
                add(presets, PRESETS + i, name, now == Some(*p));
            }
        }
        let separator = || {
            let _ = AppendMenuW(all, MF_SEPARATOR, 0, PCWSTR::null());
        };
        add(all, OPEN, &texts.open, false);
        separator();
        let title: Vec<u16> = texts.preset.encode_utf16().chain([0]).collect();
        let _ = AppendMenuW(all, MF_POPUP, presets.0 as usize, PCWSTR(title.as_ptr()));
        add(all, SETTINGS, &texts.settings, false);
        add(all, TASK_MANAGER, &texts.task_manager, false);
        separator();
        add(all, HIDE, &texts.hide, false);
        add(all, QUIT, &texts.quit, false);
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let _ = SetForegroundWindow(h);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
        let chosen = TrackPopupMenuEx(all, flags.0, at.x, at.y, h, None).0 as usize;
        let _ = PostMessageW(Some(h), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(all);
        chosen
    };
    let event = match chosen {
        OPEN => Event::Open,
        SETTINGS => Event::Settings,
        TASK_MANAGER => Event::TaskManager,
        HIDE => Event::Hide,
        QUIT => Event::Quit,
        n => match n.checked_sub(PRESETS).and_then(|i| Preset::ALL.get(i)) {
            Some(p) => Event::Preset(*p),
            None => return,
        },
    };
    with_state(|s| s.shared.event(event));
}

/// Where the taskbar is and where the strip ends.
struct Place {
    bar: RECT,
    right: i32,
    dpi: i32,
}

impl State {
    fn reload(&mut self) {
        self.config = lock(&self.shared.config).clone();
        let o = &self.config.options;
        self.sampler.close_unused(o);
        self.background.set(o);
        self.graphs.retain(|item, _| o.has(*item));
        // The timer starts again, at its new interval.
        self.pause();
        self.look();
    }

    /// See whether the strip can be seen now, and start or stop.
    fn look(&mut self) {
        let Some(place) = self.place() else {
            self.pause();
            return;
        };
        if !self.shown {
            self.sampler.restart();
            self.background.show(true);
            self.read();
            self.shown = true;
            self.timer(TICK, self.config.options.interval_ms());
        }
        self.draw(&place);
    }

    fn look_soon(&mut self) {
        self.looks = LOOKS;
        self.timer(LOOK, LOOK_MS);
    }

    /// One of the looks after a change; the timer stops with the last one.
    #[allow(unsafe_code)]
    fn look_again(&mut self) {
        self.looks = self.looks.saturating_sub(1);
        if self.looks == 0 {
            // SAFETY: our own window's timer.
            let _ = unsafe { KillTimer(Some(self.hwnd), LOOK) };
        }
        // Shown already: only see whether it should still be.
        if !self.shown || self.place().is_none() {
            self.look();
        }
    }

    fn tick(&mut self) {
        let Some(place) = self.place() else {
            self.pause();
            return;
        };
        self.read();
        self.draw(&place);
        if self.hovered {
            self.details();
        }
    }

    fn read(&mut self) {
        let o = &self.config.options;
        self.sample = self.sampler.sample(o);
        self.source = self.background.fill(&mut self.sample);
        self.sample.problems = self.notice.problems;
        self.sample.arrived.clone_from(&self.notice.arrived);
        for e in o.items.iter().filter(|e| e.show.is_graph()) {
            let speed = || self.sample.speed(e.item).map(|v| v as f32);
            if let Some(v) = self.sample.part(e.item).or_else(speed) {
                let g = self.graphs.entry(e.item).or_default();
                if g.len() == HISTORY {
                    g.pop_front();
                }
                g.push_back(v);
            }
        }
    }

    /// News from the app: redraw with it, if the strip can be seen.
    fn noticed(&mut self) {
        self.notice = lock(&self.shared.notice).clone();
        if self.notice.arrived.is_some() {
            self.timer(ARRIVED, ARRIVED_MS);
        }
        self.redraw();
    }

    #[allow(unsafe_code)]
    fn forget_arrived(&mut self) {
        // SAFETY: our own window's timer.
        let _ = unsafe { KillTimer(Some(self.hwnd), ARRIVED) };
        self.notice.arrived = None;
        self.redraw();
    }

    fn redraw(&mut self) {
        self.sample.problems = self.notice.problems;
        self.sample.arrived.clone_from(&self.notice.arrived);
        if self.shown
            && let Some(place) = self.place()
        {
            self.draw(&place);
        }
    }

    /// The pointer came: Windows says when it has rested, and when it goes.
    #[allow(unsafe_code)]
    fn pointed(&mut self) {
        const REST_MS: u32 = 400;
        if self.pointed || !self.config.options.hover {
            return;
        }
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_HOVER | TME_LEAVE,
            hwndTrack: self.hwnd,
            dwHoverTime: REST_MS,
        };
        // SAFETY: our own window and struct.
        self.pointed = unsafe { TrackMouseEvent(&mut track) }.is_ok();
    }

    #[allow(unsafe_code)]
    fn left(&mut self) {
        (self.pointed, self.hovered) = (false, false);
        if let Some(card) = self.card {
            // SAFETY: our own window.
            let _ = unsafe { ShowWindow(card, SW_HIDE) };
        }
    }

    /// Every chosen value by its full name, over the strip.
    #[allow(unsafe_code)]
    fn details(&mut self) {
        let lines = lines(&self.config, &self.sample, self.source);
        // SAFETY: a query about our own window.
        let dpi = unsafe { GetDpiForWindow(self.hwnd) } as i32;
        let Some(card) = face::card(&lines, self.colours(), dpi.max(96)) else {
            return;
        };
        if self.card.is_none() {
            // SAFETY: a window of our own on this thread, of Windows' own
            // plain class. The pointer passes through it, so it can't take
            // the pointer from the strip.
            self.card = unsafe {
                CreateWindowExW(
                    WS_EX_LAYERED
                        | WS_EX_TOOLWINDOW
                        | WS_EX_NOACTIVATE
                        | WS_EX_TOPMOST
                        | WS_EX_TRANSPARENT,
                    w!("Static"),
                    w!("Plugged details"),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    None,
                    None,
                )
            }
            .ok();
        }
        let Some(window) = self.card else { return };
        let at = POINT {
            x: if self.config.options.left && left_is_free() {
                self.at.left
            } else {
                self.at.right - card.size.cx
            },
            y: self.at.top - card.size.cy - 8 * dpi.max(96) / 96,
        };
        show(window, &card, at);
    }

    fn colours(&self) -> Colours {
        if light_taskbar() {
            self.config.light
        } else {
            self.config.dark
        }
    }

    #[allow(unsafe_code)]
    fn timer(&self, id: usize, ms: u32) {
        // SAFETY: a timer on our own window, with no callback.
        unsafe { SetTimer(Some(self.hwnd), id, ms, None) };
    }

    #[allow(unsafe_code)]
    fn pause(&mut self) {
        // SAFETY: our own window and its timer.
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TICK);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.left();
        self.background.show(false);
        self.shown = false;
    }

    /// The taskbar, if it can be seen. Window queries only.
    #[allow(unsafe_code)]
    fn place(&mut self) -> Option<Place> {
        if self.locked {
            return None;
        }
        // SAFETY: finds Explorer's taskbar by its class; static strings.
        let bar = unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.ok()?;
        self.watch(bar);
        // SAFETY: queries about a window that may go at any time: they fail
        // then. The structs are ours.
        let (rect, notify, dpi, screen) = unsafe {
            if !IsWindowVisible(bar).as_bool() {
                return None;
            }
            let notify = FindWindowExW(Some(bar), None, w!("TrayNotifyWnd"), PCWSTR::null())
                .ok()
                .and_then(window_rect);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(MonitorFromWindow(bar, MONITOR_DEFAULTTONEAREST), &mut info)
                .ok()
                .ok()?;
            (
                window_rect(bar)?,
                notify,
                GetDpiForWindow(bar) as i32,
                info.rcMonitor,
            )
        };
        let height = rect.bottom - rect.top;
        // Hidden at the screen's edge, or a taskbar standing on its side.
        let seen = rect.bottom.min(screen.bottom) - rect.top.max(screen.top);
        if seen * 2 < height || height > rect.right - rect.left || covered(bar, &rect, &screen) {
            return None;
        }
        let dpi = if dpi > 0 { dpi } else { 96 };
        let right = notify
            .filter(|n| n.left > rect.left && n.right > n.left)
            .map_or(rect.right - 200 * dpi / 96, |n| n.left);
        Some(Place {
            bar: rect,
            right: right - GAP * dpi / 96 - self.aside,
            dpi,
        })
    }

    /// Hear of it when this taskbar moves (it hides itself, or Explorer
    /// restarted and it's a new one).
    #[allow(unsafe_code)]
    fn watch(&mut self, bar: HWND) {
        if self.watched.is_some_and(|(w, _)| w == bar) {
            return;
        }
        if let Some((_, hook)) = self.watched.take() {
            // SAFETY: our own hook, removed once.
            let _ = unsafe { UnhookWinEvent(hook) };
        }
        let mut pid = 0;
        // SAFETY: a query, then a hook that only reports: limited to the
        // taskbar's own thread, delivered to ours.
        let hook = unsafe {
            let thread = GetWindowThreadProcessId(bar, Some(&mut pid));
            SetWinEventHook(
                EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_OBJECT_LOCATIONCHANGE,
                None,
                Some(on_win_event),
                pid,
                thread,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        self.watched = Some((bar, hook));
    }

    /// Draw the values and put the strip in its place, above the taskbar.
    #[allow(unsafe_code)]
    fn draw(&mut self, place: &Place) {
        let gpu = self.config.options.wants_gpu() && self.sampler.has_gpu();
        let drawn = Face {
            options: &self.config.options,
            sample: &self.sample,
            graphs: &self.graphs,
            colours: self.colours(),
            height: place.bar.bottom - place.bar.top,
            dpi: place.dpi,
            gpu,
        }
        .draw();
        let Some(drawn) = drawn else {
            // Nothing chosen: nothing to see, or click.
            // SAFETY: our own window.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            return;
        };
        self.problems = drawn.problems;
        let size = drawn.canvas.size;
        let x = if self.config.options.left && left_is_free() {
            place.bar.left + GAP * place.dpi / 96
        } else {
            place.right - size.cx
        };
        let at = POINT {
            x,
            y: place.bar.top,
        };
        self.at = RECT {
            left: x,
            top: at.y,
            right: x + size.cx,
            bottom: at.y + size.cy,
        };
        show(self.hwnd, &drawn.canvas, at);
    }
}

/// Put a picture into one of our windows, at `at`, above the taskbar.
#[allow(unsafe_code)]
fn show(window: HWND, picture: &Canvas, at: POINT) {
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
        ..Default::default()
    };
    // SAFETY: our own window, and a picture that outlives the calls.
    unsafe {
        let _ = UpdateLayeredWindow(
            window,
            None,
            Some(&at),
            Some(&picture.size),
            Some(picture.dc),
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        // A click on the taskbar brings it above us.
        let _ = SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

/// The details' lines: each chosen item's name and value.
fn lines(config: &Config, sample: &Sample, source: Option<&str>) -> Vec<(String, String)> {
    let (o, t) = (&config.options, &config.texts);
    let mut out = Vec::new();
    for e in &o.items {
        let name = t.items.get(e.item as usize).cloned().unwrap_or_default();
        match e.item {
            Item::Bluetooth => {
                for d in &sample.bluetooth {
                    let level = d.battery.map(|b| format!("{b}%"));
                    out.push((d.name.clone(), level.unwrap_or(t.connected.clone())));
                }
            }
            Item::Arrived => {}
            Item::CpuTemp | Item::DriveTemp => {
                let from = source.map(|s| format!("  ·  {s}")).unwrap_or_default();
                out.push((name, format!("{}{from}", o.text(e.item, sample))));
            }
            Item::Ping => {
                let server = o.ping.name();
                let own = server.is_some();
                let value = o.text(e.item, sample);
                out.push((server.unwrap_or(t.router.clone()), value));
                if let Some(ms) = sample.router.filter(|_| own) {
                    out.push((t.router.clone(), format!("{ms}ms")));
                }
                if let Some(lost) = sample.ping_lost {
                    out.push((t.lost.clone(), format!("{lost}%")));
                }
            }
            _ => out.push((name, o.text(e.item, sample))),
        }
    }
    out
}

/// Whether the taskbar's left end has no Start button: Windows 11 with its
/// icons in the middle. `RegGetValueW` reads the user's own setting.
fn left_is_free() -> bool {
    const ICONS: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced");
    windows_11() && user_setting(ICONS, w!("TaskbarAl")) != Some(0)
}

/// Windows 11 has its own rounded taskbar. A query, asked once.
#[allow(unsafe_code)]
fn windows_11() -> bool {
    static IS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IS.get_or_init(|| {
        let (mut text, mut size) = ([0u16; 16], 32u32);
        // SAFETY: static names, and a buffer of ours with its size in bytes.
        let read = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
                w!("CurrentBuildNumber"),
                RRF_RT_REG_SZ,
                None,
                Some(text.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        let text = String::from_utf16_lossy(&text);
        let build = text.trim_end_matches('\0').parse::<u32>();
        read == ERROR_SUCCESS && build.is_ok_and(|b| b >= 22000)
    })
}

#[allow(unsafe_code)]
fn window_rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    // SAFETY: a query into our own struct; fails if the window has gone.
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some(r)
}

fn covers(r: &RECT, screen: &RECT) -> bool {
    r.left <= screen.left
        && r.top <= screen.top
        && r.right >= screen.right
        && r.bottom >= screen.bottom
}

/// Whether a full-screen app is over the taskbar: what's at its left end is
/// another window, one that fills the screen. Asked of the screen, as the
/// windows' order doesn't tell (Explorer lowers the taskbar without moving
/// it below the app). Overlays that clicks pass through (a graphics
/// driver's, a recorder's) are never what's there. Queries only.
#[allow(unsafe_code)]
fn covered(bar: HWND, rect: &RECT, screen: &RECT) -> bool {
    let at = POINT {
        x: rect.left + 2,
        y: (rect.top + rect.bottom) / 2,
    };
    // SAFETY: queries that take plain values; no window gives a null handle.
    let top = unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) };
    !top.is_invalid() && top != bar && window_rect(top).is_some_and(|r| covers(&r, screen))
}

/// Settings › Personalization › Colors: is the taskbar light? `RegGetValueW`
/// reads the user's own setting; nothing is written.
pub fn light_taskbar() -> bool {
    const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    user_setting(THEME, w!("SystemUsesLightTheme")).is_some_and(|v| v != 0)
}

#[allow(unsafe_code)]
fn user_setting(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    // SAFETY: static names, and a DWORD of ours with its size.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    (read == ERROR_SUCCESS).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_screen_covers_its_own_screen_only() {
        let r = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let screen = r(0, 0, 2560, 1440);
        assert!(covers(&r(0, 0, 2560, 1440), &screen));
        assert!(covers(&r(-8, -8, 2568, 1448), &screen));
        // Maximised, above the taskbar; full screen on the next monitor.
        assert!(!covers(&r(-8, -8, 2568, 1400), &screen));
        assert!(!covers(&r(2560, 0, 4480, 1080), &screen));
    }

    #[test]
    fn details_name_every_value() {
        let mut options = Options::default();
        options.set(Item::Ping, true);
        let config = Config {
            options,
            dark: Colours::default(),
            light: Colours::default(),
            texts: Texts {
                items: Item::ALL.iter().map(|i| format!("{i:?}")).collect(),
                router: "Router".into(),
                lost: "Lost".into(),
                ..Default::default()
            },
        };
        let sample = Sample {
            cpu_temp: Some(76),
            ping: Some(3),
            ping_lost: Some(0),
            router: Some(1),
            ..Default::default()
        };
        let l = lines(&config, &sample, Some("HWiNFO"));
        let find = |n: &str| l.iter().find(|(a, _)| a == n).map(|(_, b)| b.as_str());
        assert_eq!(find("CpuTemp"), Some("76°C  ·  HWiNFO"));
        assert_eq!(find("Cloudflare"), Some("3ms"));
        assert_eq!((find("Router"), find("Lost")), (Some("1ms"), Some("0%")));
    }
}
