// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the live stats strip looks like (F66): the chosen values as text,
//! meters, columns, bars and graphs, and the details shown while the pointer
//! is over it. Sizes are for 96 dpi and a 48 px taskbar; a lower taskbar
//! makes them smaller. DESIGN.md › Live stats.

use super::canvas::{Canvas, Font};
use plugged_core::Kind;
use plugged_core::stats::{
    BtDevice, Cell, Colours, Entry, Item, LOW_BATTERY, Options, Sample, Show, Tint,
};
use std::collections::{HashMap, VecDeque};

/// How many readings a graph shows.
pub const HISTORY: usize = 30;
/// A "history" shows fewer, as bars.
const BARS: usize = 10;

pub type Graphs = HashMap<Item, VecDeque<f32>>;

/// Everything a picture of the strip depends on.
pub struct Face<'a> {
    pub options: &'a Options,
    pub sample: &'a Sample,
    pub graphs: &'a Graphs,
    pub colours: Colours,
    /// The taskbar's height in pixels, and its dots per inch.
    pub height: i32,
    pub dpi: i32,
    pub gpu: bool,
}

/// The picture, and where the issues are in it (left and right edge).
pub struct Drawn {
    pub canvas: Canvas,
    pub problems: Option<(i32, i32)>,
}

impl Face<'_> {
    /// None: nothing to show.
    pub fn draw(&self) -> Option<Drawn> {
        let o = self.options;
        let px = (i32::from(o.points()) * self.dpi + 36) / 72;
        let mut c = Canvas::new(px, o.sans);
        let gap = self.px(match o.spacing {
            0 => 7.0,
            1 => 12.0,
            _ => 20.0,
        }) as i32;
        let mut problems = None;
        let start = gap / 2;
        let mut x = start;
        for cell in o.cells(self.gpu) {
            let end = match &cell {
                Cell::Stack(rows) => self.stack(&mut c, x, rows),
                Cell::Tall(e) => self.tall(&mut c, x, e),
            };
            if matches!(&cell, Cell::Stack(r) if r.iter().any(|e| e.item == Item::Problems)) {
                problems = Some((x, end));
            }
            // Nothing in it now (no Bluetooth device): no gap either.
            if end > x {
                x = end + gap;
            }
        }
        if x == start {
            return None;
        }
        c.finish(x - gap + start, self.height, None)?;
        Some(Drawn {
            canvas: c,
            problems,
        })
    }

    /// Pixels for a size at 96 dpi on a 48 px taskbar.
    fn px(&self, v: f32) -> f32 {
        let full = 48.0 * self.dpi as f32 / 96.0;
        let low = (self.height as f32 / full).clamp(0.5, 1.0);
        (v * self.dpi as f32 / 96.0 * low).round().max(1.0)
    }

    fn label_colour(&self, e: &Entry) -> u32 {
        match self.options.tint {
            Tint::Labels => self.colours.of(e),
            _ => e.colour.unwrap_or(self.colours.muted),
        }
    }

    fn value_colour(&self, e: &Entry) -> u32 {
        match self.options.tint {
            Tint::Values => self.colours.of(e),
            _ => self.colours.value,
        }
    }

    fn bar_colour(&self, e: &Entry) -> u32 {
        match self.options.tint {
            Tint::None => e.colour.unwrap_or(self.colours.accent),
            _ => self.colours.of(e),
        }
    }

    /// Between a label and its value.
    fn after(&self, label: &str) -> i32 {
        if label.is_empty() {
            0
        } else {
            self.px(6.0) as i32
        }
    }

    /// One or two lines of text, one under the other.
    fn stack(&self, c: &mut Canvas, x: i32, rows: &[&Entry]) -> i32 {
        let o = self.options;
        let label_w = |c: &Canvas, e: &Entry| {
            let l = e.label();
            c.width(Font::Text, l) + self.after(l)
        };
        let widest = |c: &Canvas, e: &Entry| {
            c.width(Font::Text, &o.widest(e.item))
                .max(c.width(Font::Text, &o.text(e.item, self.sample)))
        };
        // Values start below each other, whatever their labels' lengths.
        let most = |f: &dyn Fn(&Entry) -> i32| rows.iter().map(|e| f(e)).max().unwrap_or(0);
        let labels = most(&|e| label_w(c, e));
        let w = labels + most(&|e| widest(c, e));
        // Large text on a low taskbar: rows move closer, never outside it.
        let n = rows.len().max(if o.one_row { 1 } else { 2 }) as i32;
        let full = c.line(Font::Text);
        // A little closer than lines of prose: the two read as a pair.
        let line = (full * 9 / 10).min(self.height / n);
        // A lone value sits in the first row's place, as its neighbours do.
        let top = ((self.height - (n - 1) * line - full) / 2).max(0);
        for (i, e) in rows.iter().enumerate() {
            let y = top + i as i32 * line;
            c.text(Font::Text, x, y, e.label(), self.label_colour(e));
            let value = o.text(e.item, self.sample);
            let at = if o.right {
                x + w - c.width(Font::Text, &value)
            } else {
                x + labels
            };
            let colour = match self.sample.problems {
                Some(n) if n > 0 && e.item == Item::Problems => self.colours.low,
                _ => self.value_colour(e),
            };
            c.text(Font::Text, at, y, &value, colour);
        }
        x + w
    }

    fn tall(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        match (e.item, e.show) {
            (Item::Bluetooth, show) => self.bluetooth(c, x, show == Show::Meter),
            (Item::Arrived, _) => self.arrived(c, x),
            (_, Show::Meter) => self.meter(c, x, e),
            (_, Show::Bar) => self.bar(c, x, e),
            (_, Show::Column) => {
                let (w, h) = (self.px(5.0), self.px(30.0));
                self.upright(c, x as f32, w, h, e);
                self.beside(c, x + w as i32, e)
            }
            (_, Show::Line) => {
                let end = self.line(c, x, e);
                self.beside(c, end, e)
            }
            (_, Show::History) => {
                let end = self.history(c, x, e);
                self.beside(c, end, e)
            }
            (_, Show::Text) => self.stack(c, x, &[e]),
        }
    }

    /// An upright bar in the middle of the taskbar's height.
    fn upright(&self, c: &mut Canvas, x: f32, w: f32, h: f32, e: &Entry) {
        let top = ((self.height as f32 - h) / 2.0).round();
        self.fill(c, [x, top, w, h], e);
    }

    /// The track, and the part of it that's used.
    fn fill(&self, c: &mut Canvas, [x, y, w, h]: [f32; 4], e: &Entry) {
        let r = self.px(2.0).min(w / 2.0);
        c.rect([x, y, w, h, r], self.colours.track);
        if let Some(part) = self.sample.part(e.item) {
            let full = h * part;
            c.rect(
                [x, y + h - full, w, full, r.min(full / 2.0)],
                self.bar_colour(e),
            );
        }
    }

    /// The label over the value, right of a drawing. Nothing without a label.
    fn beside(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        let o = self.options;
        if e.label().is_empty() {
            return x;
        }
        let x = x + self.px(6.0) as i32;
        let (small, text) = (c.line(Font::Small), c.line(Font::Text));
        let top = ((self.height - small - text) / 2).max(0);
        let label = e.label().trim_end_matches(':');
        c.text(Font::Small, x, top, label, self.label_colour(e));
        let value = o.text(e.item, self.sample);
        let y = (top + small).min(self.height - text);
        c.text(Font::Text, x, y, &value, self.value_colour(e));
        x + c
            .width(Font::Small, label)
            .max(c.width(Font::Text, &o.widest(e.item)))
    }

    /// Label and value with a flat bar under them.
    fn meter(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        let o = self.options;
        let label = e.label().trim_end_matches(':');
        let value = o.text(e.item, self.sample);
        let w = (self.px(60.0) as i32).max(
            c.width(Font::Text, label)
                + self.px(8.0) as i32
                + c.width(Font::Text, &o.widest(e.item)),
        );
        let (bar, space) = (self.px(4.0), self.px(4.0));
        let line = c.line(Font::Text);
        let top = ((self.height - line) as f32 - bar - space) / 2.0;
        let y = top.max(0.0) as i32;
        c.text(Font::Text, x, y, label, self.label_colour(e));
        let at = x + w - c.width(Font::Text, &value);
        c.text(Font::Text, at, y, &value, self.value_colour(e));
        let track = [
            x as f32,
            (y + line) as f32 + space,
            w as f32,
            bar,
            bar / 2.0,
        ];
        c.rect(track, self.colours.track);
        if let Some(part) = self.sample.part(e.item) {
            let [x, y, w, h, r] = track;
            c.rect([x, y, (w * part).max(h), h, r], self.bar_colour(e));
        }
        x + w
    }

    /// A bar over its label, without the value.
    fn bar(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        let label = e.label().trim_end_matches(':');
        let text = c.width(Font::Small, label);
        let (bar, h, space) = (self.px(12.0), self.px(24.0), self.px(2.0));
        let w = text.max(bar as i32);
        let line = c.line(Font::Small);
        let h = h.min(self.height as f32 - line as f32 - space);
        let top = ((self.height as f32 - h - space - line as f32) / 2.0).round();
        self.fill(
            c,
            [(x as f32 + (w as f32 - bar) / 2.0).round(), top, bar, h],
            e,
        );
        let y = (top + h + space) as i32;
        c.text(
            Font::Small,
            x + (w - text) / 2,
            y,
            label,
            self.label_colour(e),
        );
        x + w
    }

    /// The last readings, 0 to 1. Speeds and times have no full end: the
    /// highest one shown is.
    fn readings(&self, e: &Entry, most: usize) -> Vec<f32> {
        let Some(g) = self.graphs.get(&e.item) else {
            return Vec::new();
        };
        let last: Vec<f32> = g
            .iter()
            .skip(g.len().saturating_sub(most))
            .copied()
            .collect();
        if self.sample.part(e.item).is_some() {
            return last;
        }
        let top = last.iter().copied().fold(0.0, f32::max);
        last.iter()
            .map(|v| if top > 0.0 { v / top } else { 0.0 })
            .collect()
    }

    fn line(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        let (w, h) = (self.px(60.0), self.px(26.0));
        let top = (self.height as f32 - h) / 2.0;
        let step = w / (HISTORY - 1) as f32;
        let v = self.readings(e, HISTORY);
        // The newest at the right end, also before there are enough.
        let from = x as f32 + w - step * v.len().saturating_sub(1) as f32;
        let base = [x as f32, top + h, w, self.px(1.0), 0.0];
        c.rect(base, self.colours.track);
        let points = v
            .iter()
            .enumerate()
            .map(|(i, v)| (from + i as f32 * step, top + h - 1.0 - v * (h - 2.0)))
            .collect();
        c.polyline(points, self.px(1.0) * 1.5, self.bar_colour(e));
        x + w as i32
    }

    fn history(&self, c: &mut Canvas, x: i32, e: &Entry) -> i32 {
        let (bar, space, h) = (self.px(3.0), self.px(1.5), self.px(28.0));
        let top = ((self.height as f32 - h) / 2.0).round();
        let v = self.readings(e, BARS);
        for i in 0..BARS {
            let at = x as f32 + i as f32 * (bar + space);
            let reading = (i + v.len()).checked_sub(BARS).map(|n| v[n]);
            // Never nothing: an empty place keeps a short stub.
            let part = (h * reading.unwrap_or(0.0)).max(self.px(2.0));
            let colour = if reading.is_some() {
                self.bar_colour(e)
            } else {
                self.colours.track
            };
            c.rect([at, top + h - part, bar, part, 1.0], colour);
        }
        x + (BARS as f32 * (bar + space) - space) as i32
    }

    /// Connected devices: an icon, the name if wanted, and the battery.
    fn bluetooth(&self, c: &mut Canvas, x: i32, drawn: bool) -> i32 {
        /// The strip has to fit the taskbar.
        const MOST: usize = 6;
        let rows = if self.options.one_row { 1 } else { 2 };
        let line = c.line(Font::Text).min(self.height / rows as i32);
        let devices = &self.sample.bluetooth;
        let devices = &devices[..devices.len().min(MOST)];
        let mut x = x;
        for (n, column) in devices.chunks(rows).enumerate() {
            if n > 0 {
                x += self.px(12.0) as i32;
            }
            let top = (self.height - line * column.len() as i32) / 2;
            let names: Vec<String> = column
                .iter()
                .map(|d| c.fit(Font::Text, &d.name, self.px(124.0) as i32))
                .collect();
            let name_w = if self.options.names {
                let w = names.iter().map(|n| c.width(Font::Text, n)).max();
                w.unwrap_or(0) + self.px(8.0) as i32
            } else {
                0
            };
            let icon_w = c.line(Font::Icon) + self.px(5.0) as i32;
            let mut end = x;
            for (i, (d, name)) in column.iter().zip(&names).enumerate() {
                let y = top + i as i32 * line;
                let icon_y = y + (line - c.line(Font::Icon)) / 2;
                c.text(Font::Icon, x, icon_y, icon(d.kind), self.colours.muted);
                if self.options.names {
                    c.text(Font::Text, x + icon_w, y, name, self.colours.value);
                }
                let at = x + icon_w + name_w;
                end = end.max(self.battery(c, at, y, line, d, drawn));
            }
            x = end;
        }
        x
    }

    fn battery(&self, c: &mut Canvas, x: i32, y: i32, line: i32, d: &BtDevice, drawn: bool) -> i32 {
        let Some(level) = d.battery else {
            // Connected; Windows doesn't know the battery.
            return c.text(Font::Text, x, y, "●", self.colours.accent);
        };
        let low = level <= LOW_BATTERY;
        let mut x = x;
        if drawn {
            let (w, h, edge) = (self.px(20.0), self.px(9.0), self.px(1.0));
            let top = (y as f32 + (line as f32 - h) / 2.0).round();
            let (left, r) = (x as f32, self.px(2.0));
            c.rect([left, top, w, h, r], self.colours.muted);
            let hole = [
                left + edge,
                top + edge,
                w - 2.0 * edge,
                h - 2.0 * edge,
                r - edge,
            ];
            c.rect(hole, self.colours.track);
            let full = (hole[2] * f32::from(level) / 100.0).max(edge);
            let colour = if low {
                self.colours.low
            } else {
                self.colours.value
            };
            c.rect(
                [hole[0], hole[1], full, hole[3], hole[4].min(full / 2.0)],
                colour,
            );
            x += (w + self.px(5.0)) as i32;
        }
        let unit = if self.options.units { "%" } else { "" };
        let colour = if low {
            self.colours.low
        } else {
            self.colours.value
        };
        let end = c.text(Font::Text, x, y, &format!("{level}{unit}"), colour);
        end.max(x + c.width(Font::Text, &format!("100{unit}")))
    }

    /// What was just connected, for as long as the strip has it.
    fn arrived(&self, c: &mut Canvas, x: i32) -> i32 {
        let Some(text) = &self.sample.arrived else {
            return x;
        };
        let text = c.fit(Font::Text, text, self.px(200.0) as i32);
        let y = (self.height - c.line(Font::Text)) / 2;
        let x = c.text(
            Font::Icon,
            x,
            (self.height - c.line(Font::Icon)) / 2,
            PLUG,
            self.colours.accent,
        );
        c.text(
            Font::Text,
            x + self.px(5.0) as i32,
            y,
            &text,
            self.colours.value,
        )
    }
}

