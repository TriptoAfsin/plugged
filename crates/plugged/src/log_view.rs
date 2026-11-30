// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Log tab (SPECIFICATION.md F30): what came, went, dropped out or
//! changed speed, and each scan, newest first and grouped by day. Kept 30
//! days in events.json; Clear history empties it.

use super::*;
use plugged_core::events::civil;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl Main {
    /// Save the event log off the UI thread.
    pub(super) fn save_history(&self, cx: &mut Context<Self>) {
        let h = self.history.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::save_history(&h) })
            .detach();
    }

    fn clear_history(&mut self, cx: &mut Context<Self>) {
        self.history.clear();
        // Today's dropout count goes too.
        if let Some(snap) = &self.snap {
            let now = unix_now();
            let today = now - (now as i64 + self.utc_offset).rem_euclid(86_400) as u64;
            self.issues = issues(snap, &self.history.dropouts, today);
        }
        self.save_history(cx);
        cx.notify();
    }

    /// "Today", "Yesterday" or "28 Nov 2026" for the day `at` falls on.
    fn day_label(&self, at: u64) -> String {
        let date = |u: u64| {
            let (y, m, d, _, _) = civil(u, self.utc_offset);
            (y, m, d)
        };
        let (y, m, d) = date(at);
        let now = unix_now();
        if date(now) == (y, m, d) {
            return "Today".into();
        }
        if date(now.saturating_sub(86_400)) == (y, m, d) {
            return "Yesterday".into();
        }
        format!("{d} {} {y}", MONTHS[(m as usize).saturating_sub(1).min(11)])
    }

    pub(super) fn log_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let header = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(8.0))
            .pb(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(11.5))
                    .text_color(t.faint)
                    .child("Connects, disconnects, dropouts, speed changes and scans. Kept for 30 days on this computer."),
            )
            .when(!self.history.events.is_empty(), |e| {
                e.child(
                    div()
                        .id("log-clear")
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
                        .tooltip(tip(t, "Forgets every event and dropout"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.clear_history(cx)))
                        .child("Clear history"),
                )
            });
        let mut list = div()
            .flex()
            .flex_col()
            .px(px(14.0))
            .py(px(10.0))
            .child(header);
        let snap = self.snap.as_ref();
        let find = self.find.trim().to_lowercase();
        let shown: Vec<(usize, &Event)> = self
            .history
            .events
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, e)| {
                find.is_empty()
                    || e.name.to_lowercase().contains(&find)
                    || e.detail.to_lowercase().contains(&find)
                    || e.kind.label().to_lowercase().contains(&find)
            })
            .collect();
        if shown.is_empty() {
            return list
                .child(div().p(px(16.0)).text_color(t.faint).child(
                    if self.history.events.is_empty() {
                        "Nothing yet. Plugging something in or out, a dropout, a speed change or a scan shows up here."
                    } else {
                        "No events match the find box."
                    },
                ))
                .into_any_element();
        }
        let name_w = (self.list_w - 28.0 - 16.0 - 50.0 - 120.0 - 40.0) * 0.45;
        let detail_w = (self.list_w - 28.0 - 16.0 - 50.0 - 120.0 - 40.0) * 0.55;
        let mut day = String::new();
        // The newest 500: older ones stay in the file.
        for (i, e) in shown.into_iter().take(500) {
            let label = self.day_label(e.at);
            if label != day {
                list = list.child(
                    div()
                        .pt(px(if day.is_empty() { 2.0 } else { 12.0 }))
                        .pb(px(4.0))
                        .px(px(8.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.muted)
                        .child(label.clone()),
                );
                day = label;
            }
            let (_, _, _, h, m) = civil(e.at, self.utc_offset);
            let (fg, bg, glyph) = match e.kind {
                EventKind::Connected => (t.ok, t.ok_bg, "plug"),
                EventKind::Disconnected => (t.muted, t.neutral_bg, "plug"),
                EventKind::Dropout => (t.bad, t.bad_bg, "dropout"),
                EventKind::SpeedChange => (t.warn, t.warn_bg, "bolt"),
                EventKind::Scan => (t.muted, t.neutral_bg, "refresh"),
            };
            let present = snap.is_some_and(|s| s.device(&e.device).is_some());
            let id = e.device.clone();
            list = list.child(
                div()
                    .id(("event", i))
                    .h(px(32.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(t.line)
                    .when(present, |el| {
                        el.cursor_pointer()
                            .hover(|el| el.bg(t.hover))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.select(id.clone(), cx)
                            }))
                    })
                    .when(
                        present && self.selected.as_deref() == Some(e.device.as_str()),
                        |el| el.bg(t.sel_bg),
                    )
                    .child(
                        div()
                            .w(px(40.0))
                            .flex_none()
                            .font_family(MONO)
                            .text_size(px(11.5))
                            .text_color(t.faint)
                            .child(format!("{h:02}:{m:02}")),
                    )
                    .child(
                        div().w(px(120.0)).flex_none().flex().child(
                            div()
                                .h(px(20.0))
                                .px(px(7.0))
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .rounded(px(6.0))
                                .bg(bg)
                                .text_color(fg)
                                .text_size(px(11.0))
                                .child(ico(glyph, 11.0, fg))
                                .child(e.kind.label()),
                        ),
                    )
                    .child(line_w(e.name.clone(), name_w))
                    .child(
                        line_w(e.detail.clone(), detail_w)
                            .text_color(t.muted)
                            .text_size(px(11.5)),
                    ),
            );
        }
        list.into_any_element()
    }
}
