// SPDX-License-Identifier: AGPL-3.0-or-later

//! The data behind `--json` and the MCP server, in one stable shape
//! (`plugged help json`). Built for scripts and AI agents:
//!
//! - Every device has a short handle (`d-3f2a1b9c`) to ask about it again.
//!   It's a hash of Plugged's own device ID, so it stays the same between
//!   runs while the device does.
//! - OS device IDs, raw properties and Leftovers' remove commands can hold
//!   serial numbers, and what an agent reads may go to a cloud model, so
//!   they're left out unless asked for with `ids` (AGENTS.md › Privacy).

use plugged_core::{Device, Issue, Snapshot, query::Query};
use serde_json::{Value, json};

/// The shape's version: bumped only when a field changes meaning or goes.
pub const SCHEMA: u32 = 1;

/// A device's handle: `d-` and 8 hex digits (FNV-1a of its ID).
pub fn handle(d: &Device) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in d.id.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("d-{h:08x}")
}

/// The text plain words in a filter match against.
fn hay(d: &Device, snap: &Snapshot, issues: &[Issue]) -> String {
    let mut s = format!(
        "{} {} {} {} {:?}",
        d.name,
        d.kind.group(),
        d.bus_label,
        d.bus.label(),
        d.kind
    );
    if let Some(p) = d.port.as_deref().and_then(|p| snap.port(p)) {
        s.push(' ');
        s.push_str(&p.name);
    }
    if let Some(m) = &d.manufacturer {
        s.push(' ');
        s.push_str(m);
    }
    if let (Some(v), Some(p)) = (d.vendor_id, d.product_id) {
        s.push_str(&format!(" {v:04x} {p:04x} {v:04x}:{p:04x}"));
    }
    for (_, v) in &d.extra {
        s.push(' ');
        s.push_str(v);
    }
    for i in issues.iter().filter(|i| i.device == d.id) {
        s.push(' ');
        s.push_str(&i.title);
    }
    s.push(' ');
    s.push_str(&handle(d));
    s.to_lowercase()
}

/// The devices a filter (`plugged help filter`) keeps, hidden ones only
/// with `all`.
pub fn filtered<'a>(
    snap: &'a Snapshot,
    issues: &[Issue],
    filter: &str,
    all: bool,
) -> Vec<&'a Device> {
    let q = Query::parse(filter);
    snap.devices
        .iter()
        .filter(|d| all || !d.hidden)
        .filter(|d| q.keys_match(d))
        .filter(|d| {
            let h = hay(d, snap, issues);
            q.words.iter().all(|w| h.contains(w.as_str()))
        })
        .collect()
}

