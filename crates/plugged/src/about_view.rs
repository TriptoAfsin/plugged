// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings › Updates and Settings › About: the version, the update check,
//! licence, the GitHub repository and buttons to open it, report an issue
//! or see releases. Network use: the update check (`update.rs`) and links
//! the user clicks.

use super::*;
use crate::update::{self, Channel};

const REPO: &str = env!("CARGO_PKG_REPOSITORY");

impl Main {
    /// Ask for the latest release. `manual` (Settings › Updates › Check now) shows
    /// progress and errors; the daily check stays quiet unless there's news.
    pub(super) fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if !Channel::current().checks()
            || matches!(
                self.update,
                UpdateState::Checking | UpdateState::Downloading(_) | UpdateState::Ready(_)
            )
        {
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
                m.install_automatically(manual, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Install updates automatically (on by default): a newer release the
    /// check found downloads in the background and goes in when Plugged
    /// quits, as if Install had been pressed. Not where Plugged can't install
    /// itself (Scoop, Homebrew, Store, Flatpak, Linux packages), and not a
    /// version put off with Skip unless Check now found it.
    pub(super) fn install_automatically(&mut self, manual: bool, cx: &mut Context<Self>) {
        let UpdateState::Available(r) = &self.update else {
            return;
        };
        if !self.update_install
            || crate::install::supported().is_none()
            || (!manual && self.skipped_update.as_deref() == Some(&r.version))
        {
            return;
        }
        self.start_install(true, cx);
    }

    /// Download the update and check it against the release's checksums, in
    /// the background; it then waits for Plugged to quit (or Restart now).
    /// `quiet`: a failed download says nothing and is tried at the next check.
    fn start_install(&mut self, quiet: bool, cx: &mut Context<Self>) {
        let UpdateState::Available(r) = &self.update else {
            return;
        };
        let Some(method) = crate::install::supported() else {
            return;
        };
        let r = r.clone();
        self.update = UpdateState::Downloading(r.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let version = r.version.clone();
            let result = cx
                .background_executor()
                .spawn(async move { crate::install::download(&version, &method) })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.update = match result {
                    Ok(_) => UpdateState::Ready(r),
                    Err(e) if !quiet => UpdateState::Failed(e),
                    Err(_) => UpdateState::Available(r),
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Restart now: install the downloaded update and open the new version.
    pub(super) fn restart_to_update(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update, UpdateState::Ready(_)) {
            crate::install::relaunch_after_install();
            cx.quit();
        }
    }

    /// Whether a downloaded update waits for Plugged to quit.
    pub(super) fn update_ready(&self) -> bool {
        matches!(self.update, UpdateState::Ready(_))
    }

    pub(super) fn set_update_install(&mut self, on: bool, cx: &mut Context<Self>) {
        self.update_install = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.update_install = on) })
            .detach();
        if on {
            self.install_automatically(false, cx);
        }
        cx.notify();
    }

    /// The version in the title bar's Update pill, unless the user skipped it.
    pub(super) fn update_pill(&self) -> Option<&str> {
        match &self.update {
            UpdateState::Available(r) | UpdateState::Downloading(r)
                if self.skipped_update.as_deref() != Some(&r.version) =>
            {
                Some(&r.version)
            }
            UpdateState::Ready(r) => Some(&r.version),
            _ => None,
        }
    }

    pub(super) fn set_update_auto(&mut self, on: bool, cx: &mut Context<Self>) {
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

    /// Settings › Updates.
    pub(super) fn updates(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let channel = Channel::current();
        let button = |id: &'static str, label: String, primary: bool| {
            div()
                .id(id)
                .h(px(26.0))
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
        let col = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(10.0))
            .rounded(px(10.0))
            .bg(t.well)
            .text_size(px(12.0));
        // The Store and Flatpak bring their own updates: no check here.
        if let Some(hint) = channel.hint() {
            return col
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().min_w_0().text_color(t.muted).child(hint))
                        .when(channel == Channel::Store, |e| {
                            e.child(
                                button("update-store", tr("open-store").into(), false)
                                    .tooltip(tip(t, tr("open-store-tip")))
                                    .press(cx.listener(|_, _: &ClickEvent, _, cx| {
                                        cx.open_url("ms-windows-store://downloadsandupdates")
                                    })),
                            )
                        }),
                )
                .into_any_element();
        }
        let (status, color): (String, Hsla) = match &self.update {
            UpdateState::Idle if self.update_auto => (tr("update-daily").into(), t.muted),
            UpdateState::Idle => (tr("update-off").into(), t.muted),
            UpdateState::Checking => (tr("checking-busy").into(), t.muted),
            UpdateState::UpToDate => (tr("latest-version").into(), t.ok),
            UpdateState::Available(r) => (msg!("update-available", version = &r.version), t.accent),
            UpdateState::Downloading(r) => {
                (msg!("update-downloading", version = &r.version), t.muted)
            }
            UpdateState::Ready(r) => (msg!("update-ready", version = &r.version), t.accent),
            UpdateState::Failed(e) => (e.clone(), t.warn),
        };
        let checking = self.update == UpdateState::Checking;
        let on = self.update_auto;
        let check_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(div().flex_1().min_w_0().text_color(color).child(status))
            .child(
                button(
                    "update-check",
                    if checking {
                        tr("checking").into()
                    } else {
                        tr("check-now").into()
                    },
                    false,
                )
                .when(checking, |e| e.gap(px(6.0)).child(spinner(12.0, t.muted)))
                .tooltip(tip(t, tr("update-check-help")))
                .press(cx.listener(|this, _: &ClickEvent, _, cx| this.check_for_updates(true, cx))),
            );
        let auto_row = div()
            .id("update-auto")
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .text_color(t.muted)
            .press(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_update_auto(!on, cx)))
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
            .child(tr("check-daily"));
        let mut col = col.child(check_row);
        let installer = crate::install::supported();
        if let UpdateState::Downloading(_) | UpdateState::Ready(_) = &self.update {
            let ready = self.update_ready();
            col = col.child(div().flex().gap(px(8.0)).child(if ready {
                button("update-restart", tr("restart-now").into(), true)
                    .flex_1()
                    .tooltip(tip(t, tr("restart-tip")))
                    .press(cx.listener(|this, _: &ClickEvent, _, cx| this.restart_to_update(cx)))
            } else {
                button("update-downloading", tr("downloading").into(), true)
                    .flex_1()
                    .gap(px(6.0))
                    .child(spinner(12.0, t.bg))
                    .tooltip(tip(t, tr("downloading-tip")))
            }));
        }
        if let UpdateState::Available(r) = &self.update {
            let url = r.url.clone();
            let notes = format!("{REPO}/blob/main/CHANGELOG.md");
            let mut row = div().flex().gap(px(8.0));
            row =
                match channel.command() {
                    None if installer.is_some() => row.child(
                        button("update-install", tr("install").into(), true)
                            .flex_1()
                            .tooltip(tip(t, tr("install-tip")))
                            .press(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.start_install(false, cx)
                            })),
                    ),
                    Some(cmd) => row.child(
                        button(
                            "update-copy",
                            if self.update_copied {
                                tr("update-copied").into()
                            } else {
                                msg!("copy-cmd", command = cmd)
                            },
                            true,
                        )
                        .flex_1()
                        .tooltip(tip(t, msg!("copy-cmd-tip", command = cmd)))
                        .press(cx.listener(
                            move |this, _: &ClickEvent, _, cx| this.copy_update_command(cmd, cx),
                        )),
                    ),
                    None => row.child(
                        button("update-download", tr("download").into(), true)
                            .flex_1()
                            .tooltip(tip(t, tr("release-page-tip")))
                            .press(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&url))),
                    ),
                };
            row = row.child(
                button("update-notes", tr("whats-new").into(), false)
                    .tooltip(tip(t, tr("changelog-tip")))
                    .press(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&notes))),
            );
            if self.update_pill().is_some() {
                row = row.child(
                    button("update-skip", tr("skip").into(), false)
                        .tooltip(tip(t, tr("skip-tip")))
                        .press(cx.listener(|this, _: &ClickEvent, _, cx| this.skip_update(cx))),
                );
            }
            col = col.child(row);
        }
        let col = col.child(auto_row);
        let Some(method) = installer else {
            return col.into_any_element();
        };
        let install_on = self.update_install;
        col.child(
            div()
                .id("update-install-auto")
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .text_color(t.muted)
                .tooltip(tip(t, method.hint()))
                .press(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_update_install(!install_on, cx)
                }))
                .child(
                    div()
                        .size(px(14.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if install_on { t.accent } else { t.faint })
                        .when(install_on, |e| {
                            e.bg(t.accent).child(ico("check", 10.0, t.bg))
                        }),
                )
                .child(tr("auto-install")),
        )
        .into_any_element()
    }
    /// Settings › About.
    pub(super) fn about_section(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let link =
            |id: &'static str, icon_name: &'static str, label: &'static str, path: &'static str| {
                div()
                    .id(id)
                    .flex_1()
                    .h(px(30.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(7.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(t.raised)
                    .shadow(t.elev())
                    .hover(|e| e.bg(t.hover))
                    .tooltip(tip(t, msg!("open-url", url = format!("{REPO}{path}"))))
                    .press(cx.listener(move |_, _: &ClickEvent, _, cx| {
                        cx.open_url(&format!("{REPO}{path}"))
                    }))
                    .child(ico(icon_name, 13.0, t.muted))
                    .child(label)
            };
        let fact = |k: &'static str, v: String, mono: bool| {
            div()
                .flex()
                .gap(px(10.0))
                .child(div().w(px(80.0)).flex_none().text_color(t.faint).child(k))
                .child(line_w(v, 300.0).when(mono, |e| e.font_family(MONO)))
        };
        let text_link = |id: &'static str, label: &'static str, path: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .text_color(t.accent)
                .hover(|e| e.underline())
                .tooltip(tip(t, msg!("open-url", url = format!("{REPO}{path}"))))
                .press(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.open_url(&format!("{REPO}{path}"))
                }))
                .child(label)
        };
        let repo_short = REPO.trim_start_matches("https://").to_string();
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .pt(px(4.0))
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
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(17.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Plugged"),
                            )
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_size(px(11.5))
                                    .text_color(t.faint)
                                    .child(msg!("version", version = update::running())),
                            ),
                    ),
            )
            .child(div().text_color(t.muted).child(tr("about-summary")))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .text_size(px(12.0))
                    .child(fact(tr("source"), repo_short, true))
                    .child(fact(tr("licence"), tr("licence-name").into(), false))
                    .child(fact(tr("privacy"), tr("privacy-summary").into(), false))
                    .child(fact(tr("safety"), tr("safety-summary").into(), false)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(link("about-repo", "external", "GitHub", ""))
                    .child(link(
                        "about-issue",
                        "warn",
                        tr("report-issue"),
                        "/issues/new",
                    ))
                    .child(link(
                        "about-releases",
                        "history",
                        tr("releases"),
                        "/releases",
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap(px(16.0))
                    .text_size(px(11.5))
                    .child(text_link(
                        "about-privacy",
                        tr("privacy-policy"),
                        "/blob/main/PRIVACY.md",
                    ))
                    .child(text_link("about-terms", tr("terms"), "/blob/main/TERMS.md"))
                    .child(text_link(
                        "about-licence",
                        tr("licence"),
                        "/blob/main/LICENSE",
                    )),
            )
            .into_any_element()
    }
}
