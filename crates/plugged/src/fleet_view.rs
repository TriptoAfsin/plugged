// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Fleet tab (F44): every computer whose report is in a folder they all
//! reach (a network share, NFS, Syncthing), worst first. Each computer puts
//! its report there with "Put this computer's report here" or
//! `plugged report --json --to <folder>`. Nothing leaves this computer
//! unless the user picks a folder and turns that on.

use super::*;
use plugged_core::Severity;
use plugged_core::fleet::{self, Host};

impl Main {
    /// Read every report in the Fleet folder, off the UI thread.
    pub(super) fn load_fleet(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.fleet_dir.clone() else {
            return;
        };
        if self.fleet_loading {
            return;
        }
        self.fleet_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let hosts = cx
                .background_executor()
                .spawn(async move {
                    let mut hosts: Vec<Host> = std::fs::read_dir(&dir)
                        .map(|it| {
                            it.flatten()
                                .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
                                .filter(|e| e.metadata().is_ok_and(|m| m.len() < 16 << 20))
                                .filter_map(|e| {
                                    let stem = e
                                        .path()
                                        .file_stem()
                                        .map(|s| s.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    let text = std::fs::read_to_string(e.path()).ok()?;
                                    fleet::parse(&text, &stem)
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    fleet::sort(&mut hosts);
                    hosts
                })
                .await;
            let _ = this.update(cx, |m, cx| {
                m.fleet = Some(hosts);
                m.fleet_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// Write this computer's report into the Fleet folder, when that's on.
    pub(super) fn share_fleet_report(&self, cx: &mut Context<Self>) {
        let (Some(dir), true, Some(snap)) = (&self.fleet_dir, self.fleet_share, &self.snap) else {
            return;
        };
        let meta = fleet::Meta {
            host: plugged_probe::host_name(),
            generated_at: unix_now(),
            plugged: env!("CARGO_PKG_VERSION").to_string(),
        };
        let json = fleet::report_json(snap, &self.issues, &meta);
        let path = std::path::Path::new(dir).join(fleet::file_name(&meta.host));
        cx.background_executor()
            .spawn(async move {
                let tmp = path.with_extension("json.tmp");
                if std::fs::write(&tmp, json).is_ok() {
                    let _ = std::fs::rename(&tmp, &path);
                }
            })
            .detach();
    }

    fn choose_fleet_dir(&mut self, cx: &mut Context<Self>) {
        let pick = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Use this folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = pick.await else {
                return;
            };
            let Some(dir) = paths.into_iter().next() else {
                return;
            };
            let dir = dir.to_string_lossy().into_owned();
            let _ = this.update(cx, |m, cx| {
                m.fleet_dir = Some(dir.clone());
                m.fleet = None;
                cx.background_executor()
                    .spawn(async move { crate::settings::change(|s| s.fleet_dir = Some(dir)) })
                    .detach();
                m.share_fleet_report(cx);
                m.load_fleet(cx);
            });
        })
        .detach();
    }

    fn set_fleet_share(&mut self, on: bool, cx: &mut Context<Self>) {
        self.fleet_share = on;
        cx.background_executor()
            .spawn(async move { crate::settings::change(|s| s.fleet_share = on) })
            .detach();
        if on {
            self.share_fleet_report(cx);
            self.fleet = None;
        }
        cx.notify();
    }

    /// "5 min ago", "3 h ago", "2 days ago".
    fn age(at: u64) -> String {
        if at == 0 {
            return "time unknown".into();
        }
        let s = unix_now().saturating_sub(at);
        match s {
            0..=59 => "just now".into(),
            60..=3599 => format!("{} min ago", s / 60),
            3600..=86_399 => format!("{} h ago", s / 3600),
            _ => format!("{} days ago", s / 86_400),
        }
    }

    pub(super) fn fleet_list(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let button = |id: &'static str, label: &'static str, primary: bool| {
            div()
                .id(id)
                .flex_none()
                .h(px(26.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(if primary { t.accent } else { t.raised })
                .text_color(if primary { t.bg } else { t.text })
                .when(!primary, |e| e.shadow(t.elev()).hover(|e| e.bg(t.hover)))
                .when(primary, |e| e.hover(|e| e.opacity(0.9)))
                .child(label)
        };
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(14.0))
            .py(px(10.0))
            .text_size(px(12.5));
        let Some(dir) = &self.fleet_dir else {
            return list
                .child(
                    div()
                        .p(px(8.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .max_w(px(620.0))
                        .child(div().text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD).child("All your computers in one place"))
                        .child(div().text_color(t.muted).child("Pick a folder every computer can reach: a network share, an NFS mount or a Syncthing folder. Each computer puts its report there, from this tab or with plugged report --json --to <folder> in a scheduled task, and this tab lists them all, worst first. There's no server and no account; nothing leaves a computer unless you turn it on there."))
                        .child(
                            div().flex().child(
                                button("fleet-choose", "Choose a folder", true).on_click(
                                    cx.listener(|this, _: &ClickEvent, _, cx| this.choose_fleet_dir(cx)),
                                ),
                            ),
                        ),
                )
                .into_any_element();
        };
        let on = self.fleet_share;
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(8.0))
                .pb(px(6.0))
                .child(
                    line_w(dir.clone(), self.list_w - 28.0 - 300.0)
                        .font_family(MONO)
                        .text_size(px(11.0))
                        .text_color(t.faint),
                )
                .child(div().flex_1())
                .child(
                    button(
                        "fleet-refresh",
                        if self.fleet_loading {
                            "Reading..."
                        } else {
                            "Refresh"
                        },
                        false,
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.fleet = None;
                        this.load_fleet(cx)
                    })),
                )
                .child(button("fleet-change", "Change folder", false).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.choose_fleet_dir(cx)),
                )),
        );
        list = list.child(
            div()
                .id("fleet-share")
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(8.0))
                .pb(px(8.0))
                .cursor_pointer()
                .text_color(t.muted)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_fleet_share(!on, cx)))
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
                .child("Put this computer's report here (updated whenever something is plugged in or out)"),
        );
        let Some(hosts) = &self.fleet else {
            return list
                .child(div().p(px(8.0)).text_color(t.faint).child("Reading..."))
                .into_any_element();
        };
        if hosts.is_empty() {
            return list
                .child(div().p(px(8.0)).text_color(t.faint).child("No reports in this folder yet. Turn on the box above here and on each computer, or run plugged report --json --to <folder> there."))
                .into_any_element();
        }
        let w = self.list_w - 28.0 - 16.0;
        for (i, h) in hosts.iter().enumerate() {
            let bad = h.count(Severity::Bad);
            let warn = h.count(Severity::Warn);
            let stale = unix_now().saturating_sub(h.generated_at) > 2 * 86_400;
            let open = self.fleet_open.as_deref() == Some(h.host.as_str());
            let host = h.host.clone();
            let (dot, status) = if bad > 0 {
                (
                    t.bad,
                    format!("{bad} problem{}", if bad == 1 { "" } else { "s" }),
                )
            } else if warn > 0 {
                (
                    t.warn,
                    format!("{warn} warning{}", if warn == 1 { "" } else { "s" }),
                )
            } else {
                (t.ok, "OK".to_string())
            };
            list = list.child(
                div()
                    .id(("host", i))
                    .h(px(34.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_b_1()
                    .border_color(t.line)
                    .cursor_pointer()
                    .when(open, |e| e.bg(t.sel_bg))
                    .when(!open, |e| e.hover(|e| e.bg(t.hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.fleet_open = if this.fleet_open.as_deref() == Some(host.as_str()) {
                            None
                        } else {
                            Some(host.clone())
                        };
                        cx.notify();
                    }))
                    .child(div().size(px(8.0)).flex_none().rounded_full().bg(dot))
                    .child(line_w(h.host.clone(), w * 0.22).font_weight(FontWeight::SEMIBOLD))
                    .child(line_w(status, w * 0.14).text_color(dot))
                    .child(
                        line_w(
                            h.issues
                                .first()
                                .map(|i| i.title.clone())
                                .unwrap_or_default(),
                            w * 0.38,
                        )
                        .text_color(t.muted),
                    )
                    .child(line_w(format!("{} devices", h.devices), w * 0.1).text_color(t.faint))
                    .child(
                        line_w(Self::age(h.generated_at), w * 0.14)
                            .text_color(if stale { t.warn } else { t.faint })
                            .text_size(px(11.5)),
                    ),
            );
            if open {
                for (j, issue) in h.issues.iter().enumerate() {
                    let fg = match issue.severity {
                        Severity::Bad => t.bad,
                        Severity::Warn => t.warn,
                        Severity::Info => t.muted,
                    };
                    list = list.child(
                        div()
                            .id(("host-issue", i * 1000 + j))
                            .pl(px(26.0))
                            .pr(px(8.0))
                            .py(px(5.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(ico(issue.kind.icon(), 13.0, fg))
                                    .child(line_w(issue.title.clone(), w - 40.0)),
                            )
                            .child(
                                div()
                                    .pl(px(21.0))
                                    .text_size(px(11.5))
                                    .text_color(t.faint)
                                    .child(issue.advice.clone()),
                            ),
                    );
                }
                if h.issues.is_empty() {
                    list = list.child(
                        div()
                            .pl(px(26.0))
                            .py(px(5.0))
                            .text_color(t.faint)
                            .child("No issues."),
                    );
                }
                if !h.plugged.is_empty() {
                    list = list.child(
                        div()
                            .pl(px(26.0))
                            .pb(px(6.0))
                            .text_size(px(11.0))
                            .text_color(t.faint)
                            .child(format!("Reported by Plugged {}", h.plugged)),
                    );
                }
            }
        }
        list.into_any_element()
    }
}