/// One device by handle, else by name (exact, then the only partial
/// match). Err: what to tell the caller.
pub fn find<'a>(snap: &'a Snapshot, key: &str) -> Result<&'a Device, String> {
    let k = key.trim().to_lowercase();
    if k.is_empty() {
        return Err("Give a device handle (d-…) or name. `plugged list` shows both.".into());
    }
    if let Some(d) = snap.devices.iter().find(|d| handle(d) == k) {
        return Ok(d);
    }
    if let Some(d) = snap.devices.iter().find(|d| d.name.to_lowercase() == k) {
        return Ok(d);
    }
    let partial: Vec<&Device> = snap
        .devices
        .iter()
        .filter(|d| d.name.to_lowercase().contains(&k))
        .collect();
    // Hidden plumbing shares names with what's shown (Windows lists the
    // CPU once per thread): a single visible match wins.
    let visible: Vec<&Device> = partial.iter().copied().filter(|d| !d.hidden).collect();
    if let ([one], _) | (_, [one]) = (partial.as_slice(), visible.as_slice()) {
        return Ok(one);
    }
    match partial.as_slice() {
        [one] => Ok(one),
        [] => Err(format!(
            "No device matches \"{key}\". `plugged list` shows every device."
        )),
        many => Err(format!(
            "\"{key}\" matches {} devices: {}. Use a handle to pick one.",
            many.len(),
            many.iter()
                .take(8)
                .map(|d| format!("{} ({})", d.name, handle(d)))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn speed(s: Option<plugged_core::Speed>) -> Value {
    s.map_or(Value::Null, |s| json!(s.short()))
}

pub fn issue(i: &Issue, snap: &Snapshot) -> Value {
    let d = snap.device(&i.device);
    json!({
        "device": d.map(handle),
        "device_name": d.map(|d| d.name.clone()),
        "severity": i.severity,
        "kind": i.kind,
        "title": i.title,
        "advice": i.advice,
    })
}

/// A device in a list: enough to choose one.
pub fn device_brief(d: &Device, snap: &Snapshot) -> Value {
    json!({
        "id": handle(d),
        "name": d.name,
        "kind": d.kind.group(),
        "bus": d.bus.label(),
        "bus_label": d.bus_label,
        "running": speed(d.running),
        "capable": speed(d.capable),
        "slow": d.is_slow(),
        "connected": d.connected,
        "hidden": d.hidden,
        "port": d.port.as_deref().and_then(|p| snap.port(p)).map(|p| p.name.clone()),
        "problem": !d.has_driver || d.problem != 0,
    })
}

/// Everything about one device. `ids`: also the OS's device IDs.
pub fn device_full(d: &Device, snap: &Snapshot, issues: &[Issue], ids: bool) -> Value {
    let mut v = device_brief(d, snap);
    let m = v.as_object_mut().map(std::mem::take).unwrap_or_default();
    let mut m = m;
    let port = d.port.as_deref().and_then(|p| snap.port(p));
    m.insert(
        "standard".into(),
        d.running.map_or(Value::Null, |r| json!(r.standard())),
    );
    m.insert(
        "limit".into(),
        d.limit
            .filter(|_| d.is_slow())
            .map_or(Value::Null, |l| json!(format!("{l:?}").to_lowercase())),
    );
    m.insert(
        "lanes_from".into(),
        d.lanes_from
            .map_or(Value::Null, |l| json!(format!("{l:?}").to_lowercase())),
    );
    m.insert("slot".into(), json!(d.slot));
    m.insert("port_spec".into(), json!(port.map(|p| p.spec.clone())));
    m.insert("port_capable".into(), speed(port.and_then(|p| p.capable)));
    m.insert("maker".into(), json!(d.manufacturer));
    m.insert(
        "vendor_id".into(),
        json!(d.vendor_id.map(|v| format!("0x{v:04X}"))),
    );
    m.insert(
        "product_id".into(),
        json!(d.product_id.map(|v| format!("0x{v:04X}"))),
    );
    m.insert("has_driver".into(), json!(d.has_driver));
    m.insert(
        "problem_code".into(),
        json!((d.problem != 0).then_some(d.problem)),
    );
    m.insert(
        "driver".into(),
        d.driver.as_ref().map_or(Value::Null, |dr| {
            json!({ "service": dr.service, "version": dr.version, "date": dr.date, "provider": dr.provider })
        }),
    );
    m.insert("removable".into(), json!(d.removable));
    m.insert("battery_pct".into(), json!(d.battery));
    m.insert("polling_hz".into(), json!(d.polling_hz));
    m.insert("power_ma".into(), json!(d.power_ma));
    m.insert("link".into(), json!(d.link));
    m.insert("health".into(), json!(d.health));
    m.insert(
        "facts".into(),
        Value::Object(d.extra.iter().map(|(k, v)| (k.clone(), json!(v))).collect()),
    );
    m.insert("notes".into(), json!(plugged_core::notes(d)));
    m.insert(
        "issues".into(),
        Value::Array(
            issues
                .iter()
                .filter(|i| i.device == d.id)
                .map(|i| issue(i, snap))
                .collect(),
        ),
    );
    if ids {
        m.insert("os_ids".into(), json!(d.instance_ids));
    }
    Value::Object(m)
}

pub fn summary(snap: &Snapshot, issues: &[Issue]) -> Value {
    let visible: Vec<&Device> = snap.connected().collect();
    let linked = visible.iter().filter(|d| d.running.is_some()).count();
    let full = visible
        .iter()
        .filter(|d| d.running.is_some() && !d.is_slow())
        .count();
    let count = |s: plugged_core::Severity| issues.iter().filter(|i| i.severity == s).count();
    json!({
        "schema": SCHEMA,
        "plugged": env!("CARGO_PKG_VERSION"),
        "devices": visible.len(),
        "ports": snap.ports.len(),
        "links": linked,
        "links_at_full_speed": full,
        "issues": {
            "bad": count(plugged_core::Severity::Bad),
            "warn": count(plugged_core::Severity::Warn),
            "info": count(plugged_core::Severity::Info),
        },
        "issue_list": issues.iter().map(|i| issue(i, snap)).collect::<Vec<_>>(),
        "notes": snap.notes,
    })
}

pub fn list(devices: &[&Device], snap: &Snapshot) -> Value {
    json!({
        "schema": SCHEMA,
        "count": devices.len(),
        "devices": devices.iter().map(|d| device_brief(d, snap)).collect::<Vec<_>>(),
    })
}

pub fn ports(snap: &Snapshot) -> Value {
    json!({
        "schema": SCHEMA,
        "ports": snap.ports.iter().map(|p| json!({
            "name": p.name,
            "bus": p.bus.label(),
            "spec": p.spec,
            "capable": speed(p.capable),
            "devices": snap.on_port(&p.id).map(|d| json!({
                "id": handle(d),
                "name": d.name,
                "running": speed(d.running),
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

pub fn issues(snap: &Snapshot, issues: &[Issue]) -> Value {
    json!({
        "schema": SCHEMA,
        "count": issues.len(),
        "issues": issues.iter().map(|i| issue(i, snap)).collect::<Vec<_>>(),
    })
}

/// Windows' remembered devices, Bluetooth pairings and driver packages.
/// `ids`: also the instance IDs and the pnputil commands (both can hold
/// serial numbers).
pub fn leftovers(l: &plugged_core::Leftovers, ids: bool) -> Value {
    use plugged_core::leftovers::{delete_command, remove_command};
    let care = |c: plugged_core::Care| format!("{c:?}").to_lowercase();
    json!({
        "schema": SCHEMA,
        "supported": cfg!(windows),
        "how_to_remove": "Plugged never removes anything. Devices and driver packages: run the command in an administrator terminal, or use Device Manager. Bluetooth pairings: Settings › Bluetooth & devices › Devices › Remove device.",
        "devices_not_connected": l.ghosts.iter().map(|g| {
            let mut v = json!({
                "name": g.name, "class": g.class, "last_seen": g.last_seen, "care": care(g.care),
            });
            if ids && let Some(o) = v.as_object_mut() {
                o.insert("instance_id".into(), json!(g.instance_id));
                o.insert("remove_command".into(), json!(remove_command(&g.instance_id)));
            }
            v
        }).collect::<Vec<_>>(),
        "bluetooth_pairings_not_connected": l.paired.iter().map(|p| json!({
            "name": p.name, "kind": p.kind, "last_connected": p.last_connected, "care": care(p.care),
        })).collect::<Vec<_>>(),
        "driver_packages": l.packages.iter().map(|p| json!({
            "inf": p.inf, "provider": p.provider, "class": p.class, "version": p.version,
            "date": p.date, "used_by_connected": p.in_use, "used_by_not_connected": p.ghosts,
            "usage": p.usage(), "care": care(p.care()),
            "delete_command": delete_command(&p.inf),
        })).collect::<Vec<_>>(),
        "notes": l.notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::{Bus, Kind};

    fn snap() -> Snapshot {
        let mut a = Device::new(
            r"USB\VID_0781&PID_5581\4C530001",
            "SanDisk Extreme",
            Kind::Storage,
            Bus::Usb,
        );
        a.instance_ids = vec![r"USB\VID_0781&PID_5581\4C530001".into()];
        a.running = Some(plugged_core::Speed::USB_5G);
        a.capable = Some(plugged_core::Speed::USB_10G);
        let b = Device::new(
            "pci:01",
            "NVIDIA GeForce RTX 5070",
            Kind::Graphics,
            Bus::Pcie,
        );
        Snapshot {
            devices: vec![a, b],
            ..Default::default()
        }
    }

    #[test]
    fn handles_are_stable_and_find_works() {
        let s = snap();
        let h = handle(&s.devices[0]);
        assert!(h.starts_with("d-") && h.len() == 10);
        assert_eq!(h, handle(&s.devices[0]));
        assert_eq!(find(&s, &h).map(|d| d.name.as_str()), Ok("SanDisk Extreme"));
        assert_eq!(
            find(&s, "rtx").map(|d| d.name.as_str()),
            Ok("NVIDIA GeForce RTX 5070")
        );
        assert!(find(&s, "nothing like it").is_err());
    }

    #[test]
    fn issue_keys_are_not_translated() {
        let s = snap();
        plugged_core::i18n::MESSAGES.set_language(Some("de"), &[]);
        let issues = plugged_core::issues(&s, &plugged_core::DropoutLog::default(), 0);
        let output = summary(&s, &issues);
        plugged_core::i18n::MESSAGES.set_language(Some("en"), &[]);
        assert_eq!(output["issue_list"][0]["kind"], "speed");
    }

    #[test]
    fn filters_and_privacy() {
        let s = snap();
        let issues = plugged_core::issues(&s, &plugged_core::DropoutLog::default(), 0);
        assert_eq!(filtered(&s, &issues, "bus:usb is:slow", false).len(), 1);
        assert_eq!(filtered(&s, &issues, "geforce", false).len(), 1);
        assert_eq!(filtered(&s, &issues, "-bus:usb", false).len(), 1);
        // No serial in the default output; only with `ids`.
        let quiet = device_full(&s.devices[0], &s, &issues, false).to_string();
        assert!(!quiet.contains("4C530001"), "{quiet}");
        let loud = device_full(&s.devices[0], &s, &issues, true).to_string();
        assert!(loud.contains("4C530001"));
        assert!(
            !list(&filtered(&s, &issues, "", false), &s)
                .to_string()
                .contains("4C530001")
        );
    }
}
