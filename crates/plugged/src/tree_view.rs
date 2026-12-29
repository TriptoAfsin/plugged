// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tree view (F56, DESIGN.md › Tree view): controller › port › device as
//! an outline, with the table's columns. A link running below its best is
//! highlighted wherever it sits in the chain.

use super::*;

/// The controller or hub a port card belongs to: its key (the port ID
/// without the port number, so each hub is its own group) and its label
/// ("USB · controller 3", "USB · USB 2.0 hub").
fn parent_of(card: &Card, snap: &Snapshot) -> (String, String) {
    let bus = snap
        .port(&card.id)
        .map(|p| p.bus)
        .or_else(|| card.devices.first().map(|d| d.bus))
        .unwrap_or(Bus::Other);
    let label = i18n::label(bus.label());
    if bus == Bus::Usb
        && let Some((key, _)) = card.id.rsplit_once(':')
    {
        let owner = card
            .spec
            .rsplit_once(" · ")
            .map_or(card.spec.as_str(), |(_, name)| name);
        if !owner.is_empty() {
            return (key.into(), format!("{label} · {owner}"));
        }
    }
    (bus.label().into(), label.into())
}

/// The port's spec without the group's own name at the end.
fn port_spec(card: &Card) -> &str {
    if card.id.starts_with("usb:") {
        card.spec.rsplit_once(" · ").map_or("", |(speed, _)| speed)
    } else {
        &card.spec
    }
}

