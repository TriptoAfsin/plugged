// SPDX-License-Identifier: AGPL-3.0-or-later

//! Colour and depth tokens from DESIGN.md. The only place colours are
//! written (AGENTS.md §2 rule 5).

use gpui::{BoxShadow, Hsla, point, px, rgb, rgba};
use plugged_core::i18n::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

/// The accent colour (Settings › Appearance). It tints selection, focus,
/// links and toggled controls; status colours (ok, warn, bad) and the
/// Board view's CPU lanes keep their meaning and don't change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Blue,
    Violet,
    Emerald,
    Orange,
    Pink,
    Graphite,
}

impl Accent {
    pub const ALL: [Accent; 6] = [
        Accent::Blue,
        Accent::Violet,
        Accent::Emerald,
        Accent::Orange,
        Accent::Pink,
        Accent::Graphite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Accent::Blue => tr("blue"),
            Accent::Violet => tr("violet"),
            Accent::Emerald => tr("emerald"),
            Accent::Orange => tr("orange"),
            Accent::Pink => tr("pink"),
            Accent::Graphite => tr("graphite"),
        }
    }

    /// How settings.json stores it.
    pub fn key(self) -> &'static str {
        match self {
            Accent::Blue => "blue",
            Accent::Violet => "violet",
            Accent::Emerald => "emerald",
            Accent::Orange => "orange",
            Accent::Pink => "pink",
            Accent::Graphite => "graphite",
        }
    }

    pub fn from_key(s: &str) -> Accent {
        Accent::ALL
            .into_iter()
            .find(|a| a.key() == s)
            .unwrap_or_default()
    }

    /// The colour in each mode: light enough on dark, dark enough on light
    /// for text (4.5:1 on `bg`, DESIGN.md › Colour).
    fn rgb(self, mode: Mode) -> u32 {
        match (self, mode) {
            (Accent::Blue, Mode::Dark) => 0x7aa2f7,
            (Accent::Blue, Mode::Light) => 0x2456c9,
            (Accent::Violet, Mode::Dark) => 0xa78bfa,
            (Accent::Violet, Mode::Light) => 0x6d3fd6,
            (Accent::Emerald, Mode::Dark) => 0x34d399,
            (Accent::Emerald, Mode::Light) => 0x0b7a55,
            (Accent::Orange, Mode::Dark) => 0xfb923c,
            (Accent::Orange, Mode::Light) => 0xb8420c,
            (Accent::Pink, Mode::Dark) => 0xf472b6,
            (Accent::Pink, Mode::Light) => 0xbe185d,
            (Accent::Graphite, Mode::Dark) => 0xc0c4cc,
            (Accent::Graphite, Mode::Light) => 0x3f444d,
        }
    }

    /// A swatch for the Appearance picker.
    pub fn swatch(self, mode: Mode) -> Hsla {
        rgb(self.rgb(mode)).into()
    }
}

/// The live stats strip's colours (F66) on a dark or a light taskbar, which
/// follows Windows' own setting, not Plugged's theme. A colour for each item,
/// bright on dark and deep on light.
#[cfg(windows)]
pub fn stats_colours(mode: Mode) -> plugged_core::stats::Colours {
    use plugged_core::stats::{Colours, Item};
    let pick = |i: Item| match (mode, i) {
        (Mode::Dark, Item::Upload) => 0xf7cd45,
        (Mode::Dark, Item::Download) => 0xc5ef4d,
        (Mode::Dark, Item::Network | Item::Arrived) => 0x7aa2f7,
        (Mode::Dark, Item::Cpu) => 0xb3cafd,
        (Mode::Dark, Item::CpuTemp | Item::Bluetooth) => 0xa0c0ff,
        (Mode::Dark, Item::Memory) => 0xd4adfb,
        (Mode::Dark, Item::Gpu) => 0xffcede,
        (Mode::Dark, Item::GpuTemp | Item::GpuMemory) => 0xfedbcc,
        (Mode::Dark, Item::Disk | Item::DriveTemp | Item::FreeSpace) => 0x9be3d0,
        (Mode::Dark, Item::Problems) => 0xe5a445,
        (Mode::Dark, Item::Ping) => 0x8fe3a0,
        (Mode::Light, Item::Upload) => 0x7a5600,
        (Mode::Light, Item::Download) => 0x3f6b00,
        (Mode::Light, Item::Network | Item::Arrived | Item::Cpu) => 0x2456c9,
        (Mode::Light, Item::CpuTemp | Item::Bluetooth) => 0x1f5fa8,
        (Mode::Light, Item::Memory) => 0x6b3fc8,
        (Mode::Light, Item::Gpu) => 0xa82a5c,
        (Mode::Light, Item::GpuTemp | Item::GpuMemory) => 0x9a4a12,
        (Mode::Light, Item::Disk | Item::DriveTemp | Item::FreeSpace) => 0x0f6b5c,
        (Mode::Light, Item::Problems) => 0x8a5200,
        (Mode::Light, Item::Ping) => 0x1d6b35,
    };
    let items = Item::ALL.map(pick);
    match mode {
        Mode::Dark => Colours {
            items,
            muted: 0xa3a6ae,
            value: 0xffffff,
            accent: 0x7aa2f7,
            track: 0x34353d,
            low: 0xe5a445,
            card: 0x2a2a31,
        },
        Mode::Light => Colours {
            items,
            muted: 0x4a4d57,
            value: 0x17181c,
            accent: 0x2456c9,
            track: 0xc3c6cf,
            low: 0xa84300,
            card: 0xf7f8fa,
        },
    }
}

