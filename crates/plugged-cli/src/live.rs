// SPDX-License-Identifier: AGPL-3.0-or-later

//! What `plugged watch` and `plugged tui` share: snapshots read on their own
//! thread, again whenever the OS says something was plugged in or out (no
//! polling), and what changed between two of them.

use plugged_core::{
    Device, DropoutLog, DropoutTracker, Issue, Snapshot,
    events::{self, Event, EventKind},
    issues,
};
use std::{sync::mpsc, time::Duration};

/// A dock brings several devices at once: read once, this long after the
/// first notification (the app waits the same).
const SETTLE: Duration = Duration::from_millis(400);

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Text from a device, safe to print: a name can hold control characters,
/// which a terminal would obey.
pub fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

/// Reads the devices once at the start, then after every change.
pub struct Feed {
    ask: mpsc::Sender<()>,
    /// The OS tells us about changes. Without it only `rescan` reads again.
    pub live: bool,
    _watch: Option<plugged_probe::Watcher>,
}

/// Says the reading thread is gone, also when a probe panicked.
struct Gone<F: Fn(Option<Snapshot>) -> bool>(F);

impl<F: Fn(Option<Snapshot>) -> bool> Drop for Gone<F> {
    fn drop(&mut self) {
        (self.0)(None);
    }
}

impl Feed {
    /// `on` gets every snapshot, on the reading thread, and returns whether
    /// to go on; `None` means no more will come.
    pub fn start(on: impl Fn(Option<Snapshot>) -> bool + Send + 'static) -> Feed {
        let (ask, asked) = mpsc::channel();
        // Watch first, so nothing plugged in during the first read is missed.
        let changed = ask.clone();
        let watch = plugged_probe::watch(move || {
            let _ = changed.send(());
        });
        std::thread::spawn(move || {
            let on = Gone(on);
            while (on.0)(Some(plugged_probe::snapshot())) && asked.recv().is_ok() {
                std::thread::sleep(SETTLE);
                while asked.try_recv().is_ok() {}
            }
        });
        Feed {
            ask,
            live: watch.is_some(),
            _watch: watch,
        }
    }

    pub fn rescan(&self) {
        let _ = self.ask.send(());
    }
}

/// One thing that happened, ready to show.
#[derive(Debug, PartialEq)]
pub struct Change {
    pub at: u64,
    pub kind: EventKind,
    /// The device's handle (`d-3f2a1b9c`).
    pub device: String,
    pub name: String,
    /// "USB 3.2 · Port 3 · 5 Gbps", "480 Mbps → 5 Gbps", "gone 4 s".
    pub detail: String,
}

/// The latest snapshot, and the dropouts since this command started.
pub struct History {
    pub snap: Option<Snapshot>,
    tracker: DropoutTracker,
    dropouts: DropoutLog,
    since: u64,
}

impl History {
    pub fn new(now: u64) -> History {
        History {
            snap: None,
            tracker: DropoutTracker::default(),
            dropouts: DropoutLog::default(),
            since: now,
        }
    }

    /// Take the next snapshot; returns what changed (nothing for the first).
    pub fn apply(&mut self, snap: Snapshot, now: u64) -> Vec<Change> {
        let dropped = self.tracker.observe(&snap, now, &mut self.dropouts);
        let old = self.snap.take();
        let mut out = Vec::new();
        if let Some(old) = &old {
            for id in &dropped {
                let e = events::dropout_event(&snap, id, &self.dropouts, now);
                out.push(change(e, old, &snap));
            }
            for e in events::diff(old, &snap, now) {
                out.push(change(e, old, &snap));
            }
        }
        self.snap = Some(snap);
        out
    }

    pub fn issues(&self) -> Vec<Issue> {
        self.snap
            .as_ref()
            .map(|s| issues(s, &self.dropouts, self.since))
            .unwrap_or_default()
    }
}

fn change(e: Event, old: &Snapshot, new: &Snapshot) -> Change {
    let found = new
        .device(&e.device)
        .map(|d| (d, new))
        .or_else(|| old.device(&e.device).map(|d| (d, old)));
    // The event's own text for these two names the port by its OS ID, which
    // can hold a serial number (AGENTS.md §3): use the port's name.
    let detail = match (e.kind, found) {
        (EventKind::Connected | EventKind::Disconnected, Some((d, snap))) => {
            place(d, snap, e.kind == EventKind::Connected)
        }
        (EventKind::Connected | EventKind::Disconnected, None) => String::new(),
        _ => e.detail,
    };
    Change {
        at: e.at,
        kind: e.kind,
        device: found.map(|(d, _)| d.handle()).unwrap_or_default(),
        name: clean(&e.name),
        detail: clean(&detail),
    }
}

