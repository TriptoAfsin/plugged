// SPDX-License-Identifier: AGPL-3.0-or-later

//! The event log (SPECIFICATION.md F30): every connect, disconnect, dropout,
//! speed change and scan, with its time, kept for 30 days. The app saves it
//! (with the dropout log, F05) in a local file; this module only works out
//! what happened between two snapshots.

use crate::dropout::DropoutLog;
use crate::model::Snapshot;
use crate::{i18n::tr, msg};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// How long events and dropouts are kept.
pub const KEEP_SECS: u64 = 30 * 86_400;
/// The most events kept, whatever their age (a flapping hub can't grow the
/// file without end).
pub const MAX_EVENTS: usize = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Connected,
    Disconnected,
    /// A drive went and came back by itself within a minute (F05).
    Dropout,
    /// The link speed changed while connected.
    SpeedChange,
    /// Safe eject finished (F33).
    Ejected,
    /// The user scanned for hardware changes.
    Scan,
}

impl EventKind {
    pub fn label(self) -> &'static str {
        match self {
            EventKind::Connected => tr("connected"),
            EventKind::Disconnected => tr("disconnected"),
            EventKind::Dropout => tr("dropout"),
            EventKind::SpeedChange => tr("speed-changed"),
            EventKind::Ejected => tr("ejected-event"),
            EventKind::Scan => tr("scan-event"),
        }
    }
}

/// One thing that happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// Unix seconds.
    pub at: u64,
    pub kind: EventKind,
    /// The device's ID, empty for a scan.
    #[serde(default)]
    pub device: String,
    /// Its name when it happened (the device may be gone later).
    #[serde(default)]
    pub name: String,
    /// "USB · port 3", "480 Mbps → 5 Gbps", "gone 4 s"…
    #[serde(default)]
    pub detail: String,
}

/// What's saved: the events, newest last, and the dropouts per device.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub dropouts: DropoutLog,
}

impl History {
    pub fn push(&mut self, e: Event) {
        self.events.push(e);
    }

    /// Forget what's older than 30 days before `now`, and keep at most
    /// `MAX_EVENTS` events.
    pub fn prune(&mut self, now: u64) {
        let from = now.saturating_sub(KEEP_SECS);
        self.events.retain(|e| e.at >= from);
        if self.events.len() > MAX_EVENTS {
            let extra = self.events.len() - MAX_EVENTS;
            self.events.drain(..extra);
        }
        self.dropouts.prune(from);
    }

    /// What happened to one device, newest first (the detail panel's
    /// History, F43).
    pub fn of<'a>(&'a self, device: &'a str) -> impl Iterator<Item = &'a Event> {
        self.events
            .iter()
            .rev()
            .filter(move |e| !e.device.is_empty() && e.device == device)
    }

    pub fn clear(&mut self) {
        *self = History::default();
    }
}

/// Where a device is: its port's name ("Rear USB · port 3"), or its bus.
fn place(d: &crate::model::Device, snap: &Snapshot) -> String {
    match d.port.as_deref().and_then(|p| snap.port(p)) {
        Some(p) => p.name.clone(),
        None => d.bus.label().to_string(),
    }
}

/// What was just connected, for the live stats: "Ultra · 5 Gbps". The
/// fastest one when several came at once (a dock and what's on it).
pub fn arrival(old: &Snapshot, new: &Snapshot) -> Option<String> {
    let before: std::collections::HashSet<&str> = old.connected().map(|d| d.id.as_str()).collect();
    new.connected()
        .filter(|d| !before.contains(d.id.as_str()) && !d.hidden)
        .max_by_key(|d| d.running.map(|s| s.mbps()))
        .map(|d| match d.running {
            Some(s) => format!("{} · {}", d.name, s.short()),
            None => d.name.clone(),
        })
}

/// The events between `old` and `new` (taken at `now`): devices that came
/// or went, and links whose speed changed. Dropouts come from the
/// `DropoutTracker` (see `dropout_event`).
pub fn diff(old: &Snapshot, new: &Snapshot, now: u64) -> Vec<Event> {
    let before: HashMap<&str, &crate::model::Device> =
        old.connected().map(|d| (d.id.as_str(), d)).collect();
    let after: HashMap<&str, &crate::model::Device> =
        new.connected().map(|d| (d.id.as_str(), d)).collect();
    let mut out = Vec::new();
    for d in new.connected() {
        match before.get(d.id.as_str()) {
            None => out.push(Event {
                at: now,
                kind: EventKind::Connected,
                device: d.id.clone(),
                name: d.name.clone(),
                detail: match d.running {
                    Some(s) => format!("{} · {}", place(d, new), s.short()),
                    None => place(d, new),
                },
            }),
            // GPUs drop their link speed when idle: not news.
            Some(was) if !d.idles_down && was.running != d.running => {
                if let (Some(a), Some(b)) = (was.running, d.running) {
                    out.push(Event {
                        at: now,
                        kind: EventKind::SpeedChange,
                        device: d.id.clone(),
                        name: d.name.clone(),
                        detail: format!("{} → {}", a.short(), b.short()),
                    });
                }
            }
            Some(_) => {}
        }
    }
    for d in old.connected() {
        if !after.contains_key(d.id.as_str()) {
            out.push(Event {
                at: now,
                kind: EventKind::Disconnected,
                device: d.id.clone(),
                name: d.name.clone(),
                detail: place(d, old),
            });
        }
    }
    out
}

