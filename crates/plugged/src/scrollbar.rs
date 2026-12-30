// SPDX-License-Identifier: AGPL-3.0-or-later

//! The scrollbar every scrolling area shows when it holds more than fits
//! (DESIGN.md › Scrollbars). GPUI scrolls but draws no bar of its own.
//! Drag the thumb, or press the track to jump there.

use crate::theme::Theme;
use gpui::{
    Bounds, HitboxBehavior, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, ScrollHandle, Styled, canvas, fill, point, px, size,
};
use std::{cell::Cell, rc::Rc};

/// The strip at the right edge that takes the mouse.
const STRIP: f32 = 12.0;
/// The shortest thumb, so a long list's is still easy to grab.
const MIN_THUMB: f32 = 28.0;
/// Space above and below the thumb's travel.
const PAD: f32 = 3.0;

/// One area's scroll position, and where its thumb is held while dragged.
#[derive(Clone, Default)]
pub struct Bar {
    pub handle: ScrollHandle,
    grab: Rc<Cell<Option<f32>>>,
}

/// The thumb's top and height in a track `track` px high, for content that
/// overflows its `view` px by `over` px and is scrolled down `at` px.
/// None when everything fits.
fn thumb(track: f32, view: f32, over: f32, at: f32) -> Option<(f32, f32)> {
    if over < 1.0 || view <= 0.0 || track <= MIN_THUMB {
        return None;
    }
    let h = (track * view / (view + over)).clamp(MIN_THUMB, track);
    let top = (at / over).clamp(0.0, 1.0) * (track - h);
    Some((top, h))
}

/// How far down the content is when the thumb's top is at `top`.
fn scrolled(track: f32, h: f32, over: f32, top: f32) -> f32 {
    if track <= h {
        return 0.0;
    }
    (top / (track - h)).clamp(0.0, 1.0) * over
}

impl Bar {
    /// The bar, laid over the right edge. Its parent is `relative` and
    /// holds only the scrolling area (which tracks `handle`) and this.
    pub fn draw(&self, t: &Theme) -> impl IntoElement + use<> {
        let (idle, held) = (t.thumb, t.thumb_hot);
        let bar = self.clone();
        let now = self.clone();
        let place = move |bar: &Bar, b: Bounds<Pixels>| {
            let track = f32::from(b.size.height) - 2.0 * PAD;
            let over = f32::from(bar.handle.max_offset().height);
            let at = -f32::from(bar.handle.offset().y);
            thumb(track, f32::from(b.size.height), over, at).map(|(top, h)| (track, over, top, h))
        };
        canvas(
            move |b, window, _| {
                // Over the rows below, but the wheel still scrolls them.
                place(&now, b).map(|p| {
                    (
                        p,
                        window.insert_hitbox(b, HitboxBehavior::BlockMouseExceptScroll),
                    )
                })
            },
            move |b, state, window, _| {
                let Some(((track, over, top, h), hit)) = state else {
                    bar.grab.set(None);
                    return;
                };
                let hot = bar.grab.get().is_some() || hit.is_hovered(window);
                let w = if hot { 7.0 } else { 4.0 };
                let origin = point(b.right() - px(w + 2.0), b.top() + px(PAD + top));
                window.paint_quad(
                    fill(
                        Bounds::new(origin, size(px(w), px(h))),
                        if hot { held } else { idle },
                    )
                    .corner_radii(px(w / 2.0)),
                );
                let y0 = f32::from(b.top()) + PAD;
                let go = {
                    let bar = bar.clone();
                    move |top: f32| {
                        let x = bar.handle.offset().x;
                        bar.handle
                            .set_offset(point(x, px(-scrolled(track, h, over, top))));
                    }
                };
                window.on_mouse_event({
                    let (bar, go, hit) = (bar.clone(), go.clone(), hit.clone());
                    move |e: &MouseDownEvent, phase, window, cx| {
                        if !phase.bubble()
                            || e.button != MouseButton::Left
                            || !hit.is_hovered(window)
                        {
                            return;
                        }
                        let y = f32::from(e.position.y) - y0;
                        // On the thumb: hold it there. On the track: bring
                        // the thumb's middle to the pointer.
                        let hold = if (top..=top + h).contains(&y) {
                            y - top
                        } else {
                            go(y - h / 2.0);
                            h / 2.0
                        };
                        bar.grab.set(Some(hold));
                        cx.stop_propagation();
                        window.refresh();
                    }
                });
                window.on_mouse_event({
                    let (bar, hit) = (bar.clone(), hit.clone());
                    move |e: &MouseMoveEvent, phase, window, _| {
                        if !phase.bubble() {
                            return;
                        }
                        match bar.grab.get() {
                            Some(hold) if e.dragging() => {
                                go(f32::from(e.position.y) - y0 - hold);
                                window.refresh();
                            }
                            // Let go outside the window.
                            Some(_) => {
                                bar.grab.set(None);
                                window.refresh();
                            }
                            None if hit.is_hovered(window) != hot => window.refresh(),
                            None => {}
                        }
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
                    if phase.bubble() && bar.grab.take().is_some() {
                        window.refresh();
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .right_0()
        .h_full()
        .w(px(STRIP))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_bar_when_everything_fits() {
        assert_eq!(thumb(400.0, 400.0, 0.0, 0.0), None);
        assert_eq!(thumb(20.0, 20.0, 500.0, 0.0), None);
    }

    #[test]
    fn thumb_shows_how_much_is_seen_and_where() {
        // Half of the content fits: a half-height thumb.
        assert_eq!(thumb(400.0, 400.0, 400.0, 0.0), Some((0.0, 200.0)));
        assert_eq!(thumb(400.0, 400.0, 400.0, 400.0), Some((200.0, 200.0)));
        // A very long list keeps a thumb that can be grabbed, inside the track.
        assert_eq!(
            thumb(400.0, 400.0, 100_000.0, 100_000.0),
            Some((372.0, MIN_THUMB))
        );
        // Overscrolled (rubber band): still inside.
        assert_eq!(thumb(400.0, 400.0, 400.0, 900.0), Some((200.0, 200.0)));
    }

    #[test]
    fn dragging_goes_back_to_the_same_place() {
        let Some((top, h)) = thumb(400.0, 400.0, 1000.0, 250.0) else {
            panic!("overflows");
        };
        assert!((scrolled(400.0, h, 1000.0, top) - 250.0).abs() < 0.01);
        assert_eq!(scrolled(400.0, h, 1000.0, -50.0), 0.0);
        assert_eq!(scrolled(400.0, h, 1000.0, 9_999.0), 1000.0);
    }
}
