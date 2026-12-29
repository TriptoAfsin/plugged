// SPDX-License-Identifier: AGPL-3.0-or-later

//! USB port names (DESIGN.md › Port names). Every hub numbers its ports from
//! 1, so "USB · port 1" can be four different sockets. Each port therefore
//! has a place, the heading it's listed under ("Rear USB", "USB hub 2"), and
//! a number in it. Where no heading shows, the name says both: "Rear USB ·
//! port 1".

use crate::board::Placement;
use crate::model::{Port, PortKind, Snapshot};
use crate::speed::Speed;
use crate::{i18n::tr, msg};
use std::collections::{BTreeMap, HashMap};

impl Port {
    /// Put the port at `number` in `place`, and name it after both.
    pub fn put(&mut self, place: &str, number: &str) {
        self.name = if self.kind == PortKind::UsbC {
            msg!("port-name-c", bus = place, number = number)
        } else {
            msg!("port-name", bus = place, number = number)
        };
        self.place = Some(place.to_string());
        self.number = Some(number.to_string());
    }

    /// The name under its place's heading: "Port 1", "USB-C port 1". The
    /// full name for a port that has no place.
    pub fn short_name(&self) -> String {
        match &self.number {
            Some(n) if self.kind == PortKind::UsbC => msg!("port-short-c", number = n),
            Some(n) => msg!("port-short", number = n),
            None => self.name.clone(),
        }
    }
}

/// Tell apart places with the same name: "USB hub", "USB hub" → "USB hub 1",
/// "USB hub 2". `raw` is each hub's key and name, in order.
pub fn number_places(raw: &[(String, String)]) -> HashMap<String, String> {
    let mut count: HashMap<&str, usize> = HashMap::new();
    for (_, name) in raw {
        *count.entry(name).or_default() += 1;
    }
    let mut seen: HashMap<&str, usize> = HashMap::new();
    raw.iter()
        .map(|(key, name)| {
            let n = seen.entry(name).or_default();
            *n += 1;
            let name = if count.get(name.as_str()).is_some_and(|c| *c > 1) {
                format!("{name} {n}")
            } else {
                name.clone()
            };
            (key.clone(), name)
        })
        .collect()
}

/// Move the ports the user has placed (F47) under "Rear USB" or "Front USB".
/// A port whose number is then taken twice keeps its hub's name, so no two
/// ports ever share one.
pub fn apply_placements(snap: &mut Snapshot, placed: &BTreeMap<String, Placement>) {
    let target = |p: &Port| -> Option<&'static str> {
        p.number.as_ref()?;
        match placed.get(&p.id)? {
            Placement::Back => Some(tr("rear-usb")),
            Placement::Front => Some(tr("front-usb")),
            Placement::Board => None,
        }
    };
    let mut taken: HashMap<(&'static str, String), usize> = HashMap::new();
    for p in &snap.ports {
        if let Some(place) = target(p) {
            *taken.entry((place, p.short_name())).or_default() += 1;
        }
    }
    for p in &mut snap.ports {
        if let Some(place) = target(p)
            && taken.get(&(place, p.short_name())) == Some(&1)
            && let Some(n) = p.number.clone()
        {
            p.put(place, &n);
        }
    }
}

/// The free USB port that would run a device at `wanted` or closer to it
/// than `running` does (F21). Only ports a person can reach, straight on the
/// computer, whose speed the system reports; the fastest one first.
pub fn faster_free(snap: &Snapshot, running: Speed, wanted: Speed) -> Option<&Port> {
    let mbps = |p: &Port| p.capable.map_or(0, |c| c.mbps()).min(wanted.mbps());
    snap.ports
        .iter()
        .filter(|p| matches!(p.kind, PortKind::UsbA | PortKind::UsbC))
        .filter(|p| p.user_visible && !p.on_usb2_hub && mbps(p) > running.mbps())
        .filter(|p| {
            !snap
                .devices
                .iter()
                .any(|d| d.port.as_deref() == Some(p.id.as_str()))
        })
        // The first of the fastest, so the advice doesn't change by itself.
        .rev()
        .max_by_key(|p| mbps(p))
}

