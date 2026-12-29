// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Log tab (SPECIFICATION.md F30): what came, went, dropped out or
//! changed speed, and each scan, newest first and grouped by day. Kept 30
//! days in events.json; Clear history empties it.

use super::*;
use plugged_core::events::civil;

// Keep the saved events intact when switching languages.
fn event_name(event: &Event) -> &str {
    if event.kind == EventKind::Scan {
        tr("scan-event-name")
    } else {
        &event.name
    }
}

pub(super) fn event_detail(history: &History, event: &Event) -> String {
    // The log records the return time, the tracker records when the device left.
    // Use the measured gap, not a number parsed out of a translated sentence.
    if event.kind == EventKind::Dropout
        && let Some(gap) = history.dropouts.0.get(&event.device).and_then(|entries| {
            entries
                .iter()
                .rev()
                .find(|d| d.at.checked_add(d.gap_secs) == Some(event.at))
        })
    {
        return msg!("dropout-event", seconds = gap.gap_secs);
    }
    if matches!(event.kind, EventKind::Connected | EventKind::Disconnected) {
        if let Some((bus, rest)) = event.detail.split_once(" · ") {
            return format!("{} · {rest}", i18n::label(bus));
        }
        return i18n::label(&event.detail).to_string();
    }
    event.detail.clone()
}

/// An event's icon and its colour.
pub(super) fn event_look(t: &Theme, kind: EventKind) -> (&'static str, Hsla) {
    match kind {
        EventKind::Connected => ("plug", t.ok),
        EventKind::Disconnected => ("plug", t.muted),
        EventKind::Dropout => ("dropout", t.bad),
        EventKind::SpeedChange => ("bolt", t.warn),
        EventKind::Ejected => ("eject", t.muted),
        EventKind::Scan => ("refresh", t.muted),
    }
}

impl Main {
    /// Add to the log, unless Settings › Log and data turned it off.
    pub(super) fn record(&mut self, e: Event) {
        if self.keep_history {
            self.history.push(e);
        }
    }

    /// Save the event log off the UI thread.
    pub(super) fn save_history(&self, cx: &mut Context<Self>) {
        let h = self.history.clone();
        cx.background_executor()
            .spawn(async move { crate::settings::save_history(&h) })
            .detach();
    }

    pub(super) fn clear_history(&mut self, cx: &mut Context<Self>) {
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
    pub(super) fn day_label(&self, at: u64) -> String {
        let date = |u: u64| {
            let (y, m, d, _, _) = civil(u, self.utc_offset);
            (y, m, d)
        };
        let (y, m, d) = date(at);
        let now = unix_now();
        if date(now) == (y, m, d) {
            return tr("today").into();
        }
        if date(now.saturating_sub(86_400)) == (y, m, d) {
            return tr("yesterday").into();
        }
        msg!("log-date", day = d, month = m, year = y)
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
                    .child(tr("log-help")),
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
                        .tooltip(tip(t, tr("forget-events")))
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| this.clear_history(cx)))
                        .child(tr("clear-history")),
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
                    || event_name(e).to_lowercase().contains(&find)
                    || event_detail(&self.history, e)
                        .to_lowercase()
                        .contains(&find)
                    || e.kind.label().to_lowercase().contains(&find)
            })
            .collect();
        if shown.is_empty() {
            return list
                .child(div().p(px(16.0)).text_color(t.faint).child(
                    if self.history.events.is_empty() {
                        tr("log-empty")
                    } else {
                        tr("log-no-match")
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
            let (glyph, fg) = event_look(t, e.kind);
            let bg = match e.kind {
                EventKind::Connected => t.ok_bg,
                EventKind::Dropout => t.bad_bg,
                EventKind::SpeedChange => t.warn_bg,
                _ => t.neutral_bg,
            };
            let present = snap.is_some_and(|s| s.device(&e.device).is_some());
            let id = e.device.clone();
            list = list.child(
                div()
                    .id(("event", i))
                    .h(px(ui::density().row() + 2.0))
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
                    .child(line_w(event_name(e).to_owned(), name_w))
                    .child(
                        line_w(event_detail(&self.history, e), detail_w)
                            .text_color(t.muted)
                            .text_size(px(11.5)),
                    ),
            );
        }
        list.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::dropout::Dropout;

    #[test]
    fn dropouts_use_the_recorded_gap_in_the_current_language() {
        let mut history = History::default();
        history.dropouts.0.insert(
            "disk".into(),
            vec![
                Dropout { at: 7, gap_secs: 3 },
                Dropout {
                    at: 18,
                    gap_secs: 2,
                },
            ],
        );
        let mut event = plugged_core::events::dropout_event(
            &Snapshot::default(),
            "disk",
            &history.dropouts,
            10,
        );
        event.detail = "Ancien message".into();
        assert_eq!(
            event_detail(&history, &event),
            "Gone for 3 s, then came back by itself"
        );
        assert_eq!(event.detail, "Ancien message");
    }
}