/// The event for a dropout the tracker just found.
pub fn dropout_event(snap: &Snapshot, id: &str, log: &DropoutLog, now: u64) -> Event {
    let name = snap
        .device(id)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| id.to_string());
    let gap = log
        .0
        .get(id)
        .and_then(|v| v.last())
        .map(|d| d.gap_secs)
        .unwrap_or(0);
    Event {
        at: now,
        kind: EventKind::Dropout,
        device: id.to_string(),
        name,
        detail: msg!("dropout-event", seconds = gap),
    }
}

/// Unix seconds plus a UTC offset to a local date and time:
/// (year, month, day, hour, minute).
pub fn civil(unix: u64, offset_secs: i64) -> (i64, u32, u32, u32, u32) {
    let t = unix as i64 + offset_secs;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    // Howard Hinnant's days-to-civil.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, (secs / 3_600) as u32, ((secs % 3_600) / 60) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Device, Kind};
    use crate::speed::Speed;

    fn dev(id: &str, speed: Option<Speed>) -> Device {
        let mut d = Device::new(id, id, Kind::Storage, Bus::Usb);
        d.running = speed;
        d.port = Some("usb:hub:2".into());
        d
    }

    fn snap(devs: Vec<Device>) -> Snapshot {
        let mut port = crate::model::Port {
            id: "usb:hub:2".into(),
            name: String::new(),
            kind: crate::model::PortKind::UsbA,
            bus: Bus::Usb,
            capable: None,
            user_visible: true,
            on_usb2_hub: false,
            spec: String::new(),
            place: None,
            number: None,
        };
        port.put("Rear USB", "2");
        Snapshot {
            devices: devs,
            ports: vec![port],
            ..Default::default()
        }
    }

    #[test]
    fn comes_goes_and_changes_speed() {
        let a = snap(vec![
            dev("stick", Some(Speed::USB_HIGH)),
            dev("mouse", None),
        ]);
        let b = snap(vec![
            dev("stick", Some(Speed::USB_5G)),
            dev("drive", Some(Speed::USB_10G)),
        ]);
        let ev = diff(&a, &b, 100);
        let kinds: Vec<(EventKind, &str)> =
            ev.iter().map(|e| (e.kind, e.device.as_str())).collect();
        assert_eq!(
            kinds,
            vec![
                (EventKind::SpeedChange, "stick"),
                (EventKind::Connected, "drive"),
                (EventKind::Disconnected, "mouse"),
            ]
        );
        assert_eq!(ev[0].detail, "480 Mbps → 5 Gbps");
        // The port's name, never its raw ID.
        assert_eq!(ev[1].detail, "Rear USB · port 2 · 10 Gbps");
        assert_eq!(ev[2].detail, "Rear USB · port 2");
        assert!(diff(&b, &b, 200).is_empty());
    }

    #[test]
    fn idle_gpus_and_paired_but_off_are_quiet() {
        let mut gpu = dev(
            "gpu",
            Some(Speed::Pcie {
                generation: 4,
                width: 16,
            }),
        );
        gpu.idles_down = true;
        let mut idle = gpu.clone();
        idle.running = Some(Speed::Pcie {
            generation: 1,
            width: 16,
        });
        assert!(diff(&snap(vec![gpu]), &snap(vec![idle]), 1).is_empty());
    }

    #[test]
    fn keeps_thirty_days_and_a_cap() {
        let mut h = History::default();
        for i in 0..(MAX_EVENTS as u64 + 10) {
            h.push(Event {
                at: KEEP_SECS + i,
                kind: EventKind::Scan,
                device: String::new(),
                name: String::new(),
                detail: String::new(),
            });
        }
        h.push(Event {
            at: 0,
            kind: EventKind::Scan,
            device: String::new(),
            name: String::new(),
            detail: String::new(),
        });
        h.prune(KEEP_SECS + 20);
        assert_eq!(h.events.len(), MAX_EVENTS);
        assert!(h.events.iter().all(|e| e.at >= 20));
        let text = serde_json::to_string(&h).unwrap_or_default();
        assert_eq!(serde_json::from_str::<History>(&text).ok(), Some(h));
        assert_eq!(
            serde_json::from_str::<History>("{}").ok(),
            Some(History::default())
        );
    }

    #[test]
    fn one_devices_history_newest_first() {
        let ev = |at, device: &str| Event {
            at,
            kind: EventKind::Connected,
            device: device.into(),
            name: String::new(),
            detail: String::new(),
        };
        let mut h = History::default();
        for e in [ev(1, "a"), ev(2, "b"), ev(3, ""), ev(4, "a")] {
            h.push(e);
        }
        assert_eq!(h.of("a").map(|e| e.at).collect::<Vec<_>>(), [4, 1]);
        assert_eq!(h.of("").count(), 0);
    }

    #[test]
    fn dates() {
        assert_eq!(civil(0, 0), (1970, 1, 1, 0, 0));
        // 2026-11-30 05:47 UTC, shown at UTC+6.
        assert_eq!(civil(1_796_017_620, 6 * 3600), (2026, 11, 30, 11, 47));
        assert_eq!(civil(951_782_400, 0), (2000, 2, 29, 0, 0));
    }
}