fn place(d: &Device, snap: &Snapshot, with_speed: bool) -> String {
    let port = d.port.as_deref().and_then(|p| snap.port(p));
    [
        Some(d.bus_short()),
        port.map(|p| p.name.clone()),
        d.running.filter(|_| with_speed).map(|s| s.short()),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" · ")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use plugged_core::{Bus, Kind, Port, PortKind, Speed};

    /// A slow USB drive on a port whose OS ID holds a serial number.
    pub fn drive() -> Device {
        let mut d = Device::new("USB\\SERIAL123", "Samsung T7", Kind::Storage, Bus::Usb);
        d.bus_label = "USB 3.2 Gen 2 · UASP".into();
        d.port = Some("PORT\\SERIAL123".into());
        d.running = Some(Speed::USB_HIGH);
        d.capable = Some(Speed::USB_10G);
        d.removable = true;
        d.has_driver = true;
        d.connected = true;
        d
    }

    pub fn snap(devices: Vec<Device>) -> Snapshot {
        Snapshot {
            devices,
            ports: vec![Port {
                id: "PORT\\SERIAL123".into(),
                name: "Port 3".into(),
                kind: PortKind::UsbA,
                bus: Bus::Usb,
                capable: Some(Speed::USB_10G),
                user_visible: true,
                on_usb2_hub: false,
                spec: "USB 3.2 Gen 2".into(),
                place: None,
                number: None,
            }],
            ..Snapshot::default()
        }
    }

    #[test]
    fn the_feed_reads_again_when_asked_and_ends_with_its_reader() {
        let (tx, rx) = mpsc::channel();
        let feed = Feed::start(move |s| tx.send(s.is_some()).is_ok());
        let wait = Duration::from_secs(60);
        assert_eq!(rx.recv_timeout(wait), Ok(true));
        feed.rescan();
        assert_eq!(rx.recv_timeout(wait), Ok(true));
        drop(feed);
        // Notifications may have asked for more reads first.
        while rx.recv_timeout(wait) == Ok(true) {}
    }

    #[test]
    fn first_snapshot_is_not_news() {
        let mut h = History::new(0);
        assert!(h.apply(snap(vec![drive()]), 1).is_empty());
        assert!(h.apply(snap(vec![drive()]), 2).is_empty());
    }

    #[test]
    fn plugging_in_and_out_names_the_port_not_its_id() {
        let mut h = History::new(0);
        h.apply(snap(vec![]), 1);
        let c = h.apply(snap(vec![drive()]), 2);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].kind, EventKind::Connected);
        assert_eq!(c[0].detail, "USB 3.2 Gen 2 · Port 3 · 480 Mbps");
        assert_eq!(c[0].device, drive().handle());
        let c = h.apply(snap(vec![]), 100);
        assert_eq!(c[0].kind, EventKind::Disconnected);
        assert_eq!(c[0].detail, "USB 3.2 Gen 2 · Port 3");
        assert_eq!(c[0].device, drive().handle());
        assert!(!format!("{c:?}").contains("SERIAL123"));
    }

    #[test]
    fn a_new_speed_and_a_dropout() {
        let mut h = History::new(0);
        h.apply(snap(vec![drive()]), 1);
        let mut fast = drive();
        fast.running = Some(Speed::USB_10G);
        let c = h.apply(snap(vec![fast.clone()]), 2);
        assert_eq!(c[0].kind, EventKind::SpeedChange);
        assert_eq!(c[0].detail, "480 Mbps → 10 Gbps");
        // Gone and back within a minute: a dropout, and an issue.
        h.apply(snap(vec![]), 10);
        let c = h.apply(snap(vec![fast]), 14);
        assert!(c.iter().any(|c| c.kind == EventKind::Dropout), "{c:?}");
        assert!(!format!("{c:?}").contains("SERIAL123"));
        assert_eq!(h.issues().len(), 1);
    }

    #[test]
    fn device_names_cannot_control_the_terminal() {
        assert_eq!(clean("\u{1b}[2JEvil\r\n\u{9b}1m"), "[2JEvil1m");
        let mut h = History::new(0);
        h.apply(snap(vec![]), 1);
        let mut d = drive();
        d.name = "\u{1b}]0;x\u{7}T7".into();
        assert_eq!(h.apply(snap(vec![d]), 2)[0].name, "]0;xT7");
    }
}
