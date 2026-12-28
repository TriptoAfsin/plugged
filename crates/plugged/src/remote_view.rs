// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settings › Remote view and the single active hardware source (F45).

use super::*;
use plugged_remote::{Error, Event as RemoteEvent, Session};
use std::mem::take;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Id,
    Code,
    Relay,
}

#[derive(Default)]
pub(super) struct Remote {
    guest: bool,
    id: String,
    code: String,
    relay: String,
    field: Option<Field>,
    copied: Option<Field>,
    reveal: bool,
    peer: Option<String>,
    error: Option<Error>,
    session: Option<(Session, gpui::Task<()>)>,
    local: Option<LocalView>,
}

// Move the local source aside on authentication, not while typing or dialing.
// Nothing in the session's event log, selection or navigation survives it.
struct LocalView {
    snap: Option<Snapshot>,
    issues: Vec<Issue>,
    history: History,
    tracker: DropoutTracker,
    selected: Option<String>,
    tab: Tab,
    device_tab: Tab,
    view: ViewMode,
    back: Vec<Tab>,
    forward: Vec<Tab>,
    find: String,
    filters: Vec<Filter>,
    folded: std::collections::HashSet<String>,
    live: bool,
    last_scan: Option<(u8, u8)>,
    changes: Option<usize>,
}

impl Remote {
    pub(super) fn active(&self) -> bool {
        self.session.is_some() || self.error.is_some()
    }

    pub(super) fn blur(&mut self) {
        self.field = None;
        self.reveal = false;
        if self.session.is_none() {
            self.code.clear();
        }
    }

    fn status(&self) -> String {
        if let Some(error) = &self.error {
            error.message().into()
        } else if let Some(peer) = &self.peer {
            if self.guest {
                msg!("remote-viewing", peer = peer)
            } else {
                msg!("remote-sharing", peer = peer)
            }
        } else if !self.guest && !self.id.is_empty() {
            tr("remote-waiting").into()
        } else {
            tr("remote-connecting").into()
        }
    }

    fn stop_label(&self) -> &'static str {
        if self.session.is_none() {
            tr("remote-close")
        } else if !self.guest && (!self.id.is_empty() || self.peer.is_some()) {
            tr("remote-stop")
        } else if self.peer.is_some() {
            tr("remote-disconnect")
        } else {
            tr("remote-cancel")
        }
    }
}

impl Main {
    pub(super) fn visiting(&self) -> bool {
        self.remote.local.is_some()
    }

    pub(super) fn quit_remote(&mut self, cx: &mut Context<Self>) -> gpui::Task<()> {
        let session = self.remote.session.take().map(|(session, _)| session);
        cx.background_executor().spawn(async move {
            if let Some(session) = session {
                session.finish();
            }
        })
    }

    pub(super) fn tray_source(&self) -> (Option<&Snapshot>, &[Issue], &History) {
        match &self.remote.local {
            Some(local) => (local.snap.as_ref(), &local.issues, &local.history),
            None => (self.snap.as_ref(), &self.issues, &self.history),
        }
    }

    pub(super) fn publish_local(&self, snap: &Snapshot) {
        if !self.remote.guest
            && self.remote.peer.is_some()
            && let Some((session, _)) = &self.remote.session
        {
            session.publish(snap.clone(), self.live);
        }
    }

    pub(super) fn refresh_source(&self) {
        if self.visiting()
            && let Some((session, _)) = &self.remote.session
        {
            session.rescan();
        } else {
            let _ = self.refresh.try_send(());
        }
    }

    fn begin_visit(&mut self) {
        self.remote.local = Some(LocalView {
            snap: self.snap.take(),
            issues: take(&mut self.issues),
            history: take(&mut self.history),
            tracker: take(&mut self.tracker),
            selected: self.selected.take(),
            tab: self.tab,
            device_tab: self.device_tab,
            view: self.view,
            back: take(&mut self.nav_back),
            forward: take(&mut self.nav_forward),
            find: take(&mut self.find),
            filters: take(&mut self.filters),
            folded: take(&mut self.tree_folded),
            live: self.live,
            last_scan: self.last_scan.take(),
            changes: self.changes.take(),
        });
        self.tab = Tab::All;
        self.device_tab = Tab::All;
        self.view = ViewMode::Cards;
        self.live = false;
        self.source_changed();
    }

