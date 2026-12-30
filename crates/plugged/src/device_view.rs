// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a device offers wherever it's listed: its right-click menu, the
//! buttons under a selected issue, its details as text, its history, and
//! "Safe to unplug". The list of keyboard shortcuts is here too.

use super::*;
use plugged_core::events::civil;

/// The detail panel after a safe eject: it says so until another device is
/// picked, even though the drive has gone from the list by then.
pub(super) struct Unplug {
    pub id: String,
    pub name: String,
    /// "Rear USB · port 3"
    pub port: Option<String>,
}

/// The shortcuts, as the list shows them (`?`).
const SHORTCUTS: [(&str, &str); 13] = [
    ("sc-palette", "Ctrl+K"),
    ("sc-find", "Ctrl+F"),
    ("sc-scan", "F5"),
    ("sc-views", "Ctrl+1 – 4"),
    ("sc-step", "↑ ↓"),
    ("sc-controls", "Tab"),
    ("sc-panel", "Ctrl+D"),
    ("sc-copy-details", "Ctrl+C"),
    ("sc-copy-id", "Ctrl+Shift+C"),
    ("sc-search", "Ctrl+Shift+G"),
    ("sc-settings", "Ctrl+,"),
    ("sc-close", "Esc"),
    ("sc-list", "?"),
];

impl Main {
    /// Animations on: the user's choice, else what the system asks for.
    pub(super) fn motion(&self) -> bool {
        self.animations.unwrap_or(!self.reduce_motion)
    }

