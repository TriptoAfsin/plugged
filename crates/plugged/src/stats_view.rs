// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings › Live stats (F66, F67), Windows: pick a preset, or customise
//! it. The presets' pictures are drawn by the strip itself, so they show
//! what the taskbar will. DESIGN.md › Live stats.

use super::*;
use crate::monitor::{self, item_name, preset_name};
use crate::theme::{own_colour, stats_colours, taskbar};
use gpui::StyledImage;
use plugged_core::ping::{
    self, CUSTOM, Group, Place, ROUTER, Refused, SERVERS, VALVE_GAMES, ValveGame,
};
use plugged_core::stats::{EVERY_MS, Entry, Item, LABEL_MAX, Options, Preset, SIZES, Show, Tint};
use plugged_probe::sensor::Installed;
use std::sync::Arc;

/// Which of the section's pages is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Presets,
    Customise,
}

/// What the one text field on the page is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Label(Item),
    Address,
}

/// Valve's places, each with its answer time.
type Timed = Vec<(Place, Option<u32>)>;
type Pictures = Vec<Arc<gpui::RenderImage>>;

/// Who tells the temperature, and whether Plugged's own sensor was added.
/// Blocks for a moment.
fn temperature() -> (Option<&'static str>, Option<Installed>) {
    let source = plugged_probe::temperature_source();
    (source, plugged_probe::sensor::installed())
}

/// Adding Plugged's own sensor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SensorStep {
    #[default]
    Idle,
    /// It says what it does and waits for a yes.
    Asking,
    Working,
    /// Why it didn't work: a key in the catalogs.
    Ended(&'static str),
}

/// The pages' own state: nothing here is saved.
pub(super) struct StatsUi {
    page: Page,
    /// Every preset, not only the first few.
    all: bool,
    /// The item whose choices are open.
    open: Option<Item>,
    field: Option<(Field, String)>,
    focus: FocusHandle,
    /// Why the address typed isn't taken.
    refused: Option<Refused>,
    /// An address that waits for a yes.
    asking: Option<String>,
    servers_open: bool,
    servers_pressed_open: bool,
    /// A Valve game's places with their answer times; none while they load.
    places: Option<(&'static ValveGame, Option<Timed>)>,
    /// Who tells the processor's temperature; none until it was looked for.
    source: Option<Option<&'static str>>,
    looking: bool,
    /// Plugged's own sensor, if it was added.
    installed: Option<Installed>,
    sensor: SensorStep,
    /// The presets' pictures, for a light taskbar or not, at a scale.
    pictures: Option<((bool, i32), Pictures)>,
}

impl StatsUi {
    pub(super) fn new(cx: &mut Context<Main>) -> StatsUi {
        StatsUi {
            page: match std::env::var("PLUGGED_STATS_PAGE").as_deref() {
                // For screenshots.
                Ok("customise") => Page::Customise,
                _ => Page::default(),
            },
            all: false,
            open: None,
            field: None,
            focus: cx.focus_handle(),
            refused: None,
            asking: None,
            servers_open: false,
            servers_pressed_open: false,
            places: None,
            source: None,
            looking: false,
            installed: None,
            sensor: SensorStep::Idle,
            pictures: None,
        }
    }
}

/// An item on its way to another place in the list.
struct Dragged(Item);

/// What's under the pointer meanwhile.
struct Ghost(&'static str, Hsla, Hsla);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(7.0))
            .bg(self.1)
            .text_color(self.2)
            .text_size(px(12.5))
            .child(self.0)
    }
}

/// How many presets are shown before "Show all".
const FIRST: usize = 6;
const CARD_PICTURE_H: f32 = 40.0;

fn help(t: &Theme, text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_size(px(11.5))
        .text_color(t.faint)
        .pb(px(4.0))
        .child(text.into())
}

fn heading(t: &Theme, text: &'static str) -> gpui::Div {
    div()
        .mt(px(10.0))
        .pt(px(10.0))
        .pb(px(2.0))
        .border_t_1()
        .border_color(t.line)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

fn row(label: &'static str, control: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .py(px(5.0))
        .child(div().flex_1().min_w_0().child(label))
        .child(control)
}

fn button(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    label: &'static str,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(26.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(px(7.0))
        .cursor_pointer()
        .whitespace_nowrap()
        .bg(t.raised)
        .shadow(t.elev())
        .hover(|e| e.bg(t.hover))
        .child(label)
}

fn show_name(s: Show) -> &'static str {
    tr(match s {
        Show::Text => "show-text",
        Show::Meter => "show-meter",
        Show::Column => "show-column",
        Show::Bar => "show-bar",
        Show::Line => "show-line",
        Show::History => "show-history",
    })
}

fn refused_text(r: Refused) -> &'static str {
    tr(match r {
        Refused::Empty | Refused::BadName => "ping-refused-name",
        Refused::NotPlain => "ping-refused-plain",
        Refused::Reserved | Refused::LeadsInside => "ping-refused-reserved",
    })
}