    fn source_changed(&mut self) {
        self.nav_seen = self.tab;
        self.scanning = false;
        self.renaming = None;
        self.issue_menu = None;
        self.engines_open = false;
        self.export_open = false;
        self.raw_open = false;
        self.filter_open = false;
        self.views_open = false;
        self.more_open = false;
        self.snap_gen += 1;
        self.filtered.take();
    }

    fn stop_remote(&mut self, error: Option<Error>, cx: &mut Context<Self>) {
        self.remote.session = None;
        self.remote.peer = None;
        // Let the Guest retry a bad passcode without retyping the Host ID.
        if !self.remote.guest || error.is_none() {
            self.remote.id.clear();
        }
        self.remote.error = error;
        self.remote.copied = None;
        self.remote.blur();
        if let Some(local) = self.remote.local.take() {
            self.snap = local.snap;
            self.issues = local.issues;
            self.history = local.history;
            self.tracker = local.tracker;
            self.selected = local.selected;
            self.tab = local.tab;
            self.device_tab = local.device_tab;
            self.view = local.view;
            self.nav_back = local.back;
            self.nav_forward = local.forward;
            self.find = local.find;
            self.filters = local.filters;
            self.tree_folded = local.folded;
            self.live = local.live;
            self.last_scan = local.last_scan;
            self.changes = local.changes;
            self.source_changed();
            self.refresh_source();
        }
        cx.notify();
    }

    fn start_remote(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        let r = &mut self.remote;
        r.field = None;
        r.error = None;
        let (tx, rx) = smol::channel::bounded(2);
        match Session::start(r.guest.then_some(&r.id), &r.code, &r.relay, move |event| {
            let _ = tx.send_blocking(event);
        }) {
            Err(error) => r.error = Some(error),
            Ok(session) => {
                r.code.clear();
                let task = cx.spawn(async move |this, cx| {
                    while let Ok(event) = rx.recv().await {
                        if this.update(cx, |m, cx| m.remote_event(event, cx)).is_err() {
                            break;
                        }
                    }
                });
                self.remote.session = Some((session, task));
            }
        }
        cx.notify();
    }

    fn remote_event(&mut self, event: RemoteEvent, cx: &mut Context<Self>) {
        match event {
            RemoteEvent::Waiting { id, passcode } => {
                self.remote.id = id;
                self.remote.code = passcode;
            }
            RemoteEvent::Connected(peer) => {
                self.remote.peer = Some(peer.chars().take(8).collect());
                self.remote.code.clear();
                self.remote.id.clear();
                self.remote.reveal = false;
                if self.remote.guest {
                    self.begin_visit();
                    if self.settings_section == settings_view::Section::Remote {
                        self.close_settings(cx);
                    }
                }
            }
            RemoteEvent::Read => self.refresh_source(),
            RemoteEvent::Snapshot(snap, live) => {
                self.live = live;
                self.apply_view(*snap, cx);
            }
            RemoteEvent::Ended(result) => self.stop_remote(result.err(), cx),
        }
        cx.notify();
    }

