// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tray icon (F06), Windows and macOS: Plugged's icon in the
//! notification area or the menu bar, with a red dot while there are
//! problems. Right click (macOS: click) opens a native menu built from
//! `view::tray_view`, which the system draws above its own tray flyouts;
//! a left click on Windows opens the window.

use crate::view::{Line, TrayCmd, TraySummary};
use gpui::{AnyWindowHandle, App, Entity};
use std::cell::RefCell;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

thread_local! {
    /// The icon lives on the main thread, where it was made.
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
    static DOT: RefCell<bool> = const { RefCell::new(false) };
    /// What the menu shows now, and each item's command by menu ID.
    static SHOWN: RefCell<Option<TraySummary>> = const { RefCell::new(None) };
}

/// Each enabled item's command, read by the menu's event handler (which
/// runs off the main thread on some systems).
static COMMANDS: std::sync::Mutex<Vec<(MenuId, TrayCmd)>> = std::sync::Mutex::new(Vec::new());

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

/// The native menu for `s`, and each item's command.
fn menu(s: &TraySummary) -> (Menu, Vec<(MenuId, TrayCmd)>) {
    let menu = Menu::new();
    let mut commands = Vec::new();
    for (i, line) in s.lines().into_iter().enumerate() {
        match line {
            Line::Separator => {
                let _ = menu.append(&PredefinedMenuItem::separator());
            }
            Line::Item(label, cmd) => {
                // `&` marks a mnemonic in a menu label: double it.
                let item = MenuItem::with_id(
                    format!("plugged-{i}"),
                    label.replace('&', "&&"),
                    cmd.is_some(),
                    None,
                );
                if let Some(c) = cmd {
                    commands.push((item.id().clone(), c));
                }
                let _ = menu.append(&item);
            }
        }
    }
    (menu, commands)
}

/// Make the tray icon and route its clicks and menu to the main window.
pub fn init(main: Entity<crate::view::Main>, main_window: AnyWindowHandle, cx: &mut App) {
    let Some(i) = icon(false) else { return };
    let summary = TraySummary::default();
    let (m, commands) = menu(&summary);
    let Ok(tray) = TrayIconBuilder::new()
        .with_icon(i)
        .with_tooltip("Plugged")
        .with_menu(Box::new(m))
        // Windows: left click opens the window, right click the menu.
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .build()
    else {
        return;
    };
    if let Ok(mut c) = COMMANDS.lock() {
        *c = commands;
    }
    TRAY.with(|t| *t.borrow_mut() = Some(tray));
    SHOWN.with(|s| *s.borrow_mut() = Some(summary));

    let (tx, rx) = smol::channel::unbounded::<TrayCmd>();
    let clicks = tx.clone();
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        } = e
        {
            let _ = clicks.try_send(TrayCmd::Open);
        }
    }));
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        let cmd = COMMANDS.lock().ok().and_then(|c| {
            c.iter()
                .find(|(id, _)| *id == e.id)
                .map(|(_, cmd)| cmd.clone())
        });
        if let Some(cmd) = cmd {
            let _ = tx.try_send(cmd);
        }
    })));
    cx.spawn(async move |cx| {
        while let Ok(cmd) = rx.recv().await {
            let _ = cx.update(|cx| crate::view::tray_run(cmd, &main, main_window, cx));
        }
    })
    .detach();
}

/// Show what's current: the red dot (issues exist) and the menu's contents.
pub fn update(dot: bool, summary: TraySummary) {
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
    let same = SHOWN.with(|s| s.borrow().as_ref() == Some(&summary));
    if same {
        return;
    }
    let (m, commands) = menu(&summary);
    TRAY.with(|t| {
        if let Some(tray) = t.borrow().as_ref() {
            tray.set_menu(Some(Box::new(m)));
        }
    });
    if let Ok(mut c) = COMMANDS.lock() {
        *c = commands;
    }
    SHOWN.with(|s| *s.borrow_mut() = Some(summary));
}
