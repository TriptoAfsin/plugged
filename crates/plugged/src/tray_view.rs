// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray popover (F06, DESIGN.md › Tray popover): 360 px, issues (up to
//! three), recently connected devices, counts per connection, Open window
//! and Settings. It closes when it loses focus.

use super::*;
use gpui::{AnyWindowHandle, Entity, WindowBounds, WindowKind, WindowOptions};

thread_local! {
    static POPOVER: std::cell::RefCell<Option<AnyWindowHandle>> = const { std::cell::RefCell::new(None) };
}

/// The main window's scale factor, kept for placing the popover (the tray
/// reports physical pixels).
pub(crate) static SCALE: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0x3f80_0000);

pub(crate) struct TrayPopover {
    main: Entity<Main>,
    main_window: AnyWindowHandle,
    _activation: Subscription,
}

/// Open the popover near (x, y) (physical pixels), or close it if open.
pub fn toggle_tray_popover(
    main: Entity<Main>,
    main_window: AnyWindowHandle,
    x: f64,
    y: f64,
    cx: &mut App,
) {
    if let Some(h) = POPOVER.with(|p| p.borrow_mut().take()) {
        let _ = h.update(cx, |_, window, _| window.remove_window());
        return;
    }
    let scale = f32::from_bits(SCALE.load(std::sync::atomic::Ordering::Relaxed)).max(1.0);
    let (w, h) = (360.0, 470.0);
    let (lx, ly) = (x as f32 / scale, y as f32 / scale);
    let display = cx.primary_display().map(|d| d.bounds());
    let (dw, dh) = display
        .map(|b| (f32::from(b.size.width), f32::from(b.size.height)))
        .unwrap_or((1920.0, 1080.0));
    let left = (lx - w / 2.0).clamp(8.0, (dw - w - 8.0).max(8.0));
    // Taskbar at the bottom: above the click; menu bar at the top: below it.
    let top = if ly > dh / 2.0 {
        ly - h - 12.0
    } else {
        ly + 12.0
    }
    .max(8.0);
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(gpui::Bounds::new(
            gpui::point(px(left), px(top)),
            gpui::size(px(w), px(h)),
        ))),
        titlebar: None,
        focus: true,
        show: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };
    let opened = cx.open_window(opts, |window, cx| {
        cx.new(|cx| TrayPopover {
            main,
            main_window,
            _activation: cx.observe_window_activation(window, |_, window, _| {
                if !window.is_window_active() {
                    POPOVER.with(|p| p.borrow_mut().take());
                    window.remove_window();
                }
            }),
        })
    });
    if let Ok(h) = opened {
        POPOVER.with(|p| *p.borrow_mut() = Some(h.into()));
    }
}

impl TrayPopover {
    fn open_main(&self, then: impl FnOnce(&mut Main, &mut Context<Main>) + 'static, cx: &mut App) {
        let main = self.main.clone();
        let _ = self.main_window.update(cx, |_, window, cx| {
            window.activate_window();
            main.update(cx, |m, cx| {
                then(m, cx);
                cx.notify();
            });
        });
        if let Some(h) = POPOVER.with(|p| p.borrow_mut().take()) {
            let _ = h.update(cx, |_, window, _| window.remove_window());
        }
    }
}