    pub(super) fn remote_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.settings_open
            || self.settings_closing
            || self.settings_section != settings_view::Section::Remote
            || self.remote.session.is_some()
        {
            return;
        }
        let k = &event.keystroke;
        let r = &mut self.remote;
        if k.key == "tab" {
            window.focus(&self.focus);
            let first = if r.guest { Field::Id } else { Field::Code };
            r.field = Some(match (r.field, k.modifiers.shift) {
                (Some(Field::Id), false) | (Some(Field::Relay), true) => Field::Code,
                (Some(Field::Code), false) | (None | Some(Field::Id), true) => Field::Relay,
                (Some(Field::Code), true) if !r.guest => Field::Relay,
                _ => first,
            });
        } else if let Some(field) = r.field {
            let value = match field {
                Field::Id => &mut r.id,
                Field::Code => &mut r.code,
                Field::Relay => &mut r.relay,
            };
            let shortcut = k.modifiers.control || k.modifiers.platform;
            match k.key.as_str() {
                "enter" => {
                    self.start_remote(window, cx);
                    return;
                }
                "backspace" => {
                    value.pop();
                }
                "a" if shortcut => value.clear(),
                "v" if shortcut => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        value.push_str(text.trim());
                    }
                }
                _ if !shortcut && !k.modifiers.alt && !k.modifiers.function => {
                    let Some(ch) = &k.key_char else { return };
                    value.push_str(ch);
                }
                _ => return,
            }
            r.error = None;
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Main {
    fn remote_button(
        &self,
        id: &'static str,
        label: &'static str,
        t: &Theme,
    ) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .flex_none()
            .h(px(28.0))
            .px(px(11.0))
            .flex()
            .items_center()
            .rounded(px(7.0))
            .bg(t.raised)
            .shadow(t.elev())
            .cursor_pointer()
            .hover(|e| e.opacity(0.9))
            .child(label)
    }

    pub(super) fn remote_strip(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.remote;
        let (bg, ink) = if r.error.as_ref().is_some_and(|e| *e != Error::Disconnected) {
            (t.warn_bg, t.warn)
        } else {
            (t.sel_bg, t.accent)
        };
        let status = r.status();
        div()
            .id("remote-strip")
            .flex()
            .flex_none()
            .h(px(38.0))
            .items_center()
            .bg(bg)
            .px(px(14.0))
            .gap(px(9.0))
            .child(ico("monitor", 15.0, ink))
            .child(
                div()
                    .id("remote-status")
                    .flex_1()
                    .min_w_0()
                    .cursor_pointer()
                    .tooltip(tip(t, tr("remote-title")))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.open_settings(Some(settings_view::Section::Remote), cx)
                    }))
                    .child(line(status).font_weight(FontWeight::SEMIBOLD)),
            )
            .child(
                self.remote_button("remote-end", r.stop_label(), t)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.stop_remote(None, cx)),
                    ),
            )
            .into_any_element()
    }

    fn remote_field(&self, field: Field, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.remote;
        let (id, label, value, hint) = match field {
            Field::Id => ("remote-id", tr("remote-id"), &r.id, ""),
            Field::Code => (
                "remote-code",
                tr("remote-code"),
                &r.code,
                if r.guest { "" } else { tr("remote-auto") },
            ),
            Field::Relay => (
                "remote-relay",
                tr("remote-relay"),
                &r.relay,
                tr("remote-default"),
            ),
        };
        let sharing = r.session.is_some();
        let focused = r.field == Some(field);
        let mut text = if field == Field::Code && !r.reveal {
            "•".repeat(value.chars().count())
        } else {
            value.clone()
        };
        if !sharing && text.chars().count() > 46 {
            text = format!(
                "…{}",
                text.chars()
                    .skip(text.chars().count() - 45)
                    .collect::<String>()
            );
        }
        let content = div()
            .flex_1()
            .min_w_0()
            .text_size(px(12.0))
            .font_family(MONO);
        let content = if sharing {
            content.child(text).into_any_element()
        } else {
            content
                .id(id)
                .h(px(31.0))
                .px(px(9.0))
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .rounded(px(7.0))
                .cursor_text()
                .bg(t.well)
                .border_1()
                .border_color(if focused { t.accent } else { t.line })
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.remote.field = Some(field);
                    window.focus(&this.focus);
                    cx.notify();
                }))
                .when(!text.is_empty(), |e| e.child(text))
                .when(focused, |e| {
                    e.child(div().w(px(1.5)).h(px(14.0)).bg(t.accent))
                })
                .when(value.is_empty(), |e| e.text_color(t.faint).child(hint))
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(div().text_size(px(11.5)).text_color(t.muted).child(label))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .items_center()
                    .child(content)
                    .when(sharing && field == Field::Code, |row| {
                        row.child(
                            self.remote_button(
                                "remote-reveal",
                                if r.reveal {
                                    tr("remote-hide")
                                } else {
                                    tr("remote-show")
                                },
                                t,
                            )
                            .on_click(cx.listener(
                                |this, _: &ClickEvent, _, cx| {
                                    this.remote.reveal = !this.remote.reveal;
                                    cx.notify();
                                },
                            )),
                        )
                    })
                    .when(sharing, |row| {
                        row.child(
                            self.remote_button(
                                id,
                                if r.copied == Some(field) {
                                    tr("copied")
                                } else {
                                    tr("copy")
                                },
                                t,
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, _, cx| {
                                    let r = &mut this.remote;
                                    let value = match field {
                                        Field::Id => &r.id,
                                        Field::Code => &r.code,
                                        Field::Relay => &r.relay,
                                    };
                                    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                                    r.copied = Some(field);
                                    cx.notify();
                                },
                            )),
                        )
                    }),
            )
            .into_any_element()
    }

    pub(super) fn remote_settings(&self, t: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let r = &self.remote;
        let mut col = div().flex().flex_col().gap(px(11.0)).text_size(px(12.5));
        let help = |text: &'static str| div().text_size(px(11.5)).text_color(t.muted).child(text);
        if r.session.is_some() {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(ico("monitor", 16.0, t.accent))
                    .child(line(r.status()).font_weight(FontWeight::SEMIBOLD)),
            );
            if !r.guest && !r.id.is_empty() {
                col = col
                    .child(help(tr("remote-invite")))
                    .child(self.remote_field(Field::Id, t, cx))
                    .child(self.remote_field(Field::Code, t, cx));
                if !r.relay.is_empty() {
                    col = col.child(self.remote_field(Field::Relay, t, cx));
                }
            }
            return col.child(
                div().flex().child(
                    self.remote_button("remote-stop", r.stop_label(), t)
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.stop_remote(None, cx)),
                        ),
                ),
            );
        }
        let mut roles = div()
            .flex()
            .gap(px(3.0))
            .p(px(3.0))
            .rounded(px(8.0))
            .bg(t.well);
        for (guest, id, label) in [
            (false, "remote-host", tr("remote-host")),
            (true, "remote-guest", tr("remote-guest")),
        ] {
            roles = roles.child(
                div()
                    .id(id)
                    .flex_1()
                    .h(px(27.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .rounded(px(6.0))
                    .when(r.guest == guest, |e| {
                        e.bg(t.raised)
                            .shadow(t.elev())
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(r.guest != guest, |e| {
                        e.text_color(t.muted).hover(|e| e.bg(t.hover))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if this.remote.guest != guest {
                            this.remote.guest = guest;
                            this.remote.error = None;
                            this.remote.code.clear();
                            this.remote.id.clear();
                        }
                        this.remote.field = Some(if guest { Field::Id } else { Field::Code });
                        window.focus(&this.focus);
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        col = col.child(roles).child(help(tr("remote-notice")));
        if r.guest {
            col = col.child(self.remote_field(Field::Id, t, cx));
        }
        col.child(self.remote_field(Field::Code, t, cx))
            .child(self.remote_field(Field::Relay, t, cx))
            .child(help(if r.relay.trim().is_empty() {
                tr("remote-public")
            } else {
                tr("remote-custom")
            }))
            .when_some(r.error.as_ref(), |e, err| {
                e.child(
                    help(err.message())
                        .when(*err != Error::Disconnected, |msg| msg.text_color(t.bad)),
                )
            })
            .child(
                div().flex().child(
                    self.remote_button(
                        "remote-start",
                        if r.guest {
                            tr("remote-join")
                        } else {
                            tr("remote-share")
                        },
                        t,
                    )
                    .bg(t.accent)
                    .text_color(t.bg)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.start_remote(window, cx)
                        }),
                    ),
                ),
            )
    }
}
