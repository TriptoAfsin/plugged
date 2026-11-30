// SPDX-License-Identifier: AGPL-3.0-or-later

//! The About card: version, updates, licence, the GitHub repository and
//! buttons to open it, report an issue or see releases. Network use: the
//! update check (`update.rs`) and links the user clicks.

use super::*;
use crate::update::{self, Channel, Note};

const REPO: &str = env!("CARGO_PKG_REPOSITORY");

impl Main {
    /// Ask for the latest release. `manual` (About › Check now) shows
    /// progress and errors; the daily check stays quiet unless there's news.
    pub(super) fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.update == UpdateState::Checking || !Channel::current().checks() {
            return;
        }
        let before = self.update.clone();
        if manual {
            self.update = UpdateState::Checking;
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async {
                    let r = update::fetch_latest();
                    if let Ok(rel) = &r {
                        let (rel, now) = (rel.clone(), unix_now());
                        crate::settings::change(|s| {
                            s.update_checked_at = now;
                            s.latest = Some(rel);
                        });
                    }
                    r
                })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.update = match result {
                    Ok(r) if update::is_newer(&r) => UpdateState::Available(r),
                    Ok(_) => UpdateState::UpToDate,
                    Err(e) if manual => UpdateState::Failed(e),
                    Err(_) => before,
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// The version in the title bar's Update pill, unless the user skipped it.
    pub(super) fn update_pill(&self) -> Option<&str> {
        match &self.update {
            UpdateState::Available(r) if self.skipped_update.as_deref() != Some(&r.version) => {
                Some(&r.version)
            }
            _ => None,
        }
    }

    fn set_update_auto(&mut self, on: bool, cx: &mut Context<Self>) {
        self.update_auto = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.update_check = on) })
            .detach();
        cx.notify();
    }

    fn skip_update(&mut self, cx: &mut Context<Self>) {
        if let UpdateState::Available(r) = &self.update {
            let v = r.version.clone();
            self.skipped_update = Some(v.clone());
            cx.background_executor()
                .spawn(async move { crate::settings::change(|s| s.skipped_update = Some(v)) })
                .detach();
        }
        cx.notify();
    }

    /// Scoop or Homebrew: copy the update command; the button says Copied.
    fn copy_update_command(&mut self, cmd: &'static str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(cmd.to_string()));
        self.update_copied = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |m, cx| {
                m.update_copied = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// The Updates part of the About card.
    fn updates(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let channel = Channel::current();
        let button = |id: &'static str, label: String, primary: bool| {
            div()
                .id(id)
                .h(px(28.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.0))
                .cursor_pointer()
                .whitespace_nowrap()
                .bg(if primary { t.accent } else { t.raised })
                .text_color(if primary { t.bg } else { t.text })
                .when(!primary, |e| e.shadow(t.elev()).hover(|e| e.bg(t.hover)))
                .when(primary, |e| e.hover(|e| e.opacity(0.9)))
                .child(label)
        };
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .bg(t.well)
            .text_size(px(12.0));
        if let Some(hint) = channel.hint() {
            return col
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Updates"))
                .child(div().text_color(t.muted).child(hint))
                .into_any_element();
        }
        let (status, color): (String, Hsla) = match &self.update {
            UpdateState::Idle if self.update_auto => (
                "Plugged checks for a new version once a day.".into(),
                t.muted,
            ),
            UpdateState::Idle => ("Automatic checks are off.".into(), t.muted),
            UpdateState::Checking => ("Checking…".into(), t.muted),
            UpdateState::UpToDate => (
                format!("Plugged {} is the latest version.", update::running()),
                t.ok,
            ),
            UpdateState::Available(r) if r.published.is_empty() => {
                (format!("Version {} is out.", r.version), t.accent)
            }
            UpdateState::Available(r) => (
                format!("Version {} is out ({}).", r.version, r.published),
                t.accent,
            ),
            UpdateState::Failed(e) => (e.clone(), t.warn),
        };
        let checking = self.update == UpdateState::Checking;
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().text_color(color).child(status))
                .child(
                    button("update-check", "Check now".into(), false)
                        .when(checking, |e| e.opacity(0.5))
                        .tooltip(tip(
                            t,
                            "Asks plugged.t21.dev and GitHub for the latest version. Sends nothing about you or your devices.",
                        ))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.check_for_updates(true, cx)
                        })),
                ),
        );
        if let UpdateState::Available(r) = &self.update {
            let lines = update::notes(&r.notes, 12);
            if !lines.is_empty() {
                let mut list = div()
                    .id("update-notes")
                    .max_h(px(150.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .text_color(t.muted);
                for (i, n) in lines.into_iter().enumerate() {
                    list = list.child(match n {
                        Note::Heading(h) => div()
                            .when(i > 0, |e| e.mt(px(4.0)))
                            .text_color(t.text)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(h),
                        Note::Bullet(b) => div()
                            .flex()
                            .gap(px(6.0))
                            .child(div().flex_none().child("•"))
                            .child(div().flex_1().min_w_0().child(b)),
                        Note::Text(x) => div().child(x),
                    });
                }
                col = col.child(list);
            }
            let url = r.url.clone();
            let mut row = div().flex().gap(px(8.0));
            row = match channel.command() {
                Some(cmd) => row.child(
                    button(
                        "update-copy",
                        if self.update_copied {
                            "Copied. Quit Plugged, then run it".into()
                        } else {
                            format!("Copy {cmd}")
                        },
                        true,
                    )
                    .flex_1()
                    .tooltip(tip(t, format!("Copies {cmd} for a terminal")))
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| this.copy_update_command(cmd, cx),
                    )),
                ),
                None => row.child(
                    button("update-download", "Download".into(), true)
                        .flex_1()
                        .tooltip(tip(t, "Opens the release page in your browser"))
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&url))),
                ),
            };
            if self.update_pill().is_some() {
                row = row.child(
                    button("update-skip", "Skip this version".into(), false)
                        .tooltip(tip(
                            t,
                            "Hides the title bar's Update button until a newer version comes out",
                        ))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.skip_update(cx))),
                );
            }
            col = col.child(row);
        }
        let on = self.update_auto;
        col.child(
            div()
                .id("update-auto")
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .text_color(t.muted)
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.set_update_auto(!on, cx)),
                )
                .child(
                    div()
                        .size(px(14.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if on { t.accent } else { t.faint })
                        .when(on, |e| e.bg(t.accent).child(ico("check", 10.0, t.bg))),
                )
                .child("Check for updates once a day"),
        )
        .into_any_element()
    }
    pub(super) fn about(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let updates = self.updates(t, cx);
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
            .child(updates)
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
