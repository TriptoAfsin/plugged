// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged: what's plugged into this computer, how it's connected, and
//! whether it runs at full speed. Read-only (SPECIFICATION.md §3).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod notify;
mod settings;
mod state;
mod theme;
#[cfg(any(windows, target_os = "macos"))]
mod tray;
#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod tray;
mod update;
mod view;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size,
};

/// The app's ID: Wayland app_id, Flatpak, Windows AppUserModelID, macOS bundle.
pub const APP_ID: &str = "io.github.TriptoAfsin.Plugged";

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
                eprintln!(
                    "Plugged couldn't open its window: this system has no working Vulkan graphics driver.
                     Install your distribution's Vulkan driver (Debian and Ubuntu: mesa-vulkan-drivers;
                     Fedora: mesa-vulkan-drivers; Arch: vulkan-radeon, vulkan-intel or nvidia-utils).
                     The command works without it: plugged summary, plugged list, plugged report --json."
                );
                std::process::exit(1);
            }
        }
    };
    #[cfg(not(target_os = "linux"))]
    let app = Application::new();
    app.with_assets(assets::Assets).run(|cx: &mut App| {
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
            KeyBinding::new("secondary-shift-g", view::SearchOnline, None),
            KeyBinding::new("secondary-f", view::FocusFind, None),
            KeyBinding::new("secondary-q", view::Quit, None),
            KeyBinding::new("secondary-d", view::TogglePanel, None),
            KeyBinding::new("secondary-,", view::OpenSettings, None),
            KeyBinding::new("secondary-k", view::OpenPalette, None),
            KeyBinding::new("secondary-4", view::ShowTree, None),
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
        // The menu bar (macOS shows it; elsewhere it carries the same
        // shortcuts).
        cx.set_menus(vec![
            Menu {
                name: "Plugged".into(),
                items: vec![
                    MenuItem::action("About Plugged", view::ShowAbout),
                    MenuItem::action("Settings...", view::OpenSettings),
                    MenuItem::separator(),
                    MenuItem::action("Quit Plugged", view::Quit),
                ],
            },
            Menu {
                name: "View".into(),
                items: vec![
                    MenuItem::action("Cards", view::ShowCards),
                    MenuItem::action("Table", view::ShowTable),
                    MenuItem::action("Board", view::ShowBoard),
                    MenuItem::action("Tree", view::ShowTree),
                    MenuItem::action("Command Palette", view::OpenPalette),
                    MenuItem::separator(),
                    MenuItem::action("Scan for Hardware Changes", view::Scan),
                    MenuItem::action("Find", view::FocusFind),
                    MenuItem::action("Details Panel", view::TogglePanel),
                    MenuItem::action("Dark or Light", view::ToggleTheme),
                ],
            },
        ]);
        // One window: closing it quits, on macOS too (no window left
        // to come back to).
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        // Where the window was when Plugged last closed, if that place is
        // still on a screen; otherwise the default size, centred.
        let (bounds, display_id) = settings::load()
            .window
            .and_then(|p| settings::restore(p, cx))
            .unwrap_or_else(|| {
                let b = Bounds::centered(None, size(px(1080.0), px(680.0)), cx);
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
            window_min_size: Some(size(px(760.0), px(480.0))),
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            let view = cx.new(|cx| view::Main::new(window, cx));
            window.focus(&view.read(cx).focus_handle_clone());
            view
        });
        match opened {
            Ok(handle) => {
                // The tray icon and its popover (Windows, macOS).
                #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
                if let Ok(main) = handle.update(cx, |_, _, cx| cx.entity()) {
                    tray::init(main.clone(), handle.into(), cx);
                    // PLUGGED_TRAY: open the popover at start (screenshots).
                    if std::env::var("PLUGGED_TRAY").is_ok()
                        && let Some(d) = cx.primary_display()
                    {
                        let b = d.bounds();
                        let (x, y) = (
                            f64::from(f32::from(b.size.width)) - 200.0,
                            f64::from(f32::from(b.size.height)) - 20.0,
                        );
                        view::toggle_tray_popover(main, handle.into(), x, y, cx);
                    }
                }
                #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
                let _ = handle;
            }
            Err(_) => cx.quit(),
        }
        cx.activate(true);
    });
}
