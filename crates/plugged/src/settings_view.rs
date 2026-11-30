// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Settings sheet (DESIGN.md › Settings): a card over the window with a
//! section rail. Every change applies at once and is remembered.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Appearance,
    Devices,
    Updates,
    Notifications,
    Data,
    Fleet,
}

impl Section {
    const ALL: [Section; 6] = [
        Section::Appearance,
        Section::Devices,
        Section::Updates,
        Section::Notifications,
        Section::Data,
        Section::Fleet,
    ];
    fn label(self) -> &'static str {
        match self {
            Section::Appearance => "Appearance",
            Section::Devices => "Devices",
            Section::Updates => "Updates",
            Section::Notifications => "Notifications",
            Section::Data => "Log and data",
            Section::Fleet => "Fleet",
        }
    }
}

impl Main {
    fn set_theme(&mut self, pref: Option<Mode>, cx: &mut Context<Self>) {
        self.theme_pref = pref;
        let saved = pref.map(|m| if m == Mode::Dark { "dark" } else { "light" }.to_string());
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.theme = saved) })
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

    fn set_notifications(&mut self, on: bool, cx: &mut Context<Self>) {
        self.notifications = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.notifications = on) })
            .detach();
        cx.notify();
    }

    pub(super) fn settings_sheet(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut rail = div()
            .w(px(140.0))
            .flex_none()
            .bg(t.well)
            .p(px(8.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .px(px(8.0))
                    .pt(px(4.0))
                    .pb(px(8.0))
                    .text_size(px(10.5))
                    .text_color(t.faint)
                    .child("SETTINGS"),
            );
        for s in Section::ALL {
            let on = s == self.settings_section;
            rail = rail.child(
                div()
                    .id(SharedString::from(format!("set-{}", s.label())))
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.muted })
                    .when(on, |e| e.bg(t.sel_bg))
                    .when(!on, |e| e.hover(|e| e.bg(t.hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.settings_section = s;
                        cx.notify();
                    }))
                    .child(s.label()),
            );
        }
        let body = self.settings_body(t, cx);
        let card = div()
            .id("settings-card")
            .w(px(560.0))
            .h(px(400.0))
            .flex()
            .rounded(px(14.0))
            .bg(t.panel)
            .shadow(t.float())
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(rail)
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
                            .px(px(18.0))
                            .pt(px(14.0))
                            .pb(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(15.0))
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
                                    .tooltip(tip(t, "Close  Esc"))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.settings_open = false;
                                        cx.notify();
                                    }))
                                    .child(ico("close", 13.0, t.muted)),
                            ),
                    )
                    .child(
                        div()
                            .id("settings-body")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(18.0))
                            .pb(px(10.0))
                            .child(body),
                    )
                    .child(
                        div()
                            .px(px(18.0))
                            .pb(px(12.0))
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child("Changes apply at once. Esc closes."),
                    ),
            );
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
                cx.listener(|this, _, _, cx| {
                    this.settings_open = false;
                    cx.notify();
                }),
            )
            .child(card)
            .into_any_element()
    }

    fn settings_body(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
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
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| f(this, !on, cx)))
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
        match self.settings_section {
            Section::Appearance => {
                let mut seg = div().flex().gap(px(2.0)).p(px(2.0)).rounded(px(7.0)).bg(t.well);
                for (label, pref) in [("System", None), ("Dark", Some(Mode::Dark)), ("Light", Some(Mode::Light))] {
                    let on = self.theme_pref == pref;
                    seg = seg.child(
                        div()
                            .id(SharedString::from(format!("theme-{label}")))
                            .px(px(9.0))
                            .py(px(2.0))
                            .rounded(px(5.0))
                            .cursor_pointer()
                            .text_color(if on { t.text } else { t.faint })
                            .when(on, |e| e.bg(t.raised).shadow(t.elev()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_theme(pref, cx)))
                            .child(label),
                    );
                }
                col.child(row("Theme", seg.into_any_element()))
                    .child(help("System follows your computer's light or dark setting."))
                    .child(check("set-panel", "Show the detail panel (Ctrl+D)", !self.panel_hidden, |m, on, cx| {
                        m.set_panel_hidden(!on, cx)
                    }))
            }
            Section::Devices => col
                .child(check("set-hidden", "Show virtual and software devices", self.show_hidden, |m, on, cx| {
                    m.set_show_hidden(on, cx)
                }))
                .child(help("Software devices, virtual adapters and system plumbing. Hidden by default because they aren't plugged into anything.")),
            Section::Updates => col
                .child(check("set-updates", "Check for updates once a day", self.update_auto, |m, on, cx| {
                    m.set_update_auto(on, cx)
                }))
                .child(help("Asks plugged.t21.dev and GitHub for the latest version. Sends nothing about you or your devices. About shows what's new."))
                .child(
                    div().flex().pt(px(4.0)).child(
                        button("set-check-now", "Check now")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.check_for_updates(true, cx))),
                    ),
                ),
            Section::Notifications => col
                .child(check("set-notify", "Notify me about dropouts and new problems", self.notifications, |m, on, cx| {
                    m.set_notifications(on, cx)
                }))
                .child(help("Only while Plugged's window isn't the one in front: a drive dropping out, a slow or erroring link, a drive's health warning, a missing driver.")),
            Section::Data => col
                .child(help("The 30-day event log and dropouts are kept in events.json; settings, names and placements in settings.json. Nothing leaves this computer."))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .pt(px(4.0))
                        .child(button("set-clear-log", "Clear history").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.history.clear();
                            this.save_history(cx);
                            cx.notify();
                        })))
                        .when_some(crate::settings::dir(), |e, dir| {
                            e.child(button("set-open-dir", "Open the folder").on_click(move |_, _, cx| {
                                cx.reveal_path(&dir);
                            }))
                        }),
                ),
            Section::Fleet => col
                .child(help("Many computers in one view: each puts its report in a folder they all reach. The Fleet tab lists them."))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_family(MONO)
                        .text_color(t.muted)
                        .child(self.fleet_dir.clone().unwrap_or_else(|| "No folder chosen".into())),
                )
                .child(
                    div().flex().pt(px(6.0)).child(
                        button("set-fleet-open", "Open the Fleet tab").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.settings_open = false;
                            this.tab = Tab::Fleet;
                            if this.view == ViewMode::Board {
                                this.view = ViewMode::Cards;
                            }
                            cx.notify();
                        })),
                    ),
                ),
        }
    }
}
