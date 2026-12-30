// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged watch`: one line for every device that comes, goes, drops out or
//! changes speed, until it's stopped (SPECIFICATION.md F50).

use crate::{data, live};
use plugged_core::events::EventKind;
use serde_json::json;
use std::{io::Write, sync::mpsc};

/// The event's name in `--json`: stable, never translated.
fn name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Connected => "connected",
        EventKind::Disconnected => "disconnected",
        EventKind::Dropout => "dropout",
        EventKind::SpeedChange => "speed",
        EventKind::Ejected => "ejected",
        EventKind::Scan => "scan",
    }
}

fn line(c: &live::Change, json: bool, (h, m, s): (u8, u8, u8)) -> String {
    if json {
        return json!({
            "schema": data::SCHEMA,
            "at": c.at,
            "event": name(c.kind),
            "device": c.device,
            "name": c.name,
            "detail": c.detail,
        })
        .to_string();
    }
    format!(
        "{h:02}:{m:02}:{s:02}  {:<12}  {}  {}  {}",
        name(c.kind),
        c.name,
        c.detail,
        c.device
    )
}

pub fn run(json: bool) -> u8 {
    let (tx, rx) = mpsc::channel();
    let feed = live::Feed::start(move |s| tx.send(s).is_ok());
    if !feed.live {
        eprintln!("This system didn't let Plugged watch for changes. Use plugged list instead.");
        return 1;
    }
    let mut history = live::History::new(live::now());
    while let Ok(Some(snap)) = rx.recv() {
        let first = history.snap.is_none();
        let count = snap.connected().count();
        let changes = history.apply(snap, live::now());
        if first {
            // Not on stdout: that carries events only, for scripts.
            eprintln!("Watching {count} devices. Press Ctrl+C to stop.");
        }
        let mut out = std::io::stdout().lock();
        for c in &changes {
            // Whoever read this has gone (`plugged watch | head -1`): done.
            if writeln!(out, "{}", line(c, json, plugged_probe::local_clock())).is_err() {
                return 0;
            }
        }
        if out.flush().is_err() {
            return 0;
        }
    }
    eprintln!("Plugged couldn't go on reading the devices.");
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let c = live::Change {
            at: 7,
            kind: EventKind::Connected,
            device: "d-1".into(),
            name: "Samsung \"T7\"".into(),
            detail: "USB · Port 3".into(),
        };
        assert_eq!(
            line(&c, false, (9, 5, 0)),
            "09:05:00  connected     Samsung \"T7\"  USB · Port 3  d-1"
        );
        let j = line(&c, true, (9, 5, 0));
        assert!(!j.contains('\n'));
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["event"], "connected");
        assert_eq!(v["name"], "Samsung \"T7\"");
        assert_eq!(v["at"], 7);
    }
}
