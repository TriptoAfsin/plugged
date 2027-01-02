// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged: what's plugged into this computer, how it's connected, and
//! whether it runs at full speed. Read-only (SPECIFICATION.md §3).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod install;
mod login;
#[cfg(windows)]
mod monitor;
mod notify;
mod scrollbar;
mod settings;
mod state;
mod theme;
#[cfg(any(windows, target_os = "macos"))]
mod tray;
#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod tray;
mod ui;
mod update;
mod view;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size,
};
use plugged_core::{i18n::tr, msg};

/// The app's ID: Wayland app_id, Flatpak, Windows AppUserModelID, macOS bundle.
pub const APP_ID: &str = "io.github.TriptoAfsin.Plugged";

// The smallest window: the brand, four tabs and the buttons in the title
// bar, and five KPI tiles that still read, beside the detail panel.
pub(crate) const MIN_W: f32 = 980.0;
pub(crate) const MIN_H: f32 = 620.0;

fn set_menus(cx: &mut App) {
    // The menu bar (macOS shows it; elsewhere it carries the same
    // shortcuts).
    cx.set_menus(vec![
        Menu {
            name: "Plugged".into(),
            items: vec![
                MenuItem::action(tr("about-plugged"), view::ShowAbout),
                MenuItem::action(tr("menu-settings"), view::OpenSettings),
                MenuItem::separator(),
                MenuItem::action(tr("quit"), view::Quit),
            ],
        },
        Menu {
            name: tr("menu-view").into(),
            items: vec![
                MenuItem::action(tr("cards"), view::ShowCards),
                MenuItem::action(tr("table"), view::ShowTable),
                MenuItem::action(tr("board"), view::ShowBoard),
                MenuItem::action(tr("tree"), view::ShowTree),
                MenuItem::action(tr("command-palette"), view::OpenPalette),
                MenuItem::separator(),
                MenuItem::action(tr("menu-scan"), view::Scan),
                MenuItem::action(tr("find"), view::FocusFind),
                MenuItem::action(tr("menu-details"), view::TogglePanel),
                MenuItem::action(tr("menu-theme"), view::ToggleTheme),
            ],
        },
    ]);
}

