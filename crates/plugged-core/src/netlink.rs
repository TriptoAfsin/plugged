// SPDX-License-Identifier: AGPL-3.0-or-later

//! Network links: what a wired or Wi-Fi adapter negotiated, and whether it
//! looks wrong (SPECIFICATION.md F27). A gigabit adapter at 100 Mbps, a link
//! at half duplex, a link with errors piling up, a weak Wi-Fi signal: the
//! usual signs of a damaged cable, a two-pair cable, the wrong switch port or
//! a bad spot for the access point.

use crate::issues::{Issue, IssueKind, Severity};
use crate::model::Device;
use crate::{i18n::tr, msg};
use serde::{Deserialize, Serialize};

/// One adapter's link, as the system reports it right now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NetLink {
    /// The system's name for it: "Ethernet 2", "enp5s0", "en0".
    pub interface: String,
    pub wireless: bool,
    /// Cable in and link up (Wi-Fi: associated).
    pub up: bool,
    /// Negotiated speed (Wi-Fi: the current receive rate), in Mbps.
    pub mbps: Option<u64>,
    /// Wi-Fi's transmit rate when it differs from the receive rate.
    #[serde(default)]
    pub tx_mbps: Option<u64>,
    pub full_duplex: Option<bool>,
    /// Counters since the adapter came up.
    #[serde(default)]
    pub rx_packets: u64,
    #[serde(default)]
    pub tx_packets: u64,
    #[serde(default)]
    pub rx_errors: u64,
    #[serde(default)]
    pub tx_errors: u64,
    /// Wi-Fi signal quality, 0–100 %.
    #[serde(default)]
    pub signal: Option<u8>,
    /// Wi-Fi signal in dBm, when the system gives it.
    #[serde(default)]
    pub rssi_dbm: Option<i32>,
    #[serde(default)]
    pub channel: Option<u32>,
    /// "2.4 GHz", "5 GHz", "6 GHz".
    #[serde(default)]
    pub band: Option<String>,
    /// "Wi-Fi 6 (802.11ax)".
    #[serde(default)]
    pub standard: Option<String>,
}

impl NetLink {
    /// "1 Gbps", "100 Mbps", "866 Mbps".
    pub fn speed_text(mbps: u64) -> String {
        if mbps >= 1000 && mbps.is_multiple_of(1000) {
            format!("{} Gbps", mbps / 1000)
        } else if mbps >= 1000 {
            format!("{:.1} Gbps", mbps as f64 / 1000.0)
        } else {
            format!("{mbps} Mbps")
        }
    }

    /// "1 Gbps, full duplex" / "866 Mbps, 5 GHz, channel 36" / "No cable".
    pub fn summary(&self) -> String {
        if !self.up {
            return if self.wireless {
                tr("not-connected").into()
            } else {
                tr("no-link").into()
            };
        }
        let mut parts = Vec::new();
        if let Some(m) = self.mbps {
            parts.push(Self::speed_text(m));
        }
        if !self.wireless {
            match self.full_duplex {
                Some(true) => parts.push(tr("full-duplex").into()),
                Some(false) => parts.push(tr("half-duplex").into()),
                None => {}
            }
        }
        if let Some(b) = &self.band {
            parts.push(b.clone());
        }
        if let Some(c) = self.channel {
            parts.push(msg!("channel", channel = c));
        }
        parts.join(", ")
    }

    pub fn errors(&self) -> u64 {
        self.rx_errors + self.tx_errors
    }
}

/// Whether `name` (lower case) has `pat` in it, spaces and hyphens aside. A
/// number has to start where `pat` does: "10 gigabit" is a speed, the end of
/// "i210 gigabit" isn't.
fn mentions(name: &str, pat: &str) -> bool {
    let number = pat.starts_with(|c: char| c.is_ascii_digit());
    name.char_indices().any(|(i, _)| {
        let mut rest = name[i..].chars().filter(|c| !matches!(c, ' ' | '-'));
        pat.chars().all(|p| rest.next() == Some(p))
            && !(number && name[..i].ends_with(|c: char| c.is_ascii_digit()))
    })
}

