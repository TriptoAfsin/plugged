// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Leftovers tab (Windows): devices Windows remembers that aren't
//! connected, paired Bluetooth devices that aren't connected, and driver
//! packages in its driver store, each marked safe, careful or leave alone.
//! Plugged never removes anything (AGENTS.md §1): each row offers the
//! pnputil command to copy, Device Manager opens for doing it by hand, and
//! Bluetooth pairings are removed in Windows' Bluetooth settings.

use super::*;
use plugged_core::leftovers::{Care, delete_command, remove_command};

impl Main {
    /// Read the leftovers off the UI thread, the first time the tab shows
    /// and when Refresh is pressed.
    pub(super) fn load_leftovers(&mut self, cx: &mut Context<Self>) {
        if self.leftovers_loading {
            return;
        }
        self.leftovers_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let l = cx
                .background_executor()
                .spawn(async { plugged_probe::leftovers() })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.leftovers = Some(l);
                m.leftovers_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// Copy a command; its button says Copied for a moment.
    pub(super) fn copy_command(&mut self, key: String, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied_cmd = Some(key.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |m, cx| {
                if m.copied_cmd.as_deref() == Some(key.as_str()) {
                    m.copied_cmd = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn small_button(
        &self,
        t: &Theme,
        id: String,
        label: &'static str,
        text: String,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let copied = self.copied_cmd.as_deref() == Some(id.as_str());
        let key = id.clone();
        div()
            .id(SharedString::from(id))
            .flex_none()
            .h(px(24.0))
            .px(px(9.0))
            .flex()
            .items_center()
            .gap(px(5.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .bg(t.raised)
            .shadow(t.elev())
            .hover(|e| e.bg(t.hover))
            .text_size(px(11.5))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.copy_command(key.clone(), text.clone(), cx)
            }))
            .child(ico(if copied { "check" } else { "copy" }, 11.0, t.muted))
            .child(if copied { "Copied" } else { label })
    }

    fn care_head(&self, t: &Theme, care: Care, n: usize, help: &'static str) -> gpui::Div {
        let fg = match care {
            Care::Safe => t.ok,
            Care::Careful => t.warn,
            Care::Leave => t.faint,
        };
        div()
            .pt(px(10.0))
            .pb(px(4.0))
            .px(px(8.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().size(px(8.0)).rounded_full().bg(fg))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{} · {n}", care.label())),
                    ),
            )
            .child(div().text_size(px(11.5)).text_color(t.faint).child(help))
    }

    /// Paired Bluetooth devices that aren't connected. Windows keeps a
    /// pairing until it's removed, and Device Manager shows it as present,
    /// so these never appear among the hidden devices. Removing one means
    /// unpairing it in Settings, which Plugged opens and doesn't do itself.
    fn paired_section(
        &self,
        t: &Theme,
        paired: &[plugged_core::Paired],
        hit: &dyn Fn(&str) -> bool,
        w: f32,
        mut list: gpui::Div,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        list = list.child(
            div()
                .pt(px(18.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "Paired Bluetooth devices that aren't connected ({})",
                            paired.len()
                        )),
                )
                .child(
                    div()
                        .id("left-bt-settings")
                        .flex_none()
                        .h(px(24.0))
                        .px(px(9.0))
                        .flex()
                        .items_center()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(t.raised)
                        .shadow(t.elev())
                        .hover(|e| e.bg(t.hover))
                        .text_size(px(11.5))
                        .child("Bluetooth settings")
                        // Opens the Settings page. Nothing is changed.
                        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                            cx.open_url("ms-settings:bluetooth")
                        })),
                ),
        );
        if paired.is_empty() {
            return list.child(
                div()
                    .px(px(8.0))
                    .py(px(6.0))
                    .text_size(px(11.5))
                    .text_color(t.faint)
                    .child("None. Every paired device is connected, or nothing is paired."),
            );
        }
        for (care, help) in [
            (
                Care::Safe,
                "Windows keeps a pairing until you remove it. In Settings › Bluetooth & devices › Devices, open the device's ⋯ menu › Remove device. To use it again, pair it again.",
            ),
            (
                Care::Careful,
                "Keyboards and mice. One that's only asleep may be the one you use, and pairing it again needs another way to type or click.",
            ),
        ] {
            let rows: Vec<_> = paired
                .iter()
                .filter(|p| {
                    p.care == care
                        && (hit(&p.name) || hit(p.kind.as_deref().unwrap_or("")) || hit(&p.address))
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            list = list.child(self.care_head(t, care, rows.len(), help));
            for p in rows {
                let last = p.last_connected.as_ref().map_or_else(
                    || "never connected".into(),
                    |d| format!("last connected {d}"),
                );
                list = list.child(
                    div()
                        .h(px(32.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .border_b_1()
                        .border_color(t.line)
                        .child(line_w(p.name.clone(), w * 0.36))
                        .child(
                            line_w(
                                p.kind.clone().unwrap_or_else(|| "Bluetooth".into()),
                                w * 0.18,
                            )
                            .text_color(t.muted),
                        )
                        .child(
                            line_w(last, w * 0.22)
                                .text_size(px(11.5))
                                .text_color(t.faint),
                        )
                        .child(
                            line_w(p.address.clone(), w * 0.2)
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(t.faint),
                        ),
                );
            }
        }
        list
    }

    pub(super) fn leftovers_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div()
            .flex()
            .flex_col()
            .px(px(14.0))
            .py(px(10.0))
            .text_size(px(12.5));
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .flex_none()
                .h(px(26.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(t.raised)
                .shadow(t.elev())
                .hover(|e| e.bg(t.hover))
                .child(label)
        };
        list = list.child(
            div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .px(px(8.0))
                .pb(px(6.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(11.5))
                        .text_color(t.muted)
                        .child("What Windows remembers but doesn't use now. Plugged never removes anything: copy a command and run it in Terminal (Admin), or in Device Manager choose View › Show hidden devices, then right-click › Uninstall device. Bluetooth pairings are removed in Settings."),
                )
                .child(
                    button("left-devmgr", "Device Manager")
                        .on_click(|_, _, cx| super::open_device_manager(cx)),
                )
                .child(
                    button(
                        "left-refresh",
                        if self.leftovers_loading { "Reading" } else { "Refresh" },
                    )
                    .when(self.leftovers_loading, |e| e.child(super::spinner(12.0, t.muted)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.load_leftovers(cx)
                    })),
                ),
        );
        let Some(l) = self.leftovers.clone() else {
            return list
                .child(div().p(px(16.0)).text_color(t.faint).child("Reading…"))
                .into_any_element();
        };
        let find = self.find.trim().to_lowercase();
        let hit = |s: &str| find.is_empty() || s.to_lowercase().contains(&find);
        let w = self.list_w - 28.0 - 16.0;

        list = list.child(
            div()
                .pt(px(8.0))
                .px(px(8.0))
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!(
                    "Devices that aren't connected ({})",
                    l.ghosts.len()
                )),
        );
        for (care, help) in [
            (
                Care::Safe,
                "USB sticks, phones, mice, headsets and the like. If one comes back, Windows sets it up again.",
            ),
            (
                Care::Careful,
                "Removing these can lose a setting: a network adapter's fixed IP, a drive's letter, a COM port number, a printer's setup.",
            ),
            (
                Care::Leave,
                "Part of the computer or of Windows. Leave these alone.",
            ),
        ] {
            let rows: Vec<_> = l
                .ghosts
                .iter()
                .filter(|g| g.care == care && (hit(&g.name) || hit(&g.class)))
                .collect();
            if rows.is_empty() {
                continue;
            }
            let mut head = self.care_head(t, care, rows.len(), help);
            if care == Care::Safe && rows.len() > 1 {
                let all = rows
                    .iter()
                    .map(|g| remove_command(&g.instance_id))
                    .collect::<Vec<_>>()
                    .join("\r\n");
                head = head.child(div().pt(px(4.0)).flex().child(self.small_button(
                    t,
                    "ghosts-safe-all".into(),
                    "Copy commands for all of these",
                    all,
                    cx,
                )));
            }
            list = list.child(head);
            for (i, g) in rows.into_iter().enumerate() {
                let mut row = div()
                    .h(px(32.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(t.line)
                    .child(line_w(g.name.clone(), w * 0.36))
                    .child(line_w(g.class.clone(), w * 0.14).text_color(t.muted))
                    .child(
                        line_w(
                            g.last_seen
                                .as_ref()
                                .map(|d| format!("last seen {d}"))
                                .unwrap_or_default(),
                            w * 0.18,
                        )
                        .text_size(px(11.5))
                        .text_color(t.faint),
                    )
                    .child(
                        line_w(g.instance_id.clone(), w * 0.32 - 175.0)
                            .font_family(MONO)
                            .text_size(px(10.5))
                            .text_color(t.faint),
                    );
                if care != Care::Leave {
                    row = row.child(div().flex_1()).child(self.small_button(
                        t,
                        format!("ghost-{care:?}-{i}"),
                        "Copy command",
                        remove_command(&g.instance_id),
                        cx,
                    ));
                }
                list = list.child(row);
            }
        }

        list = self.paired_section(t, &l.paired, &hit, w, list, cx);

        list = list.child(
            div()
                .pt(px(18.0))
                .px(px(8.0))
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!("Driver packages ({})", l.packages.len())),
        );
        for (care, help) in [
            (
                Care::Safe,
                "No device uses these. If you plug in a device that needs one later, Windows Update or the maker's installer brings it back.",
            ),
            (
                Care::Careful,
                "Only devices that aren't connected use these. Remove those devices first, or keep the package if they'll come back.",
            ),
            (
                Care::Leave,
                "In use, or attached in ways Plugged can't see (extensions, audio effects, system parts). pnputil refuses ones in use anyway.",
            ),
        ] {
            let rows: Vec<_> = l
                .packages
                .iter()
                .filter(|p| {
                    p.care() == care
                        && (hit(&p.inf)
                            || hit(p.provider.as_deref().unwrap_or(""))
                            || hit(p.class.as_deref().unwrap_or("")))
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            list = list.child(self.care_head(t, care, rows.len(), help));
            for (i, p) in rows.into_iter().enumerate() {
                let mut row = div()
                    .h(px(32.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(t.line)
                    .child(
                        line_w(p.inf.clone(), 86.0)
                            .font_family(MONO)
                            .text_size(px(11.5)),
                    )
                    .child(line_w(
                        p.provider.clone().unwrap_or_else(|| "Unknown maker".into()),
                        w * 0.24,
                    ))
                    .child(
                        line_w(p.class.clone().unwrap_or_default(), w * 0.14).text_color(t.muted),
                    )
                    .child(
                        line_w(p.version.clone().unwrap_or_default(), w * 0.14)
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(t.faint),
                    )
                    .child(
                        line_w(p.usage(), w * 0.46 - 86.0 - 175.0)
                            .text_size(px(11.5))
                            .text_color(t.faint),
                    );
                if care != Care::Leave {
                    row = row.child(div().flex_1()).child(self.small_button(
                        t,
                        format!("pkg-{care:?}-{i}"),
                        "Copy command",
                        delete_command(&p.inf),
                        cx,
                    ));
                }
                list = list.child(row);
            }
        }
        for n in &l.notes {
            list = list.child(div().p(px(8.0)).text_color(t.faint).child(n.clone()));
        }
        list.into_any_element()
    }
}
