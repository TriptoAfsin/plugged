// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats in the taskbar (F66), Windows: the switch between Settings and
//! the strip (plugged_probe::strip), which reads and draws by itself. With
//! it off there's no window, no thread and no reading.

use super::*;
use crate::monitor::{self, Goal, config};
use plugged_core::stats::Options;
use plugged_probe::strip::{Event, Notice, Strip};

/// The strip while it's on, and where its clicks go.
pub(super) struct LiveStats {
    strip: Option<Strip>,
    clicks: smol::channel::Sender<Event>,
    /// The last news, for a strip that's turned on later.
    notice: Notice,
}

impl LiveStats {
    pub(super) fn new(options: &Options, window: &Window, cx: &mut Context<Main>) -> LiveStats {
        let (clicks, rx) = smol::channel::unbounded();
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            while let Ok(e) = rx.recv().await {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = this.update(cx, |m, cx| match e {
                        Event::DoubleClick if !m.stats.task_manager => m.bring_forward(window),
                        Event::DoubleClick | Event::TaskManager => monitor::open_task_manager(),
                        Event::Open => m.bring_forward(window),
                        Event::Problems | Event::Settings => {
                            m.bring_forward(window);
                            m.go_to(
                                if e == Event::Problems {
                                    Goal::Problems
                                } else {
                                    Goal::Settings
                                },
                                cx,
                            );
                        }
                        Event::Preset(p) => m.set_stats(|o| *o = o.with(p), cx),
                        Event::Hide => {
                            // It may be all there was to see of Plugged.
                            m.set_stats(|o| o.on = false, cx);
                        }
                        Event::Quit => cx.quit(),
                    });
                });
            }
        })
        .detach();
        let mut stats = LiveStats {
            strip: None,
            clicks,
            notice: Notice::default(),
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
            let click = move |e| {
                let _ = clicks.try_send(e);
            };
            // The one that was there before the window, or a new one.
            self.strip = match monitor::kept() {
                Some(s) => {
                    s.listen(click);
                    s.set(config(options));
                    Some(s)
                }
                None => Strip::start(config(options), click),
            };
            self.tell(Notice {
                arrived: None,
                ..self.notice.clone()
            });
        }
    }

    /// What the device list has to say: issues, and what just came.
    pub(super) fn tell(&mut self, notice: Notice) {
        self.notice = notice;
        if let Some(s) = &self.strip {
            s.tell(self.notice.clone());
            s.devices_changed();
        }
    }
}

impl Main {
    /// Show what was asked for from the strip.
    pub(crate) fn go_to(&mut self, goal: Goal, cx: &mut Context<Self>) {
        match goal {
            Goal::Window => {}
            Goal::Problems => {
                self.tab = Tab::Issues;
                if self.view == ViewMode::Board {
                    self.view = ViewMode::Cards;
                }
            }
            Goal::Settings => {
                self.open_settings(Some(settings_view::Section::LiveStats), cx);
            }
        }
        cx.notify();
    }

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
        // Only the live stats: all but the strip goes, and it starts anew.
        if self.stats.only {
            // An update is put in first: it can't be while Plugged runs.
            if !crate::install::to_tray_after_install() {
                monitor::hand_over();
            }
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