impl Main {
    pub(super) fn tree(&self, t: &Theme, snap: &Snapshot, cx: &mut Context<Self>) -> AnyElement {
        let cols: [(&str, f32); 3] = [
            (tr("running-at"), 112.0),
            (tr("capable-of"), 104.0),
            (tr("status"), 90.0),
        ];
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .h(px(28.0))
            .px(px(14.0))
            .border_b_1()
            .border_color(t.line)
            .text_size(px(10.5))
            .text_color(t.faint)
            .child(line(tr("device").to_uppercase()).flex_1());
        for (n, w) in cols {
            head = head.child(line_w(n.to_uppercase(), w));
        }
        // Controllers in the order their first port appears.
        let mut keyed: Vec<(String, String, Vec<Card>)> = Vec::new();
        for card in state::cards(snap, self.tab) {
            let (key, label) = parent_of(&card, snap);
            match keyed.iter_mut().find(|(k, _, _)| *k == key) {
                Some((_, _, v)) => v.push(card),
                None => keyed.push((key, label, vec![card])),
            }
        }
        // Hubs with the same name get a number: "USB 2.0 hub 2".
        let names: Vec<String> = keyed
            .iter()
            .enumerate()
            .map(|(i, (_, label, _))| {
                let same = keyed.iter().filter(|(_, l, _)| l == label).count();
                let nth = keyed[..=i].iter().filter(|(_, l, _)| l == label).count();
                if same > 1 {
                    format!("{label} {nth}")
                } else {
                    label.clone()
                }
            })
            .collect();
        let groups: Vec<(String, Vec<Card>)> = keyed
            .into_iter()
            .zip(names)
            .map(|((_, _, cards), name)| (name, cards))
            .collect();
        let name_w = self.list_w - 28.0 - 10.0 * 3.0 - 112.0 - 104.0 - 90.0;
        let speed =
            |s: Option<plugged_core::Speed>| s.map(|s| s.short()).unwrap_or_else(|| "—".into());
        let mut body = div().flex().flex_col();
        for (gi, (group, cards)) in groups.into_iter().enumerate() {
            let folded = self.tree_folded.contains(&group);
            let key = group.clone();
            body = body.child(
                div()
                    .id(("tree-g", gi))
                    .h(px(30.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .border_b_1()
                    .border_color(t.line)
                    .cursor_pointer()
                    .hover(|e| e.bg(t.hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.tree_folded.remove(&key) {
                            this.tree_folded.insert(key.clone());
                        }
                        cx.notify();
                    }))
                    .child(ico(
                        if folded { "chevron" } else { "chevron-down" },
                        12.0,
                        t.faint,
                    ))
                    .child(line_w(group.clone(), name_w - 20.0).font_weight(FontWeight::SEMIBOLD)),
            );
            if folded {
                continue;
            }
            for (ci, card) in cards.iter().enumerate() {
                let slow = card.devices.iter().any(|d| d.is_slow());
                body = body.child(
                    div()
                        .h(px(30.0))
                        .pl(px(34.0))
                        .pr(px(14.0))
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .border_b_1()
                        .border_color(t.line)
                        .when(slow, |e| e.bg(t.warn_bg))
                        .child(ico(card.icon, 13.0, t.muted))
                        .child(
                            line_w(
                                match port_spec(card) {
                                    "" => card.name.clone(),
                                    spec => format!("{} · {spec}", card.name),
                                },
                                name_w - 40.0,
                            )
                            .text_color(t.muted),
                        )
                        .child(div().flex_1())
                        .when_some(card.pill.clone(), |e, (text, lvl)| {
                            let (bg, fg) = level_colors(t, lvl);
                            e.child(
                                div()
                                    .flex_none()
                                    .px(px(6.0))
                                    .rounded_full()
                                    .bg(bg)
                                    .text_color(fg)
                                    .font_family(MONO)
                                    .text_size(px(10.5))
                                    .child(text),
                            )
                        }),
                );
                for (di, d) in card.devices.iter().enumerate() {
                    let on = self.selected.as_deref() == Some(d.id.as_str());
                    let lvl = state::level(d);
                    let (_, fg) = level_colors(t, lvl);
                    let id = d.id.clone();
                    body = body.child(
                        div()
                            .id(("tree-d", gi * 10_000 + ci * 100 + di))
                            .h(px(30.0))
                            .pl(px(54.0))
                            .pr(px(14.0))
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .border_b_1()
                            .border_color(t.line)
                            .cursor_pointer()
                            .when(d.is_slow(), |e| e.bg(t.warn_bg))
                            .when(on, |e| e.bg(t.sel_bg))
                            .when(!on, |e| e.hover(|e| e.bg(t.row_hover)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.select(id.clone(), cx)
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .border_l_1()
                                    .border_color(t.line)
                                    .pl(px(10.0))
                                    .child(ico(d.kind.icon(), 13.0, t.muted))
                                    .child(line_w(d.name.clone(), name_w - 76.0)),
                            )
                            .child(
                                line_w(speed(d.running), 112.0)
                                    .font_family(MONO)
                                    .text_size(px(11.5))
                                    .text_color(if d.is_slow() { t.warn } else { t.text }),
                            )
                            .child(
                                line_w(speed(d.capable), 104.0)
                                    .font_family(MONO)
                                    .text_size(px(11.5))
                                    .text_color(t.faint),
                            )
                            .child(
                                line_w(
                                    match lvl {
                                        Level::Bad if !d.has_driver => tr("no-driver").to_string(),
                                        Level::Bad => msg!("problem-code", code = d.problem),
                                        Level::Warn => tr("slow").to_string(),
                                        _ => tr("ok").to_string(),
                                    },
                                    90.0,
                                )
                                .text_color(fg),
                            ),
                    );
                }
            }
        }
        // The header stays put; only the rows scroll.
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(head)
            .child(self.scrolls(t, "tree-rows", |e| e.child(body)))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_tree_uses_port_id_and_keeps_the_speed_together() {
        let card = Card {
            id: "usb:root:11".into(),
            name: "USB-C · porta 11".into(),
            icon: "usbc",
            spec: "USB 2.0 · High Speed · controlador 1".into(),
            pill: None,
            lanes: None,
            devices: vec![Device::new("d", "Key", plugged_core::Kind::Other, Bus::Usb)],
        };
        assert_eq!(
            parent_of(&card, &Snapshot::default()),
            ("usb:root".into(), "USB · controlador 1".into())
        );
        assert_eq!(port_spec(&card), "USB 2.0 · High Speed");
    }
}
