// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats in the taskbar (F66), Windows: the switch between Settings and
//! the strip (plugged_probe::strip), which reads and draws by itself. With
//! it off there's no window, no thread and no reading.

use super::*;
use plugged_core::stats::Options;
use plugged_probe::strip::{Config, Event, Strip};

/// The strip while it's on, and where its clicks go.
pub(super) struct LiveStats {
    strip: Option<Strip>,
    clicks: smol::channel::Sender<Event>,
}

fn config(options: &Options) -> Config {
    let colours = |mode| crate::theme::stats_colours(mode, options.plain);
    Config {
        options: options.clone(),
        dark: colours(Mode::Dark),
        light: colours(Mode::Light),
    }
}

impl LiveStats {
    pub(super) fn new(options: &Options, window: &Window, cx: &mut Context<Main>) -> LiveStats {
        let (clicks, rx) = smol::channel::unbounded();
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            while let Ok(e) = rx.recv().await {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = this.update(cx, |m, cx| match e {
                        Event::DoubleClick if m.stats.task_manager => {
                            // Through the shell, as devmgmt.msc is opened.
                            cx.open_url(&system32("Taskmgr.exe").to_string_lossy());
                        }
                        Event::DoubleClick | Event::Open => m.bring_forward(window),
                        Event::RightClick => {
                            m.bring_forward(window);
                            m.open_settings(Some(settings_view::Section::LiveStats), cx);
                        }
                    });
                });
            }
        })
        .detach();
        let mut stats = LiveStats {
            strip: None,
            clicks,
        };
        stats.apply(options);
        stats
    }

    /// Show the strip, change it or take it away.
    pub(super) fn apply(&mut self, options: &Options) {
        if !options.on {
            self.strip = None;
        } else if let Some(s) = &self.strip {
            s.set(config(options));
        } else {
            let clicks = self.clicks.clone();
            self.strip = Strip::start(config(options), move |e| {
                let _ = clicks.try_send(e);
            });
        }
    }
}

impl Main {
    /// Change one of Settings › Live stats' choices, and remember them.
    pub(super) fn set_stats(&mut self, f: impl FnOnce(&mut Options), cx: &mut Context<Self>) {
        f(&mut self.stats);
        self.live_stats.apply(&self.stats);
        let saved = self.stats.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.live_stats = saved) })
            .detach();
        cx.notify();
    }

    /// With the strip on, closing the window leaves Plugged in the tray: it
    /// would take the strip with it. Returns whether the window may close.
    pub(crate) fn may_close(&mut self, window: &Window) -> bool {
        if !self.stats.on {
            return true;
        }
        let Some(h) = hwnd(window) else { return true };
        plugged_probe::desktop::set_window_shown(h, false);
        self.in_tray = true;
        false
    }

    /// Show the window, in front, also from the tray.
    pub(super) fn bring_forward(&mut self, window: &Window) {
        if std::mem::take(&mut self.in_tray)
            && let Some(h) = hwnd(window)
        {
            plugged_probe::desktop::set_window_shown(h, true);
        }
        window.activate_window();
    }
}

fn hwnd(window: &Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}
