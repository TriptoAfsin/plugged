// SPDX-License-Identifier: AGPL-3.0-or-later

//! Bluetooth devices on macOS, from `system_profiler SPBluetoothDataType
//! -json`: System Information's read-only report of the radio and every
//! paired device, connected or not, with battery levels where the device
//! sends them. macOS 12 and later; older reports have another shape and
//! give nothing here.

use crate::bt_common::{kind, stable_id};
use crate::common::search_name;
use plugged_core::{Bus, Device, Port, PortKind, i18n::tr, msg};
use serde_json::Value;

/// The radio (when IOKit didn't find a USB one) and the paired devices.
#[derive(Debug, Default)]
pub struct Report {
    pub radio: Option<Port>,
    pub devices: Vec<Device>,
}

pub fn read() -> Option<Report> {
    let out = std::process::Command::new("/usr/sbin/system_profiler")
        .args(["SPBluetoothDataType", "-json"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(parse(&String::from_utf8_lossy(&out.stdout)))
}

/// "0x004C (Apple)", "0x4A0F" -> 0x004C, 0x4A0F.
fn hex_id(v: &Value) -> Option<u16> {
    let s = v.as_str()?.trim();
    let h = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))?;
    u16::from_str_radix(h.split_whitespace().next()?, 16).ok()
}

/// "85%" -> 85.
fn percent(v: &Value) -> Option<u8> {
    v.as_str()?
        .trim()
        .trim_end_matches('%')
        .trim()
        .parse::<u8>()
        .ok()
        .map(|p| p.min(100))
}

fn device(name: &str, p: &Value, connected: bool) -> Device {
    let s = |k: &str| {
        p.get(k)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let addr = s("device_address");
    let id = if addr.is_empty() {
        format!("bt:{name}")
    } else {
        stable_id(&addr)
    };
    let mut d = Device::new(id, name, kind(&s("device_minorType"), name), Bus::Bluetooth);
    d.bus_label = "Bluetooth".into();
    d.connected = connected;
    d.vendor_id = p.get("device_vendorID").and_then(hex_id);
    d.product_id = p.get("device_productID").and_then(hex_id);
    if d.vendor_id == Some(0x004C) {
        d.manufacturer = Some("Apple".into());
    }
    let level = |k: &str| p.get(k).and_then(percent);
    // One battery: the device's own, else the lower earbud.
    d.battery = level("device_batteryLevelMain").or_else(|| {
        match (
            level("device_batteryLevelLeft"),
            level("device_batteryLevelRight"),
        ) {
            (Some(l), Some(r)) => Some(l.min(r)),
            (l, r) => l.or(r),
        }
    });
    for (key, label) in [
        ("device_batteryLevelLeft", "Left battery"),
        ("device_batteryLevelRight", "Right battery"),
        ("device_batteryLevelCase", "Case battery"),
    ] {
        if let Some(v) = level(key) {
            d.extra.push((label.into(), format!("{v} %")));
        }
    }
    let fw = s("device_firmwareVersion");
    if !fw.is_empty() {
        d.extra.push(("Firmware".into(), fw));
    }
    let minor = s("device_minorType");
    if !minor.is_empty() {
        d.raw.push(("device_minorType".into(), minor));
    }
    let services = s("device_services");
    if !services.is_empty() {
        d.raw.push(("device_services".into(), services));
    }
    d.search_query = search_name(name);
    d
}

/// The report's shape (macOS 12+): `SPBluetoothDataType[0]` holds
/// `controller_properties`, and `device_connected` / `device_not_connected`,
/// each a list of one-key objects { "<name>": { properties } }.
pub fn parse(json: &str) -> Report {
    let mut r = Report::default();
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return r;
    };
    let Some(top) = v
        .get("SPBluetoothDataType")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
    else {
        return r;
    };
    if let Some(c) = top.get("controller_properties") {
        let s = |k: &str| {
            c.get(k)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let chip = s("controller_chipset");
        let transport = s("controller_transport");
        r.radio = Some(Port {
            id: "bt:radio".into(),
            name: if chip.is_empty() {
                tr("radio").into()
            } else {
                msg!("radio-chip", chip = chip)
            },
            kind: PortKind::BluetoothRadio,
            bus: Bus::Bluetooth,
            capable: None,
            user_visible: false,
            on_usb2_hub: false,
            spec: if transport.is_empty() {
                tr("radio").into()
            } else {
                msg!("radio-on", transport = transport)
            },
            place: None,
            number: None,
        });
    }
    for (key, connected) in [("device_connected", true), ("device_not_connected", false)] {
        for entry in top.get(key).and_then(Value::as_array).into_iter().flatten() {
            let Some(obj) = entry.as_object() else {
                continue;
            };
            for (name, props) in obj {
                r.devices.push(device(name, props, connected));
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::Kind;

    const REPORT: &str = r#"{"SPBluetoothDataType":[{
        "controller_properties":{"controller_address":"AA:BB:CC:DD:EE:FF","controller_chipset":"BCM_4387","controller_transport":"PCIe","controller_state":"attrib_on"},
        "device_connected":[
            {"Sam’s AirPods Pro":{"device_address":"11:22:33:44:55:66","device_batteryLevelCase":"60%","device_batteryLevelLeft":"100%","device_batteryLevelRight":"90%","device_firmwareVersion":"6A321","device_minorType":"Headphones","device_productID":"0x2014","device_vendorID":"0x004C"}},
            {"MX Master 3S":{"device_address":"22:33:44:55:66:77","device_batteryLevelMain":"85%","device_minorType":"Mouse","device_productID":"0xB034","device_vendorID":"0x046D"}}
        ],
        "device_not_connected":[
            {"Magic Keyboard":{"device_address":"33:44:55:66:77:88","device_minorType":"Keyboard","device_vendorID":"0x004C"}}
        ]}]}"#;

    #[test]
    fn devices_and_radio() {
        let r = parse(REPORT);
        assert_eq!(
            r.radio.as_ref().map(|p| p.name.as_str()),
            Some("Bluetooth radio · BCM_4387")
        );
        assert_eq!(r.devices.len(), 3);
        let pods = &r.devices[0];
        assert_eq!(pods.kind, Kind::Earbuds);
        assert_eq!(pods.battery, Some(90));
        assert_eq!(pods.vendor_id, Some(0x004C));
        assert_eq!(pods.search_query, "AirPods Pro");
        assert!(pods.extra.contains(&("Case battery".into(), "60 %".into())));
        assert!(!pods.id.contains("11:22"));
        let mouse = &r.devices[1];
        assert_eq!((mouse.kind, mouse.battery), (Kind::Mouse, Some(85)));
        let kb = &r.devices[2];
        assert_eq!(kb.kind, Kind::Keyboard);
        assert!(!kb.connected);
    }

    #[test]
    fn other_shapes_give_nothing() {
        let r = parse(r#"{"SPBluetoothDataType":[{"local_device_title":{}}]}"#);
        assert!(r.radio.is_none() && r.devices.is_empty());
        assert!(parse("not json").devices.is_empty());
    }
}
