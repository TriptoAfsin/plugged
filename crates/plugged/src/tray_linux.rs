// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon on Linux (F06): a StatusNotifierItem over D-Bus (ksni,
//! pure Rust, no GTK). KDE Plasma, Xfce, Cinnamon, MATE, LXQt, Budgie and
//! GNOME with the AppIndicator extension show it. A click opens the same
//! popover as on Windows and macOS. Without a StatusNotifier host there's
//! no icon, and nothing else changes.

use gpui::{AnyWindowHandle, App, Entity};
use ksni::blocking::TrayMethods;
use std::cell::RefCell;

struct PluggedTray {
    dot: bool,
    clicks: smol::channel::Sender<(f64, f64)>,
}

thread_local! {
    static HANDLE: RefCell<Option<ksni::blocking::Handle<PluggedTray>>> = const { RefCell::new(None) };
}

/// Plugged's 32 px icon as ARGB32 (network byte order, as StatusNotifierItem
/// wants), with a red dot in the corner when `dot`.
fn pixmap(dot: bool) -> Vec<ksni::Icon> {
    let png = include_bytes!("../../../assets/brand/png/plugged-32.png");
    let Ok(img) = image::load_from_memory(png) else {
        return Vec::new();
    };
    let img = img.to_rgba8();
    let (w, h) = img.dimensions();
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for (x, y, p) in img.enumerate_pixels() {
        let [mut r, mut g, mut b, mut a] = p.0;
        if dot {
            let (dx, dy) = (
                x as f32 + 0.5 - (w as f32 - 6.0),
                y as f32 + 0.5 - (h as f32 - 6.0),
            );
            if dx * dx + dy * dy <= 5.5 * 5.5 {
                (r, g, b, a) = (0xf0, 0x5a, 0x5a, 0xff);
            }
        }
        data.extend_from_slice(&[a, r, g, b]);
    }
    vec![ksni::Icon {
        width: w as i32,
        height: h as i32,
        data,
    }]
}

impl ksni::Tray for PluggedTray {
    fn id(&self) -> String {
        crate::APP_ID.into()
    }
    fn title(&self) -> String {
        "Plugged".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        pixmap(self.dot)
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: if self.dot {
                "Plugged: there are issues".into()
            } else {
                "Plugged".into()
            },
            ..Default::default()
        }
    }
    fn activate(&mut self, x: i32, y: i32) {
        let _ = self.clicks.try_send((f64::from(x), f64::from(y)));
    }
}

/// Make the tray icon and route its clicks to the popover.
pub fn init(main: Entity<crate::view::Main>, main_window: AnyWindowHandle, cx: &mut App) {
    let (tx, rx) = smol::channel::unbounded::<(f64, f64)>();
    let Ok(handle) = PluggedTray {
        dot: false,
        clicks: tx,
    }
    .spawn() else {
        return; // no StatusNotifier host, or no session bus
    };
    HANDLE.with(|h| *h.borrow_mut() = Some(handle));
    cx.spawn(async move |cx| {
        while let Ok((mut x, mut y)) = rx.recv().await {
            let _ = cx.update(|cx| {
                // Some panels don't say where they were clicked: the top right.
                if x <= 0.0
                    && y <= 0.0
                    && let Some(d) = cx.primary_display()
                {
                    let b = d.bounds();
                    x = f64::from(f32::from(b.size.width)) - 200.0;
                    y = 30.0;
                }
                crate::view::toggle_tray_popover(main.clone(), main_window, x, y, cx)
            });
        }
    })
    .detach();
}

/// Show or clear the red dot (issues exist).
pub fn set_dot(dot: bool) {
    HANDLE.with(|h| {
        if let Some(handle) = h.borrow().as_ref() {
            handle.update(|t| t.dot = dot);
        }
    });
}
