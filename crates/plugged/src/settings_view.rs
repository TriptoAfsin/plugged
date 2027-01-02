// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Settings sheet (DESIGN.md › Settings): a card over the window with a
//! section rail. Updates and About sit at the bottom of the rail. Every
//! change applies at once and is remembered. The sheet fades and lifts in,
//! the rail's highlight slides to the chosen section and the section
//! settles in; closing fades it out before it goes.

use super::*;
use plugged_core::i18n::MESSAGES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Appearance,
    Startup,
    #[cfg(windows)]
    LiveStats,
    Devices,
    Notifications,
    Data,
    Fleet,
    Agents,
    Updates,
    About,
}

/// The sheet and rail, in pixels: the rail's items are placed exactly so
/// its highlight can slide between them.
const CARD_W: f32 = 640.0;
const CARD_H: f32 = 520.0;
const RAIL_W: f32 = 176.0;
const PAD: f32 = 10.0;
const HEAD: f32 = 28.0;
const ITEM_H: f32 = 32.0;
const STEP: f32 = 34.0;
/// How long the sheet takes to fade out before it's gone.
const CLOSE_MS: u64 = 160;

impl Section {
    const TOP: &[Section] = &[
        Section::Appearance,
        Section::Startup,
        #[cfg(windows)]
        Section::LiveStats,
        Section::Devices,
        Section::Notifications,
        Section::Data,
        Section::Fleet,
        Section::Agents,
    ];
    const BOTTOM: [Section; 2] = [Section::Updates, Section::About];

    /// Every section, rail order.
    pub(super) fn every() -> Vec<Section> {
        Section::TOP
            .iter()
            .copied()
            .chain(Section::BOTTOM)
            .collect()
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Section::Appearance => tr("appearance"),
            Section::Startup => tr("startup"),
            #[cfg(windows)]
            Section::LiveStats => tr("live-stats"),
            Section::Devices => tr("devices"),
            Section::Notifications => tr("notifications"),
            Section::Data => tr("log-and-data"),
            Section::Fleet => tr("fleet"),
            Section::Agents => tr("agents"),
            Section::Updates => tr("updates"),
            Section::About => tr("about-plugged"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Section::Appearance => "sun",
            Section::Startup => "power",
            #[cfg(windows)]
            Section::LiveStats => "bolt",
            Section::Devices => "plug",
            Section::Notifications => "warn",
            Section::Data => "history",
            Section::Fleet => "globe",
            Section::Agents => "robot",
            Section::Updates => "refresh",
            Section::About => "info",
        }
    }

    /// The top of this section's row in the rail.
    fn y(self) -> f32 {
        if let Some(i) = Section::TOP.iter().position(|s| *s == self) {
            PAD + HEAD + i as f32 * STEP
        } else {
            let i = Section::BOTTOM.iter().position(|s| *s == self).unwrap_or(0);
            CARD_H - PAD - (Section::BOTTOM.len() - i) as f32 * STEP + (STEP - ITEM_H)
        }
    }
}

/// The agent skill for the `plugged` command (docs/skill/SKILL.md).
const SKILL: &str = include_str!("../../../docs/skill/SKILL.md");

/// Save the skill where Claude Code reads skills:
/// ~/.claude/skills/plugged/SKILL.md. Only when the user clicks.
fn add_skill_to_claude_code() -> std::io::Result<()> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .ok_or_else(|| std::io::Error::other(tr("no-home")))?;
    let dir = std::path::PathBuf::from(home).join(".claude/skills/plugged");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("SKILL.md"), SKILL)
}

impl Main {
    /// Open Settings at `section` (Ctrl+, opens it where it was).
    pub(super) fn open_settings(&mut self, section: Option<Section>, cx: &mut Context<Self>) {
        if let Some(s) = section {
            self.settings_prev = s;
            self.settings_section = s;
        } else {
            self.settings_prev = self.settings_section;
        }
        if !self.settings_open || self.settings_closing {
            self.settings_gen += 1;
        }
        self.settings_open = true;
        self.settings_closing = false;
        cx.notify();
    }

