// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Board view (DESIGN.md § Components): where each device's PCIe lanes
//! come from (CPU or chipset), where it's plugged in (back panel, front
//! panel, on the board), and an optional drawing of a typical board. Every
//! slot or row that runs below its best is marked, and its tooltip says why.

use super::*;
use plugged_core::board::{SlotKind, lanes_of};
use plugged_core::{LaneSource, Placement, PortKind, Speed};

/// Built-in graphics: part of the CPU, not a card on its lanes.
fn integrated(d: &Device) -> bool {
    let n = d.name.to_lowercase();
    d.kind == plugged_core::Kind::Graphics
        && [
            "(tm) graphics",
            "radeon graphics",
            "uhd graphics",
            "iris",
            "intel(r) graphics",
        ]
        .iter()
        .any(|k| n.contains(k))
}

/// PCIe devices with their own lanes, CPU-fed and chipset-fed, slots first,
/// widest first.
fn lane_users(snap: &Snapshot) -> (Vec<&Device>, Vec<&Device>) {
    let mut cpu = Vec::new();
    let mut chip = Vec::new();
    for d in snap.connected() {
        if !matches!(d.running, Some(Speed::Pcie { .. })) || integrated(d) {
            continue;
        }
        match d.lanes_from {
            Some(LaneSource::Cpu) => cpu.push(d),
            Some(LaneSource::Chipset) => chip.push(d),
            None => {}
        }
    }
    let order = |a: &&Device, b: &&Device| {
        b.slot
            .is_some()
            .cmp(&a.slot.is_some())
            .then(lanes_of(b).cmp(&lanes_of(a)))
            .then(a.name.cmp(&b.name))
    };
    cpu.sort_by(order);
    chip.sort_by(order);
    (cpu, chip)
}

/// "x16 · 5.0", or "x2 of 4" when the slot gives it fewer lanes.
fn lanes_label(d: &Device) -> String {
    match (d.running, d.capable) {
        (
            Some(Speed::Pcie {
                generation,
                width: rw,
            }),
            Some(Speed::Pcie { width: cw, .. }),
        ) if rw < cw => {
            let _ = generation;
            format!("x{rw} of {cw}")
        }
        (Some(Speed::Pcie { generation, width }), _) => format!("x{width} · {generation}.0"),
        _ => String::new(),
    }
}

/// The device's icon, with NVMe drives drawn as NVMe sticks.
fn dev_icon(d: &Device) -> &'static str {
    if d.kind == plugged_core::Kind::Storage && d.bus_label.starts_with("NVMe") {
        "nvme"
    } else {
        d.kind.icon()
    }
}

fn source_color(t: &Theme, l: Option<LaneSource>) -> Hsla {
    match l {
        Some(LaneSource::Cpu) => t.lane_cpu,
        Some(LaneSource::Chipset) => t.lane_chip,
        None => t.lane_off,
    }
}