    /// Read the system's reduced-motion setting, off the UI thread.
    pub(super) fn read_motion(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let reduce = cx
                .background_executor()
                .spawn(async { plugged_probe::desktop::reduce_motion() })
                .await;
            let _ = this.update(cx, |m, cx| {
                if m.reduce_motion != reduce {
                    m.reduce_motion = reduce;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The device's facts as text to paste (F04): its model rather than a
    /// name the user gave it, and no OS IDs, which can hold serial numbers.
    pub(super) fn details_text(&self, d: &Device, snap: &Snapshot) -> String {
        let mut out = format!(
            "{}\n{}\n",
            plugged_core::issues::model(d),
            i18n::label(&d.bus_label)
        );
        for (k, v, _) in self.facts(d, snap) {
            out.push_str(&format!("{k}: {v}\n"));
        }
        for i in self.issues.iter().filter(|i| i.device == d.id) {
            out.push_str(&format!(
                "\n{}\n{}\n",
                plugged_core::issues::copy_title(i, Some(d)),
                i.advice
            ));
        }
        out
    }

    pub(super) fn copy_details(&mut self, cx: &mut Context<Self>) {
        let (Some(d), Some(snap)) = (self.selected_device(), self.snap.as_ref()) else {
            return;
        };
        let text = self.details_text(d, snap);
        self.copy_command("details".into(), text, cx);
    }

    /// Windows' own Properties sheet for the device (Device Manager's).
    /// Plugged only opens it.
    #[cfg(windows)]
    pub(super) fn open_properties(instance: Option<&str>, cx: &mut App) {
        match instance {
            Some(id) => {
                let _ = std::process::Command::new(system32("rundll32.exe"))
                    .args(["devmgr.dll,DeviceProperties_RunDLL", "/DeviceID", id])
                    .spawn();
            }
            None => open_device_manager(cx),
        }
    }

    #[cfg(not(windows))]
    pub(super) fn open_properties(_: Option<&str>, _: &mut App) {}

    /// Open a device's right-click menu.
    pub(super) fn open_device_menu(
        &mut self,
        id: String,
        at: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.device_menu = Some((at, id));
        cx.notify();
    }

    /// A device's right-click menu (DESIGN.md › Menus and right-click).
    pub(super) fn device_menu(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (at, id) = self.device_menu.as_ref()?;
        let d = self.snap.as_ref()?.device(id)?;
        let line = || div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(t.line);
        let row = |key: &'static str,
                   icon: &'static str,
                   label: &'static str,
                   hint: &str,
                   f: fn(&mut Main, &mut Context<Main>)| {
            let id = id.clone();
            div()
                .id(key)
                .h(px(28.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(|e| e.bg(t.hover))
                .pick(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.device_menu = None;
                    this.select(id.clone(), cx);
                    f(this, cx);
                    cx.notify();
                }))
                .child(ico(icon, 16.0, t.muted))
                .child(div().flex_1().whitespace_nowrap().child(label))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(11.0))
                        .text_color(t.faint)
                        .child(keys(hint)),
                )
        };
        let menu = div()
            .id("device-menu")
            .w(px(250.0))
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
                this.device_menu = None;
                cx.notify();
            }))
            .child(row("dm-show", "info", tr("menu-show"), "", |_, _| {}))
            .when(!cfg!(target_os = "macos") && d.connected, |e| {
                e.child(row("dm-board", "board", tr("menu-board"), "", |m, _| {
                    m.view = ViewMode::Board;
                }))
            })
            .child(line())
            .child(row(
                "dm-copy",
                "copy",
                tr("copy-details"),
                "Ctrl+C",
                |m, cx| m.copy_details(cx),
            ))
            .when(Self::copy_target(d).is_some(), |e| {
                e.child(row(
                    "dm-copy-id",
                    "copy",
                    tr("copy-id"),
                    "Ctrl+Shift+C",
                    |m, cx| m.copy_id(cx),
                ))
            })
            .child(row(
                "dm-search",
                "globe",
                tr("menu-search"),
                "Ctrl+Shift+G",
                |m, cx| m.search(cx),
            ))
            .when(Self::can_eject(d) || cfg!(windows), |e| e.child(line()))
            .when(Self::can_eject(d), |e| {
                e.child(row("dm-eject", "eject", tr("safe-eject"), "", |m, cx| {
                    m.eject(cx)
                }))
            })
            .when(cfg!(windows) && d.bus != Bus::System, |e| {
                e.child(row(
                    "dm-props",
                    "external",
                    tr("properties"),
                    "",
                    |m, cx| {
                        let id = m
                            .selected_device()
                            .and_then(|d| d.instance_ids.first().cloned());
                        Self::open_properties(id.as_deref(), cx);
                    },
                ))
            });
        Some(
            gpui::deferred(
                gpui::anchored()
                    .position(*at)
                    .snap_to_window()
                    .child(menu_in("device-menu-in", menu)),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    pub(super) fn can_eject(d: &Device) -> bool {
        d.removable && d.connected && d.eject.is_some()
    }

    /// Under a selected issue: all of its advice, and what can be done
    /// about it from here.
    pub(super) fn issue_details(
        &self,
        t: &Theme,
        issue: &Issue,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use plugged_core::IssueKind as K;
        let device = self.snap.as_ref().and_then(|s| s.device(&issue.device));
        let button = |id: &str, icon: &'static str, label: &'static str| {
            div()
                .id(SharedString::from(format!(
                    "{id}-{:?}-{}",
                    issue.kind, issue.device
                )))
                .flex_none()
                .h(px(26.0))
                .px(px(9.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(t.raised)
                .shadow(t.elev())
                .hover(|e| e.bg(t.hover))
                .child(ico(icon, 13.0, t.muted))
                .child(label)
        };
        let copied = self.copied_cmd.as_deref() == Some("details");
        let ejecting = self.ejecting.as_deref() == Some(issue.device.as_str());
        let buttons =
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .when_some(device, |e, d| {
                    e.when(matches!(issue.kind, K::Driver | K::Problem), |e| {
                        e.child(
                            button("is-search", "globe", tr("menu-search"))
                                .press(cx.listener(|this, _: &ClickEvent, _, cx| this.search(cx))),
                        )
                    })
                    .when(
                        !cfg!(target_os = "macos")
                            && matches!(issue.kind, K::Speed | K::Dropout)
                            && !d.hidden,
                        |e| {
                            e.child(button("is-board", "board", tr("menu-board")).press(
                                cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.view = ViewMode::Board;
                                    cx.notify();
                                }),
                            ))
                        },
                    )
                    .when(Self::can_eject(d), |e| {
                        e.child(
                            button(
                                "is-eject",
                                "eject",
                                if ejecting {
                                    tr("ejecting")
                                } else {
                                    tr("safe-eject")
                                },
                            )
                            .press(cx.listener(|this, _: &ClickEvent, _, cx| this.eject(cx))),
                        )
                    })
                    .child(
                        button(
                            "is-copy",
                            if copied { "check" } else { "copy" },
                            if copied {
                                tr("copied")
                            } else {
                                tr("copy-details")
                            },
                        )
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| this.copy_details(cx))),
                    )
                });
        div()
            .flex()
            .flex_col()
            .gap(px(9.0))
            .pl(px(32.0))
            .pr(px(12.0))
            .pt(px(2.0))
            .pb(px(12.0))
            .bg(t.sel_bg)
            .border_b_1()
            .border_color(t.line)
            .child(div().text_color(t.muted).child(issue.advice.clone()))
            .child(buttons)
            .moves(
                motion_id("issue-more", &format!("{:?}{}", issue.kind, issue.device)),
                settle(140),
                |e, d| e.opacity(d),
            )
    }

