// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon on Linux (F06): a StatusNotifierItem over D-Bus (ksni,
//! pure Rust, no GTK). KDE Plasma, Xfce, Cinnamon, MATE, LXQt, Budgie and
//! GNOME with the AppIndicator extension show it. Right click opens the
//! same menu as on Windows and macOS (`view::tray_view`); a click opens the
//! window. Without a StatusNotifier host there's no icon, and nothing else
//! changes.

use crate::view::{Line, TrayCmd, TraySummary};
use gpui::{AnyWindowHandle, App, Entity};
use ksni::blocking::TrayMethods;
use std::cell::RefCell;

struct PluggedTray {
    dot: bool,
    summary: TraySummary,
    cmds: smol::channel::Sender<TrayCmd>,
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
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.cmds.try_send(TrayCmd::Open);
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        self.summary
            .lines()
            .into_iter()
            .map(|line| match line {
                Line::Separator => ksni::MenuItem::Separator,
                Line::Item { text, cmd, mark } => ksni::menu::StandardItem {
                    label: text,
                    enabled: cmd.is_some(),
                    // StatusNotifier menus take icons as PNG bytes.
                    icon_data: mark.map(mark_png).unwrap_or_default(),
                    activate: Box::new(move |this: &mut Self| {
                        if let Some(c) = cmd.clone() {
                            let _ = this.cmds.try_send(c);
                        }
                    }),
                    ..Default::default()
                }
                .into(),
            })
            .collect()
    }
}

/// A menu line's mark as a 16 px PNG.
fn mark_png(m: crate::view::Mark) -> Vec<u8> {
    let mut out = Vec::new();
    let px = crate::view::tray_mark_image(m, 16).unwrap_or_default();
    let _ = image::RgbaImage::from_raw(16, 16, px)
        .map(|img| img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png));
    out
}

/// Make the tray icon and route its clicks and menu to the main window.
pub fn init(main: Entity<crate::view::Main>, main_window: AnyWindowHandle, cx: &mut App) {
    let (tx, rx) = smol::channel::unbounded::<TrayCmd>();
    let Ok(handle) = PluggedTray {
        dot: false,
        summary: TraySummary::default(),
        cmds: tx,
    }
    .spawn() else {
        return; // no StatusNotifier host, or no session bus
    };
    HANDLE.with(|h| *h.borrow_mut() = Some(handle));
    cx.spawn(async move |cx| {
        while let Ok(cmd) = rx.recv().await {
            let _ = cx.update(|cx| crate::view::tray_run(cmd, &main, main_window, cx));
        }
    })
    .detach();
}

/// The desktop's panel opens the menu itself on Linux.
pub fn show_menu() {}

/// Show what's current: the red dot (issues exist) and the menu's contents.
pub fn update(dot: bool, summary: TraySummary) {
    HANDLE.with(|h| {
        if let Some(handle) = h.borrow().as_ref() {
            handle.update(|t| {
                if t.dot != dot || t.summary != summary {
                    t.dot = dot;
                    t.summary = summary;
                }
            });
        }
    });
}
