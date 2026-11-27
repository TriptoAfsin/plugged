// SPDX-License-Identifier: AGPL-3.0-or-later

//! The About card: version, licence, the GitHub repository and buttons to
//! open it, report an issue or see releases. Opening a link is the only
//! network use, and only when the user clicks.

use super::*;

const REPO: &str = env!("CARGO_PKG_REPOSITORY");

impl Main {
    pub(super) fn about(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let link = |id: &'static str,
                    icon_name: &'static str,
                    label: &'static str,
                    path: &'static str,
                    primary: bool| {
            div()
                .id(id)
                .flex_1()
                .h(px(32.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(7.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .bg(if primary { t.accent } else { t.raised })
                .text_color(if primary { t.bg } else { t.text })
                .when(!primary, |e| e.shadow(t.elev()).hover(|e| e.bg(t.hover)))
                .when(primary, |e| e.hover(|e| e.opacity(0.9)))
                .tooltip(tip(t, format!("Opens {REPO}{path} in your browser")))
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.open_url(&format!("{REPO}{path}"))
                }))
                .child(ico(icon_name, 14.0, if primary { t.bg } else { t.muted }))
                .child(label)
        };
        let fact = |k: &'static str, v: String, mono: bool| {
            div()
                .flex()
                .gap(px(10.0))
                .child(div().w(px(80.0)).flex_none().text_color(t.faint).child(k))
                .child(line_w(v, 270.0).when(mono, |e| e.font_family(MONO)))
        };
        let repo_short = REPO.trim_start_matches("https://").to_string();
        let card = div()
            .id("about-card")
            .w(px(400.0))
            .p(px(20.0))
            .rounded(px(14.0))
            .bg(t.panel)
            .shadow(t.float())
            .flex()
            .flex_col()
            .gap(px(14.0))
            // Clicks inside the card don't close it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .size(px(48.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(12.0))
                            .bg(t.raised)
                            .shadow(t.elev())
                            .child(
                                svg()
                                    .path("brand/glyph.svg")
                                    .size(px(28.0))
                                    .text_color(t.accent),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(18.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Plugged"),
                            )
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_size(px(11.5))
                                    .text_color(t.faint)
                                    .child(format!("Version {}", env!("CARGO_PKG_VERSION"))),
                            ),
                    )
                    .child(
                        div()
                            .id("about-close")
                            .size(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.0))
                            .cursor_pointer()
                            .hover(|e| e.bg(t.hover))
                            .tooltip(tip(t, "Close  Esc"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.about_open = false;
                                cx.notify();
                            }))
                            .child(ico("close", 14.0, t.muted)),
                    ),
            )
            .child(div().text_color(t.muted).child(
                "See what's plugged in, how it's connected, and whether it runs as fast as it can.",
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .text_size(px(12.0))
                    .child(fact("Source", repo_short, true))
                    .child(fact(
                        "Licence",
                        "AGPL-3.0-or-later, free and open source".into(),
                        false,
                    ))
                    .child(fact("Privacy", "No telemetry, no accounts".into(), false))
                    .child(fact(
                        "Safety",
                        "Read-only: never changes drivers or hardware".into(),
                        false,
                    )),
            )
            .child(link(
                "about-repo",
                "external",
                "GitHub repository",
                "",
                true,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(link(
                        "about-issue",
                        "warn",
                        "Report an issue",
                        "/issues/new",
                        false,
                    ))
                    .child(link(
                        "about-releases",
                        "history",
                        "Releases",
                        "/releases",
                        false,
                    )),
            )
            .child({
                let text_link = |id: &'static str, label: &'static str, path: &'static str| {
                    div()
                        .id(id)
                        .cursor_pointer()
                        .text_color(t.accent)
                        .hover(|e| e.underline())
                        .tooltip(tip(t, format!("Opens {REPO}{path} in your browser")))
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                            cx.open_url(&format!("{REPO}{path}"))
                        }))
                        .child(label)
                };
                div()
                    .flex()
                    .justify_center()
                    .gap(px(16.0))
                    .text_size(px(11.5))
                    .child(text_link(
                        "about-privacy",
                        "Privacy Policy",
                        "/blob/main/PRIVACY.md",
                    ))
                    .child(text_link(
                        "about-terms",
                        "Terms of Use",
                        "/blob/main/TERMS.md",
                    ))
                    .child(text_link("about-licence", "Licence", "/blob/main/LICENSE"))
            });
        div()
            .id("about")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.about_open = false;
                    cx.notify();
                }),
            )
            .child(card)
            .into_any_element()
    }
}