// Segoe MDL2 Assets, which Windows 10 and 11 have.
const PLUG: &str = "\u{E88E}";

fn icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Gamepad => "\u{E7FC}",
        Kind::Speaker | Kind::SoundCard => "\u{E7F5}",
        Kind::Headphones | Kind::Earbuds => "\u{E7F6}",
        Kind::Microphone => "\u{E720}",
        Kind::Keyboard => "\u{E765}",
        Kind::Mouse => "\u{E962}",
        Kind::Phone => "\u{E8EA}",
        _ => "\u{E702}",
    }
}

/// The details as a card: a name and a value a line.
pub fn card(lines: &[(String, String)], colours: Colours, dpi: i32) -> Option<Canvas> {
    let px = |v: i32| v * dpi / 96;
    let mut c = Canvas::new(px(12), true);
    let most = px(260);
    let lines: Vec<(String, String)> = lines
        .iter()
        .map(|(a, b)| (c.fit(Font::Text, a, most), c.fit(Font::Text, b, most)))
        .collect();
    let w = |c: &Canvas, pick: fn(&(String, String)) -> &String| {
        let all = lines.iter().map(|l| c.width(Font::Text, pick(l)));
        all.max().unwrap_or(0)
    };
    let (names, values) = (w(&c, |l| &l.0), w(&c, |l| &l.1));
    let (pad, line) = (px(12), c.line(Font::Text) + px(3));
    for (i, (name, value)) in lines.iter().enumerate() {
        let y = px(9) + i as i32 * line;
        c.text(Font::Text, pad, y, name, colours.muted);
        c.text(Font::Text, pad + names + px(18), y, value, colours.value);
    }
    let size = (
        pad * 2 + names + px(18) + values,
        px(18) + lines.len() as i32 * line - px(3),
    );
    c.finish(size.0, size.1, Some((colours.card, px(8) as f32)))?;
    Some(c)
}

