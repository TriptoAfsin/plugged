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

use super::stats::Sampler;
use plugged_core::stats::{Colours, Item, Options, Sample};
use std::cell::RefCell;
use std::sync::{Arc, Mutex, mpsc};
use windows::Win32::Foundation::{
    COLORREF, ERROR_SUCCESS, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER,
    BLENDFUNCTION, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW,
    DEFAULT_CHARSET, DIB_RGB_COLORS, DeleteDC, DeleteObject, FF_MODERN, FIXED_PITCH, FW_NORMAL,
    GdiFlush, GetMonitorInfoW, GetTextExtentPoint32W, GetTextMetricsW, HDC,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, OUT_DEFAULT_PRECIS, SelectObject,
    SetBkMode, SetTextColor, TEXTMETRICW, TRANSPARENT, TextOutW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Shell::{
    ABM_NEW, ABM_REMOVE, ABN_FULLSCREENAPP, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, FindWindowExW, FindWindowW, GA_ROOT, GetAncestor, GetMessageW,
    GetWindowRect, GetWindowThreadProcessId, HWND_TOPMOST, IDC_ARROW, IsWindowVisible, KillTimer,
    LoadCursorW, MA_NOACTIVATE, MSG, OBJID_WINDOW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetTimer, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WINEVENT_OUTOFCONTEXT,
    WM_APP, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONDBLCLK,
    WM_MOUSEACTIVATE, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK, WindowFromPoint,
};
use windows::core::{PCWSTR, w};

/// What the strip shows and its colours on a dark and a light taskbar.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub options: Options,
    pub dark: Colours,
    pub light: Colours,
}

/// What the user did on the strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    DoubleClick,
    RightClick,
    /// Plugged was started again: show this one's window.
    Open,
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
/// The next reading.
const TICK: usize = 1;
/// A few looks after a window came forward or was minimised: windows are
/// still moving when the event arrives, and a game can take a second.
const LOOK: usize = 2;
const LOOK_MS: u32 = 500;
const LOOKS: u8 = 4;
/// Between columns, and between the strip and the notification area, at 96 dpi.
const GAP: i32 = 12;

/// The running strip. Dropping it closes the window and ends its thread.
pub struct Strip {
    hwnd: isize,
    config: Arc<Mutex<Config>>,
}

impl Strip {
    /// Show the strip. `on_event` is called on the strip's own thread.
    pub fn start(config: Config, on_event: impl Fn(Event) + Send + 'static) -> Option<Strip> {
        let config = Arc::new(Mutex::new(config));
        let shared = config.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("live-stats".into())
            .spawn(move || run(shared, Box::new(on_event), &tx))
            .ok()?;
        let hwnd = rx.recv().ok()??;
        Some(Strip { hwnd, config })
    }