impl Render for TrayPopover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.main.read(cx);
        // The same choice as the main window: the user's, else the system's.
        let dark = match m.theme_pref {
            Some(mode) => mode == Mode::Dark,
            None => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        let t = if dark { Theme::dark() } else { Theme::light() };
        let devices = m.snap.as_ref().map(|s| s.connected().count()).unwrap_or(0);
        let issues: Vec<Issue> = m
            .issues
            .iter()
            .filter(|i| i.severity != plugged_core::Severity::Info)
            .cloned()
            .collect();
        let recent: Vec<Event> = m
            .history
            .events
            .iter()
            .rev()
            .filter(|e| e.kind == EventKind::Connected)
            .take(5)
            .cloned()
            .collect();
        let mut buses: Vec<(Bus, usize)> = Vec::new();
        if let Some(s) = &m.snap {
            for b in Bus::ALL {
                let n = s.connected().filter(|d| d.bus == b).count();
                if n > 0 {
                    buses.push((b, n));
                }
            }
        }
        let offset = m.utc_offset;
        let label = |text: String| {
            div()
                .px(px(12.0))
                .pt(px(9.0))
                .pb(px(3.0))
                .text_size(px(10.5))
                .text_color(t.faint)
                .child(text)
        };
        let mut col = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.raised)
            .text_color(t.text)
            .text_size(px(12.5))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .py(px(11.0))
                    .border_b_1()
                    .border_color(t.line)
                    .child(
                        svg()
                            .path("brand/glyph.svg")
                            .size(px(15.0))
                            .text_color(t.accent),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Plugged"))
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(10.5))
                            .text_color(t.faint)
                            .child(format!("{devices} devices")),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("tray-open")
                            .cursor_pointer()
                            .text_color(t.accent)
                            .hover(|e| e.underline())
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.open_main(|_, _| {}, cx)
                            }))
                            .child("Open window"),
                    ),
            );
        col = col.child(label(format!("ISSUES · {}", issues.len())));
        if issues.is_empty() {
            col = col.child(
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_color(t.faint)
                    .child("No issues."),
            );
        }
        for (i, issue) in issues.iter().take(3).enumerate() {
            let fg = if issue.severity == plugged_core::Severity::Bad {
                t.bad
            } else {
                t.warn
            };
            let id = issue.device.clone();
            col = col.child(
                div()
                    .id(("tray-issue", i))
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .px(px(12.0))
                    .py(px(6.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let id = id.clone();
                        this.open_main(move |m, cx| m.select(id, cx), cx)
                    }))
                    .child(ico(issue.kind.icon(), 14.0, fg))
                    .child(line_w(issue.title.clone(), 300.0)),
            );
        }
        if issues.len() > 3 {
            col = col.child(
                div()
                    .id("tray-more")
                    .px(px(12.0))
                    .py(px(4.0))
                    .cursor_pointer()
                    .text_color(t.accent)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.open_main(|m, _| m.tab = Tab::Issues, cx)
                    }))
                    .child(format!("{} more", issues.len() - 3)),
            );
        }
        col = col.child(div().h(px(1.0)).mt(px(6.0)).bg(t.line));
        col = col.child(label("RECENTLY CONNECTED".into()));
        if recent.is_empty() {
            col = col.child(
                div()
                    .px(px(12.0))
                    .py(px(6.0))
                    .text_color(t.faint)
                    .child("Nothing yet."),
            );
        }
        for (i, e) in recent.iter().enumerate() {
            let (_, _, _, h, mi) = plugged_core::events::civil(e.at, offset);
            let id = e.device.clone();
            col = col.child(
                div()
                    .id(("tray-recent", i))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(12.0))
                    .py(px(6.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let id = id.clone();
                        this.open_main(move |m, cx| m.select(id, cx), cx)
                    }))
                    .child(
                        div()
                            .size(px(28.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(8.0))
                            .bg(t.well)
                            .child(ico("plug", 15.0, t.muted)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(line_w(e.name.clone(), 230.0))
                            .child(
                                line_w(e.detail.clone(), 230.0)
                                    .text_size(px(11.0))
                                    .text_color(t.faint),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child(format!("{h:02}:{mi:02}")),
                    ),
            );
        }
        col = col.child(div().flex_1());
        let mut footer = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(12.0))
            .py(px(9.0))
            .border_t_1()
            .border_color(t.line)
            .text_size(px(11.5))
            .text_color(t.faint);
        for (b, n) in buses.into_iter().take(4) {
            footer = footer.child(div().child(format!("{} {n}", b.label())));
        }
        footer = footer.child(div().flex_1()).child(
            div()
                .id("tray-settings")
                .cursor_pointer()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.open_main(|m, _| m.settings_open = true, cx)
                }))
                .child(ico("settings", 14.0, t.muted)),
        );
        col.child(footer)
    }
}