/// Made-up values, for a picture of a preset.
fn sample() -> Sample {
    let bt = |name: &str, kind, battery| BtDevice {
        name: name.into(),
        kind,
        battery,
    };
    Sample {
        upload: Some(1.5e6),
        download: Some(4.1e4),
        cpu: Some(17),
        memory: Some(52),
        gpu: Some(55),
        gpu_memory: Some(78),
        cpu_temp: Some(76),
        gpu_temp: Some(60),
        problems: Some(2),
        ping: Some(45),
        bluetooth: vec![
            bt("Xbox Controller", Kind::Gamepad, Some(82)),
            bt("EDIFIER R33BT", Kind::Speaker, None),
            bt("Buds", Kind::Earbuds, Some(18)),
        ],
        ..Default::default()
    }
}

/// What a preset looks like on a taskbar of this colour: width, height and
/// opaque BGRA pixels. For Settings; nothing is read.
pub fn preview(
    o: &Options,
    colours: Colours,
    ground: u32,
    dpi: i32,
) -> Option<(u32, u32, Vec<u8>)> {
    let wave = |n: usize| {
        (0..HISTORY)
            .map(|v| ((v * n % 17) as f32 + 3.0) / 20.0)
            .collect()
    };
    let graphs = Item::ALL.iter().enumerate().map(|(n, i)| (*i, wave(n + 3)));
    let drawn = Face {
        options: o,
        sample: &sample(),
        graphs: &graphs.collect(),
        colours,
        height: 48 * dpi / 96,
        dpi,
        gpu: true,
    }
    .draw()?;
    let (w, h, pixels) = drawn.canvas.pixels();
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for p in pixels {
        let part = |s: u32| {
            let under = ((ground >> s) & 0xff) * (255 - (p >> 24)) / 255;
            (((p >> s) & 0xff) + under).min(255) as u8
        };
        out.extend([part(0), part(8), part(16), 255]);
    }
    Some((w as u32, h as u32, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::stats::{Preset, SIZES};

    pub fn colours() -> Colours {
        Colours {
            items: [0xf7cd45; Item::ALL.len()],
            muted: 0xa3a6ae,
            value: 0xffffff,
            accent: 0x7aa2f7,
            track: 0x34353d,
            low: 0xe5a445,
            card: 0x2a2a31,
        }
    }

    fn draw(o: &Options, s: &Sample, height: i32, dpi: i32) -> Option<(i32, i32)> {
        let g = Item::ALL.map(|i| (i, (0..30).map(|v| v as f32 / 30.0).collect()));
        Face {
            options: o,
            sample: s,
            graphs: &g.into_iter().collect(),
            colours: colours(),
            height,
            dpi,
            gpu: true,
        }
        .draw()
        .map(|d| (d.canvas.size.cx, d.canvas.size.cy))
    }

    /// Every preset, at every text size, on a normal and a low taskbar.
    #[test]
    fn draws_every_preset() {
        for p in Preset::ALL {
            for size in SIZES {
                for (height, dpi) in [(48, 96), (30, 96), (72, 144)] {
                    let o = Options {
                        size,
                        ..Options::default().with(p)
                    };
                    let (w, h) = draw(&o, &sample(), height, dpi).unwrap();
                    assert!(h == height && w > 30 && w < 900, "{p:?} {size}: {w}×{h}");
                }
            }
        }
    }

    #[test]
    fn draws_every_item_every_way() {
        for item in Item::ALL {
            for show in Show::ALL {
                for s in [sample(), Sample::default()] {
                    let o = Options {
                        items: vec![Entry::new(item, show)],
                        ..Default::default()
                    };
                    // Nothing to show is fine; a panic isn't.
                    let _ = draw(&o, &s, 48, 96);
                }
            }
        }
    }

    #[test]
    fn nothing_moves_as_numbers_change() {
        let o = Options::default();
        let low = Sample {
            cpu: Some(3),
            upload: Some(9.0),
            ..sample()
        };
        assert_eq!(draw(&o, &sample(), 48, 96), draw(&o, &low, 48, 96));
    }

    #[test]
    fn no_device_no_place() {
        let o = Options {
            items: vec![Entry::new(Item::Bluetooth, Show::Text)],
            ..Default::default()
        };
        assert_eq!(draw(&o, &Sample::default(), 48, 96), None);
    }

    /// Every preset as a picture, to look at: PLUGGED_FACES names a folder.
    /// `cargo test -p plugged-probe faces -- --ignored`.
    #[test]
    #[ignore]
    fn faces() {
        let folder = std::path::PathBuf::from(std::env::var_os("PLUGGED_FACES").unwrap());
        for (i, p) in Preset::ALL.iter().enumerate() {
            let o = Options::default().with(*p);
            let (w, h, pixels) = preview(&o, colours(), 0x16141c, 144).unwrap();
            let mut f = format!("P6 {w} {h} 255\n").into_bytes();
            pixels.chunks(4).for_each(|p| f.extend([p[2], p[1], p[0]]));
            std::fs::write(folder.join(format!("{:02}-{p:?}.ppm", i + 1)), f).unwrap();
        }
    }
}