/// What a hub without its own power supply gets from its port, and what the
/// devices on it may ask for together, when that's more (F23). USB 2.0
/// ports give 500 mA, USB 3 ports 900 mA.
pub fn hub_overload(gets_ma: u32, asked_ma: &[u32]) -> Option<u32> {
    let sum = asked_ma.iter().sum();
    (asked_ma.len() > 1 && sum > gets_ma).then_some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Device, Kind};

    fn port(id: &str, kind: PortKind, capable: Speed) -> Port {
        let mut p = Port {
            id: id.into(),
            name: String::new(),
            kind,
            bus: Bus::Usb,
            capable: Some(capable),
            user_visible: true,
            on_usb2_hub: false,
            spec: String::new(),
            place: None,
            number: None,
        };
        p.put("USB hub", id.rsplit(':').next().unwrap_or("1"));
        p
    }

    #[test]
    fn names_say_the_place_and_number() {
        let mut p = port("usb:a:1", PortKind::UsbA, Speed::USB_5G);
        assert_eq!(p.name, "USB hub · port 1");
        assert_eq!(p.short_name(), "Port 1");
        p.kind = PortKind::UsbC;
        p.put("Rear USB", "2");
        assert_eq!(p.name, "Rear USB · USB-C port 2");
        assert_eq!(p.short_name(), "USB-C port 2");
    }

    #[test]
    fn hubs_with_one_name_are_numbered() {
        let raw = |k: &str, n: &str| (k.to_string(), n.to_string());
        let out = number_places(&[
            raw("a", "USB hub"),
            raw("b", "USB controller 1"),
            raw("c", "USB hub"),
        ]);
        assert_eq!(out["a"], "USB hub 1");
        assert_eq!(out["b"], "USB controller 1");
        assert_eq!(out["c"], "USB hub 2");
    }

    #[test]
    fn placed_ports_move_but_never_share_a_name() {
        let mut snap = Snapshot::default();
        for id in ["usb:a:1", "usb:b:1", "usb:b:2", "usb:b:3"] {
            snap.ports.push(port(id, PortKind::UsbA, Speed::USB_5G));
        }
        let placed = [
            ("usb:a:1", Placement::Back),
            ("usb:b:1", Placement::Back),
            ("usb:b:2", Placement::Back),
            ("usb:b:3", Placement::Front),
        ]
        .map(|(k, p)| (k.to_string(), p))
        .into();
        apply_placements(&mut snap, &placed);
        let names: Vec<&str> = snap.ports.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "USB hub · port 1",
                "USB hub · port 1",
                "Rear USB · port 2",
                "Front USB · port 3"
            ]
        );
    }

    #[test]
    fn faster_port_is_free_reachable_and_faster() {
        let mut snap = Snapshot::default();
        snap.ports
            .push(port("usb:a:1", PortKind::UsbA, Speed::USB_5G));
        snap.ports
            .push(port("usb:a:2", PortKind::UsbC, Speed::USB_10G));
        snap.ports
            .push(port("usb:a:3", PortKind::UsbC, Speed::USB_10G));
        let find =
            |s: &Snapshot| faster_free(s, Speed::USB_5G, Speed::USB_10G).map(|p| p.id.clone());
        assert_eq!(find(&snap).as_deref(), Some("usb:a:2"));
        // Taken: the next one.
        let mut d = Device::new("d", "SSD", Kind::Storage, Bus::Usb);
        d.port = Some("usb:a:2".into());
        snap.devices.push(d);
        assert_eq!(find(&snap).as_deref(), Some("usb:a:3"));
        // Inside the case, or behind a USB 2.0 hub: no advice.
        snap.ports[2].user_visible = false;
        assert_eq!(find(&snap), None);
        snap.ports[2].user_visible = true;
        snap.ports[2].on_usb2_hub = true;
        assert_eq!(find(&snap), None);
    }

    #[test]
    fn overloaded_hub() {
        assert_eq!(hub_overload(500, &[500, 100]), Some(600));
        assert_eq!(hub_overload(900, &[500, 100]), None);
        // One device asking for a lot is between it and the port.
        assert_eq!(hub_overload(100, &[500]), None);
        assert_eq!(hub_overload(500, &[]), None);
    }
}
