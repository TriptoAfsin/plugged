//! Plugged: what's plugged into this computer, how it's connected, and
//! whether it runs at full speed. Read-only (SPECIFICATION.md §3).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod state;
mod theme;
mod view;

use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, px, size,
};

fn main() {
    Application::new()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("f5", view::Scan, None),
                KeyBinding::new("ctrl-r", view::Scan, None),
                KeyBinding::new("ctrl-1", view::ShowCards, None),
                KeyBinding::new("ctrl-2", view::ShowTable, None),
                KeyBinding::new("ctrl-shift-l", view::ToggleTheme, None),
                KeyBinding::new("escape", view::ClearSelection, None),
                KeyBinding::new("ctrl-shift-c", view::CopyId, None),
                KeyBinding::new("ctrl-shift-g", view::SearchOnline, None),
            ]);
            let bounds = Bounds::centered(None, size(px(1080.0), px(680.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Plugged".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(gpui::point(px(12.0), px(14.0))),
                }),
                window_background: WindowBackgroundAppearance::Opaque,
                app_id: Some("dev.plugged.app".into()),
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