    /// "Safe to unplug", over the whole panel (DESIGN.md › Detail panel).
    pub(super) fn unplug_panel(&self, t: &Theme, u: &Unplug, cx: &mut Context<Self>) -> AnyElement {
        let w = PANEL_W - 28.0;
        div()
            .size_full()
            .p(px(14.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(56.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(t.ok_bg)
                    .child(ico("check", 28.0, t.ok)),
            )
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr("unplug-title")),
            )
            .child(
                div()
                    .w(px(w))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .text_center()
                    .child(cut_w(u.name.clone(), w))
                    .children(
                        u.port
                            .clone()
                            .map(|p| cut_w(p, w).text_size(px(11.5)).text_color(t.faint)),
                    ),
            )
            .child(
                div()
                    .id("unplug-done")
                    .h(px(28.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .rounded(px(8.0))
                    .bg(t.raised)
                    .shadow(t.elev())
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.unplug = None;
                        cx.notify();
                    }))
                    .child(tr("done")),
            )
            .into_any_element()
    }

    /// What happened to the device lately (F43), from the saved log.
    pub(super) fn history_section(&self, t: &Theme, d: &Device) -> Option<AnyElement> {
        const TIME_W: f32 = 104.0;
        let mut list = div().flex().flex_col();
        let mut any = false;
        for (i, e) in self.history.of(&d.id).take(6).enumerate() {
            any = true;
            let (_, _, _, h, m) = civil(e.at, self.utc_offset);
            let (glyph, fg) = log_view::event_look(t, e.kind);
            let detail = log_view::event_detail(&self.history, e);
            let text = if detail.is_empty() {
                e.kind.label().to_string()
            } else {
                format!("{} · {detail}", e.kind.label())
            };
            list = list.child(
                div()
                    .id(("history", i))
                    .tooltip(tip(t, text.clone()))
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .border_b_1()
                    .border_color(t.line)
                    .text_size(px(12.0))
                    .child(
                        cut_w(format!("{} {h:02}:{m:02}", self.day_label(e.at)), TIME_W)
                            .text_size(px(11.0))
                            .text_color(t.faint),
                    )
                    .child(ico(glyph, 13.0, fg))
                    .child(line_w(text, PANEL_W - 28.0 - TIME_W - 29.0)),
            );
        }
        any.then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.muted)
                        .child(tr("history-title")),
                )
                .child(list)
                .child(
                    div()
                        .pt(px(2.0))
                        .text_size(px(11.0))
                        .text_color(t.faint)
                        .child(tr("history-note")),
                )
                .into_any_element()
        })
    }

    /// Draw a device's row: it flashes once when it has just connected, and
    /// fades away when it has gone (DESIGN.md › Motion).
    pub(super) fn row_motion(
        &self,
        t: &Theme,
        id: &str,
        row: gpui::Stateful<gpui::Div>,
    ) -> AnyElement {
        if self.gone.contains(id) {
            return row.moves(motion_id("gone", id), settle(200), |e, d| {
                e.opacity(1.0 - d)
            });
        }
        if self.arrived.contains(id) {
            let flash = div()
                .absolute()
                .inset_0()
                .rounded(px(7.0))
                .bg(t.accent.opacity(0.42))
                .moves(motion_id("arrived", id), settle(300), |e, d| {
                    e.opacity(1.0 - d)
                });
            return row.relative().child(flash).into_any_element();
        }
        row.into_any_element()
    }

    /// The keyboard shortcuts (`?`), on a sheet like Settings.
    pub(super) fn shortcuts_sheet(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div().flex().flex_col();
        for (label, k) in SHORTCUTS {
            list = list.child(
                div()
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .border_b_1()
                    .border_color(t.line)
                    .child(line_w(tr(label), 230.0).flex_1())
                    .child(
                        div()
                            .flex_none()
                            .px(px(7.0))
                            .py(px(1.0))
                            .rounded(px(5.0))
                            .bg(t.well)
                            .border_1()
                            .border_color(t.line)
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(t.muted)
                            .child(keys(k)),
                    ),
            );
        }
        let close = |this: &mut Main, cx: &mut Context<Main>| {
            this.shortcuts_open = false;
            cx.notify();
        };
        let card = div()
            .id("shortcuts-card")
            .w(px(400.0))
            .p(px(18.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .rounded(px(14.0))
            .bg(t.bg)
            .shadow(t.float())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("shortcuts")),
                    )
                    .child(
                        div()
                            .id("shortcuts-close")
                            .size(px(26.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .cursor_pointer()
                            .hover(|e| e.bg(t.hover))
                            .tooltip(tip(t, tr("close-esc")))
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| close(this, cx)))
                            .child(ico("close", 13.0, t.muted)),
                    ),
            )
            .child(list);
        div()
            .id("shortcuts")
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
                cx.listener(move |this, _, _, cx| close(this, cx)),
            )
            .child(card.moves("shortcuts-in", settle(160), |e, d| {
                e.opacity(d).mt(px(8.0 * (1.0 - d)))
            }))
            .into_any_element()
    }
}