/// What stands for the taskbar behind a preset's picture in Settings.
#[cfg(windows)]
pub fn taskbar(mode: Mode) -> u32 {
    match mode {
        Mode::Dark => 0x16141c,
        Mode::Light => 0xe9eaef,
    }
}

/// A colour the user gave a live stats item.
#[cfg(windows)]
pub fn own_colour(c: u32) -> Hsla {
    rgb(c).into()
}

/// A coloured dot before a tray menu line. Native menus follow the
/// system's theme, not Plugged's, so these are mid tones that read on both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dot {
    /// The MCP server is running; a device connected recently.
    Green,
    /// A broken device (bad).
    Red,
    /// Slower or worse than it should be (warn).
    Amber,
    /// A Bluetooth device.
    Blue,
}

impl Dot {
    /// RGBA, for drawing the dot as a small image.
    pub fn rgba(self) -> [u8; 4] {
        match self {
            Dot::Green => [0x2e, 0xa6, 0x6b, 0xff],
            Dot::Red => [0xe5, 0x48, 0x4d, 0xff],
            Dot::Amber => [0xe2, 0xa3, 0x36, 0xff],
            Dot::Blue => [0x4c, 0x8d, 0xf6, 0xff],
        }
    }

    /// The grey tray menu icons are drawn in: native menus follow the
    /// system's theme, so a mid tone that reads on light and dark.
    pub const ICON_STROKE: &'static str = "#6b6f78";

    /// A `size` × `size` RGBA image: the dot, centred, soft-edged.
    pub fn image(self, size: u32) -> Vec<u8> {
        let [r, g, b, _] = self.rgba();
        let c = size as f32 / 2.0;
        let radius = size as f32 * 0.3;
        let mut px = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
                let a = (radius + 0.5 - d).clamp(0.0, 1.0);
                px.extend_from_slice(&[r, g, b, (a * 255.0) as u8]);
            }
        }
        px
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: Mode,
    pub bg: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub well: Hsla,
    pub line: Hsla,
    pub hover: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub accent: Hsla,
    pub sel_bg: Hsla,
    pub sel_ring: Hsla,
    /// Dropdown menus: a surface a step above `raised`, with a hairline
    /// edge, so a menu stands off the window it opens over.
    pub menu: Hsla,
    pub menu_edge: Hsla,
    pub ok: Hsla,
    pub ok_bg: Hsla,
    pub warn: Hsla,
    pub warn_bg: Hsla,
    pub bad: Hsla,
    pub bad_bg: Hsla,
    pub neutral_bg: Hsla,
    pub lane_off: Hsla,
    /// A scrollbar's thumb, and the same while pointed at or dragged.
    pub thumb: Hsla,
    pub thumb_hot: Hsla,
    /// Lanes and traces from the CPU, and from the chipset (Board view).
    pub lane_cpu: Hsla,
    pub lane_chip: Hsla,
    /// Behind a dialog (About).
    pub scrim: Hsla,
    pub close_hover: Hsla,
    /// A card or tile under the pointer: a step brighter than `raised`.
    pub card_hover: Hsla,
    /// The outline of a hovered card or tile.
    pub hover_ring: Hsla,
    /// A device row under the pointer (stronger than `hover`).
    pub row_hover: Hsla,
    /// No colour: keeps a border's space without drawing it.
    pub none: Hsla,
}

