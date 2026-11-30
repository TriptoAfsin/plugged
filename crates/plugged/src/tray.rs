// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon (F06), Windows and macOS: Plugged's icon in the
//! notification area or the menu bar, with a red dot while there are
//! problems. A click opens the popover (`view::tray_view`). Linux has no
//! tray yet (it needs a StatusNotifier host and GTK).

use gpui::{AnyWindowHandle, App, Entity};
use std::cell::RefCell;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

thread_local! {
    /// The icon lives on the main thread, where it was made.
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
    static DOT: RefCell<bool> = const { RefCell::new(false) };
}

/// Plugged's 32 px icon, with a red dot in the corner when `dot`.
fn icon(dot: bool) -> Option<Icon> {
    let png = include_bytes!("../../../assets/brand/png/plugged-32.png");
    let img = image::load_from_memory(png).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let mut rgba = img.into_raw();
    if dot {
        // A 5 px dot in the bottom right, like the design's.
        let (cx, cy, r) = (w as f32 - 6.0, h as f32 - 6.0, 5.5f32);
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= r * r {
                    let i = ((y * w + x) * 4) as usize;
                    rgba[i..i + 4].copy_from_slice(&[0xf0, 0x5a, 0x5a, 0xff]);
                }
            }
        }
    }
    Icon::from_rgba(rgba, w, h).ok()
}

/// Make the tray icon and route its clicks to the popover.
pub fn init(main: Entity<crate::view::Main>, main_window: AnyWindowHandle, cx: &mut App) {
    let Some(i) = icon(false) else { return };
    let Ok(tray) = TrayIconBuilder::new()
        .with_icon(i)
        .with_tooltip("Plugged")
        .build()
    else {
        return;
    };
    TRAY.with(|t| *t.borrow_mut() = Some(tray));
    let (tx, rx) = smol::channel::unbounded::<(f64, f64)>();
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            position,
            ..
        } = e
        {
            let _ = tx.try_send((position.x, position.y));
        }
    }));
    cx.spawn(async move |cx| {
        while let Ok((x, y)) = rx.recv().await {
            let _ = cx
                .update(|cx| crate::view::toggle_tray_popover(main.clone(), main_window, x, y, cx));
        }
    })
    .detach();
}

/// Show or clear the red dot (issues exist).
pub fn set_dot(dot: bool) {
    let changed = DOT.with(|d| {
        let was = *d.borrow();
        *d.borrow_mut() = dot;
        was != dot
    });
    if changed && let Some(i) = icon(dot) {
        TRAY.with(|t| {
            if let Some(tray) = t.borrow().as_ref() {
                let _ = tray.set_icon(Some(i));
            }
        });
    }
}
