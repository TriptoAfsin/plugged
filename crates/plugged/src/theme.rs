// SPDX-License-Identifier: AGPL-3.0-or-later

//! Colour and depth tokens from DESIGN.md. The only place colours are
//! written (AGENTS.md §2 rule 5).

use gpui::{BoxShadow, Hsla, point, px, rgb, rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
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
    pub ok: Hsla,
    pub ok_bg: Hsla,
    pub warn: Hsla,
    pub warn_bg: Hsla,
    pub bad: Hsla,
    pub bad_bg: Hsla,
    pub neutral_bg: Hsla,
    pub lane_off: Hsla,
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
            ok: rgb(0x4cc38a).into(),
            ok_bg: rgba(0x4cc38a21).into(),
            warn: rgb(0xe6b450).into(),
            warn_bg: rgba(0xe6b45021).into(),
            bad: rgb(0xf07a7a).into(),
            bad_bg: rgba(0xf07a7a21).into(),
            neutral_bg: rgb(0x25262c).into(),
            lane_off: rgb(0x2a2b31).into(),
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
            ok: rgb(0x1a7f4e).into(),
            ok_bg: rgb(0xe5f4ec).into(),
            warn: rgb(0x8f5b00).into(),
            warn_bg: rgb(0xfff2d9).into(),
            bad: rgb(0xc12f2f).into(),
            bad_bg: rgb(0xfde9e9).into(),
            neutral_bg: rgb(0xeef0f3).into(),
            lane_off: rgb(0xe6e8ec).into(),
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