/// The fastest a wired adapter is likely to go, from its name ("Intel(R)
/// Ethernet Controller I226-V" says nothing; "Realtek Gaming 2.5GbE" does).
/// Most wired adapters sold since about 2010 do at least 1 Gbps, so that's
/// the floor, unless the name says Fast Ethernet. Returns (Mbps, whether the
/// name said so).
pub fn expected_mbps(name: &str) -> (u64, bool) {
    let n = name.to_lowercase();
    for (pat, mbps) in [
        ("100gbe", 100_000),
        ("100gigabit", 100_000),
        ("40gbe", 40_000),
        ("40gigabit", 40_000),
        ("25gbe", 25_000),
        ("25gigabit", 25_000),
        ("10gbe", 10_000),
        ("10gigabit", 10_000),
        ("10gbase", 10_000),
        ("x540", 10_000),
        ("x550", 10_000),
        ("x520", 10_000),
        ("82599", 10_000),
        ("aqc107", 10_000),
        ("aqc113", 10_000),
        // Before "5gbe", which "2.5gbe" contains.
        ("2.5gbe", 2_500),
        ("2.5gigabit", 2_500),
        ("2.5g", 2_500),
        ("5gbe", 5_000),
        ("5gigabit", 5_000),
        ("aqc111", 5_000),
        ("i225", 2_500),
        ("i226", 2_500),
        ("rtl8125", 2_500),
        ("rtl8156", 2_500),
    ] {
        if mentions(&n, pat) {
            return (mbps, true);
        }
    }
    let says = |pats: &[&str]| pats.iter().any(|pat| mentions(&n, pat));
    if says(&["gigabit", "gbe", "1000"]) {
        return (1_000, true);
    }
    // Realtek writes Fast Ethernet as "FE": "Realtek PCIe FE Family Controller".
    if says(&[
        "fastethernet",
        "fefamily",
        "10/100",
        "100mbps",
        "100base",
        "pro/100",
    ]) {
        return (100, true);
    }
    (1_000, false)
}

