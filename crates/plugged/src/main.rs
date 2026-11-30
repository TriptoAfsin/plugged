// SPDX-License-Identifier: AGPL-3.0-or-later

//! Plugged: what's plugged into this computer, how it's connected, and
//! whether it runs at full speed. Read-only (SPECIFICATION.md §3).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod settings;
mod state;
mod theme;
mod update;
mod view;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, px, size,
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
    Application::new()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("f5", view::Scan, None),
                KeyBinding::new("ctrl-r", view::Scan, None),
                KeyBinding::new("ctrl-1", view::ShowCards, None),
                KeyBinding::new("ctrl-2", view::ShowTable, None),
                KeyBinding::new("ctrl-3", view::ShowBoard, None),
                KeyBinding::new("ctrl-shift-l", view::ToggleTheme, None),
                KeyBinding::new("escape", view::ClearSelection, None),
                KeyBinding::new("ctrl-shift-c", view::CopyId, None),
                KeyBinding::new("ctrl-shift-g", view::SearchOnline, None),
                KeyBinding::new("ctrl-f", view::FocusFind, None),
                // In the find box: Esc clears it (then leaves it), Backspace
                // deletes a character.
                KeyBinding::new("escape", view::ClearFind, Some("Find")),
                KeyBinding::new("backspace", view::FindBackspace, Some("Find")),
            ]);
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
            if opened.is_err() {
                cx.quit();
            }
            cx.activate(true);
        });
}