/// The CPU's name without the maker's padding: "Ryzen 9 9900X".
fn short_cpu(cpu: &str) -> String {
    let c = cpu
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("AMD ", "")
        .replace("Intel ", "");
    let c = c.split(" with ").next().unwrap_or(&c).to_string();
    c.split_whitespace()
        .filter(|w| !w.ends_with("-Core") && !matches!(*w, "Core" | "Processor" | "CPU"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A short board name: "MAG B850 TOMAHAWK MAX WIFI".
fn short_board(model: &str) -> String {
    model.split(" (").next().unwrap_or(model).trim().to_string()
}

impl Main {
    /// What a board row's tooltip says: where it is, how it runs, and the
    /// issue with its advice.
    fn board_tip(&self, d: &Device) -> String {
        let mut parts = vec![d.name.clone()];
        if let Some(s) = &d.slot {
            parts.push(s.clone());
        }
        if let Some(l) = d.lanes_from {
            parts.push(format!("lanes from the {}", l.label().to_lowercase()));
        }
        match (d.running, d.capable) {
            (Some(r), Some(c)) if r != c => {
                parts.push(format!("running at {} of {}", r.short(), c.short()))
            }
            (Some(r), _) => parts.push(format!("running at {}", r.short())),
            _ => {}
        }
        let mut s = parts.join(" · ");
        if let Some(i) = self.issues.iter().find(|i| i.device == d.id) {
            s.push_str(&format!(". {}", i.advice));
        } else {
            s.push_str(". Click for details.");
        }
        s
    }

    pub(super) fn board_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(snap) = &self.snap else {
            return div().into_any_element();
        };
        let inner = (self.list_w - 32.0).max(320.0);
        let board = snap.board.as_ref();
        let title = board
            .map(|b| short_board(&b.model))
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| "This computer".into());
        let mem: Vec<&Device> = snap.visible().filter(|d| d.bus == Bus::Memory).collect();
        let mem_gb: f64 = mem
            .iter()
            .filter_map(|d| d.extra.iter().find(|(k, _)| k == "Size"))
            .filter_map(|(_, v)| v.split_whitespace().next()?.parse::<f64>().ok())
            .sum();
        let mut sub = Vec::new();
        if let Some(b) = board
            && !b.cpu.is_empty()
        {
            sub.push(short_cpu(&b.cpu));
        }
        if mem_gb > 0.0 {
            let kind = mem
                .first()
                .map(|d| d.bus_label.split(" · ").next().unwrap_or("").to_string())
                .unwrap_or_default();
            sub.push(format!("{mem_gb:.0} GB {kind}").trim().to_string());
        }
        if let Some(c) = board.and_then(|b| b.chipset.as_ref()) {
            sub.push(format!("{c} chipset"));
        }

        let modes = [
            (
                BoardMode::Lanes,
                "Lane map",
                "Which devices get lanes from the CPU and which share the chipset's link",
            ),
            (
                BoardMode::Placement,
                "Placement",
                "Back panel, front panel or on the board",
            ),
            (
                BoardMode::Drawing,
                "Drawing",
                "A drawing of a typical board with your slots and devices",
            ),
        ];
        // Laptops and tablets have no back panel, front panel or slots to
        // draw: only the lane map.
        let desktop = self.desktop_board();
        let mode = if desktop {
            self.board_mode
        } else {
            BoardMode::Lanes
        };
        let mut switch = div()
            .flex()
            .flex_none()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(px(8.0))
            .bg(t.well)
            .when(!desktop, |e| e.invisible());
        for (m, label, tipt) in modes {
            let on = mode == m;
            switch = switch.child(
                div()
                    .id(SharedString::from(format!("bmode-{}", m.key())))
                    .h(px(24.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.faint })
                    .when(on, |d| d.bg(t.raised).shadow(t.elev()))
                    .when(!on, |d| d.hover(|e| e.text_color(t.text)))
                    .tooltip(tip(t, tipt))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.set_board_mode(m, cx)),
                    )
                    .child(label),
            );
        }
        let switch_w = 250.0;
        let header = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(ico("board", 18.0, t.muted))
                            .child(
                                line_w(title, inner - switch_w - 40.0)
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            ),
                    )
                    .child(line_w(sub.join(", "), inner - switch_w - 14.0).text_color(t.faint)),
            )
            .child(switch);

        let body = match mode {
            BoardMode::Lanes => self.lane_map(t, snap, inner, cx),
            BoardMode::Placement => self.placement_view(t, snap, inner, cx),
            BoardMode::Drawing => self.drawing(t, snap, inner, cx),
        };
        div()
            .id("board-view")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .px(px(16.0))
                    .py(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(header)
                    .child(body),
            )
            .into_any_element()
    }

    /// A bar of lane segments `w` wide: (lanes, colour, tooltip) each.
    fn lane_bar(&self, t: &Theme, id: &str, segs: &[(u8, Hsla, String)], w: f32) -> AnyElement {
        let total: f32 = segs.iter().map(|s| f32::from(s.0)).sum::<f32>().max(1.0);
        let gaps = 2.0 * (segs.len().saturating_sub(1)) as f32;
        let mut bar = div().flex().gap(px(2.0)).h(px(14.0)).w(px(w));
        if segs.is_empty() {
            bar = bar.child(div().h_full().w(px(w)).rounded(px(3.0)).bg(t.lane_off));
        }
        for (i, (lanes, color, tipt)) in segs.iter().enumerate() {
            let sw = ((w - gaps) * f32::from(*lanes) / total).max(3.0);
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("{id}-{i}")))
                    .h_full()
                    .w(px(sw))
                    .flex_none()
                    .rounded(px(3.0))
                    .bg(*color)
                    .tooltip(tip(t, tipt.clone())),
            );
        }
        bar.into_any_element()
    }

    fn lane_map(
        &self,
        t: &Theme,
        snap: &Snapshot,
        inner: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (cpu, chip) = lane_users(snap);
        let board = snap.board.as_ref();
        if cpu.is_empty() && chip.is_empty() {
            return div()
                .text_color(t.faint)
                .child(
                    "This system doesn't report where PCIe lanes come from. Placement still works.",
                )
                .into_any_element();
        }
        let link = board.and_then(|b| b.chipset_link);
        let link_w = match link {
            Some(Speed::Pcie { width, .. }) => width,
            _ => 4,
        };
        let has_chipset = !chip.is_empty() || board.is_some_and(|b| b.chipset.is_some());
        let card_w = (inner - 10.0) / 2.0;
        let bar_w = card_w - 24.0;

        // CPU lanes: each CPU-fed device, then the chipset's link.
        let mut segs: Vec<(u8, Hsla, String)> = cpu
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let l = lanes_of(d).unwrap_or(1);
                let fade = [1.0, 0.8, 0.62, 0.5, 0.42][i.min(4)];
                (l, t.lane_cpu.opacity(fade), format!("x{l} {}", d.name))
            })
            .collect();
        if has_chipset {
            segs.push((link_w, t.lane_chip, format!("x{link_w} to the chipset")));
        }
        let cpu_total: u32 = segs.iter().map(|s| u32::from(s.0)).sum();
        let mut labels = div()
            .flex()
            .gap(px(12.0))
            .text_size(px(11.5))
            .text_color(t.muted)
            .overflow_hidden();
        for d in &cpu {
            labels = labels.child(div().flex_none().child(format!(
                "x{} {}",
                lanes_of(d).unwrap_or(1),
                short_gpu_name(&d.name)
            )));
        }
        if has_chipset {
            labels = labels.child(
                div()
                    .flex_none()
                    .text_color(t.lane_chip)
                    .child(format!("x{link_w} to the chipset")),
            );
        }
        let cpu_card = div()
            .w(px(card_w))
            .flex_none()
            .p(px(12.0))
            .rounded(px(10.0))
            .bg(t.raised)
            .shadow(t.elev())
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("CPU lanes"))
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(t.muted)
                            .child(format!("{cpu_total} in use")),
                    ),
            )
            .child(self.lane_bar(t, "cpu-bar", &segs, bar_w))
            .child(labels);

        // The chipset link: everything behind it shares it.
        let asked: u32 = chip
            .iter()
            .map(|d| u32::from(lanes_of(d).unwrap_or(1)))
            .sum();
        let over = asked > u32::from(link_w);
        let chip_segs: Vec<(u8, Hsla, String)> = chip
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let l = lanes_of(d).unwrap_or(1);
                let fade = [1.0, 0.85, 0.72, 0.62, 0.54, 0.46][i.min(5)];
                (l, t.lane_chip.opacity(fade), format!("x{l} {}", d.name))
            })
            .collect();
        let gbs = link.map(|l| l.mbps() as f64 / 8000.0).unwrap_or(0.0);
        let usb_sata = snap
            .connected()
            .filter(|d| {
                d.lanes_from == Some(LaneSource::Chipset) && !chip.iter().any(|c| c.id == d.id)
            })
            .count();
        let note = match link {
            Some(l) => format!(
                "{} device{}{} share one {} link to the CPU, about {gbs:.1} GB/s between them.",
                chip.len(),
                if chip.len() == 1 { "" } else { "s" },
                if usb_sata > 0 {
                    format!(" and {usb_sata} on the chipset's USB and SATA")
                } else {
                    String::new()
                },
                l.short(),
            ),
            None => "The chipset's link to the CPU isn't reported on this system.".to_string(),
        };
        let chip_card = div()
            .w(px(card_w))
            .flex_none()
            .p(px(12.0))
            .rounded(px(10.0))
            .bg(t.raised)
            .shadow(t.elev())
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Chipset link"))
                    .child(
                        div()
                            .id("chip-asked")
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(if over { t.warn } else { t.muted })
                            .when(over, |e| {
                                e.tooltip(tip(
                                    t,
                                    format!(
                                        "Devices behind the chipset could use x{asked} between them, but its link to the CPU is x{link_w}. When several are busy at once, they slow each other down."
                                    ),
                                ))
                            })
                            .child(if over {
                                format!("x{asked} asked of an x{link_w} link")
                            } else {
                                format!("x{asked} of x{link_w}")
                            }),
                    ),
            )
            .child(self.lane_bar(t, "chip-bar", &chip_segs, bar_w))
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(t.muted)
                    .child(note),
            );

        let rows_w = inner - 150.0 - 14.0;
        let cpu_name = board
            .map(|b| short_cpu(&b.cpu))
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "Processor".into());
        let cpu_rows: Vec<AnyElement> = cpu
            .iter()
            .map(|d| self.lane_row(t, d, LaneSource::Cpu, rows_w, cx))
            .chain(self.side_rows(t, snap, LaneSource::Cpu, rows_w))
            .collect();
        let chip_rows: Vec<AnyElement> = chip
            .iter()
            .map(|d| self.lane_row(t, d, LaneSource::Chipset, rows_w, cx))
            .chain(self.side_rows(t, snap, LaneSource::Chipset, rows_w))
            .collect();
        let block = |icon_name: &'static str,
                     name: String,
                     sub: String,
                     foot: String,
                     color: Hsla,
                     rows: usize| {
            div()
                .w(px(150.0))
                .flex_none()
                .h(px((rows.max(3) as f32) * 34.0 - 4.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .bg(t.raised)
                .border_1()
                .border_color(color)
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(ico(icon_name, 20.0, color))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(name)),
                )
                .child(line_w(sub, 124.0).text_color(t.faint))
                .child(div().flex_1())
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(color)
                        .child(foot),
                )
        };
        let cpu_lanes: u32 = cpu
            .iter()
            .map(|d| u32::from(lanes_of(d).unwrap_or(1)))
            .sum::<u32>()
            + if has_chipset { u32::from(link_w) } else { 0 };
        let mut schematic = div().flex().flex_col().gap(px(10.0)).child(
            div()
                .flex()
                .gap(px(14.0))
                .child(block(
                    "cpu",
                    "CPU".into(),
                    cpu_name,
                    format!("{cpu_lanes} lanes in use"),
                    t.lane_cpu,
                    cpu_rows.len(),
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .children(cpu_rows),
                ),
        );
        if has_chipset {
            schematic = schematic.child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .child(block(
                        "chipset",
                        "Chipset".into(),
                        board
                            .and_then(|b| b.chipset.clone())
                            .unwrap_or_else(|| "Chipset".into()),
                        format!("x{link_w} link to CPU"),
                        t.lane_chip,
                        chip_rows.len(),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .children(chip_rows),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .child(cpu_card)
                    .when(has_chipset, |e| e.child(chip_card)),
            )
            .child(schematic)
            .into_any_element()
    }

    /// One device on a block: connector, lanes, then a chip with its slot,
    /// name and speed. Marked when it runs below its best.
    fn lane_row(
        &self,
        t: &Theme,
        d: &Device,
        src: LaneSource,
        w: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let color = source_color(t, Some(src));
        let slow = d.is_slow();
        let selected = self.selected.as_deref() == Some(d.id.as_str());
        let speed = d.running.map(|r| r.short()).unwrap_or_default();
        let speed_w = text_w(&speed, 11.0, true);
        let chip_w = w - 46.0 - 64.0 - 20.0;
        let slot = d.slot.clone().unwrap_or_else(|| match src {
            LaneSource::Cpu => "CPU lanes".into(),
            LaneSource::Chipset => "via chipset".into(),
        });
        let name_w = chip_w - 20.0 - 84.0 - 10.0 - speed_w - 10.0;
        let id = d.id.clone();
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .h(px(30.0))
            .child(div().w(px(46.0)).h(px(2.0)).flex_none().bg(color))
            .child(
                div()
                    .w(px(64.0))
                    .flex_none()
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .text_color(if slow { t.warn } else { color })
                    .child(lanes_label(d)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("lrow-{}", d.id)))
                    .w(px(chip_w))
                    .flex_none()
                    .h(px(30.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(if selected {
                        t.sel_bg
                    } else if slow {
                        t.warn_bg
                    } else {
                        t.raised
                    })
                    .border_1()
                    .border_color(if selected {
                        t.sel_ring
                    } else if slow {
                        t.warn.opacity(0.45)
                    } else {
                        t.none
                    })
                    .hover(|e| e.bg(t.row_hover))
                    .tooltip(tip(t, self.board_tip(d)))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)),
                    )
                    .child(line_w(slot, 84.0).text_color(t.faint))
                    .child(ico(dev_icon(d), 18.0, if slow { t.warn } else { t.text }))
                    .child(line_w(d.name.clone(), name_w - 28.0).flex_1())
                    .when(slow, |e| e.child(ico("warn", 12.0, t.warn)))
                    .child(
                        div()
                            .flex_none()
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(if slow { t.warn } else { t.muted })
                            .child(speed),
                    ),
            )
            .into_any_element()
    }

    /// The quieter rows under a block: memory (CPU) and the USB and SATA
    /// devices that reach it through a controller.
    fn side_rows(&self, t: &Theme, snap: &Snapshot, src: LaneSource, w: f32) -> Vec<AnyElement> {
        let mut out = Vec::new();
        let mut row = |key: &str,
                       icon_name: &'static str,
                       slot: &str,
                       text: String,
                       right: String,
                       tipt: String| {
            let chip_w = w - 46.0 - 64.0 - 20.0;
            out.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .h(px(30.0))
                    .child(
                        div()
                            .w(px(46.0))
                            .h(px(2.0))
                            .flex_none()
                            .bg(source_color(t, Some(src)).opacity(0.5)),
                    )
                    .child(
                        div()
                            .w(px(64.0))
                            .flex_none()
                            .child(ico(icon_name, 14.0, t.faint)),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("srow-{key}-{}", src.label())))
                            .w(px(chip_w))
                            .flex_none()
                            .h(px(30.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(t.line)
                            .tooltip(tip(t, tipt))
                            .child(line_w(slot.to_string(), 84.0).text_color(t.faint))
                            .child(
                                line_w(
                                    text,
                                    chip_w - 20.0 - 94.0 - text_w(&right, 11.0, true) - 10.0,
                                )
                                .flex_1()
                                .text_color(t.muted),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .font_family(MONO)
                                    .text_size(px(11.0))
                                    .text_color(t.faint)
                                    .child(right),
                            ),
                    )
                    .into_any_element(),
            );
        };
        if src == LaneSource::Cpu {
            let mem: Vec<&Device> = snap.visible().filter(|d| d.bus == Bus::Memory).collect();
            if let Some(first) = mem.first() {
                row(
                    "mem",
                    "ram",
                    "Memory",
                    format!("{} × {}", mem.len(), first.name),
                    first.running.map(|r| r.short()).unwrap_or_default(),
                    "Memory talks to the CPU directly, not over PCIe lanes".into(),
                );
            }
        }
        let on = |bus: Bus| -> Vec<&Device> {
            snap.connected()
                .filter(|d| d.bus == bus && d.lanes_from == Some(src))
                .collect()
        };
        let usb = on(Bus::Usb);
        if !usb.is_empty() {
            row(
                "usb",
                "usb",
                "USB",
                format!(
                    "{} device{} on the {}'s USB controllers",
                    usb.len(),
                    if usb.len() == 1 { "" } else { "s" },
                    match src {
                        LaneSource::Cpu => "CPU",
                        LaneSource::Chipset => "chipset",
                    }
                ),
                String::new(),
                usb.iter()
                    .map(|d| d.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        let sata: Vec<&Device> = snap
            .connected()
            .filter(|d| {
                d.lanes_from == Some(src)
                    && d.port.as_deref().is_some_and(|p| p.starts_with("sata:"))
            })
            .collect();
        if !sata.is_empty() {
            row(
                "sata",
                "sata",
                "SATA",
                format!(
                    "{} drive{}",
                    sata.len(),
                    if sata.len() == 1 { "" } else { "s" }
                ),
                String::new(),
                sata.iter()
                    .map(|d| d.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        out
    }

    fn placement_view(
        &self,
        t: &Theme,
        snap: &Snapshot,
        inner: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // A slim lane strip on top.
        let (cpu, chip) = lane_users(snap);
        let link_w = match snap.board.as_ref().and_then(|b| b.chipset_link) {
            Some(Speed::Pcie { width, .. }) => width,
            _ => 4,
        };
        let asked: u32 = chip
            .iter()
            .map(|d| u32::from(lanes_of(d).unwrap_or(1)))
            .sum();
        let mut segs: Vec<(u8, Hsla, String)> = cpu
            .iter()
            .map(|d| {
                let l = lanes_of(d).unwrap_or(1);
                (l, t.lane_cpu, format!("x{l} {} (CPU)", d.name))
            })
            .collect();
        if !chip.is_empty() {
            segs.push((
                link_w,
                if asked > u32::from(link_w) {
                    t.warn
                } else {
                    t.lane_chip
                },
                format!(
                    "x{link_w} to the chipset, shared by {} devices asking for x{asked}",
                    chip.len()
                ),
            ));
        }
        let cpu_sum: u32 = cpu
            .iter()
            .map(|d| u32::from(lanes_of(d).unwrap_or(1)))
            .sum();
        let right = format!("CPU {cpu_sum}");
        let right2 = if chip.is_empty() {
            String::new()
        } else {
            format!("chipset x{link_w}, shared by {}", chip.len())
        };
        let strip_bar =
            inner - 24.0 - 70.0 - text_w(&right, 11.0, true) - text_w(&right2, 11.0, true) - 36.0;
        let strip = div()
            .h(px(36.0))
            .px(px(12.0))
            .rounded(px(10.0))
            .bg(t.raised)
            .shadow(t.elev())
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .w(px(58.0))
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Lanes"),
            )
            .child(self.lane_bar(t, "strip", &segs, strip_bar.max(60.0)))
            .child(
                div()
                    .flex_none()
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .text_color(t.muted)
                    .child(right),
            )
            .child(
                div()
                    .flex_none()
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .text_color(if asked > u32::from(link_w) {
                        t.warn
                    } else {
                        t.muted
                    })
                    .child(right2),
            );

        let col_w = (inner - 24.0) / 3.0;
        let mut cols = div().flex().gap(px(12.0)).items_start();
        for place in Placement::ALL {
            let mut devs: Vec<&Device> = snap
                .connected()
                .filter(|d| d.placement == Some(place))
                .collect();
            devs.sort_by(|a, b| {
                b.is_slow()
                    .cmp(&a.is_slow())
                    .then(a.bus.cmp(&b.bus))
                    .then(a.name.cmp(&b.name))
            });
            let count = format!(
                "{} device{}",
                devs.len(),
                if devs.len() == 1 { "" } else { "s" }
            );
            let mut col = div()
                .w(px(col_w))
                .flex_none()
                .p(px(12.0))
                .rounded(px(12.0))
                .bg(t.raised)
                .shadow(t.elev())
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .mb(px(4.0))
                        .child(ico(place.icon(), 16.0, t.muted))
                        .child(
                            line_w(
                                place.label(),
                                col_w - 24.0 - 24.0 - text_w(&count, 11.5, false) - 10.0,
                            )
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(13.5)),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(11.5))
                                .text_color(t.faint)
                                .child(count),
                        ),
                );
            for d in &devs {
                col = col.child(self.place_row(t, snap, d, col_w - 24.0, cx));
            }
            let note = match place {
                Placement::Back if devs.is_empty() => "Nothing on the back panel.",
                Placement::Back => "A guess from the device type. Select a device to correct it.",
                Placement::Front if devs.is_empty() => {
                    "Nothing marked as front yet. Select a device and choose Front."
                }
                Placement::Front => "Set by you. Saved on this computer.",
                Placement::Board => "Slots, M.2, memory and internal headers.",
            };
            col = col.child(
                div()
                    .pt(px(4.0))
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(note),
            );
            cols = cols.child(col);
        }
        let wireless = snap
            .connected()
            .filter(|d| d.placement.is_none() && d.bus == Bus::Bluetooth)
            .count();
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(strip)
            .child(cols)
            .when(wireless > 0, |e| {
                e.child(div().text_size(px(11.5)).text_color(t.faint).child(format!(
                    "{wireless} Bluetooth device{} connected without a cable.",
                    if wireless == 1 { " is" } else { "s are" }
                )))
            })
            .into_any_element()
    }

    fn place_row(
        &self,
        t: &Theme,
        snap: &Snapshot,
        d: &Device,
        w: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let slow = d.is_slow();
        let selected = self.selected.as_deref() == Some(d.id.as_str());
        let speed = state::speed_text(d);
        let speed_w = text_w(&speed, 11.0, true);
        let port = d
            .slot
            .clone()
            .or_else(|| {
                d.port
                    .as_deref()
                    .and_then(|p| snap.port(p))
                    .map(|p| p.name.clone())
            })
            .unwrap_or_else(|| d.kind.group().to_string());
        let text_w_px = w - 18.0 - 3.0 - 16.0 - 8.0 * 3.0 - speed_w - if slow { 20.0 } else { 0.0 };
        let id = d.id.clone();
        div()
            .id(SharedString::from(format!("prow-{}", d.id)))
            .h(px(38.0))
            .px(px(9.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(px(8.0))
            .cursor_pointer()
            .bg(if selected {
                t.sel_bg
            } else if slow {
                t.warn_bg
            } else {
                t.bg
            })
            .border_1()
            .border_color(if selected {
                t.sel_ring
            } else if slow {
                t.warn.opacity(0.45)
            } else {
                t.none
            })
            .hover(|e| e.bg(t.row_hover))
            .tooltip(tip(t, self.board_tip(d)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)))
            .child(
                div()
                    .w(px(3.0))
                    .h(px(20.0))
                    .flex_none()
                    .rounded(px(2.0))
                    .bg(source_color(t, d.lanes_from)),
            )
            .child(ico(dev_icon(d), 18.0, if slow { t.warn } else { t.text }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(line_w(d.name.clone(), text_w_px))
                    .child(
                        line_w(port, text_w_px)
                            .text_size(px(11.0))
                            .text_color(t.faint),
                    ),
            )
            .when(slow, |e| e.child(ico("warn", 12.0, t.warn)))
            .child(
                div()
                    .flex_none()
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .text_color(if slow { t.warn } else { t.muted })
                    .child(speed),
            )
            .into_any_element()
    }

    /// The detail panel's "where is it plugged in" switch.
    pub(super) fn placement_switch(
        &self,
        t: &Theme,
        id: &str,
        place: Placement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let set_by_user = self
            .snap
            .as_ref()
            .and_then(|s| s.device(id))
            .is_some_and(|d| self.placements.contains_key(&placement_key(d)));
        let mut seg = div()
            .flex()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(px(8.0))
            .bg(t.well);
        for p in Placement::ALL {
            let on = p == place;
            let id = id.to_string();
            seg = seg.child(
                div()
                    .id(SharedString::from(format!("place-{}", p.short())))
                    .flex_1()
                    .h(px(24.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.faint })
                    .when(on, |d| d.bg(t.raised).shadow(t.elev()))
                    .when(!on, |d| d.hover(|e| e.text_color(t.text)))
                    .tooltip(tip(
                        t,
                        format!("Plugged in on the {}", p.label().to_lowercase()),
                    ))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_placement(&id, p, cx)
                    }))
                    .child(ico(p.icon(), 13.0, if on { t.text } else { t.faint }))
                    .child(p.short()),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .text_size(px(12.0))
            .child(div().text_color(t.faint).child("Where is it plugged in?"))
            .child(seg)
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(if set_by_user {
                        "Set by you. Saved on this computer."
                    } else {
                        if cfg!(windows) {
                            "A guess: Windows reports most ports as rear, even internal ones."
                        } else {
                            "A guess from what the system reports. Pick the right one if it's wrong."
                        }
                    }),
            )
            .into_any_element()
    }

    /// The optional drawing: a typical ATX layout with this computer's
    /// slots, memory, ports and devices on it.
    fn drawing(
        &self,
        t: &Theme,
        snap: &Snapshot,
        inner: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(board) = snap.board.as_ref() else {
            return div()
                .text_color(t.faint)
                .child("The firmware doesn't describe this board, so there's nothing to draw.")
                .into_any_element();
        };
        let cw = inner.min(1000.0);
        let k = cw / 780.0;
        let ch = 616.0 * k;
        let at = |x: f32, y: f32, w: f32, h: f32| {
            div()
                .absolute()
                .left(px(x * k))
                .top(px(y * k))
                .w(px(w * k))
                .h(px(h * k))
        };
        let mut c = div()
            .relative()
            .w(px(cw))
            .h(px(ch))
            .rounded(px(14.0))
            .bg(t.panel)
            .border_1()
            .border_color(t.line);

        // Back panel: one tile per port in use (icon of what's in it), then
        // how many reachable ports are free.
        let mut back: Vec<(String, Vec<&Device>)> = Vec::new();
        for d in snap.connected().filter(|d| {
            d.placement == Some(Placement::Back) && d.kind != plugged_core::Kind::Monitor
        }) {
            let key = placement_key(d);
            match back.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1.push(d),
                None => back.push((key, vec![d])),
            }
        }
        let free = state::free_ports(snap).iter().map(|f| f.1).sum::<usize>();
        let tile_w = 132.0 * k;
        let mut io = at(0.0, 24.0, 150.0, 520.0)
            .rounded_r(px(10.0))
            .bg(t.well)
            .flex()
            .flex_col()
            .gap(px(5.0))
            .px(px(9.0 * k))
            .pt(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(ico("back-panel", 14.0, t.faint))
                    .child("Back panel"),
            );
        let shown = back.len().min(11);
        for (i, (_, devs)) in back.iter().take(shown).enumerate() {
            let d = devs[0];
            let slow = devs.iter().any(|d| d.is_slow());
            let color = source_color(t, d.lanes_from);
            let label = devs
                .iter()
                .map(|d| self.board_tip(d))
                .collect::<Vec<_>>()
                .join(" | ");
            let id = d.id.clone();
            let more = if devs.len() > 1 {
                format!("+{}", devs.len() - 1)
            } else {
                String::new()
            };
            io = io.child(
                div()
                    .id(("rear", i))
                    .w(px(tile_w))
                    .h(px(34.0))
                    .px(px(7.0))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .rounded(px(7.0))
                    .bg(if slow { t.warn_bg } else { color.opacity(0.16) })
                    .border_1()
                    .border_color(if slow { t.warn } else { color.opacity(0.55) })
                    .cursor_pointer()
                    .hover(|e| e.bg(t.row_hover))
                    .tooltip(tip(t, label))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.select(id.clone(), cx)),
                    )
                    .child(ico(dev_icon(d), 20.0, if slow { t.warn } else { t.text }))
                    .child(
                        line_w(
                            d.name.clone(),
                            tile_w - 14.0 - 27.0 - text_w(&more, 10.5, true) - 6.0,
                        )
                        .flex_1()
                        .text_size(px(11.5)),
                    )
                    .when(!more.is_empty(), |e| {
                        e.child(
                            div()
                                .flex_none()
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(t.faint)
                                .child(more),
                        )
                    }),
            );
        }
        if back.len() > shown {
            io = io.child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(format!("{} more", back.len() - shown)),
            );
        }
        if free > 0 {
            io = io.child(div().text_size(px(11.0)).text_color(t.faint).child(format!(
                "{free} port{} free",
                if free == 1 { "" } else { "s" }
            )));
        }
        c = c.child(io);

        // CPU socket.
        let (cpu_devs, chip_devs) = lane_users(snap);
        c = c.child(
            at(170.0, 50.0, 150.0, 150.0)
                .id("draw-cpu")
                .rounded(px(10.0))
                .bg(t.raised)
                .border_2()
                .border_color(t.lane_cpu)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.0))
                .tooltip(tip(
                    t,
                    format!(
                        "{} · lanes to {} device{} and the chipset",
                        board.cpu,
                        cpu_devs.len(),
                        if cpu_devs.len() == 1 { "" } else { "s" }
                    ),
                ))
                .child(ico("cpu", 22.0, t.lane_cpu))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("CPU"))
                .child(
                    line_w(short_cpu(&board.cpu), 130.0 * k)
                        .text_size(px(11.0))
                        .text_color(t.faint),
                ),
        );

        // Memory: slots from the memory card's "2 of 4 slots".
        let mem: Vec<&Device> = snap.visible().filter(|d| d.bus == Bus::Memory).collect();
        let total_slots = snap
            .ports
            .iter()
            .find(|p| p.kind == PortKind::MemorySlots)
            .and_then(|p| {
                let s = p.spec.split(" of ").nth(1)?;
                s.split_whitespace().next()?.parse::<usize>().ok()
            })
            .unwrap_or(mem.len().max(2))
            .clamp(1, 8);
        let mem_tip = if mem.is_empty() {
            "Memory: not reported".to_string()
        } else {
            format!(
                "{} of {total_slots} memory slots in use: {}",
                mem.len(),
                mem.iter()
                    .map(|d| {
                        let slot = d
                            .extra
                            .iter()
                            .find(|(k, _)| k == "Slot")
                            .map(|(_, v)| v.as_str())
                            .unwrap_or("");
                        format!("{slot} {}", d.name).trim().to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let mut dimms = at(380.0, 40.0, 22.0 * total_slots as f32, 200.0)
            .id("draw-mem")
            .flex()
            .gap(px(10.0 * k))
            .tooltip(tip(t, mem_tip));
        // Boards fill the second slot of each channel first (A2, B2).
        let filled: Vec<bool> = (0..total_slots)
            .map(|i| match (mem.len(), total_slots) {
                (2, 4) => i == 1 || i == 3,
                (n, _) => i < n,
            })
            .collect();
        for f in filled {
            dimms = dimms.child(
                div()
                    .w(px(12.0 * k))
                    .h_full()
                    .rounded(px(4.0 * k))
                    .bg(if f { t.muted } else { t.lane_off }),
            );
        }
        c = c.child(dimms);
        if let Some(m) = mem.first() {
            c = c.child(
                at(372.0, 248.0, 200.0, 16.0)
                    .text_size(px(10.5))
                    .text_color(t.faint)
                    .child(format!("{} × {}", mem.len(), m.name)),
            );
        }

        // Slots in the firmware's order.
        let n = board.slots.len().max(1) as f32;
        let step = (230.0 / n).min(52.0);
        for (i, s) in board.slots.iter().enumerate() {
            let y = 280.0 + step * i as f32;
            let (x, w) = match (s.kind, s.width) {
                (SlotKind::M2, _) => (210.0, 270.0),
                (_, 16) => (170.0, 400.0),
                (_, 8) => (170.0, 340.0),
                _ => (170.0, 310.0),
            };
            let dev = snap
                .connected()
                .find(|d| d.slot.as_deref() == Some(&s.name));
            let color = source_color(t, s.lanes_from);
            let slow = dev.is_some_and(|d| d.is_slow());
            let right = dev.map(lanes_label).unwrap_or_else(|| {
                if s.width > 0 {
                    format!("x{}", s.width)
                } else {
                    String::new()
                }
            });
            let what = match (dev, s.in_use, s.lanes_from) {
                (Some(d), _, _) => d.name.clone(),
                (None, true, Some(LaneSource::Chipset)) => "In use, on chipset lanes".into(),
                (None, true, _) => "In use".into(),
                (None, false, _) => "Free".into(),
            };
            let kind = if s.kind == SlotKind::M2 {
                "M.2"
            } else {
                "PCIe"
            };
            let tipt = match dev {
                Some(d) => format!(
                    "{} · {kind} x{} slot · {}",
                    s.name,
                    s.width,
                    self.board_tip(d)
                ),
                None => format!(
                    "{} · {kind} x{} slot · {}{}",
                    s.name,
                    s.width,
                    what,
                    match s.lanes_from {
                        Some(l) => format!(" · lanes from the {}", l.label().to_lowercase()),
                        None => String::new(),
                    }
                ),
            };
            let label_w = w * k - 20.0 - text_w(&right, 11.0, true) - 12.0;
            let id = dev.map(|d| d.id.clone());
            c = c.child(
                at(x, y, w, (step - 12.0).clamp(24.0, 36.0))
                    .id(SharedString::from(format!("draw-slot-{i}")))
                    .rounded(px(4.0))
                    .bg(color.opacity(0.2))
                    .border_1()
                    .border_color(if slow { t.warn } else { color })
                    .px(px(10.0 * k))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .text_size(px(11.0))
                    .cursor_pointer()
                    .hover(|e| e.bg(color.opacity(0.32)))
                    .tooltip(tip(t, tipt))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(id) = id.clone() {
                            this.select(id, cx)
                        }
                    }))
                    .child(ico(
                        match (dev, s.kind) {
                            (Some(d), _) => dev_icon(d),
                            (None, SlotKind::M2) => "m2",
                            (None, _) => "pcie",
                        },
                        18.0,
                        if dev.is_some() { t.text } else { t.faint },
                    ))
                    .child(
                        line_w(format!("{}  {what}", s.name), label_w - 26.0)
                            .flex_1()
                            .text_color(if dev.is_some() || s.in_use {
                                t.text
                            } else {
                                t.faint
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_family(MONO)
                            .text_color(if slow { t.warn } else { color })
                            .child(right),
                    ),
            );
        }

        // SATA ports, lit for each drive on them.
        let sata: Vec<&Device> = snap
            .connected()
            .filter(|d| d.port.as_deref().is_some_and(|p| p.starts_with("sata:")))
            .collect();
        let mut sata_el = at(600.0, 220.0, 150.0, 40.0)
            .id("draw-sata")
            .flex()
            .flex_col()
            .gap(px(4.0))
            .tooltip(tip(
                t,
                if sata.is_empty() {
                    "SATA: no drives".to_string()
                } else {
                    format!(
                        "SATA: {}",
                        sata.iter()
                            .map(|d| d.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                },
            ))
            .child(div().text_size(px(10.5)).text_color(t.faint).child("SATA"));
        let mut boxes = div().flex().gap(px(6.0 * k));
        for i in 0..sata.len().max(4) {
            let d = sata.get(i);
            boxes = boxes.child(
                div().w(px(26.0 * k)).h(px(14.0 * k)).rounded(px(3.0)).bg(d
                    .map(|d| source_color(t, d.lanes_from))
                    .unwrap_or(t.lane_off)),
            );
        }
        sata_el = sata_el.child(boxes);
        c = c.child(sata_el);

        // The chipset and what hangs off it without a named slot.
        if board.chipset.is_some() || !chip_devs.is_empty() {
            let link = board
                .chipset_link
                .map(|l| l.short())
                .unwrap_or_else(|| "link not reported".into());
            c = c.child(
                at(600.0, 280.0, 150.0, 96.0)
                    .id("draw-chipset")
                    .rounded(px(10.0))
                    .bg(t.raised)
                    .border_2()
                    .border_color(t.lane_chip)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(3.0))
                    .tooltip(tip(
                        t,
                        format!(
                            "{} chipset · {link} to the CPU · {} PCIe device{} behind it",
                            board.chipset.clone().unwrap_or_default(),
                            chip_devs.len(),
                            if chip_devs.len() == 1 { "" } else { "s" }
                        ),
                    ))
                    .child(ico("chipset", 20.0, t.lane_chip))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(board.chipset.clone().unwrap_or_else(|| "Chipset".into())),
                    )
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .text_color(t.lane_chip)
                            .child(link),
                    ),
            );
            let loose: Vec<&&Device> = chip_devs
                .iter()
                .filter(|d| d.slot.is_none())
                .take(6)
                .collect();
            for (i, d) in loose.iter().enumerate() {
                let slow = d.is_slow();
                let id = d.id.clone();
                let right = lanes_label(d);
                c = c.child(
                    at(590.0, 390.0 + 30.0 * i as f32, 190.0, 26.0)
                        .id(SharedString::from(format!("draw-chip-{i}")))
                        .px(px(6.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(11.0))
                        .bg(if slow {
                            t.warn_bg
                        } else {
                            t.lane_chip.opacity(0.14)
                        })
                        .cursor_pointer()
                        .hover(|e| e.bg(t.row_hover))
                        .tooltip(tip(t, self.board_tip(d)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.select(id.clone(), cx)
                        }))
                        .child(ico(dev_icon(d), 16.0, if slow { t.warn } else { t.text }))
                        .child(
                            line_w(
                                d.name.clone(),
                                190.0 * k - 12.0 - 22.0 - text_w(&right, 10.5, true) - 6.0,
                            )
                            .flex_1(),
                        )
                        .child(
                            div()
                                .flex_none()
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(if slow { t.warn } else { t.lane_chip })
                                .child(right),
                        ),
                );
            }
        }

        // Front panel and the connectors the firmware lists.
        let front = snap
            .connected()
            .filter(|d| d.placement == Some(Placement::Front))
            .count();
        let mut groups: Vec<(String, usize)> = Vec::new();
        for h in &board.headers {
            match groups.iter_mut().find(|g| g.0 == *h) {
                Some(g) => g.1 += 1,
                None => groups.push((h.clone(), 1)),
            }
        }
        let mut row = at(170.0, 580.0, 600.0, 26.0)
            .flex()
            .items_center()
            .gap(px(8.0))
            .overflow_hidden()
            .child(
                div()
                    .id("draw-front")
                    .flex_none()
                    .h(px(22.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(4.0))
                    .text_size(px(11.0))
                    .bg(if front > 0 { t.lane_chip.opacity(0.18) } else { t.raised })
                    .tooltip(tip(
                        t,
                        "Devices you marked as front panel. Select a device and choose Front to move it here.",
                    ))
                    .child(ico("front-panel", 12.0, t.muted))
                    .child(format!("Front panel: {front}")),
            );
        for (name, count) in groups.iter().take(7) {
            row = row.child(
                div()
                    .flex_none()
                    .h(px(22.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(t.line)
                    .text_size(px(11.0))
                    .text_color(t.muted)
                    .child(ico("header", 12.0, t.faint))
                    .child(if *count > 1 {
                        format!("{name} ×{count}")
                    } else {
                        name.clone()
                    }),
            );
        }
        c = c.child(row);

        // Key.
        let key = |color: Hsla, label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().w(px(14.0)).h(px(8.0)).rounded(px(2.0)).bg(color))
                .child(label)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(c)
            .child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .text_size(px(11.5))
                    .text_color(t.muted)
                    .child(key(t.lane_cpu, "Lanes from the CPU"))
                    .child(key(t.lane_chip, "Lanes from the chipset"))
                    .child(key(t.lane_off, "Free"))
                    .child(key(t.warn, "Running below its best")),
            )
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child("Slots, ports and lanes come from the firmware and the PCI tree; positions follow a typical ATX layout, not your exact board."),
            )
            .into_any_element()
    }
}

/// "NVIDIA GeForce RTX 5070" → "RTX 5070"; other names unchanged.
fn short_gpu_name(name: &str) -> String {
    for pre in ["NVIDIA GeForce ", "AMD Radeon ", "Intel(R) "] {
        if let Some(r) = name.strip_prefix(pre) {
            return r.to_string();
        }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_cpu_names() {
        assert_eq!(
            super::short_cpu("AMD Ryzen 9 9900X 12-Core Processor   "),
            "Ryzen 9 9900X"
        );
        assert_eq!(super::short_cpu("Intel(R) Core(TM) i7-14700K"), "i7-14700K");
    }
}