impl Main {
    fn stats_mode(&self) -> Mode {
        if plugged_probe::strip::light_taskbar() {
            Mode::Light
        } else {
            Mode::Dark
        }
    }

    /// Before the page is drawn: its pictures, and who tells the
    /// temperature. Called from `render`, which has the window's scale.
    pub(super) fn prepare_stats(&mut self, scale: f32, cx: &mut Context<Self>) {
        if !self.settings_open
            || self.settings_closing
            || self.settings_section != settings_view::Section::LiveStats
        {
            return;
        }
        let mode = self.stats_mode();
        let key = (mode == Mode::Light, (96.0 * scale) as i32);
        if self.stats_ui.pictures.as_ref().map(|p| p.0) != Some(key) {
            let pictures = Preset::ALL.map(|p| {
                // Small text: a card is narrower than the taskbar.
                let o = Options {
                    size: SIZES[0],
                    ..Options::default().with(p)
                };
                let drawn =
                    plugged_probe::strip::preview(&o, stats_colours(mode), taskbar(mode), key.1);
                let (w, h, pixels) = drawn.unwrap_or((1, 1, vec![0; 4]));
                let image = image::RgbaImage::from_raw(w, h, pixels).unwrap_or_default();
                Arc::new(gpui::RenderImage::new(vec![image::Frame::new(image)]))
            });
            if let Some((_, old)) = self.stats_ui.pictures.replace((key, pictures.into())) {
                old.into_iter().for_each(|i| cx.drop_image(i, None));
            }
        }
        if !self.stats_ui.looking {
            self.stats_ui.looking = true;
            cx.spawn(async move |this, cx| {
                let (source, installed) = cx
                    .background_executor()
                    .spawn(async { temperature() })
                    .await;
                let _ = this.update(cx, |m, cx| {
                    m.stats_ui.source = Some(source);
                    m.stats_ui.installed = installed;
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// Settings closed: look again for the temperature next time, and let
    /// go of what was being typed.
    pub(super) fn leave_stats(&mut self) {
        let ui = &mut self.stats_ui;
        (ui.field, ui.refused, ui.asking) = (None, None, None);
        (ui.servers_open, ui.looking) = (false, false);
    }

    fn stats_check(
        &self,
        t: &Theme,
        id: &'static str,
        label: &'static str,
        on: bool,
        f: fn(&mut Main, bool, &mut Context<Main>),
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(8.0))
            .py(px(5.0))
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
    }

    /// A segmented switch: each choice's label and whether it's the one now.
    fn stats_pick(
        &self,
        t: &Theme,
        id: &'static str,
        choices: Vec<(SharedString, bool)>,
        set: impl Fn(&mut Options, usize) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let mut group = div()
            .flex()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(px(7.0))
            .bg(t.well);
        for (n, (label, on)) in choices.into_iter().enumerate() {
            let set = set.clone();
            group = group.child(
                div()
                    .id(SharedString::from(format!("{id}-{n}")))
                    .flex_none()
                    .whitespace_nowrap()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(5.0))
                    .cursor_pointer()
                    .text_color(if on { t.text } else { t.faint })
                    .when(on, |e| e.bg(t.raised).shadow(t.elev()))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_stats(|o| set(o, n), cx)
                    }))
                    .child(label),
            );
        }
        group
    }

    pub(super) fn stats_page(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let col = div().flex().flex_col().text_size(px(12.5));
        let col = col.child(self.stats_check(
            t,
            "stats-on",
            tr("stats-show"),
            self.stats.on,
            |m, on, cx| m.set_stats(|o| o.on = on, cx),
            cx,
        ));
        if !self.stats.on {
            return col.child(help(t, tr("stats-help")));
        }
        match self.stats_ui.page {
            Page::Presets => self.stats_presets(col, t, cx),
            Page::Customise => self.stats_customise(col, t, cx),
        }
    }

    fn stats_presets(&self, col: gpui::Div, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let now = self.stats.preset();
        let mode = self.stats_mode();
        let pictures = self.stats_ui.pictures.as_ref().map(|p| &p.1);
        // The chosen one is always there to see.
        let all = self.stats_ui.all || now.is_some_and(|p| !Preset::ALL[..FIRST].contains(&p));
        let shown = if all { Preset::ALL.len() } else { FIRST };
        let cards = Preset::ALL[..shown].chunks(2).enumerate().map(|(r, pair)| {
            div().flex().gap(px(10.0)).children(
                pair.iter()
                    .enumerate()
                    .map(|(c, p)| {
                        let (p, on) = (*p, now == Some(*p));
                        let picture = pictures.and_then(|v| v.get(r * 2 + c)).cloned();
                        div()
                            .id(SharedString::from(format!("preset-{p:?}")))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .rounded(px(9.0))
                            .overflow_hidden()
                            .cursor_pointer()
                            .border_1()
                            .border_color(if on { t.accent } else { t.line })
                            .bg(t.raised)
                            .hover(|e| e.bg(t.hover))
                            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.set_stats(|o| *o = o.with(p), cx)
                            }))
                            .child(
                                div()
                                    .h(px(CARD_PICTURE_H))
                                    .px(px(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(own_colour(taskbar(mode)))
                                    .children(picture.map(|i| {
                                        gpui::img(gpui::ImageSource::Render(i))
                                            .max_w_full()
                                            .h(px(CARD_PICTURE_H - 4.0))
                                            .object_fit(gpui::ObjectFit::Contain)
                                    })),
                            )
                            .child(
                                div()
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .flex()
                                    .items_center()
                                    .child(div().flex_1().min_w_0().child(preset_name(p)))
                                    .when(on, |e| e.child(ico("check", 12.0, t.accent))),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
        });
        let cards: Vec<_> = cards.collect();
        let col = col
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .pt(px(6.0))
                    .pb(px(10.0))
                    .children(cards),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        button(t, "stats-customise", tr("stats-customise")).press(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.stats_ui.page = Page::Customise;
                                cx.notify();
                            },
                        )),
                    )
                    .when(!all, |e| {
                        e.child(
                            button(t, "stats-all", tr("stats-all-presets")).press(cx.listener(
                                |this, _: &ClickEvent, _, cx| {
                                    this.stats_ui.all = true;
                                    cx.notify();
                                },
                            )),
                        )
                    }),
            )
            .children(self.stats_source(t, cx))
            .child(heading(t, tr("stats-running")));
        let col = match self.at_login {
            Some(on) => col.child(self.stats_check(
                t,
                "stats-login",
                tr("start-at-login"),
                on,
                |m, on, cx| m.set_at_login(on, cx),
                cx,
            )),
            None => col.child(help(t, tr("startup-store"))),
        };
        col.children(self.login_error.clone().map(|e| {
            div()
                .text_size(px(11.5))
                .text_color(t.warn)
                .child(msg!("start-at-login-error", error = e))
        }))
        .child(self.stats_check(
            t,
            "stats-only",
            tr("stats-only"),
            self.stats.only,
            |m, on, cx| m.set_stats(|o| o.only = on, cx),
            cx,
        ))
        .child(help(t, tr("stats-only-help")))
        .child(help(t, tr("stats-help")))
    }

