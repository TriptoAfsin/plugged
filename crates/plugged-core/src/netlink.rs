// SPDX-License-Identifier: AGPL-3.0-or-later

//! Network links: what a wired or Wi-Fi adapter negotiated, and whether it
//! looks wrong (SPECIFICATION.md F27). A gigabit adapter at 100 Mbps, a link
//! at half duplex, a link with errors piling up, a weak Wi-Fi signal: the
//! usual signs of a damaged cable, a two-pair cable, the wrong switch port or
//! a bad spot for the access point.

use crate::issues::{Issue, IssueKind, Severity};
use crate::model::Device;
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
                "Not connected".into()
            } else {
                "No cable or no link".into()
            };
        }
        let mut parts = Vec::new();
        if let Some(m) = self.mbps {
            parts.push(Self::speed_text(m));
        }
        if !self.wireless {
            match self.full_duplex {
                Some(true) => parts.push("full duplex".into()),
                Some(false) => parts.push("half duplex".into()),
                None => {}
            }
        }
        if let Some(b) = &self.band {
            parts.push(b.clone());
        }
        if let Some(c) = self.channel {
            parts.push(format!("channel {c}"));
        }
        parts.join(", ")
    }

    pub fn errors(&self) -> u64 {
        self.rx_errors + self.tx_errors
    }
}

/// The fastest a wired adapter is likely to go, from its name ("Intel(R)
/// Ethernet Controller I226-V" says nothing; "Realtek Gaming 2.5GbE" does).
/// Every wired adapter sold since about 2010 does at least 1 Gbps, so that's
/// the floor. Returns (Mbps, whether the name said so).
pub fn expected_mbps(name: &str) -> (u64, bool) {
    let n = name.to_lowercase().replace([' ', '-'], "");
    for (pat, mbps) in [
        ("100gbe", 100_000),
        ("100gigabit", 100_000),
        ("40gbe", 40_000),
        ("25gbe", 25_000),
        ("10gbe", 10_000),
        ("10gigabit", 10_000),
        ("10gbase", 10_000),
        ("x540", 10_000),
        ("x550", 10_000),
        ("aqc107", 10_000),
        ("aqc113", 10_000),
        ("5gbe", 5_000),
        ("5gigabit", 5_000),
        ("aqc111", 5_000),
        ("2.5gbe", 2_500),
        ("2.5gigabit", 2_500),
        ("2.5g", 2_500),
        ("i225", 2_500),
        ("i226", 2_500),
        ("rtl8125", 2_500),
        ("rtl8156", 2_500),
    ] {
        if n.contains(pat) {
            return (mbps, true);
        }
    }
    (
        1_000,
        n.contains("gigabit") || n.contains("gbe") || n.contains("1000"),
    )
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
                    format!("it can do {}", NetLink::speed_text(want))
                } else {
                    "wired adapters do at least 1 Gbps".to_string()
                };
                let title = format!("{} links at {} ({can})", d.name, NetLink::speed_text(m));
                if m >= 1_000 {
                    // A 2.5G or 5G adapter on a gigabit router or switch is
                    // normal: say so, don't warn.
                    out.push(issue(
                        Severity::Info,
                        title,
                        "If your router or switch only does 1 Gbps, this is expected: the link runs at the slower end's speed. If the other end is faster too, check the cable (Cat 5e or better for 2.5 Gbps, Cat 6 for 5 and 10 Gbps) and the port's speed setting.".into(),
                    ));
                } else {
                    out.push(issue(
                        Severity::Warn,
                        title,
                        "The link came up slower than the adapter can go. The usual causes: a damaged cable or plug, an old cable with only two of its four pairs wired (Cat 5 or a flat cable), a switch or router port that's slower or set to a fixed speed, or a long run with a bad joint. Try another cable and another port; if the speed changes, that was it.".into(),
                    ));
                }
            }
        }
        if l.full_duplex == Some(false) {
            out.push(issue(
                Severity::Warn,
                format!("{} runs at half duplex", d.name),
                "Half duplex means the link can't send and receive at the same time, and collisions slow it down. It happens when one end is set to a fixed speed and the other negotiates. Set both the adapter and the switch port to automatic, or replace the cable.".into(),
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
            format!("{} has {errors} errors on its link", d.name),
            if l.wireless {
                "Wi-Fi frames are failing: interference, distance or a crowded channel. Moving closer to the access point, or putting the access point on a less crowded channel, usually helps.".into()
            } else {
                "Packets arrive damaged (bad checksums, short frames). On a wired link that's nearly always the cable, a plug, or the port at the other end: try another cable first, then another switch port.".into()
            },
        ));
    }
    if l.wireless {
        let weak = l.signal.is_some_and(|s| s < 40) || l.rssi_dbm.is_some_and(|r| r < -75);
        if weak {
            out.push(issue(
                Severity::Info,
                format!("{} has a weak Wi-Fi signal", d.name),
                "A weak signal means lower speeds and dropouts. Move closer to the access point or a mesh node, or away from metal and thick walls; a wired connection is steadier for a computer that stays put.".into(),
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
}