    /// Fade the sheet out, then remove it.
    pub(super) fn close_settings(&mut self, cx: &mut Context<Self>) {
        if !self.settings_open || self.settings_closing {
            return;
        }
        self.settings_closing = true;
        self.language_open = false;
        let generation = self.settings_gen;
        let out_ms = if self.motion() { CLOSE_MS } else { 0 };
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(out_ms))
                .await;
            let _ = this.update(cx, |m, cx| {
                if m.settings_closing && m.settings_gen == generation {
                    m.settings_open = false;
                    m.settings_closing = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn set_section(&mut self, s: Section, cx: &mut Context<Self>) {
        if s != self.settings_section {
            self.settings_prev = self.settings_section;
            self.settings_section = s;
            cx.notify();
        }
    }

    fn set_theme(&mut self, pref: Option<Mode>, cx: &mut Context<Self>) {
        self.theme_pref = pref;
        let saved = pref.map(|m| if m == Mode::Dark { "dark" } else { "light" }.to_string());
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.theme = saved) })
            .detach();
        cx.notify();
    }

    /// Settings › Appearance › Language: a dropdown, as thirteen languages
    /// and System don't fit a row of buttons. System names the one it picked.
    fn language_picker(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        const W: f32 = 220.0;
        static SYSTEM: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
        let system =
            SYSTEM.get_or_init(|| MESSAGES.system_language(&plugged_probe::ui_languages()));
        let system = format!("{} ({system})", tr("system"));
        let current = MESSAGES
            .languages()
            .find(|(tag, _)| self.language.as_deref() == Some(*tag))
            .map_or_else(|| system.clone(), |(_, name)| name.to_string());
        let button = div()
            .id("language")
            .w(px(W))
            .h(px(28.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(px(7.0))
            .cursor_pointer()
            .bg(t.raised)
            .shadow(t.elev())
            .hover(|e| e.bg(t.hover))
            // The press that lands here has already closed an open menu:
            // remember it was open, so the click doesn't open it again.
            .capture_any_mouse_down(
                cx.listener(|this, _, _, _| this.language_pressed_open = this.language_open),
            )
            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.language_open = !this.language_pressed_open;
                cx.notify();
            }))
            .child(line_w(current, W - 20.0 - 18.0).flex_1())
            .child(ico("chevron-down", 12.0, t.muted));
        let mut picker = div().flex().flex_col().child(button);
        if self.language_open {
            let mut menu = div()
                .id("language-menu")
                .w(px(W))
                .max_h(px(420.0))
                .overflow_y_scroll()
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
                    this.language_open = false;
                    cx.notify();
                }));
            let choices = std::iter::once((None, system)).chain(
                MESSAGES
                    .languages()
                    .map(|(tag, name)| (Some(tag), name.to_string())),
            );
            for (pref, name) in choices {
                let on = self.language.as_deref() == pref;
                menu = menu.child(
                    div()
                        .id(SharedString::from(format!(
                            "lang-{}",
                            pref.unwrap_or("system")
                        )))
                        .flex_none()
                        .h(px(27.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .when(on, |e| e.bg(t.sel_bg))
                        .hover(|e| e.bg(t.hover))
                        .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.language_open = false;
                            this.set_language(pref, cx);
                            cx.notify();
                        }))
                        .child(line_w(name, W - 8.0 - 16.0 - 18.0).flex_1())
                        .when(on, |e| e.child(ico("check", 12.0, t.accent))),
                );
            }
            // Over the sheet, not pushing its rows down.
            picker = picker.child(
                div().h(px(0.0)).child(
                    gpui::deferred(
                        gpui::anchored()
                            .snap_to_window()
                            .child(menu_in("language-in", menu)),
                    )
                    .with_priority(2),
                ),
            );
        }
        picker.into_any_element()
    }

    fn set_language(&mut self, pref: Option<&'static str>, cx: &mut Context<Self>) {
        if self.language.as_deref() == pref {
            return;
        }
        let previous = MESSAGES.language();
        self.language = MESSAGES
            .set_language(pref, &plugged_probe::ui_languages())
            .map(str::to_owned);
        let saved = self.language.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.language = saved) })
            .detach();
        if previous != MESSAGES.language() {
            crate::set_menus(cx);
            self.leftovers = None;
            self.eject_note = None;
            self.export_note = None;
            if matches!(self.update, UpdateState::Failed(_)) {
                self.update = UpdateState::Idle;
            }
            // Regenerate probe captions through the normal background path, not a manual Scan event.
            let _ = self.refresh.try_send(());
            #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
            self.refresh_tray();
        }
        cx.notify();
    }

    fn set_accent(&mut self, a: crate::theme::Accent, cx: &mut Context<Self>) {
        self.accent = a;
        let key = a.key().to_string();
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.accent = Some(key)) })
            .detach();
        cx.notify();
    }

    /// Settings › Appearance › UI scale: zoom the window (the Zoom patch in
    /// tools/patch_gpui.py) and remember it. Going up grows a window that
    /// would be smaller than the minimum size in zoomed units, as far as the
    /// screen allows.
    fn set_ui_scale(&mut self, percent: u16, window: &mut Window, cx: &mut Context<Self>) {
        if percent == self.ui_scale {
            return;
        }
        let up = percent > self.ui_scale;
        self.ui_scale = percent;
        let zoom = f32::from(percent) / 100.0;
        window.set_ui_zoom(zoom);
        if up && matches!(window.window_bounds(), gpui::WindowBounds::Windowed(_)) {
            let now = window.bounds().size;
            let (w, h) = (f32::from(now.width), f32::from(now.height));
            let (mut want_w, mut want_h) = (crate::MIN_W * zoom, crate::MIN_H * zoom);
            if let Some(screen) = window.display(cx).map(|d| d.bounds().size) {
                want_w = want_w.min(f32::from(screen.width));
                want_h = want_h.min(f32::from(screen.height));
            }
            if w < want_w || h < want_h {
                window.resize(gpui::size(px(w.max(want_w)), px(h.max(want_h))));
            }
        }
        cx.background_executor()
            .spawn(async move {
                crate::settings::change(|s| s.ui_scale = (percent != 100).then_some(percent))
            })
            .detach();
        cx.notify();
    }

    /// The apps with a live MCP session, read at most once a second.
    fn mcp_clients(&self) -> Vec<String> {
        let mut cache = self.mcp_live.borrow_mut();
        if let Some((at, list)) = cache.as_ref()
            && at.elapsed() < Duration::from_secs(1)
        {
            return list.clone();
        }
        #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
        let list: Vec<String> = super::tray_view::live_mcp_sessions()
            .iter()
            .map(super::tray_view::client_name)
            .collect();
        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        let list: Vec<String> = Vec::new();
        *cache = Some((std::time::Instant::now(), list.clone()));
        list
    }

    pub(super) fn set_mcp(&mut self, on: bool, cx: &mut Context<Self>) {
        // What's connected changes with it: read it again next time.
        self.mcp_live.borrow_mut().take();
        self.mcp = on;
        // Off ends what's running now, not at its next request.
        #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
        if !on {
            super::tray_view::end_mcp_sessions();
        }
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.mcp = on) })
            .detach();
        cx.notify();
    }

    fn set_show_hidden(&mut self, on: bool, cx: &mut Context<Self>) {
        self.show_hidden = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.show_hidden = on) })
            .detach();
        self.scan(cx);
    }

    fn set_animations(&mut self, on: Option<bool>, cx: &mut Context<Self>) {
        self.animations = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.animations = on) })
            .detach();
        cx.notify();
    }

    fn set_density(&mut self, d: ui::Density, cx: &mut Context<Self>) {
        self.density = d;
        cx.background_executor()
            .spawn(
                async move { crate::settings::change(|s| s.density = d.key().map(str::to_string)) },
            )
            .detach();
        cx.notify();
    }

    /// Ports under a heading for each place, or one list (F03).
    pub(super) fn set_group_ports(&mut self, on: bool, cx: &mut Context<Self>) {
        self.group_ports = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.group_ports = on) })
            .detach();
        cx.notify();
    }

    fn set_quiet(&mut self, quiet: (bool, u16, u16), cx: &mut Context<Self>) {
        self.quiet = quiet;
        cx.background_executor()
            .spawn(async move {
                crate::settings::change(|s| (s.quiet, s.quiet_from, s.quiet_to) = quiet)
            })
            .detach();
        cx.notify();
    }

    fn set_keep_history(&mut self, on: bool, cx: &mut Context<Self>) {
        self.keep_history = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.keep_history = on) })
            .detach();
        cx.notify();
    }

    /// Start Plugged at sign-in, or stop (login.rs). The box shows what the
    /// system has once it's done.
    fn set_at_login(&mut self, on: bool, cx: &mut Context<Self>) {
        self.at_login = Some(on);
        self.login_error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (done, now) = cx
                .background_executor()
                .spawn(async move { (crate::login::set(on), crate::login::is_on()) })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.at_login = Some(now);
                m.login_error = done.err();
                cx.notify();
            });
        })
        .detach();
    }

    fn set_notifications(&mut self, on: bool, cx: &mut Context<Self>) {
        self.notifications = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.notifications = on) })
            .detach();
        cx.notify();
    }

    fn rail(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (from, to) = (self.settings_prev.y(), self.settings_section.y());
        let mut rail = div()
            .id("settings-rail")
            .relative()
            .w(px(RAIL_W))
            .h_full()
            .flex_none()
            .bg(t.panel)
            .child(
                div()
                    .absolute()
                    .left(px(PAD + 8.0))
                    .top(px(PAD + 6.0))
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(tr("settings")),
            )
            // The highlight slides from the last section to this one.
            .child(
                div()
                    .absolute()
                    .left(px(PAD))
                    .w(px(RAIL_W - 2.0 * PAD))
                    .h(px(ITEM_H))
                    .top(px(to))
                    .rounded(px(8.0))
                    .bg(t.sel_bg)
                    .moves(
                        motion_id(
                            "settings-rail",
                            &format!(
                                "{:?}{:?}{}",
                                self.settings_prev, self.settings_section, self.settings_gen
                            ),
                        ),
                        settle(220),
                        move |e, d| e.top(px(from + (to - from) * d)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(PAD))
                    .w(px(RAIL_W - 2.0 * PAD))
                    .top(px(Section::Updates.y() - 7.0))
                    .h(px(1.0))
                    .bg(t.line),
            );
        for s in Section::every() {
            let on = s == self.settings_section;
            let badge = s == Section::Updates && self.update_pill().is_some();
            rail = rail.child(
                div()
                    .id(SharedString::from(format!("set-{}", s.label())))
                    .absolute()
                    .left(px(PAD))
                    .top(px(s.y()))
                    .w(px(RAIL_W - 2.0 * PAD))
                    .h(px(ITEM_H))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .text_size(px(12.5))
                    .text_color(if on { t.text } else { t.muted })
                    .when(!on, |e| e.hover(|e| e.bg(t.hover)))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_section(s, cx)))
                    .child(ico(s.icon(), 13.0, if on { t.accent } else { t.faint }))
                    .child(div().flex_1().min_w_0().child(s.label()))
                    .when(badge, |e| {
                        e.child(
                            div()
                                .px(px(6.0))
                                .rounded(px(8.0))
                                .bg(t.accent)
                                .text_color(t.bg)
                                .font_family(MONO)
                                .text_size(px(10.0))
                                .child(self.update_pill().unwrap_or_default().to_string()),
                        )
                    }),
            );
        }
        rail
    }

    pub(super) fn settings_sheet(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let body = self.settings_body(t, cx);
        let closing = self.settings_closing;
        let card = div()
            .id("settings-card")
            .w(px(CARD_W))
            .h(px(CARD_H))
            .flex()
            .rounded(px(14.0))
            .bg(t.bg)
            .shadow(t.float())
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.rail(t, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .px(px(20.0))
                            .pt(px(16.0))
                            .pb(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.settings_section.label()),
                            )
                            .child(
                                div()
                                    .id("settings-close")
                                    .size(px(26.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(7.0))
                                    .cursor_pointer()
                                    .hover(|e| e.bg(t.hover))
                                    .tooltip(tip(t, tr("close-esc")))
                                    .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.close_settings(cx)
                                    }))
                                    .child(ico("close", 13.0, t.muted)),
                            ),
                    )
                    .child(self.scrolls(t, "settings-body", |e| {
                        e.px(px(20.0))
                            .pb(px(10.0))
                            // Each section settles in as it's chosen.
                            .child(body.moves(
                                motion_id("settings-body", &format!("{:?}", self.settings_section)),
                                settle(160),
                                |e, d| e.opacity(d).mt(px(4.0 * (1.0 - d))),
                            ))
                    }))
                    .child(
                        div()
                            .px(px(20.0))
                            .pb(px(12.0))
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child(tr("settings-apply")),
                    ),
            );
        // In: the scrim fades, the card fades and lifts 8 px. Out: both fade.
        let generation = self.settings_gen;
        div()
            .id("settings")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_settings(cx)),
            )
            .child(card.moves(
                motion_id("settings-card", &format!("{generation}{closing}")),
                if closing {
                    settle(CLOSE_MS)
                } else {
                    settle(200)
                },
                move |e, d| {
                    if closing {
                        // Fades and sinks 6 px: the way it came in, reversed.
                        e.opacity(1.0 - d).mt(px(6.0 * d))
                    } else {
                        e.opacity(d).mt(px(8.0 * (1.0 - d)))
                    }
                },
            ))
            .moves(
                motion_id("settings-scrim", &format!("{generation}{closing}")),
                if closing {
                    settle(CLOSE_MS)
                } else {
                    settle(160)
                },
                move |e, d| e.opacity(if closing { 1.0 - d } else { d }),
            )
            .into_any_element()
    }

    fn settings_body(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let language = matches!(self.settings_section, Section::Appearance)
            .then(|| self.language_picker(t, cx));
        let row = |label: &'static str, control: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .py(px(6.0))
                .child(div().flex_1().min_w_0().child(label))
                .child(control)
        };
        let help = |text: &'static str| {
            div()
                .text_size(px(11.5))
                .text_color(t.faint)
                .pb(px(4.0))
                .child(text)
        };
        let check = |id: &'static str,
                     label: &'static str,
                     on: bool,
                     f: fn(&mut Main, bool, &mut Context<Main>)| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(8.0))
                .py(px(6.0))
                .cursor_pointer()
                .press(cx.listener(move |this, _: &ClickEvent, _, cx| f(this, !on, cx)))
                .child(
                    div()
                        .size(px(14.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if on { t.accent } else { t.faint })
                        .when(on, |e| e.bg(t.accent).child(ico("check", 10.0, t.bg))),
                )
                .child(label)
        };
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .flex_none()
                .h(px(26.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(t.raised)
                .shadow(t.elev())
                .hover(|e| e.bg(t.hover))
                .child(label)
        };
        let col = div().flex().flex_col().text_size(px(12.5));
        let group = || {
            div()
                .flex()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(px(7.0))
                .bg(t.well)
        };
        let segment = |id: String, on: bool| {
            div()
                .id(SharedString::from(id))
                .flex_none()
                .whitespace_nowrap()
                .px(px(9.0))
                .py(px(2.0))
                .rounded(px(5.0))
                .cursor_pointer()
                .text_color(if on { t.text } else { t.faint })
                .when(on, |e| e.bg(t.raised).shadow(t.elev()))
        };
        match self.settings_section {
            Section::Startup => {
                let Some(on) = self.at_login else {
                    return col.child(help(tr("startup-store")));
                };
                col.child(check("set-login", tr("start-at-login"), on, |m, on, cx| {
                    m.set_at_login(on, cx)
                }))
                .child(help(tr("start-at-login-help")))
                .children(self.login_error.clone().map(|e| {
                    div()
                        .text_size(px(11.5))
                        .text_color(t.warn)
                        .child(msg!("start-at-login-error", error = e))
                }))
            }
            Section::Appearance => {
                let mut seg = group();
                for (label, pref) in [
                    (tr("system"), None),
                    (tr("dark"), Some(Mode::Dark)),
                    (tr("light"), Some(Mode::Light)),
                ] {
                    let on = self.theme_pref == pref;
                    seg = seg.child(
                        segment(format!("theme-{label}"), on)
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.set_theme(pref, cx)
                            }))
                            .child(label),
                    );
                }
                // Accent: a round swatch each; the chosen one has a ring.
                let mut swatches = div().flex().items_center().gap(px(8.0));
                for a in crate::theme::Accent::ALL {
                    let on = self.accent == a;
                    swatches = swatches.child(
                        div()
                            .id(SharedString::from(format!("accent-{}", a.key())))
                            .size(px(22.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .border_2()
                            .border_color(if on { t.text } else { t.none })
                            .tooltip(tip(t, a.label()))
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.set_accent(a, cx)
                            }))
                            .child(div().size(px(14.0)).rounded_full().bg(a.swatch(t.mode))),
                    );
                }
                // UI scale: a segmented switch like Theme (DESIGN.md › UI scale).
                let mut scale = group();
                for n in crate::settings::UI_SCALES {
                    let on = self.ui_scale == n;
                    scale = scale.child(
                        segment(format!("scale-{n}"), on)
                            .px(px(7.0))
                            .press(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.set_ui_scale(n, window, cx)
                            }))
                            .child(format!("{n}%")),
                    );
                }
                let mut dens = group();
                for d in ui::Density::ALL {
                    let label = match d {
                        ui::Density::Dense => tr("density-dense"),
                        ui::Density::Compact => tr("density-compact"),
                        ui::Density::Standard => tr("density-standard"),
                    };
                    dens = dens.child(
                        segment(format!("density-{d:?}"), self.density == d)
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.set_density(d, cx)
                            }))
                            .child(label),
                    );
                }
                let mut anim = group();
                for (id, label, pref) in [
                    ("anim-system", tr("system"), None),
                    ("anim-on", tr("on"), Some(true)),
                    ("anim-off", tr("off"), Some(false)),
                ] {
                    anim = anim.child(
                        segment(id.into(), self.animations == pref)
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.set_animations(pref, cx)
                            }))
                            .child(label),
                    );
                }
                col.child(row(tr("theme"), seg.into_any_element()))
                    .child(help(tr("theme-system-help")))
                    .children(language.map(|picker| row(tr("language"), picker)))
                    .child(help(tr("language-help")))
                    .child(row(tr("accent"), swatches.into_any_element()))
                    .child(help(tr("accent-help")))
                    .child(row(tr("scale"), scale.into_any_element()))
                    .child(help(tr("scale-help")))
                    .child(row(tr("density"), dens.into_any_element()))
                    .child(help(tr("density-help")))
                    .child(row(tr("animations"), anim.into_any_element()))
                    .child(help(tr("animations-help")))
                    .child(check(
                        "set-group-ports",
                        tr("group-ports"),
                        self.group_ports,
                        |m, on, cx| m.set_group_ports(on, cx),
                    ))
                    .child(help(tr("group-ports-help")))
                    .child(check(
                        "set-panel",
                        tr("settings-panel"),
                        !self.panel_hidden,
                        |m, on, cx| m.set_panel_hidden(!on, cx),
                    ))
            }
            #[cfg(windows)]
            Section::LiveStats => {
                use plugged_core::stats::{Item, Options, SECONDS, SIZES};
                type Set = fn(&mut Main, bool, &mut Context<Main>);
                let o = &self.stats;
                let items: [(&'static str, &'static str, Item, Set); 6] = [
                    ("stats-up", tr("stats-upload"), Item::Upload, |m, on, cx| {
                        m.set_stats(|o| o.set(Item::Upload, on), cx)
                    }),
                    (
                        "stats-down",
                        tr("stats-download"),
                        Item::Download,
                        |m, on, cx| m.set_stats(|o| o.set(Item::Download, on), cx),
                    ),
                    ("stats-cpu", tr("stats-cpu"), Item::Cpu, |m, on, cx| {
                        m.set_stats(|o| o.set(Item::Cpu, on), cx)
                    }),
                    ("stats-mem", tr("memory"), Item::Memory, |m, on, cx| {
                        m.set_stats(|o| o.set(Item::Memory, on), cx)
                    }),
                    ("stats-gpu", tr("stats-gpu"), Item::Gpu, |m, on, cx| {
                        m.set_stats(|o| o.set(Item::Gpu, on), cx)
                    }),
                    (
                        "stats-temp",
                        tr("stats-gpu-temp"),
                        Item::GpuTemp,
                        |m, on, cx| m.set_stats(|o| o.set(Item::GpuTemp, on), cx),
                    ),
                ];
                // Two columns, as in the strip's own pairs.
                let pairs = items.chunks(2).map(|pair| {
                    div().flex().gap(px(12.0)).children(
                        pair.iter()
                            .map(|(id, label, item, set)| {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(check(id, label, o.has(*item), *set))
                            })
                            .collect::<Vec<_>>(),
                    )
                });
                let pairs: Vec<_> = pairs.collect();
                // A segmented switch: each choice's label, whether it's the
                // one now, and what the chosen one's place changes.
                let pick = |id: &'static str,
                            choices: Vec<(String, bool)>,
                            set: fn(&mut Options, usize)| {
                    let mut g = group();
                    for (n, (label, on)) in choices.into_iter().enumerate() {
                        g = g.child(
                            segment(format!("{id}-{n}"), on)
                                .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.set_stats(|o| set(o, n), cx)
                                }))
                                .child(label),
                        );
                    }
                    g.into_any_element()
                };
                let layout = pick(
                    "stats-rows",
                    vec![
                        (tr("stats-two-rows").into(), !o.one_row),
                        (tr("stats-one-row").into(), o.one_row),
                    ],
                    |o, n| o.one_row = n == 1,
                );
                let colours = pick(
                    "stats-colours",
                    vec![
                        (tr("stats-per-item").into(), !o.plain),
                        (tr("stats-plain").into(), o.plain),
                    ],
                    |o, n| o.plain = n == 1,
                );
                let size = pick(
                    "stats-size",
                    [tr("stats-small"), tr("stats-medium"), tr("stats-large")]
                        .into_iter()
                        .zip(SIZES)
                        .map(|(label, v)| (label.into(), o.points() == v))
                        .collect(),
                    |o, n| o.size = SIZES[n],
                );
                let every = pick(
                    "stats-every",
                    SECONDS
                        .iter()
                        .map(|v| (format!("{v} s"), o.seconds == *v))
                        .collect(),
                    |o, n| o.seconds = SECONDS[n],
                );
                let on = o.on;
                col.child(check("stats-on", tr("stats-show"), on, |m, on, cx| {
                    m.set_stats(|o| o.on = on, cx)
                }))
                .child(help(tr("stats-help")))
                .when(on, |e| {
                    e.child(div().h(px(1.0)).my(px(4.0)).bg(t.line))
                        .children(pairs)
                        .child(help(tr("stats-items-help")))
                        .child(div().h(px(1.0)).my(px(4.0)).bg(t.line))
                        .child(row(tr("stats-layout"), layout))
                        .child(row(tr("stats-colours"), colours))
                        .child(row(tr("stats-text"), size))
                        .child(row(tr("stats-every"), every))
                        .child(check(
                            "stats-taskmgr",
                            tr("stats-task-manager"),
                            o.task_manager,
                            |m, on, cx| m.set_stats(|o| o.task_manager = on, cx),
                        ))
                })
            }
            Section::Devices => col
                .child(check(
                    "set-hidden",
                    tr("settings-show-hidden"),
                    self.show_hidden,
                    |m, on, cx| m.set_show_hidden(on, cx),
                ))
                .child(help(tr("show-hidden-help"))),
            Section::Updates => col
                .child(self.updates(t, cx))
                .child(div().pt(px(8.0)).child(help(tr("update-check-help")))),
            Section::Notifications => {
                let (on, from, to) = self.quiet;
                // A time with − and +, half an hour a press, round the clock.
                let time = |id: &'static str, at: u16, set: fn(&mut (bool, u16, u16), u16)| {
                    let step = |key: String, sign: &'static str, by: u16| {
                        div()
                            .id(SharedString::from(key))
                            .size(px(22.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .hover(|e| e.bg(t.hover))
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                let mut q = this.quiet;
                                set(&mut q, (at + by) % 1440);
                                this.set_quiet(q, cx);
                            }))
                            .child(sign)
                    };
                    group()
                        .items_center()
                        .child(step(format!("{id}-less"), "−", 1440 - 30))
                        .child(
                            div()
                                .w(px(44.0))
                                .text_center()
                                .font_family(MONO)
                                .text_size(px(12.0))
                                .child(format!("{:02}:{:02}", at / 60, at % 60)),
                        )
                        .child(step(format!("{id}-more"), "+", 30))
                };
                let hours = div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(time("quiet-from", from, |q, v| q.1 = v))
                    .child(div().text_color(t.faint).child("–"))
                    .child(time("quiet-to", to, |q, v| q.2 = v));
                col.child(check(
                    "set-notify",
                    tr("notify-problems"),
                    self.notifications,
                    |m, on, cx| m.set_notifications(on, cx),
                ))
                .child(help(tr("notify-help")))
                .child(check("set-quiet", tr("quiet-hours"), on, |m, on, cx| {
                    m.set_quiet((on, m.quiet.1, m.quiet.2), cx)
                }))
                .when(on, |e| {
                    e.child(row(tr("quiet-times"), hours.into_any_element()))
                })
                .child(help(tr("quiet-help")))
            }
            Section::Data => col
                .child(check(
                    "set-history",
                    tr("keep-history"),
                    self.keep_history,
                    |m, on, cx| m.set_keep_history(on, cx),
                ))
                .child(help(tr("settings-data-help")))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .pt(px(4.0))
                        .child(button("set-clear-log", tr("clear-history")).press(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.clear_history(cx)),
                        ))
                        .when_some(crate::settings::dir(), |e, dir| {
                            e.child(button("set-open-dir", tr("open-folder")).press(
                                move |_, _, cx| {
                                    cx.reveal_path(&dir);
                                },
                            ))
                        }),
                ),
            Section::Fleet => col
                .child(help(tr("settings-fleet-help")))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_family(MONO)
                        .text_color(t.muted)
                        .child(
                            self.fleet_dir
                                .clone()
                                .unwrap_or_else(|| tr("no-folder").into()),
                        ),
                )
                .child(div().flex().pt(px(6.0)).child(
                    button("set-fleet-open", tr("open-fleet")).press(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            this.close_settings(cx);
                            this.tab = Tab::Fleet;
                            if this.view == ViewMode::Board {
                                this.view = ViewMode::Cards;
                            }
                            cx.notify();
                        },
                    )),
                )),
            Section::Agents => {
                // A setup line with its own Copy button (Copied for 2 s).
                let setup = |id: &'static str, text: &'static str| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .py(px(3.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(t.well)
                                .font_family(MONO)
                                .text_size(px(11.0))
                                .truncate()
                                .child(text),
                        )
                        .child(
                            button(
                                id,
                                if self.copied_cmd.as_deref() == Some(id) {
                                    tr("copied")
                                } else {
                                    tr("copy")
                                },
                            )
                            .press(cx.listener(
                                move |this, _: &ClickEvent, _, cx| {
                                    this.copy_command(id.to_string(), text.to_string(), cx)
                                },
                            )),
                        )
                };
                let heading = |text: &'static str| {
                    div()
                        .pt(px(14.0))
                        .pb(px(2.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(text)
                };
                let live = self.mcp_clients();
                // Running counts as on, as in the tray menu.
                let on = self.mcp || !live.is_empty();
                let (dot, state) = match (on, live.is_empty()) {
                    (false, _) => (t.faint, tr("mcp-off").to_string()),
                    (true, true) => (t.accent, tr("mcp-waiting").to_string()),
                    (true, false) => (t.ok, msg!("mcp-running", apps = live.join(", "))),
                };
                // The switch: a 36 × 20 track, the knob slides to the "on" end.
                let knob_from = if on { 2.0 } else { 18.0 };
                let knob_to = if on { 18.0 } else { 2.0 };
                let switch = div()
                    .id("mcp-switch")
                    .relative()
                    .flex_none()
                    .w(px(36.0))
                    .h(px(20.0))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(if on { t.accent } else { t.line })
                    .tooltip(tip(
                        t,
                        if on {
                            tr("mcp-switch-off")
                        } else {
                            tr("mcp-switch-on")
                        },
                    ))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_mcp(!on, cx)))
                    .child(
                        div()
                            .absolute()
                            .top(px(2.0))
                            .left(px(knob_to))
                            .size(px(16.0))
                            .rounded_full()
                            .bg(if on { t.bg } else { t.muted })
                            .shadow(t.elev())
                            .moves(
                                motion_id("mcp-knob", if on { "on" } else { "off" }),
                                settle(160),
                                move |e, d| e.left(px(knob_from + (knob_to - knob_from) * d)),
                            ),
                    );
                let restart = (!live.is_empty()).then(|| {
                    div()
                        .flex()
                        .pt(px(8.0))
                        .child(button("mcp-restart", tr("mcp-restart")).press(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
                                super::tray_view::end_mcp_sessions();
                                this.mcp_live.borrow_mut().take();
                                cx.notify();
                            },
                        )))
                });
                let skill_added = self.copied_cmd.as_deref() == Some("skill-add");
                col.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(9.0))
                        .px(px(12.0))
                        .py(px(10.0))
                        .rounded(px(10.0))
                        .bg(t.well)
                        .child(div().size(px(9.0)).flex_none().rounded_full().bg(dot))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(state),
                        )
                        .child(switch),
                )
                .children(restart)
                .child(div().pt(px(8.0)).child(help(tr("mcp-help"))))
                .child(heading(tr("mcp-connect")))
                .child(help(tr("mcp-connect-help")))
                .child(
                    div()
                        .pt(px(2.0))
                        .text_color(t.muted)
                        .child(tr("mcp-claude-terminal")),
                )
                .child(setup("mcp-claude", "claude mcp add plugged -- plugged mcp"))
                .child(
                    div()
                        .pt(px(6.0))
                        .text_color(t.muted)
                        .child(tr("mcp-other-apps")),
                )
                .child(setup(
                    "mcp-json",
                    r#"{ "mcpServers": { "plugged": { "command": "plugged", "args": ["mcp"] } } }"#,
                ))
                .child(heading(tr("skill-command")))
                .child(help(tr("skill-help")))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .pt(px(4.0))
                        .child(
                            button(
                                "skill-copy",
                                if self.copied_cmd.as_deref() == Some("skill-copy") {
                                    tr("copied")
                                } else {
                                    tr("skill-copy")
                                },
                            )
                            .press(cx.listener(
                                |this, _: &ClickEvent, _, cx| {
                                    this.copy_command("skill-copy".into(), SKILL.into(), cx)
                                },
                            )),
                        )
                        .child(
                            button(
                                "skill-add",
                                if skill_added {
                                    tr("skill-added")
                                } else {
                                    tr("skill-add")
                                },
                            )
                            .tooltip(tip(t, tr("skill-save")))
                            .press(cx.listener(
                                |this, _: &ClickEvent, _, cx| {
                                    if add_skill_to_claude_code().is_ok() {
                                        // Shows "Added" for 2 s, like Copy.
                                        this.copy_command("skill-add".into(), SKILL.into(), cx);
                                    }
                                },
                            )),
                        ),
                )
            }
            Section::About => col.child(self.about_section(t, cx)),
        }
    }
}
