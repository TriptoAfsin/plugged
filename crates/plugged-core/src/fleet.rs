// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fleet (SPECIFICATION.md F44): many computers in one view without a
//! server. Each computer writes its JSON report, named after its host, into
//! a folder they all reach (a network share, NFS, Syncthing). Plugged reads
//! every report in that folder. Nothing is sent anywhere by Plugged itself.

use crate::issues::{Issue, Severity};
use crate::model::Snapshot;
use serde::{Deserialize, Serialize};

/// Who wrote a report, and when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub host: String,
    /// Unix seconds.
    pub generated_at: u64,
    /// The Plugged version that wrote it.
    pub plugged: String,
}

/// The JSON report with who wrote it and when: what `plugged report --json`
/// prints and what Fleet reads. `ids`: also the OS's device IDs and raw
/// properties, which can hold serial numbers; only when the user asks.
pub fn report_json(snap: &Snapshot, issues: &[Issue], meta: &Meta, ids: bool) -> String {
    if !ids {
        let (snap, issues) = snap.without_os_ids(issues);
        return report_json(&snap, &issues, meta, true);
    }
    let v = serde_json::json!({
        "host": meta.host,
        "generated_at": meta.generated_at,
        "plugged": meta.plugged,
        "devices": snap.visible().collect::<Vec<_>>(),
        "ports": snap.ports,
        "board": snap.board,
        "issues": issues,
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// A file name for a host's report: letters, digits, `-`, `_` and `.`.
pub fn file_name(host: &str) -> String {
    let safe: String = host
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe = safe.trim_matches('.');
    format!("{}.json", if safe.is_empty() { "computer" } else { safe })
}

/// One computer, as its report describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub host: String,
    pub generated_at: u64,
    pub plugged: String,
    pub devices: usize,
    pub issues: Vec<Issue>,
}

impl Host {
    pub fn count(&self, s: Severity) -> usize {
        self.issues.iter().filter(|i| i.severity == s).count()
    }
}

/// Read one report. Reports from before 0.6 (no host) use `fallback`, the
/// file's name. None: not a Plugged report.
pub fn parse(json: &str, fallback: &str) -> Option<Host> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let devices = v.get("devices")?.as_array()?.len();
    let issues: Vec<Issue> = v
        .get("issues")
        .and_then(|i| serde_json::from_value(i.clone()).ok())
        .unwrap_or_default();
    let text = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    Some(Host {
        host: text("host")
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| fallback.to_string()),
        generated_at: v.get("generated_at").and_then(|x| x.as_u64()).unwrap_or(0),
        plugged: text("plugged").unwrap_or_default(),
        devices,
        issues,
    })
}

/// Worst first: problems, then warnings, then the rest by name.
pub fn sort(hosts: &mut [Host]) {
    hosts.sort_by(|a, b| {
        b.count(Severity::Bad)
            .cmp(&a.count(Severity::Bad))
            .then(b.count(Severity::Warn).cmp(&a.count(Severity::Warn)))
            .then(a.host.to_lowercase().cmp(&b.host.to_lowercase()))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issues::IssueKind;

    #[test]
    fn round_trip_and_names() {
        let snap = Snapshot::default();
        let issue = Issue {
            device: "n".into(),
            kind: IssueKind::Network,
            severity: Severity::Warn,
            title: "NIC links at 100 Mbps".into(),
            advice: "Cable".into(),
        };
        let meta = Meta {
            host: "nas-01".into(),
            generated_at: 1_800_000_000,
            plugged: "0.6.0".into(),
        };
        let h = parse(&report_json(&snap, &[issue], &meta, false), "x").unwrap();
        assert_eq!(
            (h.host.as_str(), h.devices, h.count(Severity::Warn)),
            ("nas-01", 0, 1)
        );
        assert_eq!(
            parse(r#"{"devices":[],"issues":[]}"#, "old-box")
                .unwrap()
                .host,
            "old-box"
        );
        assert!(parse("{}", "x").is_none());
        assert!(parse("not json", "x").is_none());
        assert_eq!(file_name("DESKTOP-7 (main)"), "DESKTOP-7__main_.json");
        assert!(!file_name("../etc/passwd").contains('/'));
    }

    #[test]
    fn serials_only_when_asked_for() {
        use crate::{Bus, Device, Kind, Port, PortKind};
        const SERIAL: &str = "4C530001230987";
        let os_id = format!(r"USB\VID_0781&PID_5581\{SERIAL}");
        let mut d = Device::new(format!("n:{os_id}"), "Stick", Kind::Storage, Bus::Usb);
        d.port = Some(format!("usb:{os_id}:1"));
        d.instance_ids = vec![os_id.clone()];
        d.raw = vec![("Instance ID".into(), os_id.clone())];
        d.eject = Some(os_id.clone());
        let issue = Issue {
            device: d.id.clone(),
            kind: IssueKind::Speed,
            severity: Severity::Warn,
            title: "Stick is slow".into(),
            advice: "Try another port".into(),
        };
        let snap = Snapshot {
            ports: vec![Port {
                id: format!("usb:{os_id}:1"),
                name: "USB port 1".into(),
                kind: PortKind::UsbA,
                bus: Bus::Usb,
                capable: None,
                user_visible: true,
                on_usb2_hub: false,
                spec: String::new(),
                place: None,
                number: None,
            }],
            devices: vec![d],
            ..Default::default()
        };
        let meta = Meta {
            host: "pc".into(),
            generated_at: 1,
            plugged: "1".into(),
        };
        let safe = report_json(&snap, std::slice::from_ref(&issue), &meta, false);
        assert!(!safe.contains(SERIAL), "{safe}");
        // What points at a device or port still finds it.
        let v: serde_json::Value = serde_json::from_str(&safe).unwrap();
        assert_eq!(v["devices"][0]["id"], v["issues"][0]["device"]);
        assert_eq!(v["devices"][0]["port"], v["ports"][0]["id"]);
        // Fleet reads the same from it.
        let host = parse(&safe, "x").unwrap();
        assert_eq!((host.devices, host.count(Severity::Warn)), (1, 1));

        let full = report_json(&snap, &[issue], &meta, true);
        assert_eq!(full.matches(SERIAL).count(), 7, "{full}");
    }
}
