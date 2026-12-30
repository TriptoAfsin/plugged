// SPDX-License-Identifier: AGPL-3.0-or-later

//! What every view shares: the Animations switch, keyboard focus and row
//! heights (DESIGN.md › Motion, Keyboard, Density). They're read deep in
//! helpers, so the frame being drawn sets them here once (`Frame::begin`).

use crate::theme::Theme;
use gpui::{
    Animation, AnimationExt, AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, FocusHandle,
    Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, point, px,
};
use std::cell::RefCell;
use std::time::Duration;

/// Settings › Appearance › Density (F62).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    Dense,
    #[default]
    Compact,
    Standard,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Dense, Density::Compact, Density::Standard];

    /// As remembered: compact, the default, isn't written.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Density::Dense => Some("dense"),
            Density::Compact => None,
            Density::Standard => Some("standard"),
        }
    }

    pub fn from_key(k: Option<&str>) -> Density {
        match k {
            Some("dense") => Density::Dense,
            Some("standard") => Density::Standard,
            _ => Density::Compact,
        }
    }

    /// Table and tree rows.
    pub fn row(self) -> f32 {
        [26.0, 30.0, 36.0][self as usize]
    }

    /// A device's line on a card.
    pub fn card_line(self) -> f32 {
        [24.0, 28.0, 32.0][self as usize]
    }

    /// The title bar. macOS' own window buttons need theirs as it is.
    pub fn title_bar(self) -> f32 {
        if cfg!(target_os = "macos") {
            42.0
        } else {
            [38.0, 42.0, 48.0][self as usize]
        }
    }
}

/// What the frame being drawn needs to know.
#[derive(Clone, Default)]
struct Frame {
    motion: bool,
    density: Density,
    /// Controls can be reached with Tab. Off behind an open sheet or menu.
    tabs: bool,
    /// Tab was used last: show where the focus is. A click hides it.
    ring: Option<Hsla>,
    /// Where the focus goes when a control is clicked, not tabbed to.
    home: Option<FocusHandle>,
}

thread_local! {
    static FRAME: RefCell<Frame> = RefCell::default();
}

/// Start a frame.
pub fn begin(motion: bool, density: Density, ring: bool, t: &Theme, home: &FocusHandle) {
    FRAME.with(|f| {
        *f.borrow_mut() = Frame {
            motion,
            density,
            tabs: true,
            ring: ring.then_some(t.accent),
            home: Some(home.clone()),
        }
    });
}

/// Whether Tab reaches the controls made from here on.
pub fn set_tabs(on: bool) {
    FRAME.with(|f| f.borrow_mut().tabs = on);
}

pub fn density() -> Density {
    FRAME.with(|f| f.borrow().density)
}

pub fn motion() -> bool {
    FRAME.with(|f| f.borrow().motion)
}

/// `with_animation` that respects Settings › Appearance › Animations: with
/// it off, the element is drawn as it ends up, at once.
pub trait Moves: IntoElement + Sized + 'static {
    fn moves(
        self,
        id: impl Into<ElementId>,
        how: Animation,
        f: impl Fn(Self, f32) -> Self + 'static,
    ) -> AnyElement {
        if motion() {
            self.with_animation(id, how, f).into_any_element()
        } else {
            f(self, 1.0).into_any_element()
        }
    }
}

impl<E: IntoElement + 'static> Moves for E {}

/// DESIGN.md › Motion: a short ease-out, so things settle rather than slide.
pub fn settle(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).with_easing(gpui::ease_out_quint())
}

/// A menu or popover coming in: a 120 ms fade and 4 px slide.
pub fn menu_in(id: &'static str, menu: impl IntoElement) -> AnyElement {
    div().relative().child(menu).moves(id, settle(120), |e, d| {
        e.opacity(d).top(px(-4.0 * (1.0 - d)))
    })
}

/// Controls that work from the keyboard as well: Tab reaches them, Enter and
/// Space press them, and a ring shows which one has the focus.
pub trait Press: Sized {
    /// A button, tab or switch.
    fn press(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    /// A row of an open menu: Tab reaches it while what's behind is out of
    /// reach.
    fn pick(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl Press for Stateful<Div> {
    fn press(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let tabs = FRAME.with(|f| f.borrow().tabs);
        reach(self, tabs).on_click(f)
    }

    fn pick(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        reach(self, true).on_click(f)
    }
}

fn reach(el: Stateful<Div>, tabs: bool) -> Stateful<Div> {
    let (ring, home) = FRAME.with(|f| {
        let f = f.borrow();
        (f.ring, f.home.clone())
    });
    let mut el = el.tab_index(0).tab_stop(tabs);
    if let Some(color) = ring {
        // A shadow, so nothing moves to make room for it.
        el = el.focus(move |s| {
            s.shadow(vec![BoxShadow {
                color,
                offset: point(px(0.0), px(0.0)),
                // GPUI draws nothing at all for a blur of 0.
                blur_radius: px(0.5),
                spread_radius: px(2.0),
            }])
        });
    }
    // A click presses the control but leaves the focus on the window, so a
    // later Space or Enter never presses it again by surprise.
    if let Some(home) = home {
        el = el.on_mouse_down(MouseButton::Left, move |_, window, _| {
            if !window.default_prevented() {
                window.focus(&home);
                window.prevent_default();
            }
        });
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_is_remembered() {
        for d in Density::ALL {
            assert_eq!(Density::from_key(d.key()), d);
        }
        assert_eq!(Density::from_key(Some("roomy")), Density::Compact);
        assert_eq!(Density::default().row(), 30.0);
    }
}