    pub fn set(&self, config: Config) {
        *self.config.lock().unwrap_or_else(|e| e.into_inner()) = config;
        self.post(WM_CONFIG);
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
    shared: Arc<Mutex<Config>>,
    config: Config,
    on_event: Box<dyn Fn(Event)>,
    sampler: Sampler,
    sample: Sample,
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
fn run(
    shared: Arc<Mutex<Config>>,
    on_event: Box<dyn Fn(Event)>,
    ready: &mpsc::Sender<Option<isize>>,
) {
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
    let config = shared.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // SAFETY: the name is a static string.
    let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            hwnd: window,
            shared,
            config,
            on_event,
            sampler: Sampler::default(),
            sample: Sample::default(),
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
        WM_TIMER => with_state(State::look_again),
        WM_CONFIG => with_state(State::reload),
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
        WM_LBUTTONDBLCLK => with_state(|s| (s.on_event)(Event::DoubleClick)),
        WM_RBUTTONUP => with_state(|s| (s.on_event)(Event::RightClick)),
        WM_OPEN => with_state(|s| (s.on_event)(Event::Open)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // SAFETY: our own window, destroyed on its own thread; what was
        // asked for in `run` is taken back.
        WM_CLOSE => unsafe {
            SHAppBarMessage(ABM_REMOVE, &mut appbar(h));
            let _ = WTSUnRegisterSessionNotification(h);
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

/// Where the taskbar is and where the strip ends.
struct Place {
    bar: RECT,
    right: i32,
    dpi: i32,
}

impl State {
    fn reload(&mut self) {
        self.config = self
            .shared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if !self.config.options.wants_gpu() {
            self.sampler.close_gpu();
        }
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
            self.sample = self.sampler.sample(self.config.options.wants_gpu());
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
        self.sample = self.sampler.sample(self.config.options.wants_gpu());
        self.draw(&place);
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
        let columns = self.config.options.columns(gpu);
        let colours = if light_taskbar() {
            self.config.light
        } else {
            self.config.dark
        };
        let Some(picture) = Picture::new(&columns, &self.sample, colours, place, &self.config)
        else {
            // Nothing chosen: nothing to see, or click.
            // SAFETY: our own window.
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            return;
        };
        let at = POINT {
            x: place.right - picture.size.cx,
            y: place.bar.top + (place.bar.bottom - place.bar.top - picture.size.cy) / 2,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // SAFETY: our own window, and a picture that outlives the calls.
        unsafe {
            let _ = UpdateLayeredWindow(
                self.hwnd,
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
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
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
#[allow(unsafe_code)]
fn light_taskbar() -> bool {
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    // SAFETY: static names, and a DWORD of ours with its size.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    read == ERROR_SUCCESS && value != 0
}

/// The strip as a picture with an alpha channel, in a memory DC.
struct Picture {
    dc: HDC,
    size: SIZE,
    /// Freed with the DC.
    bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
    font: windows::Win32::Graphics::Gdi::HFONT,
}

impl Drop for Picture {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own objects, each freed once; the DC goes first, as an
        // object can't be deleted while it's selected in one.
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteObject(self.font.into());
        }
    }
}

/// A piece of text to draw: where, and in what colour.
struct Run {
    x: i32,
    y: i32,
    w: i32,
    text: Vec<u16>,
    colour: u32,
}

impl Picture {
    #[allow(unsafe_code)]
    fn new(
        columns: &[Vec<Item>],
        sample: &Sample,
        colours: Colours,
        place: &Place,
        config: &Config,
    ) -> Option<Picture> {
        if columns.is_empty() {
            return None;
        }
        // SAFETY: makes a memory DC and a font, owned by `p` from here on
        // and freed when it's dropped.
        let mut p = unsafe {
            Picture {
                dc: CreateCompatibleDC(None),
                size: SIZE::default(),
                bitmap: Default::default(),
                font: CreateFontW(
                    -(i32::from(config.options.points()) * place.dpi + 36) / 72,
                    0,
                    0,
                    0,
                    FW_NORMAL.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    // Grey, not ClearType: its coverage becomes the alpha.
                    ANTIALIASED_QUALITY,
                    u32::from(FIXED_PITCH.0 | FF_MODERN.0),
                    w!("Cascadia Mono"),
                ),
            }
        };
        let mut metrics = TEXTMETRICW::default();
        // SAFETY: our DC, font and struct.
        unsafe {
            SelectObject(p.dc, p.font.into());
            let _ = GetTextMetricsW(p.dc, &mut metrics);
        }
        let bar = place.bar.bottom - place.bar.top;
        let rows = columns.iter().map(Vec::len).max().unwrap_or(1) as i32;
        // Large text on a small taskbar: rows move closer, never outside it.
        let line = metrics.tmHeight.min(bar / rows);
        let gap = GAP * place.dpi / 96;
        let mut runs = Vec::new();
        let mut x = gap / 2;
        for column in columns {
            let label_w = |i: &Item| p.width(i.label());
            let w = column
                .iter()
                .map(|i| label_w(i) + p.width(i.widest()))
                .max()
                .unwrap_or(0);
            for (row, item) in column.iter().enumerate() {
                let y = row as i32 * line;
                let l = label_w(item);
                runs.push(Run {
                    x,
                    y,
                    w: l,
                    text: item.label().encode_utf16().collect(),
                    colour: colours.labels[*item as usize],
                });
                runs.push(Run {
                    x: x + l,
                    y,
                    w: w - l,
                    text: sample.text(*item).encode_utf16().collect(),
                    colour: colours.value,
                });
            }
            x += w + gap;
        }
        p.size = SIZE {
            cx: x - gap / 2,
            cy: rows * line,
        };
        p.paint(&runs, line)?;
        Some(p)
    }

    #[allow(unsafe_code)]
    fn width(&self, text: &str) -> i32 {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut s = SIZE::default();
        // SAFETY: our DC, a slice with its length, and our struct.
        let _ = unsafe { GetTextExtentPoint32W(self.dc, &text, &mut s) };
        s.cx
    }

    /// GDI knows no alpha: draw white on black, then take each pixel's
    /// brightness as its coverage and give it the colour of its run.
    #[allow(unsafe_code)]
    fn paint(&mut self, runs: &[Run], line: i32) -> Option<()> {
        let (w, h) = (self.size.cx, self.size.cy);
        if w <= 0 || h <= 0 {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // Negative: the first row is the top one.
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: GDI makes the bitmap and points `bits` at its w × h pixels,
        // which live as long as `self.bitmap`. GdiFlush finishes the drawing
        // before they're read.
        let pixels = unsafe {
            self.bitmap =
                CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            if bits.is_null() {
                return None;
            }
            SelectObject(self.dc, self.bitmap.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, COLORREF(0x00ff_ffff));
            for r in runs {
                let _ = TextOutW(self.dc, r.x, r.y, &r.text);
            }
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(bits.cast::<u32>(), (w * h) as usize)
        };
        for r in runs {
            for y in r.y..(r.y + line).min(h) {
                for x in r.x..(r.x + r.w).min(w) {
                    let p = &mut pixels[(y * w + x) as usize];
                    *p = tint(*p & 0xff, r.colour);
                }
            }
        }
        for p in pixels {
            // Not quite clear: a clear pixel lets clicks through.
            if *p >> 24 == 0 {
                *p = 0x0100_0000;
            }
        }
        Some(())
    }
}

/// `colour` (0xRRGGBB) at `coverage` of 255, as premultiplied ARGB.
fn tint(coverage: u32, colour: u32) -> u32 {
    let part = |shift: u32| (((colour >> shift) & 0xff) * coverage + 127) / 255;
    (coverage << 24) | (part(16) << 16) | (part(8) << 8) | part(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_is_premultiplied() {
        assert_eq!(tint(255, 0xf7cd45), 0xfff7_cd45);
        assert_eq!(tint(0, 0xf7cd45), 0);
        assert_eq!(tint(128, 0xffffff), 0x8080_8080);
    }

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
    fn draws_every_choice() {
        let place = Place {
            bar: r48(),
            right: 2000,
            dpi: 96,
        };
        let colours = Colours {
            labels: [0xffffff; 6],
            value: 0xffffff,
        };
        let sample = Sample {
            cpu: Some(9),
            ..Default::default()
        };
        for size in plugged_core::stats::SIZES {
            for one_row in [false, true] {
                let config = Config {
                    options: Options {
                        size,
                        one_row,
                        ..Default::default()
                    },
                    dark: colours,
                    light: colours,
                };
                let columns = config.options.columns(true);
                let p = Picture::new(&columns, &sample, colours, &place, &config).unwrap();
                assert!(p.size.cy <= 48 && p.size.cx > 100, "{:?}", p.size);
            }
        }
    }

    fn r48() -> RECT {
        RECT {
            left: 0,
            top: 1392,
            right: 2560,
            bottom: 1440,
        }
    }
}
