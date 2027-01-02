// SPDX-License-Identifier: AGPL-3.0-or-later

//! The command palette (F52, DESIGN.md › Command palette): Ctrl+K / Cmd+K
//! finds every device, action and setting. Words match the start of words.

use super::*;

/// What a palette row does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Cmd {
    Device(String),
    Eject(String),
    Scan,
    View(ViewMode),
    Tab(Tab),
    Theme,
    Panel,
    GroupPorts,
    Search,
    Copy,
    Details,
    Shortcuts,
    Export(&'static str),
    Updates,
    About,
    Settings(settings_view::Section),
}

pub(super) struct Row {
    pub group: &'static str,
    pub label: String,
    /// Shortcut (actions) or status text (devices).
    pub hint: String,
    pub level: Option<Level>,
    pub cmd: Cmd,
}

/// Every word of `q` starts a word of `text` (case-insensitive).
fn matches(q: &str, text: &str) -> bool {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    q.split_whitespace()
        .map(str::to_lowercase)
        .all(|q| words.iter().any(|w| w.starts_with(&q)))
}

impl Main {
    pub(super) fn palette_rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        if let Some(snap) = &self.snap {
            for d in snap.visible() {
                let lvl = state::level(d);
                let hint = match lvl {
                    Level::Bad => tr("problem").to_string(),
                    Level::Warn => tr("slow").to_string(),
                    _ => d.running.map(|r| r.short()).unwrap_or_default(),
                };
                rows.push(Row {
                    group: tr("devices"),
                    label: d.name.clone(),
                    hint,
                    level: Some(lvl),
                    cmd: Cmd::Device(d.id.clone()),
                });
            }
            for d in snap
                .connected()
                .filter(|d| d.removable && d.eject.is_some())
            {
                rows.push(Row {
                    group: tr("actions"),
                    label: msg!("eject-device", name = &d.name),
                    hint: String::new(),
                    level: None,
                    cmd: Cmd::Eject(d.id.clone()),
                });
            }
        }
        let action = |label: &str, hint: &str, cmd: Cmd| Row {
            group: tr("actions"),
            label: label.to_string(),
            hint: keys(hint),
            level: None,
            cmd,
        };
        rows.extend([
            action(tr("scan-hardware"), "F5", Cmd::Scan),
            action(tr("show-cards"), "Ctrl+1", Cmd::View(ViewMode::Cards)),
            action(tr("show-table"), "Ctrl+2", Cmd::View(ViewMode::Table)),
            action(tr("show-board"), "Ctrl+3", Cmd::View(ViewMode::Board)),
            action(tr("show-tree"), "Ctrl+4", Cmd::View(ViewMode::Tree)),
            action(tr("go-issues"), "", Cmd::Tab(Tab::Issues)),
            action(tr("go-log"), "", Cmd::Tab(Tab::Log)),
            action(tr("go-fleet"), "", Cmd::Tab(Tab::Fleet)),
            action(tr("dark-or-light"), "Ctrl+Shift+L", Cmd::Theme),
            action(tr("show-details"), "Ctrl+D", Cmd::Panel),
            action(tr("group-ports"), "", Cmd::GroupPorts),
            action(tr("search-selected"), "Ctrl+Shift+G", Cmd::Search),
            action(tr("copy-selected-id"), "Ctrl+Shift+C", Cmd::Copy),
            action(tr("copy-selected-details"), "Ctrl+C", Cmd::Details),
            action(tr("shortcuts"), "?", Cmd::Shortcuts),
            action(tr("export-markdown"), "", Cmd::Export("md")),
            action(tr("export-json"), "", Cmd::Export("json")),
            action(tr("export-csv"), "", Cmd::Export("csv")),
            action(tr("check-updates"), "", Cmd::Updates),
            action(tr("about-plugged"), "", Cmd::About),
        ]);
        if cfg!(windows) {
            rows.push(action(tr("go-leftovers"), "", Cmd::Tab(Tab::Leftovers)));
        }
        for (label, s) in [
            (
                tr("settings-appearance"),
                settings_view::Section::Appearance,
            ),
            (tr("settings-startup"), settings_view::Section::Startup),
            #[cfg(windows)]
            (tr("settings-live-stats"), settings_view::Section::LiveStats),
            (tr("settings-devices"), settings_view::Section::Devices),
            (tr("settings-updates"), settings_view::Section::Updates),
            (
                tr("settings-notifications"),
                settings_view::Section::Notifications,
            ),
            (tr("settings-data"), settings_view::Section::Data),
            (tr("settings-fleet"), settings_view::Section::Fleet),
            (tr("settings-agents"), settings_view::Section::Agents),
        ] {
            rows.push(Row {
                group: tr("settings"),
                label: label.into(),
                hint: String::new(),
                level: None,
                cmd: Cmd::Settings(s),
            });
        }
        let q = self.palette_query.trim();
        let mut out: Vec<Row> = Vec::new();
        for group in [tr("devices"), tr("actions"), tr("settings")] {
            out.extend(
                rows.iter()
                    .filter(|r| r.group == group)
                    .filter(|r| q.is_empty() || matches(q, &r.label))
                    .take(if q.is_empty() && group == tr("devices") {
                        0
                    } else {
                        8
                    })
                    .map(|r| Row {
                        group: r.group,
                        label: r.label.clone(),
                        hint: r.hint.clone(),
                        level: r.level,
                        cmd: r.cmd.clone(),
                    }),
            );
        }
        out
    }

    pub(super) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_sel = 0;
        window.focus(&self.palette_focus);
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        window.focus(&self.focus);
        cx.notify();
    }

    pub(super) fn run_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.palette_rows();
        let Some(row) = rows.get(self.palette_sel) else {
            return;
        };
        let cmd = row.cmd.clone();
        self.close_palette(window, cx);
        match cmd {
            Cmd::Device(id) => {
                if self.view == ViewMode::Board {
                    self.view = ViewMode::Cards;
                }
                self.select(id, cx);
            }
            Cmd::Eject(id) => {
                self.select(id, cx);
                self.eject(cx);
            }
            Cmd::Scan => self.scan(cx),
            Cmd::View(v) => {
                if v != ViewMode::Board || !cfg!(target_os = "macos") {
                    self.view = v;
                }
            }
            Cmd::Tab(t) => {
                self.tab = t;
                if self.view == ViewMode::Board {
                    self.view = ViewMode::Cards;
                }
            }
            Cmd::Theme => self.toggle_theme(window, cx),
            Cmd::Panel => self.set_panel_hidden(!self.panel_hidden, cx),
            Cmd::GroupPorts => self.set_group_ports(!self.group_ports, cx),
            Cmd::Search => self.search(cx),
            Cmd::Copy => self.copy_id(cx),
            Cmd::Details => self.copy_details(cx),
            Cmd::Shortcuts => self.shortcuts_open = true,
            Cmd::Export(f) => self.export(f, cx),
            Cmd::Updates => {
                self.check_for_updates(true, cx);
                self.open_settings(Some(settings_view::Section::Updates), cx);
            }
            Cmd::About => self.open_settings(Some(settings_view::Section::About), cx),
            Cmd::Settings(s) => self.open_settings(Some(s), cx),
        }
        cx.notify();
    }

    pub(super) fn palette(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.palette_rows();
        let sel = self.palette_sel.min(rows.len().saturating_sub(1));
        let input = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(10.0))
            .h(px(36.0))
            .border_b_1()
            .border_color(t.line)
            .child(ico("search", 14.0, t.faint))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(self.palette_query.is_empty(), |e| {
                        e.text_color(t.faint).child(tr("palette-find"))
                    })
                    .when(!self.palette_query.is_empty(), |e| {
                        e.child(format!("{}▏", self.palette_query))
                    }),
            )
            .child(
                div()
                    .font_family(MONO)
                    .text_size(px(10.5))
                    .text_color(t.faint)
                    .child("Esc"),
            );
        let mut list = div().flex().flex_col().p(px(6.0));
        let mut group = "";
        for (i, r) in rows.iter().enumerate() {
            if r.group != group {
                group = r.group;
                list = list.child(
                    div()
                        .px(px(8.0))
                        .pt(px(if i == 0 { 2.0 } else { 8.0 }))
                        .pb(px(3.0))
                        .text_size(px(10.5))
                        .text_color(t.faint)
                        .child(group.to_uppercase()),
                );
            }
            let on = i == sel;
            let mut row = div()
                .id(("pal", i))
                .h(px(28.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .when(on, |e| e.bg(t.sel_bg))
                .when(!on, |e| e.hover(|e| e.bg(t.hover)))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.palette_sel = i;
                    this.run_palette(window, cx);
                }))
                .child(line_w(r.label.clone(), 380.0));
            row = row.child(div().flex_1());
            if !r.hint.is_empty() {
                row = row.child(match r.level {
                    Some(l) => {
                        let (bg, fg) = level_colors(t, l);
                        div()
                            .flex_none()
                            .px(px(6.0))
                            .rounded_full()
                            .bg(bg)
                            .text_color(fg)
                            .font_family(MONO)
                            .text_size(px(10.5))
                            .child(r.hint.clone())
                    }
                    None => div()
                        .flex_none()
                        .font_family(MONO)
                        .text_size(px(10.5))
                        .text_color(t.faint)
                        .child(r.hint.clone()),
                });
            }
            list = list.child(row);
        }
        if rows.is_empty() {
            list = list.child(div().p(px(10.0)).text_color(t.faint).child(tr("no-match")));
        }
        let card = div()
            .id("palette-card")
            .key_context("Palette")
            .track_focus(&self.palette_focus)
            .on_action(cx.listener(|this, _: &PaletteUp, _, cx| {
                this.palette_sel = this.palette_sel.saturating_sub(1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &PaletteDown, _, cx| {
                let n = this.palette_rows().len();
                this.palette_sel = (this.palette_sel + 1).min(n.saturating_sub(1));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &PaletteRun, window, cx| this.run_palette(window, cx)))
            .on_action(
                cx.listener(|this, _: &PaletteClose, window, cx| this.close_palette(window, cx)),
            )
            .on_action(cx.listener(|this, _: &PaletteBackspace, _, cx| {
                this.palette_query.pop();
                this.palette_sel = 0;
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                let m = &e.keystroke.modifiers;
                if m.control || m.alt || m.platform || m.function {
                    return;
                }
                if let Some(ch) = e.keystroke.key_char.as_deref()
                    && !ch.chars().any(char::is_control)
                    && this.palette_query.chars().count() < 60
                {
                    this.palette_query.push_str(ch);
                    this.palette_sel = 0;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .w(px(520.0))
            .max_h(px(440.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(t.panel)
            .shadow(t.float())
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(input)
            .child(self.scrolls(t, "palette-list", |e| e.child(list)))
            .child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .px(px(14.0))
                    .py(px(7.0))
                    .border_t_1()
                    .border_color(t.line)
                    .text_size(px(11.0))
                    .text_color(t.faint)
                    .child(tr("palette-choose"))
                    .child(tr("palette-run")),
            );
        div()
            .id("palette")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(60.0))
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
            )
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn words_match_word_starts() {
        assert!(super::matches("sam ev", "Samsung SSD 860 EVO"));
        assert!(super::matches("eje", "Safe eject: Samsung SSD"));
        assert!(!super::matches("sung", "Samsung SSD"));
        assert!(super::matches("", "anything"));
    }
}
