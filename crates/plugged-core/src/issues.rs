// SPDX-License-Identifier: AGPL-3.0-or-later

//! Issue rules: a snapshot (and the dropout log) in, a plain list out
//! (SPECIFICATION.md F04, F05, F20, F41).

use crate::Speed;
use crate::dropout::DropoutLog;
use crate::model::{Limit, Snapshot};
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
}

impl IssueKind {
    pub fn label(self) -> &'static str {
        match self {
            IssueKind::Dropout => "Dropout",
            IssueKind::Driver => "Driver",
            IssueKind::Speed => "Speed",
            IssueKind::Problem => "Problem",
            IssueKind::Network => "Network",
            IssueKind::Health => "Health",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            IssueKind::Dropout => "dropout",
            IssueKind::Network => "ethernet",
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

/// "5 of 10 Gbps", "PCIe 3.0 x4 instead of PCIe 4.0 x4".
pub fn ratio(r: Speed, c: Speed) -> String {
    match (r, c) {
        (Speed::Usb { mbps: a }, Speed::Usb { mbps: b }) if a >= 1_000 && b >= 1_000 => {
            format!("{} of {} Gbps", a / 1_000, b / 1_000)
        }
        (Speed::Pcie { .. }, Speed::Pcie { .. }) => {
            format!("{} instead of {}", r.short(), c.short())
        }
        _ => format!("{} of {}", r.short(), c.short()),
    }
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
                title: format!(
                    "{} dropped out {} today",
                    d.name,
                    if n == 1 { "once".to_string() } else { format!("{n} times") }
                ),
                advice: format!(
                    "Dropped out {} today, last back after {} s. Often a loose cable, a worn port or a port that can't supply enough power.",
                    if n == 1 { "once".to_string() } else { format!("{n} times") },
                    last.gap_secs
                ),
            });
        }
        if !d.has_driver {
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Driver,
                severity: Severity::Bad,
                title: format!("{} has no driver", d.name),
                advice: "No driver installed. Search the hardware ID to find one.".into(),
            });
        } else if d.problem != 0 {
            out.push(Issue {
                device: d.id.clone(),
                kind: IssueKind::Problem,
                severity: Severity::Bad,
                title: format!("{} reports a problem (code {})", d.name, d.problem),
                advice: match &d.problem_part {
                    Some(part) => format!(
                        "Windows reports problem code {} on {part}, one part of this device; the rest may work normally. Open Device Manager for details.",
                        d.problem
                    ),
                    None => format!(
                        "Windows reports problem code {}. Open Device Manager for details.",
                        d.problem
                    ),
                },
            });
        }
        if d.is_slow()
            && let (Some(r), Some(c)) = (d.running, d.capable)
        {
            let what = format!("{} runs at {}", d.name, ratio(r, c));
            let advice = match d.limit {
                _ if matches!(r, Speed::Refresh { .. }) => format!("The display can refresh {} times a second at this resolution but is set to {}. Choose {} in the display settings (Windows: Settings › System › Display › Advanced display; macOS: System Settings › Displays). Laptops may lower it on battery to save power. If the higher rate isn't offered, the cable or port is the limit.", c.short().trim_end_matches(" Hz"), r.short(), c.short()),
                _ if matches!(r, Speed::Ram { .. }) => "The memory runs below its rated speed. Some boards lower it with more modules installed; otherwise check the memory settings in the BIOS (XMP or EXPO).".to_string(),
                _ if matches!(r, Speed::Pcie { .. }) && d.lanes_from == Some(crate::LaneSource::Chipset) => "The slot gives it fewer lanes than the device can use, and it sits behind the chipset, so it also shares the chipset's one link to the CPU with every other device there. A slot wired to the CPU would give it all its lanes: check the motherboard manual for which ones are.".to_string(),
                _ if matches!(r, Speed::Pcie { .. }) => "The slot gives it fewer lanes than the device can use. Many boards wire some M.2 and PCIe slots for x1 or x2, or share lanes between slots: check the motherboard manual for a full-speed slot.".to_string(),
                Some(Limit::Port) => "The port or slot is the limit. Try a faster one.".to_string(),
                Some(Limit::Hub) => "A slower hub sits between the port and the device. Plug it straight into the computer.".to_string(),
                Some(Limit::CableOrAdapter) => "The port supports more, so the cable or an adapter is the likely limit.".to_string(),
                _ => "Something between the computer and the device keeps the link slower than the device can go.".to_string(),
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
    out.sort_by_key(|i| i.severity);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dropout::Dropout;
    use crate::model::{Bus, Device, Kind};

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