impl Theme {
    pub fn dark() -> Self {
        Theme {
            mode: Mode::Dark,
            bg: rgb(0x131418).into(),
            panel: rgb(0x101114).into(),
            raised: rgb(0x1c1d22).into(),
            well: rgb(0x0d0e11).into(),
            line: rgb(0x25262c).into(),
            hover: rgb(0x1a1b20).into(),
            text: rgb(0xe9eaee).into(),
            muted: rgb(0xa3a6ae).into(),
            faint: rgb(0x868993).into(),
            accent: rgb(0x7aa2f7).into(),
            sel_bg: rgba(0x7aa2f724).into(),
            sel_ring: rgba(0x7aa2f773).into(),
            menu: rgb(0x25262d).into(),
            menu_edge: rgba(0xffffff24).into(),
            ok: rgb(0x4cc38a).into(),
            ok_bg: rgba(0x4cc38a21).into(),
            warn: rgb(0xe6b450).into(),
            warn_bg: rgba(0xe6b45021).into(),
            bad: rgb(0xf07a7a).into(),
            bad_bg: rgba(0xf07a7a21).into(),
            neutral_bg: rgb(0x25262c).into(),
            lane_off: rgb(0x2a2b31).into(),
            thumb: rgb(0x62656f).into(),
            thumb_hot: rgb(0x868993).into(),
            lane_cpu: rgb(0x7aa2f7).into(),
            lane_chip: rgb(0xb49cf2).into(),
            scrim: rgba(0x0000008c).into(),
            close_hover: rgb(0xc42b1c).into(),
            card_hover: rgb(0x23242a).into(),
            hover_ring: rgba(0x7aa2f773).into(),
            row_hover: rgb(0x2b2c34).into(),
            none: rgba(0x00000000).into(),
        }
    }

    pub fn light() -> Self {
        Theme {
            mode: Mode::Light,
            bg: rgb(0xffffff).into(),
            panel: rgb(0xf7f8fa).into(),
            raised: rgb(0xffffff).into(),
            well: rgb(0xf0f1f4).into(),
            line: rgb(0xe7e8ec).into(),
            hover: rgb(0xf3f4f6).into(),
            text: rgb(0x17181c).into(),
            muted: rgb(0x50535c).into(),
            faint: rgb(0x686b74).into(),
            accent: rgb(0x2456c9).into(),
            sel_bg: rgba(0x2456c914).into(),
            sel_ring: rgba(0x2456c959).into(),
            menu: rgb(0xffffff).into(),
            menu_edge: rgba(0x1414282e).into(),
            ok: rgb(0x1a7f4e).into(),
            ok_bg: rgb(0xe5f4ec).into(),
            warn: rgb(0x8f5b00).into(),
            warn_bg: rgb(0xfff2d9).into(),
            bad: rgb(0xc12f2f).into(),
            bad_bg: rgb(0xfde9e9).into(),
            neutral_bg: rgb(0xeef0f3).into(),
            lane_off: rgb(0xe6e8ec).into(),
            thumb: rgb(0x8d909a).into(),
            thumb_hot: rgb(0x686b74).into(),
            lane_cpu: rgb(0x2456c9).into(),
            lane_chip: rgb(0x6b4fc8).into(),
            scrim: rgba(0x14142840).into(),
            close_hover: rgb(0xc42b1c).into(),
            card_hover: rgb(0xfbfcfe).into(),
            hover_ring: rgba(0x2456c966).into(),
            row_hover: rgb(0xe9ecf3).into(),
            none: rgba(0x00000000).into(),
        }
    }

    /// This theme with another accent: the accent and the selection, ring
    /// and hover tints made from it, at the same strengths as Blue's.
    pub fn with_accent(mut self, a: Accent) -> Self {
        let c = a.rgb(self.mode) << 8;
        let (sel, ring, hover) = match self.mode {
            Mode::Dark => (0x24, 0x73, 0x73),
            Mode::Light => (0x14, 0x59, 0x66),
        };
        self.accent = rgb(c >> 8).into();
        self.sel_bg = rgba(c | sel).into();
        self.sel_ring = rgba(c | ring).into();
        self.hover_ring = rgba(c | hover).into();
        self
    }

    fn shadow(&self, layers: &[(u32, f32, f32, f32)]) -> Vec<BoxShadow> {
        layers
            .iter()
            .map(|&(c, y, blur, spread)| BoxShadow {
                color: rgba(c).into(),
                offset: point(px(0.0), px(y)),
                blur_radius: px(blur),
                spread_radius: px(spread),
            })
            .collect()
    }

    /// Raised controls and cards. GPUI has no inset shadows, so DESIGN.md's
    /// top highlight is left out.
    pub fn elev(&self) -> Vec<BoxShadow> {
        match self.mode {
            Mode::Dark => self.shadow(&[(0x0000008c, 0.0, 0.0, 1.0), (0x0000004d, 2.0, 6.0, 0.0)]),
            Mode::Light => self.shadow(&[
                (0x14142814, 0.0, 0.0, 1.0),
                (0x14142812, 1.0, 2.0, 0.0),
                (0x1414280a, 2.0, 6.0, 0.0),
            ]),
        }
    }

    /// Menus and popovers.
    pub fn float(&self) -> Vec<BoxShadow> {
        match self.mode {
            Mode::Dark => self.shadow(&[(0x00000099, 0.0, 0.0, 1.0), (0x00000066, 8.0, 20.0, 0.0)]),
            Mode::Light => {
                self.shadow(&[(0x14142814, 0.0, 0.0, 1.0), (0x14142814, 4.0, 12.0, 0.0)])
            }
        }
    }
}