    /// Where the processor's temperature comes from, when it's chosen, and
    /// Plugged's own sensor (F68): added after a click and a yes.
    fn stats_source(&self, t: &Theme, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if !self.stats.has(Item::CpuTemp) {
            return None;
        }
        let ui = &self.stats_ui;
        let col = div().pt(px(8.0)).flex().flex_col().gap(px(8.0));
        let line = |text: String, colour| {
            div()
                .text_size(px(11.5))
                .text_color(colour)
                .child(SharedString::from(text))
        };
        if ui.sensor == SensorStep::Working {
            return Some(col.child(line(tr("sensor-working").into(), t.faint)));
        }
        let exe = monitor::sensor_exe();
        let source = ui.source?;
        let col = col.child(match source {
            Some(app) => line(msg!("stats-source", app = app), t.faint),
            None if ui.installed.is_some() => line(tr("sensor-silent").into(), t.warn),
            None if exe.is_none() => line(tr("sensor-store").into(), t.warn),
            None => line(tr("stats-no-source").into(), t.warn),
        });
        // Another program may be telling it while ours can't.
        let col = match ui.sensor {
            _ if ui.installed.is_some() && source.is_some_and(|s| s != "Plugged") => {
                col.child(line(tr("sensor-silent").into(), t.warn))
            }
            SensorStep::Ended(key) => col.child(line(tr(key).into(), t.warn)),
            _ => col,
        };
        let Some(exe) = exe else { return Some(col) };
        if ui.sensor == SensorStep::Asking {
            return Some(
                col.child(
                    div()
                        .p(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .rounded(px(9.0))
                        .bg(t.well)
                        .border_1()
                        .border_color(t.warn)
                        .child(tr("sensor-confirm"))
                        .child(
                            div()
                                .flex()
                                .gap(px(8.0))
                                .child(button(t, "sensor-yes", tr("sensor-yes")).press(
                                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.change_sensor(exe.clone(), true, cx)
                                    }),
                                ))
                                .child(button(t, "sensor-no", tr("sensor-no")).press(cx.listener(
                                    |this, _: &ClickEvent, _, cx| {
                                        this.stats_ui.sensor = SensorStep::Idle;
                                        cx.notify();
                                    },
                                ))),
                        ),
                ),
            );
        }
        let row = div().flex().gap(px(8.0));
        let Some(there) = ui.installed else {
            return Some(
                col.child(
                    row.child(button(t, "sensor-add", tr("sensor-add")).press(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            this.stats_ui.sensor = SensorStep::Asking;
                            // Bring the answers into view, below the button.
                            let page = this.bar("settings-body").handle;
                            let at = page.offset();
                            page.set_offset(gpui::point(at.x, at.y - px(200.0)));
                            cx.notify();
                        },
                    ))),
                ),
            );
        };
        let newer = exe.clone();
        let update = there.outdated.then(|| {
            button(t, "sensor-update", tr("sensor-update")).press(cx.listener(
                move |this, _: &ClickEvent, _, cx| this.change_sensor(newer.clone(), true, cx),
            ))
        });
        Some(col.child(row.children(update).child(
            button(t, "sensor-remove", tr("sensor-remove")).press(cx.listener(
                move |this, _: &ClickEvent, _, cx| this.change_sensor(exe.clone(), false, cx),
            )),
        )))
    }

    /// Add or remove the sensor: Windows asks for the rights.
    fn change_sensor(&mut self, exe: std::path::PathBuf, add: bool, cx: &mut Context<Self>) {
        use plugged_probe::sensor::{Outcome, change};
        self.stats_ui.sensor = SensorStep::Working;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (ended, (source, installed)) = cx
                .background_executor()
                .spawn(async move {
                    let ended = change(&exe, add);
                    (ended, temperature())
                })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.stats_ui.source = Some(source);
                m.stats_ui.installed = installed;
                m.stats_ui.sensor = match ended {
                    Outcome::Done | Outcome::Cancelled => SensorStep::Idle,
                    Outcome::Unsupported => SensorStep::Ended("sensor-unsupported"),
                    Outcome::Download => SensorStep::Ended("sensor-download"),
                    Outcome::Restart => SensorStep::Ended("sensor-restart"),
                    // The page says so itself, as long as it's true.
                    Outcome::Silent => SensorStep::Idle,
                    Outcome::Failed => SensorStep::Ended("sensor-failed"),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn stats_customise(&self, col: gpui::Div, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let o = &self.stats;
        let choices = |list: &[(&'static str, bool)]| -> Vec<(SharedString, bool)> {
            list.iter().map(|(k, on)| (tr(k).into(), *on)).collect()
        };
        let items: Vec<_> = o.items.iter().map(|e| self.stats_item(t, e, cx)).collect();
        // What can still be added.
        let rest: Vec<_> = Item::ALL
            .into_iter()
            .filter(|i| !o.has(*i))
            .map(|i| {
                div()
                    .id(SharedString::from(format!("stats-add-{i:?}")))
                    .flex_none()
                    .px(px(9.0))
                    .py(px(3.0))
                    .rounded(px(7.0))
                    .cursor_pointer()
                    .whitespace_nowrap()
                    .bg(t.raised)
                    .shadow(t.elev())
                    .hover(|e| e.bg(t.hover))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_stats(|o| o.set(i, true), cx)
                    }))
                    .child(format!("+ {}", item_name(i)))
            })
            .collect();
        let every = |ms: u32| {
            let s = f64::from(ms) / 1000.0;
            SharedString::from(format!("{s} s"))
        };
        col.child(
            div().pt(px(4.0)).pb(px(6.0)).child(
                button(t, "stats-back", tr("back"))
                    .press(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.stats_ui.page = Page::Presets;
                        this.stats_ui.field = None;
                        window.focus(&this.focus);
                        cx.notify();
                    }))
                    .w(px(0.0))
                    .min_w(px(64.0)),
            ),
        )
        .child(help(t, tr("stats-items-help")))
        .children(items)
        .when(!rest.is_empty(), |e| {
            e.child(
                div()
                    .pt(px(8.0))
                    .pb(px(2.0))
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .children(rest),
            )
        })
        .children(self.stats_source(t, cx))
        .when(o.has(Item::Ping), |e| e.child(self.stats_ping(t, cx)))
        .child(heading(t, tr("stats-look")))
        .child(row(
            tr("stats-layout"),
            self.stats_pick(
                t,
                "stats-rows",
                choices(&[("stats-two-rows", !o.one_row), ("stats-one-row", o.one_row)]),
                |o, n| o.one_row = n == 1,
                cx,
            ),
        ))
        .child(row(
            tr("stats-colours"),
            self.stats_pick(
                t,
                "stats-tint",
                choices(&[
                    ("stats-tint-labels", o.tint == Tint::Labels),
                    ("stats-tint-values", o.tint == Tint::Values),
                    ("stats-plain", o.tint == Tint::None),
                ]),
                |o, n| o.tint = [Tint::Labels, Tint::Values, Tint::None][n],
                cx,
            ),
        ))
        .child(row(
            tr("stats-font"),
            self.stats_pick(
                t,
                "stats-font",
                choices(&[("stats-font-fixed", !o.sans), ("system", o.sans)]),
                |o, n| o.sans = n == 1,
                cx,
            ),
        ))
        .child(row(
            tr("stats-text"),
            self.stats_pick(
                t,
                "stats-size",
                choices(&[
                    ("stats-small", o.points() == SIZES[0]),
                    ("stats-medium", o.points() == SIZES[1]),
                    ("stats-large", o.points() == SIZES[2]),
                ]),
                |o, n| o.size = SIZES[n],
                cx,
            ),
        ))
        .child(row(
            tr("stats-spacing"),
            self.stats_pick(
                t,
                "stats-spacing",
                choices(&[
                    ("stats-tight", o.spacing == 0),
                    ("stats-normal", o.spacing == 1),
                    ("stats-wide", o.spacing > 1),
                ]),
                |o, n| o.spacing = n as u8,
                cx,
            ),
        ))
        .child(row(
            tr("stats-align"),
            self.stats_pick(
                t,
                "stats-align",
                choices(&[("stats-left", !o.right), ("stats-right", o.right)]),
                |o, n| o.right = n == 1,
                cx,
            ),
        ))
        .child(heading(t, tr("stats-values")))
        .child(row(
            tr("stats-network"),
            self.stats_pick(
                t,
                "stats-bits",
                vec![("MB/s".into(), !o.bits), ("Mbit/s".into(), o.bits)],
                |o, n| o.bits = n == 1,
                cx,
            ),
        ))
        .child(row(
            tr("memory"),
            self.stats_pick(
                t,
                "stats-gb",
                vec![("%".into(), !o.gigabytes), ("GB".into(), o.gigabytes)],
                |o, n| o.gigabytes = n == 1,
                cx,
            ),
        ))
        .child(row(
            tr("stats-every"),
            self.stats_pick(
                t,
                "stats-every",
                EVERY_MS
                    .iter()
                    .map(|v| (every(*v), o.every_ms == *v))
                    .collect(),
                |o, n| o.every_ms = EVERY_MS[n],
                cx,
            ),
        ))
        .child(self.stats_check(
            t,
            "stats-units",
            tr("stats-units"),
            o.units,
            |m, on, cx| m.set_stats(|o| o.units = on, cx),
            cx,
        ))
        .when(o.has(Item::Bluetooth), |e| {
            e.child(self.stats_check(
                t,
                "stats-names",
                tr("stats-names"),
                o.names,
                |m, on, cx| m.set_stats(|o| o.names = on, cx),
                cx,
            ))
        })
        .child(heading(t, tr("stats-place")))
        .child(row(
            tr("stats-side"),
            self.stats_pick(
                t,
                "stats-side",
                choices(&[("stats-left", o.left), ("stats-right", !o.left)]),
                |o, n| o.left = n == 0,
                cx,
            ),
        ))
        .child(help(t, tr("stats-side-help")))
        .child(self.stats_check(
            t,
            "stats-taskmgr",
            tr("stats-task-manager"),
            o.task_manager,
            |m, on, cx| m.set_stats(|o| o.task_manager = on, cx),
            cx,
        ))
        .child(self.stats_check(
            t,
            "stats-hover",
            tr("stats-hover"),
            o.hover,
            |m, on, cx| m.set_stats(|o| o.hover = on, cx),
            cx,
        ))
    }

    /// A chosen item: its name, how it's shown and a cross; its other
    /// choices under it when it's open. Dragging it moves it.
    fn stats_item(&self, t: &Theme, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let item = e.item;
        let open = self.stats_ui.open == Some(item);
        let colours = stats_colours(self.stats_mode());
        let (ghost, text, over) = (t.raised, t.text, t.sel_bg);
        let small = |id: String, icon: &'static str, label: &'static str| {
            div()
                .id(SharedString::from(id))
                .size(px(22.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(|e| e.bg(t.hover))
                .tooltip(tip(t, label))
                .child(ico(icon, 12.0, t.muted))
        };
        let head = div()
            .id(SharedString::from(format!("stats-item-{item:?}")))
            .h(px(32.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .rounded(px(6.0))
            .px(px(4.0))
            .hover(|e| e.bg(t.hover))
            .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let ui = &mut this.stats_ui;
                ui.open = (ui.open != Some(item)).then_some(item);
                ui.field = None;
                cx.notify();
            }))
            .on_drag(Dragged(item), move |d, _, _, cx| {
                cx.new(|_| Ghost(item_name(d.0), ghost, text))
            })
            .drag_over::<Dragged>(move |s, _, _, _| s.bg(over))
            .on_drop(cx.listener(move |this, d: &Dragged, _, cx| {
                this.set_stats(|o| o.move_to(d.0, item), cx)
            }))
            .child(
                div()
                    .size(px(10.0))
                    .flex_none()
                    .rounded(px(3.0))
                    .bg(own_colour(colours.of(e))),
            )
            .child(div().flex_1().min_w_0().child(item_name(item)))
            .child(
                div()
                    .flex_none()
                    .text_color(t.faint)
                    .child(show_name(e.show)),
            )
            .child(ico(
                if open { "chevron-down" } else { "chevron" },
                12.0,
                t.faint,
            ));
        let line = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .child(div().flex_1().min_w_0().child(head))
            .child(
                small(
                    format!("stats-remove-{item:?}"),
                    "close",
                    tr("stats-remove"),
                )
                .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_stats(|o| o.set(item, false), cx)
                })),
            );
        let whole = div()
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(t.line)
            .child(line);
        if !open {
            return whole.into_any_element();
        }
        let shows: Vec<Show> = item.shows().to_vec();
        let pick = self.stats_pick(
            t,
            "stats-show-as",
            shows
                .iter()
                .map(|s| (show_name(*s).into(), e.show == *s))
                .collect(),
            move |o, n| {
                if let Some(e) = o.items.iter_mut().find(|e| e.item == item) {
                    e.show = shows[n];
                }
            },
            cx,
        );
        // The theme's own colours for the items, each once.
        let mut palette: Vec<u32> = Vec::new();
        for c in colours.items {
            if !palette.contains(&c) {
                palette.push(c);
            }
        }
        let swatches = std::iter::once(None)
            .chain(palette.into_iter().map(Some))
            .map(|c| {
                let on = e.colour == c;
                let fill = c.unwrap_or(colours.items[item as usize]);
                div()
                    .id(SharedString::from(format!("stats-colour-{c:?}")))
                    .size(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .border_2()
                    .border_color(if on { t.text } else { t.none })
                    .when(c.is_none(), |e| e.tooltip(tip(t, tr("stats-own-colour"))))
                    .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_stats(
                            |o| {
                                if let Some(e) = o.items.iter_mut().find(|e| e.item == item) {
                                    e.colour = c;
                                }
                            },
                            cx,
                        )
                    }))
                    .child(div().size(px(12.0)).rounded_full().bg(own_colour(fill)))
            })
            .collect::<Vec<_>>();
        let place = self.stats.items.iter().position(|i| i.item == item);
        let before = place
            .and_then(|i| i.checked_sub(1))
            .map(|i| self.stats.items[i].item);
        let after = place
            .and_then(|i| self.stats.items.get(i + 1))
            .map(|e| e.item);
        let step = |id: &str, sign, label, to: Option<Item>, cx: &mut Context<Self>| {
            button(t, SharedString::from(format!("{id}-{item:?}")), sign)
                .tooltip(tip(t, label))
                .when(to.is_none(), |e| e.opacity(0.35))
                .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(to) = to {
                        this.set_stats(|o| o.move_to(item, to), cx)
                    }
                }))
        };
        let moves = div()
            .flex()
            .gap(px(4.0))
            .child(step("stats-sooner", "‹", tr("stats-sooner"), before, cx))
            .child(step("stats-later", "›", tr("stats-later"), after, cx));
        let has_label = !matches!(item, Item::Bluetooth | Item::Arrived);
        whole
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pl(px(22.0))
                    .pr(px(24.0))
                    .pb(px(6.0))
                    .child(row(tr("stats-show-as"), pick))
                    .when(has_label, |d| {
                        d.child(row(
                            tr("stats-label"),
                            self.stats_field(
                                t,
                                Field::Label(item),
                                e.label().to_string(),
                                110.0,
                                cx,
                            ),
                        ))
                        .child(row(
                            tr("stats-colour"),
                            div().flex().flex_wrap().gap(px(2.0)).children(swatches),
                        ))
                    })
                    .child(row(tr("stats-order"), moves)),
            )
            .into_any_element()
    }

    /// A text field: click it, type, Enter. Esc leaves it as it was.
    fn stats_field(
        &self,
        t: &Theme,
        field: Field,
        now: String,
        width: f32,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let typing = match &self.stats_ui.field {
            Some((f, text)) if *f == field => Some(text.clone()),
            _ => None,
        };
        let most = match field {
            Field::Label(_) => LABEL_MAX,
            Field::Address => 253,
        };
        let on = typing.is_some();
        let shown = match typing {
            // The end stays in sight as a long address is typed.
            Some(text) => {
                let fits = (width / 7.5) as usize;
                let skip = text.chars().count().saturating_sub(fits);
                format!("{}▏", text.chars().skip(skip).collect::<String>())
            }
            None => now.clone(),
        };
        let base = div()
            .id(SharedString::from(format!("stats-field-{field:?}")))
            .w(px(width))
            .h(px(26.0))
            .px(px(8.0))
            .flex()
            .items_center()
            .overflow_hidden()
            .whitespace_nowrap()
            .rounded(px(6.0))
            .bg(t.well)
            .border_1()
            .border_color(if on { t.accent } else { t.line })
            .child(shown);
        if !on {
            return base.cursor_pointer().press(cx.listener(
                move |this, _: &ClickEvent, window, cx| {
                    this.stats_ui.field = Some((field, now.clone()));
                    this.stats_ui.refused = None;
                    window.focus(&this.stats_ui.focus);
                    cx.notify();
                },
            ));
        }
        base.key_context("Rename")
            .track_focus(&self.stats_ui.focus)
            .on_action(cx.listener(move |this, _: &RenameDone, window, cx| {
                this.stats_typed(field, window, cx)
            }))
            .on_action(cx.listener(|this, _: &RenameCancel, window, cx| {
                this.stats_ui.field = None;
                window.focus(&this.focus);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &RenameBackspace, _, cx| {
                if let Some((_, text)) = this.stats_ui.field.as_mut() {
                    text.pop();
                }
                cx.notify();
            }))
            .on_key_down(cx.listener(move |this, e: &gpui::KeyDownEvent, _, cx| {
                let m = &e.keystroke.modifiers;
                let typed = if m.control && e.keystroke.key == "v" {
                    cx.read_from_clipboard().and_then(|c| c.text())
                } else if m.control || m.alt || m.platform || m.function {
                    None
                } else {
                    e.keystroke.key_char.clone()
                };
                if let (Some(typed), Some((_, text))) = (typed, this.stats_ui.field.as_mut()) {
                    let room = most.saturating_sub(text.chars().count());
                    text.extend(typed.chars().filter(|c| !c.is_control()).take(room));
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
    }

    fn stats_typed(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, text)) = self.stats_ui.field.take() else {
            return;
        };
        window.focus(&self.focus);
        match field {
            Field::Label(item) => self.set_stats(
                |o| {
                    if let Some(e) = o.items.iter_mut().find(|e| e.item == item) {
                        let text = text.trim();
                        e.label = (text != item.label()).then(|| text.to_string());
                    }
                },
                cx,
            ),
            // Not used yet: the user is asked first.
            Field::Address => match ping::parse(&text) {
                Ok(host) => self.stats_ui.asking = Some(host.to_string()),
                Err(why) => self.stats_ui.refused = Some(why),
            },
        }
        cx.notify();
    }

    /// The server to ping, how often, and the user's own address.
    fn stats_ping(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let p = &self.stats.ping;
        let col = div()
            .flex()
            .flex_col()
            .child(heading(t, tr("stats-ping")))
            .child(row(tr("ping-server"), self.server_picker(t, cx)));
        let note = match ping::server(&p.server).map(|s| s.group) {
            Some(Group::ValorantRegion) => Some("ping-valorant-region-help"),
            Some(Group::ValorantEntry) => Some("ping-valorant-entry-help"),
            Some(Group::Cloud) => Some("ping-cloud-help"),
            _ if p.valve().is_some() => Some("ping-valve-help"),
            _ => None,
        };
        let col = col.children(note.map(|k| help(t, tr(k))));
        let col = if p.is_custom() {
            self.own_server(col, t, cx)
        } else {
            col
        };
        let least = if p.is_custom() {
            ping::CUSTOM_MIN_SECONDS
        } else {
            ping::SECONDS[0]
        };
        let steps: Vec<u16> = ping::SECONDS.into_iter().filter(|s| *s >= least).collect();
        let now = p.seconds.max(least);
        col.child(row(
            tr("ping-every"),
            self.stats_pick(
                t,
                "ping-every",
                steps
                    .iter()
                    .map(|s| (format!("{s} s").into(), now == *s))
                    .collect(),
                move |o, n| o.ping.seconds = steps[n],
                cx,
            ),
        ))
        .child(help(t, tr("ping-help")))
    }

    /// The user's own address: checked as it's typed, and asked about once
    /// more before anything is sent to it.
    fn own_server(&self, col: gpui::Div, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let p = &self.stats.ping;
        let col = col
            .child(row(
                tr("ping-address"),
                self.stats_field(t, Field::Address, p.custom.host.clone(), 210.0, cx),
            ))
            .child(help(t, tr("ping-address-help")))
            .children(self.stats_ui.refused.map(|why| {
                div()
                    .pb(px(4.0))
                    .text_size(px(11.5))
                    .text_color(t.warn)
                    .child(refused_text(why))
            }));
        // Just typed, or from a settings file of another computer.
        let waiting = || p.custom.waiting().map(|h| h.to_string());
        let Some(host) = self.stats_ui.asking.clone().or_else(waiting) else {
            return col;
        };
        let text = msg!("ping-confirm", host = host.as_str());
        col.child(
            div()
                .my(px(6.0))
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .rounded(px(9.0))
                .bg(t.well)
                .border_1()
                .border_color(t.warn)
                .child(text)
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            button(t, "ping-yes", tr("ping-confirm-yes")).press(cx.listener(
                                move |this, _: &ClickEvent, _, cx| {
                                    let host = host.clone();
                                    this.stats_ui.asking = None;
                                    if let Ok(host) = ping::parse(&host) {
                                        this.set_stats(|o| o.ping.custom.confirm(&host), cx)
                                    }
                                },
                            )),
                        )
                        .child(
                            button(t, "ping-no", tr("ping-confirm-no")).press(cx.listener(
                                |this, _: &ClickEvent, _, cx| {
                                    this.stats_ui.asking = None;
                                    if this.stats.ping.custom.waiting().is_some() {
                                        this.set_stats(|o| o.ping.custom = Default::default(), cx)
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                ),
        )
    }

    fn server_picker(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        const W: f32 = 250.0;
        let p = &self.stats.ping;
        let current = match p.server.as_str() {
            CUSTOM => tr("ping-custom").to_string(),
            ROUTER => tr("ping-router").to_string(),
            _ => p.name().unwrap_or_default(),
        };
        let button = div()
            .id("ping-servers")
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
            // As the language's menu: this press already closed an open one.
            .capture_any_mouse_down(cx.listener(|this, _, _, _| {
                this.stats_ui.servers_pressed_open = this.stats_ui.servers_open
            }))
            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.stats_ui.servers_open = !this.stats_ui.servers_pressed_open;
                this.stats_ui.places = None;
                cx.notify();
            }))
            .child(line_w(current, W - 38.0).flex_1())
            .child(ico("chevron-down", 12.0, t.muted));
        let picker = div().flex().flex_col().child(button);
        if !self.stats_ui.servers_open {
            return picker;
        }
        let title = |text: SharedString| {
            div()
                .flex_none()
                .px(px(8.0))
                .pt(px(8.0))
                .pb(px(2.0))
                .text_size(px(11.0))
                .text_color(t.faint)
                .child(text)
        };
        let line = |id: String, name: String, after: String, on: bool| {
            div()
                .id(SharedString::from(id))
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
                .child(line_w(name, W - 90.0).flex_1())
                .child(div().flex_none().text_color(t.faint).child(after))
        };
        let choose = |id: &str, name: String, cx: &mut Context<Self>| {
            let server = id.to_string();
            line(format!("ping-{id}"), name, String::new(), p.server == id).pick(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.choose_server(server.clone(), String::new(), cx)
                },
            ))
        };
        let mut menu = div()
            .id("ping-menu")
            .w(px(W))
            .max_h(px(340.0))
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
                this.stats_ui.servers_open = false;
                cx.notify();
            }));
        if let Some((game, places)) = &self.stats_ui.places {
            // A Valve game's places, nearest first.
            menu = menu.child(title(game.name.into()));
            match places {
                None => menu = menu.child(title(tr("ping-loading").into())),
                Some(list) if list.is_empty() => {
                    menu = menu.child(title(tr("ping-no-list").into()));
                }
                Some(list) => {
                    for (place, ms) in list {
                        let server = format!("{}/{}", game.id, place.id);
                        let name = place.name.clone();
                        let ms = ms.map_or_else(|| "–".into(), |ms| format!("{ms} ms"));
                        let on = p.server == server;
                        menu =
                            menu.child(line(format!("ping-{server}"), name.clone(), ms, on).pick(
                                cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.choose_server(server.clone(), name.clone(), cx)
                                }),
                            ));
                    }
                }
            }
        } else {
            menu = menu
                .child(title(tr("ping-internet").into()))
                .children(
                    Self::servers_in(Group::Internet).map(|s| choose(s.id, s.name.into(), cx)),
                )
                .child(choose(ROUTER, tr("ping-router").into(), cx))
                .child(title(tr("ping-games").into()));
            for game in &VALVE_GAMES {
                let on = p.valve().is_some_and(|(g, _)| g.id == game.id);
                menu = menu.child(
                    line(
                        format!("ping-{}", game.id),
                        game.name.into(),
                        "›".into(),
                        on,
                    )
                    .pick(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.list_places(game, cx)),
                    ),
                );
            }
            for (key, name, group) in [
                (None, "Fortnite", Group::Fortnite),
                (None, "Overwatch 2", Group::Overwatch),
                (Some("ping-valorant-region"), "", Group::ValorantRegion),
                (Some("ping-valorant-entry"), "", Group::ValorantEntry),
                (Some("ping-cloud"), "", Group::Cloud),
            ] {
                menu = menu
                    .child(title(key.map_or(name, tr).into()))
                    .children(Self::servers_in(group).map(|s| choose(s.id, s.name.into(), cx)));
            }
            menu = menu.child(title(tr("ping-own").into())).child(choose(
                CUSTOM,
                tr("ping-custom").into(),
                cx,
            ));
        }
        picker.child(
            div().h(px(0.0)).child(
                gpui::deferred(
                    gpui::anchored()
                        .snap_to_window()
                        .child(menu_in("ping-servers-in", menu)),
                )
                .with_priority(2),
            ),
        )
    }

    fn servers_in(group: Group) -> impl Iterator<Item = &'static ping::Server> {
        SERVERS.iter().filter(move |s| s.group == group)
    }

    fn choose_server(&mut self, server: String, place: String, cx: &mut Context<Self>) {
        let ui = &mut self.stats_ui;
        (ui.servers_open, ui.refused, ui.asking) = (false, None, None);
        self.set_stats(
            |o| {
                o.ping.server = server;
                o.ping.place = place;
            },
            cx,
        );
    }

    /// Ask Valve for a game's places, and each of them once for its time.
    fn list_places(&mut self, game: &'static ValveGame, cx: &mut Context<Self>) {
        self.stats_ui.places = Some((game, None));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let list = cx
                .background_executor()
                .spawn(async move { plugged_probe::nearest(plugged_probe::places(game.app)) })
                .await;
            let _ = this.update(cx, |m, cx| {
                if let Some((g, places)) = &mut m.stats_ui.places
                    && g.id == game.id
                {
                    *places = Some(list);
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
