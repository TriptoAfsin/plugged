// SPDX-License-Identifier: AGPL-3.0-or-later

//! Issue rules: a snapshot (and the dropout log) in, a plain list out
//! (SPECIFICATION.md F04, F05, F20, F41).

use crate::dropout::DropoutLog;
use crate::model::{Bus, Device, Limit, Snapshot};
use crate::{Speed, i18n::tr, msg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Bad,
    Warn,
    Info,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueKind {
    Dropout,
    Driver,
    Speed,
    Problem,
    /// A network link: slow, half duplex, errors, weak Wi-Fi (F27).
    Network,
    /// A drive's own health report (F32).
    Health,
    /// A hub whose devices may ask for more power than it gets (F23).
    Power,
}

impl IssueKind {
    pub fn label(self) -> &'static str {
        match self {
            IssueKind::Dropout => tr("dropout"),
            IssueKind::Driver => tr("driver"),
            IssueKind::Speed => tr("speed"),
            IssueKind::Problem => tr("problem"),
            IssueKind::Network => tr("network"),
            IssueKind::Health => tr("health"),
            IssueKind::Power => tr("power"),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            IssueKind::Dropout => "dropout",
            IssueKind::Network => "ethernet",
            IssueKind::Power => "bolt",
            _ => "warn",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Issue {
    pub device: String,
    pub kind: IssueKind,
    pub severity: Severity,
    /// One line for lists: "Tripto++ Ultra (M:) runs at 5 of 10 Gbps".
    pub title: String,
    /// What to try, for the detail panel.
    pub advice: String,
}

/// The device's model, never a name the user gave it (a rename, "Sam's
/// AirPods").
pub fn model(d: &Device) -> &str {
    if d.bus == Bus::Bluetooth {
        return &d.search_query;
    }
    // A renamed device keeps its own name as "Model".
    d.extra
        .iter()
        .find(|(k, _)| k == "Model")
        .map_or(&d.name, |(_, v)| v)
}

/// An issue's message alone, to paste into a search engine, with the
/// device's model in place of a name the user gave it (AGENTS.md §3).
pub fn copy_title(issue: &Issue, device: Option<&Device>) -> String {
    device
        .and_then(|d| {
            let rest = issue.title.strip_prefix(d.name.as_str())?;
            Some(format!("{}{rest}", model(d)))
        })
        .unwrap_or_else(|| issue.title.clone())
}

/// An issue as text to paste into an AI chat: the message, what to try, and
/// the IDs that identify the hardware. Only IDs that can't hold a serial or
/// a Bluetooth address are included (AGENTS.md §3).
pub fn copy_text(issue: &Issue, device: Option<&Device>) -> String {
    let id = device.and_then(|d| {
        d.raw
            .iter()
            .find(|(k, v)| {
                k == "Hardware ID"
                    && ["PCI\\", "USB\\", "HDAUDIO\\", "ACPI\\"]
                        .iter()
                        .any(|bus| v.starts_with(bus))
            })
            .map(|(_, v)| msg!("issue-hardware-id", id = v))
            .or_else(|| {
                (d.search_query != model(d)).then(|| msg!("issue-device", model = &d.search_query))
            })
    });
    let mut out = format!("{}\n{}", copy_title(issue, device), issue.advice);
    if let Some(id) = id {
        out.push('\n');
        out.push_str(&id);
    }
    out
}

/// "5 of 10 Gbps", "PCIe 3.0 x4 instead of PCIe 4.0 x4".
pub fn ratio(r: Speed, c: Speed) -> String {
    match (r, c) {
        (Speed::Usb { mbps: a }, Speed::Usb { mbps: b }) if a >= 1_000 && b >= 1_000 => {
            msg!("ratio-gbps", running = a / 1_000, capable = b / 1_000)
        }
        (Speed::Pcie { .. }, Speed::Pcie { .. }) => {
            msg!("ratio-pcie", running = r.short(), capable = c.short())
        }
        _ => msg!("ratio", running = r.short(), capable = c.short()),
    }
}

/// A PCIe link with every lane the device has, so only the generation is lower.
fn same_lanes(running: Speed, capable: Speed) -> bool {
    matches!(
        (running, capable),
        (Speed::Pcie { width: r, .. }, Speed::Pcie { width: c, .. }) if r >= c
    )
}

/// Every issue in `snap`, worst first. `today` is the start of the day in
/// unix seconds, for dropout counts.
pub fn issues(snap: &Snapshot, dropouts: &DropoutLog, today: u64) -> Vec<Issue> {
    let mut out = Vec::new();
    for d in snap.connected() {
        let today_drops = dropouts.since(&d.id, today);
        if let Some(last) = today_drops.last() {
            let n = today_drops.len();
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Dropout,
                severity: Severity::Bad,
                title: msg!("issue-dropout", device = &d.name, count = n),
                advice: msg!("dropout-help", count = n, gap = last.gap_secs),
            });
        }
        if !d.has_driver {
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Driver,
                severity: Severity::Bad,
                title: msg!("issue-driver", device = &d.name),
                advice: tr("missing-driver-help").into(),
            });
        } else if d.problem != 0 {
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Problem,
                severity: Severity::Bad,
                title: msg!("issue-problem", device = &d.name, code = d.problem),
                advice: match &d.problem_part {
                    Some(part) => msg!("problem-part-help", code = d.problem, part = part),
                    None => msg!("problem-help", code = d.problem),
                },
            });
        }
        if d.is_slow()
            && let (Some(r), Some(c)) = (d.running, d.capable)
        {
            let what = msg!("issue-speed", device = &d.name, ratio = ratio(r, c));
            let advice = match d.limit {
                _ if matches!(r, Speed::Refresh { .. }) => msg!(
                    "slow-refresh-help",
                    maximum = c.short().trim_end_matches(" Hz"),
                    running = r.short(),
                    capable = c.short()
                ),
                _ if matches!(r, Speed::Ram { .. }) => tr("slow-memory-help").to_string(),
                _ if same_lanes(r, c) => msg!(
                    "slow-generation-help",
                    running = r.short(),
                    capable = c.short()
                ),
                _ if matches!(r, Speed::Pcie { .. })
                    && d.lanes_from == Some(crate::LaneSource::Chipset) =>
                {
                    tr("slow-chipset-help").to_string()
                }
                _ if matches!(r, Speed::Pcie { .. }) => tr("slow-pcie-help").to_string(),
                // Name the free port to move it to, when there is one (F21).
                Some(l @ (Limit::Port | Limit::Hub)) => {
                    let here = d
                        .port
                        .as_deref()
                        .and_then(|p| snap.port(p))
                        .map(|p| p.name.as_str());
                    match (crate::ports::faster_free(snap, r, c), here) {
                        (Some(free), Some(here)) => msg!(
                            "faster-port-help",
                            here = here,
                            running = r.short(),
                            free = &free.name,
                            speed = free.capable.map(|s| s.short()).unwrap_or_default()
                        ),
                        _ if l == Limit::Hub => tr("slow-hub-help").to_string(),
                        _ => tr("slow-port-help").to_string(),
                    }
                }
                Some(Limit::CableOrAdapter) => tr("slow-cable-help").to_string(),
                _ => tr("slow-other-help").to_string(),
            };
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Speed,
                severity: Severity::Warn,
                title: what,
                advice,
            });
        }
    }
    for d in snap.connected() {
        out.extend(crate::netlink::issues(d));
        out.extend(crate::health::issues(d));
    }
    for d in &snap.devices {
        if let Some(p) = d.hub_power {
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Power,
                severity: Severity::Warn,
                title: msg!(
                    "issue-hub-power",
                    device = &d.name,
                    asks = p.asks,
                    gets = p.gets
                ),
                advice: tr("hub-power-help").into(),
            });
        }
    }
    out.sort_by_key(|i| i.severity);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dropout::Dropout;
    use crate::model::Kind;

    #[test]
    fn monitor_below_its_best_refresh_rate() {
        let mut m = Device::new("mon", "Mi Monitor", Kind::Monitor, Bus::Display);
        m.running = Some(Speed::Refresh { hz: 60 });
        m.capable = Some(Speed::Refresh { hz: 144 });
        let snap = Snapshot {
            devices: vec![m.clone()],
            ..Default::default()
        };
        let list = issues(&snap, &DropoutLog::default(), 0);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].severity, Severity::Warn);
        assert_eq!(list[0].title, "Mi Monitor runs at 60 Hz of 144 Hz");
        assert!(
            list[0].advice.contains("Choose 144 Hz"),
            "{}",
            list[0].advice
        );
        // At its best: nothing.
        m.running = Some(Speed::Refresh { hz: 144 });
        let snap = Snapshot {
            devices: vec![m],
            ..Default::default()
        };
        assert!(issues(&snap, &DropoutLog::default(), 0).is_empty());
    }

    #[test]
    fn copied_text_names_the_model_and_no_private_ids() {
        let issue = |d: &Device| Issue {
            device: d.id.clone(),
            kind: IssueKind::Speed,
            severity: Severity::Warn,
            title: format!("{} runs at 5 of 10 Gbps", d.name),
            advice: "Try a faster port.".into(),
        };
        // Renamed by the user: the model is copied, not their name for it.
        let mut ssd = Device::new("ssd", "Sam's backup", Kind::Storage, Bus::Usb);
        ssd.extra.push(("Model".into(), "Samsung T7".into()));
        ssd.search_query = "Samsung T7 USB VID_04E8 PID_4001".into();
        assert_eq!(
            copy_title(&issue(&ssd), Some(&ssd)),
            "Samsung T7 runs at 5 of 10 Gbps"
        );
        assert_eq!(
            copy_text(&issue(&ssd), Some(&ssd)),
            "Samsung T7 runs at 5 of 10 Gbps\nTry a faster port.\nDevice: Samsung T7 USB VID_04E8 PID_4001"
        );
        ssd.raw
            .push(("Hardware ID".into(), "USB\\VID_04E8&PID_4001".into()));
        assert!(
            copy_text(&issue(&ssd), Some(&ssd)).ends_with("\nHardware ID: USB\\VID_04E8&PID_4001")
        );
        // Bluetooth: no owner's name, and no address from the hardware ID.
        let mut pods = Device::new("bt", "Sam's AirPods", Kind::Headphones, Bus::Bluetooth);
        pods.search_query = "AirPods Pro".into();
        pods.raw
            .push(("Hardware ID".into(), "BTHENUM\\Dev_A1B2C3D4E5F6".into()));
        assert_eq!(
            copy_text(&issue(&pods), Some(&pods)),
            "AirPods Pro runs at 5 of 10 Gbps\nTry a faster port."
        );
        // The device is gone by now: the message as shown.
        assert_eq!(
            copy_text(&issue(&pods), None),
            "Sam's AirPods runs at 5 of 10 Gbps\nTry a faster port."
        );
    }

    #[test]
    fn slow_usb_drive_and_missing_driver() {
        let mut ssd = Device::new("ssd", "Tripto++ Ultra (M:)", Kind::Storage, Bus::Usb);
        ssd.running = Some(Speed::USB_5G);
        ssd.capable = Some(Speed::USB_10G);
        ssd.limit = Some(Limit::Port);
        let mut odd = Device::new("odd", "Unknown USB device", Kind::Unknown, Bus::Usb);
        odd.has_driver = false;
        let snap = Snapshot {
            devices: vec![ssd, odd],
            ..Default::default()
        };
        let list = issues(&snap, &DropoutLog::default(), 0);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].kind, IssueKind::Driver);
        assert_eq!(list[1].title, "Tripto++ Ultra (M:) runs at 5 of 10 Gbps");
    }

    #[test]
    fn slow_drive_is_told_which_free_port_is_faster() {
        let mut ssd = Device::new("ssd", "Samsung T7", Kind::Storage, Bus::Usb);
        ssd.running = Some(Speed::USB_HIGH);
        ssd.capable = Some(Speed::USB_10G);
        ssd.limit = Some(Limit::Port);
        ssd.port = Some("a".into());
        let port = |id: &str, capable, place: &str, n: &str| {
            let mut p = crate::model::Port {
                id: id.into(),
                name: String::new(),
                kind: crate::model::PortKind::UsbA,
                bus: Bus::Usb,
                capable: Some(capable),
                user_visible: true,
                on_usb2_hub: false,
                spec: String::new(),
                place: None,
                number: None,
            };
            p.put(place, n);
            p
        };
        let mut snap = Snapshot {
            devices: vec![ssd],
            ports: vec![port("a", Speed::USB_HIGH, "Rear USB", "1")],
            ..Default::default()
        };
        let advice = |s: &Snapshot| issues(s, &DropoutLog::default(), 0)[0].advice.clone();
        assert_eq!(advice(&snap), tr("slow-port-help"));
        snap.ports
            .push(port("b", Speed::USB_5G, "USB controller 2", "3"));
        assert_eq!(
            advice(&snap),
            "Rear USB · port 1 runs it at 480 Mbps. USB controller 2 · port 3 is free and does \
             5 Gbps: move it there. If it's a drive, eject it first."
        );
    }

    #[test]
    fn hub_over_its_power_budget() {
        let mut hub = Device::new("hub", "USB hub", Kind::Hub, Bus::Usb);
        hub.hidden = true;
        hub.hub_power = Some(crate::model::HubPower {
            gets: 500,
            asks: 1_400,
        });
        let snap = Snapshot {
            devices: vec![hub],
            ..Default::default()
        };
        let list = issues(&snap, &DropoutLog::default(), 0);
        assert_eq!(list[0].kind, IssueKind::Power);
        assert_eq!(
            list[0].title,
            "USB hub: its devices may ask for 1400 mA, but it gets 500 mA"
        );
    }

    #[test]
    fn idle_gpu_is_not_slow_but_narrow_link_is() {
        let mut gpu = Device::new("gpu", "GPU", Kind::Graphics, Bus::Pcie);
        gpu.idles_down = true;
        gpu.running = Some(Speed::Pcie {
            generation: 1,
            width: 16,
        });
        gpu.capable = Some(Speed::Pcie {
            generation: 4,
            width: 16,
        });
        assert!(!gpu.is_slow());
        gpu.running = Some(Speed::Pcie {
            generation: 4,
            width: 8,
        });
        assert!(gpu.is_slow());
    }

    #[test]
    fn pcie_advice_matches_what_is_lower() {
        let pcie = |generation, width| Some(Speed::Pcie { generation, width });
        let advice = |running, capable| {
            let mut d = Device::new("ssd", "SSD", Kind::Storage, Bus::Storage);
            d.running = running;
            d.capable = capable;
            let snap = Snapshot {
                devices: vec![d],
                ..Default::default()
            };
            issues(&snap, &DropoutLog::default(), 0)
                .pop()
                .map(|i| i.advice)
        };
        // All four lanes: never "fewer lanes" (issue #15).
        let same = advice(pcie(2, 4), pcie(3, 4)).unwrap_or_default();
        assert!(
            same.contains("PCIe 2.0 x4 instead of PCIe 3.0 x4"),
            "{same}"
        );
        assert!(!same.contains("fewer"), "{same}");
        let fewer = advice(pcie(3, 1), pcie(3, 4)).unwrap_or_default();
        assert!(fewer.contains("fewer lanes"), "{fewer}");
        // A PCIe 4.0 drive on a PCIe 3.0 board: a note, no issue.
        assert_eq!(advice(pcie(3, 4), pcie(4, 4)), None);
    }

    #[test]
    fn dropouts_count_today_only() {
        let d = Device::new("m", "M:", Kind::Storage, Bus::Usb);
        let snap = Snapshot {
            devices: vec![d],
            ..Default::default()
        };
        let mut log = DropoutLog::default();
        log.0.insert(
            "m".into(),
            vec![
                Dropout {
                    at: 50,
                    gap_secs: 1,
                },
                Dropout {
                    at: 150,
                    gap_secs: 2,
                },
                Dropout {
                    at: 160,
                    gap_secs: 3,
                },
            ],
        );
        let list = issues(&snap, &log, 100);
        assert_eq!(list[0].title, "M: dropped out 2 times today");
    }
}