fn main() {
    // `plugged list` and friends from a terminal (macOS, Linux): run the
    // command and stop, before any window code.
    #[cfg(not(windows))]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|a| plugged_cli::is_command(&a))
    {
        std::process::exit(i32::from(plugged_cli::run(
            std::env::args().skip(1).collect(),
        )));
    }
    // The portable zip keeps its settings beside the exe (F64).
    plugged_core::paths::set_up_portable();
    let hidden = std::env::args_os().any(|a| a == login::TRAY_ARG) || login::started_at_sign_in();
    // It may be in the tray, with the live stats strip (F66).
    #[cfg(windows)]
    let only = std::env::args_os().any(|a| a == monitor::ARG);
    #[cfg(windows)]
    if only {
        if !monitor::wait_for_turn() {
            return;
        }
    } else if plugged_probe::strip::already_running(!hidden) {
        return;
    }
    let mut saved = settings::load();
    saved.language = plugged_core::i18n::MESSAGES
        .set_language(saved.language.as_deref(), &plugged_probe::ui_languages())
        .map(str::to_owned);
    // Only the live stats: no window until it's asked for.
    #[cfg(windows)]
    let hidden = {
        let stats = &saved.live_stats;
        let alone = (hidden || only) && stats.on && stats.only;
        if alone {
            if !monitor::run(&saved) {
                return;
            }
            // Another preset may have been chosen meanwhile.
            saved.live_stats = settings::load().live_stats;
        } else if only {
            return;
        }
        hidden && !alone
    };
    // Linux: the window needs a Vulkan driver. Without one gpui panics while
    // starting; say what's missing and what still works instead.
    #[cfg(target_os = "linux")]
    let app = {
        let quiet = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let made = std::panic::catch_unwind(Application::new);
        std::panic::set_hook(quiet);
        match made {
            Ok(app) => app,
            Err(_) => {
                eprintln!("{}", tr("no-vulkan"));
                std::process::exit(1);
            }
        }
    };
    #[cfg(not(target_os = "linux"))]
    let app = Application::new();
    app.with_assets(assets::Assets).run(move |cx: &mut App| {
        // "secondary" is Cmd on macOS and Ctrl elsewhere.
        cx.bind_keys([
            KeyBinding::new("f5", view::Scan, None),
            KeyBinding::new("secondary-r", view::Scan, None),
            KeyBinding::new("secondary-1", view::ShowCards, None),
            KeyBinding::new("secondary-2", view::ShowTable, None),
            KeyBinding::new("secondary-3", view::ShowBoard, None),
            KeyBinding::new("secondary-shift-l", view::ToggleTheme, None),
            KeyBinding::new("escape", view::ClearSelection, None),
            KeyBinding::new("secondary-shift-c", view::CopyId, None),
            KeyBinding::new("secondary-c", view::CopyDetails, None),
            KeyBinding::new("tab", view::FocusNext, None),
            KeyBinding::new("shift-tab", view::FocusPrev, None),
            KeyBinding::new("secondary-shift-g", view::SearchOnline, None),
            KeyBinding::new("secondary-f", view::FocusFind, None),
            KeyBinding::new("secondary-q", view::Quit, None),
            KeyBinding::new("secondary-d", view::TogglePanel, None),
            KeyBinding::new("secondary-,", view::OpenSettings, None),
            KeyBinding::new("secondary-k", view::OpenPalette, None),
            KeyBinding::new("secondary-4", view::ShowTree, None),
            // Back and Forward through the tabs and views visited.
            KeyBinding::new("alt-left", view::GoBack, None),
            KeyBinding::new("alt-right", view::GoForward, None),
            #[cfg(target_os = "macos")]
            KeyBinding::new("cmd-[", view::GoBack, None),
            #[cfg(target_os = "macos")]
            KeyBinding::new("cmd-]", view::GoForward, None),
            KeyBinding::new("up", view::PaletteUp, Some("Palette")),
            KeyBinding::new("down", view::PaletteDown, Some("Palette")),
            KeyBinding::new("enter", view::PaletteRun, Some("Palette")),
            KeyBinding::new("escape", view::PaletteClose, Some("Palette")),
            KeyBinding::new("backspace", view::PaletteBackspace, Some("Palette")),
            KeyBinding::new("down", view::SelectNext, None),
            KeyBinding::new("up", view::SelectPrev, None),
            // In the find box: Esc clears it (then leaves it), Backspace
            // deletes a character.
            KeyBinding::new("escape", view::ClearFind, Some("Find")),
            KeyBinding::new("backspace", view::FindBackspace, Some("Find")),
            KeyBinding::new("secondary-v", view::FindPaste, Some("Find")),
            KeyBinding::new("ctrl-backspace", view::FindDeleteWord, Some("Find")),
            KeyBinding::new("alt-backspace", view::FindDeleteWord, Some("Find")),
            // No selection yet: select-all-then-type becomes "clear".
            KeyBinding::new("secondary-a", view::ClearFind, Some("Find")),
            KeyBinding::new("enter", view::RenameDone, Some("Rename")),
            KeyBinding::new("escape", view::RenameCancel, Some("Rename")),
            KeyBinding::new("backspace", view::RenameBackspace, Some("Rename")),
        ]);
        cx.on_action(|_: &view::Quit, cx| cx.quit());
        // An update downloaded by Install (or automatically) goes in now,
        // once Plugged has gone (install.rs).
        cx.on_app_quit(|_| {
            // The live stats already go on alone: the update waits.
            #[cfg(windows)]
            let install = !monitor::handed_over();
            #[cfg(not(windows))]
            let install = true;
            if install && let Err(e) = install::install_staged() {
                eprintln!("{}", msg!("update-start-error", error = e.to_string()));
                #[cfg(windows)]
                if install::goes_to_tray() {
                    monitor::hand_over();
                }
            }
            async {}
        })
        .detach();
        set_menus(cx);
        // One window: closing it quits, on macOS too (no window left
        // to come back to).
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        // Where the window was when Plugged last closed, if that place is
        // still on a screen; otherwise a size that shows every tab and the
        // detail panel (most of the screen, up to 1480 × 940), centred.
        let (bounds, display_id) = saved
            .window
            .and_then(|p| settings::restore(p, cx))
            .unwrap_or_else(|| {
                let screen = cx
                    .primary_display()
                    .map(|d| d.bounds().size)
                    .unwrap_or(size(px(1440.0), px(900.0)));
                let w = (f32::from(screen.width) * 0.85).clamp(MIN_W, 1480.0);
                let h = (f32::from(screen.height) * 0.85).clamp(MIN_H, 940.0);
                let b = Bounds::centered(None, size(px(w), px(h)), cx);
                (WindowBounds::Windowed(b), None)
            });
        let options = WindowOptions {
            window_bounds: Some(bounds),
            display_id,
            titlebar: Some(TitlebarOptions {
                title: Some("Plugged".into()),
                appears_transparent: true,
                traffic_light_position: Some(gpui::point(px(12.0), px(14.0))),
            }),
            window_background: WindowBackgroundAppearance::Opaque,
            app_id: Some(APP_ID.into()),
            window_min_size: Some(size(px(MIN_W), px(MIN_H))),
            // Started at sign-in: only the tray icon, until it's opened.
            show: !hidden,
            focus: !hidden,
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            let view = cx.new(|cx| view::Main::new(window, cx, saved, hidden));
            // Settings › Appearance › UI scale (DESIGN.md › UI scale).
            window.set_ui_zoom(f32::from(view.read(cx).ui_scale) / 100.0);
            window.focus(&view.read(cx).focus_handle_clone());
            #[cfg(windows)]
            {
                let main = view.clone();
                window.on_window_should_close(cx, move |window, cx| {
                    main.update(cx, |m, _| m.may_close(window))
                });
            }
            view
        });
        match opened {
            Ok(handle) => {
                #[cfg(windows)]
                if let Some(goal) = monitor::goal() {
                    let _ = handle.update(cx, |view, _, cx| view.go_to(goal, cx));
                }
                // Linux windows can't open unseen: minimised is the nearest.
                #[cfg(target_os = "linux")]
                if hidden {
                    let _ = handle.update(cx, |_, window, _| window.minimize_window());
                }
                // The tray icon and its menu.
                #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
                if let Ok(main) = handle.update(cx, |_, _, cx| cx.entity()) {
                    tray::init(main, handle.into(), cx);
                }
                #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
                let _ = handle;
            }
            Err(_) => cx.quit(),
        }
        if !hidden {
            cx.activate(true);
        }
    });
}