/// Issues for one adapter's link.
pub fn issues(d: &Device) -> Vec<Issue> {
    let Some(l) = d.link.as_ref().filter(|l| l.up) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let issue = |severity, title: String, advice: String| Issue {
        device: d.id.clone(),
        kind: IssueKind::Network,
        severity,
        title,
        advice,
    };
    if !l.wireless {
        if let Some(m) = l.mbps.filter(|m| *m > 0) {
            let (want, named) = expected_mbps(&d.name);
            if m < want {
                let can = if named {
                    msg!("adapter-capable", speed = NetLink::speed_text(want))
                } else {
                    tr("ethernet-min").to_string()
                };
                let title = msg!(
                    "issue-network",
                    device = &d.name,
                    speed = NetLink::speed_text(m),
                    capability = can
                );
                if m >= 1_000 {
                    // A 2.5G or 5G adapter on a gigabit router or switch is
                    // normal: say so, don't warn.
                    out.push(issue(Severity::Info, title, tr("gigabit-help").into()));
                } else {
                    out.push(issue(
                        Severity::Warn,
                        title,
                        tr("network-speed-help").into(),
                    ));
                }
            }
        }
        if l.full_duplex == Some(false) {
            out.push(issue(
                Severity::Warn,
                msg!("issue-half-duplex", device = &d.name),
                tr("half-duplex-help").into(),
            ));
        }
    }
    let errors = l.errors();
    let packets = l.rx_packets + l.tx_packets;
    // Errors that matter: more than a handful, and more than 1 in 10,000
    // packets (a few right after plugging in are normal).
    if errors >= 50 && (packets == 0 || errors * 10_000 > packets) {
        out.push(issue(
            Severity::Warn,
            msg!("issue-link-errors", device = &d.name, errors = errors),
            if l.wireless {
                tr("wifi-errors-help").into()
            } else {
                tr("wired-errors-help").into()
            },
        ));
    }
    if l.wireless {
        let weak = l.signal.is_some_and(|s| s < 40) || l.rssi_dbm.is_some_and(|r| r < -75);
        if weak {
            out.push(issue(
                Severity::Info,
                msg!("issue-weak-wifi", device = &d.name),
                tr("weak-wifi-help").into(),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Kind};

    fn nic(name: &str, link: NetLink) -> Device {
        let mut d = Device::new("n", name, Kind::Network, Bus::Network);
        d.link = Some(link);
        d
    }

    fn wired(mbps: u64) -> NetLink {
        NetLink {
            interface: "Ethernet".into(),
            up: true,
            mbps: Some(mbps),
            full_duplex: Some(true),
            ..Default::default()
        }
    }

    #[test]
    fn gigabit_at_100_and_half_duplex() {
        let i = issues(&nic("Realtek PCIe GbE Family Controller", wired(100)));
        assert_eq!(i.len(), 1);
        assert!(i[0].title.contains("links at 100 Mbps"));
        assert!(issues(&nic("Realtek PCIe GbE Family Controller", wired(1000))).is_empty());
        let i = issues(&nic("Intel(R) Ethernet Controller I226-V", wired(1000)));
        assert!(i[0].title.contains("it can do 2.5 Gbps"));
        assert_eq!(i[0].severity, Severity::Info);
        assert_eq!(
            issues(&nic("Realtek PCIe GbE", wired(100)))[0].severity,
            Severity::Warn
        );
        let mut half = wired(1000);
        half.full_duplex = Some(false);
        assert!(issues(&nic("NIC", half))[0].title.contains("half duplex"));
        let mut down = wired(10);
        down.up = false;
        assert!(issues(&nic("NIC", down)).is_empty());
    }

    #[test]
    fn errors_and_weak_wifi() {
        let mut l = wired(1000);
        l.rx_packets = 100_000;
        l.rx_errors = 400;
        assert!(
            issues(&nic("NIC", l.clone()))[0]
                .title
                .contains("400 errors")
        );
        l.rx_packets = 100_000_000;
        assert!(issues(&nic("NIC", l)).is_empty());
        let w = NetLink {
            wireless: true,
            up: true,
            mbps: Some(144),
            signal: Some(30),
            ..Default::default()
        };
        assert_eq!(issues(&nic("Wi-Fi", w))[0].severity, Severity::Info);
        assert_eq!(expected_mbps("Aquantia AQC107 10GbE").0, 10_000);
        assert_eq!(NetLink::speed_text(2500), "2.5 Gbps");
    }

    #[test]
    fn a_model_number_is_not_a_speed() {
        for name in [
            "Intel(R) I210 Gigabit Network Connection",
            "Broadcom NetXtreme BCM57765 Gigabit Ethernet PCIe",
            "Broadcom NetXtreme BCM5755 Gigabit Ethernet PCI Express",
        ] {
            assert_eq!(expected_mbps(name), (1_000, true), "{name}");
            assert!(issues(&nic(name, wired(1_000))).is_empty(), "{name}");
        }
        // A speed after the model number, or after a port count, still counts.
        for name in [
            "Broadcom NetXtreme II BCM57810 10 Gigabit Ethernet",
            "Intel 82599ES 10-Gigabit SFI/SFP+ Network Connection",
            "AR-TK242 2x10GbE",
        ] {
            assert_eq!(expected_mbps(name), (10_000, true), "{name}");
        }
        let silicom = "Dual Port 25 Gigabit Ethernet PCI Express Server Adapter (PE325G2I71)";
        assert_eq!(expected_mbps(silicom), (25_000, true));
        assert_eq!(expected_mbps("40-Gigabit Ethernet"), (40_000, true));
    }

    #[test]
    fn fast_ethernet_at_100_is_full_speed() {
        for name in [
            "Realtek PCIe FE Family Controller",
            // The wired port of a Raspberry Pi 2 or 3 B.
            "SMSC9512/9514 Fast Ethernet Adapter",
            "Intel(R) PRO/100 VE Network Connection",
        ] {
            assert!(issues(&nic(name, wired(100))).is_empty(), "{name}");
            let i = issues(&nic(name, wired(10)));
            assert!(i[0].title.contains("it can do 100 Mbps"), "{name}");
        }
        for name in [
            "LAN7500 Ethernet 10/100/1000 Adapter",
            "Intel(R) PRO/1000 MT Network Connection",
        ] {
            assert_eq!(expected_mbps(name), (1_000, true), "{name}");
        }
    }

    #[test]
    fn two_and_a_half_gigabit_is_not_five() {
        for name in [
            "Realtek PCIe 2.5GbE Family Controller",
            "Realtek Gaming 2.5GbE Family Controller",
            "USB 2.5 Gigabit Ethernet",
        ] {
            assert_eq!(expected_mbps(name), (2_500, true), "{name}");
        }
        assert_eq!(
            expected_mbps("Realtek PCIe 5GbE Family Controller").0,
            5_000
        );
        assert_eq!(expected_mbps("Mellanox ConnectX-4 Lx 25GbE").0, 25_000);
        let link = wired(2_500);
        assert!(issues(&nic("Realtek PCIe 2.5GbE Family Controller", link)).is_empty());
    }
}
