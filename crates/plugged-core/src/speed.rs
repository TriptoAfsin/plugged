// SPDX-License-Identifier: AGPL-3.0-or-later

//! Link speeds: what a device runs at, and what it (or its port) can do.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A link speed, in the units the bus itself uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "bus", rename_all = "snake_case")]
pub enum Speed {
    /// USB signalling rate in megabits per second (1.5 is stored as 1).
    Usb { mbps: u32 },
    /// PCI Express generation (1 = 2.5 GT/s … 5 = 32 GT/s) and lane count.
    Pcie { generation: u8, width: u8 },
    /// SATA generation: 1 = 1.5, 2 = 3, 3 = 6 Gb/s.
    Sata { generation: u8 },
    /// Memory transfer rate in MT/s (DDR: twice the memory clock).
    Ram { mts: u32 },
    /// A display's refresh rate in hertz, at its current resolution.
    Refresh { hz: u32 },
}

impl Speed {
    pub const USB_LOW: Speed = Speed::Usb { mbps: 1 };
    pub const USB_FULL: Speed = Speed::Usb { mbps: 12 };
    pub const USB_HIGH: Speed = Speed::Usb { mbps: 480 };
    pub const USB_5G: Speed = Speed::Usb { mbps: 5_000 };
    pub const USB_10G: Speed = Speed::Usb { mbps: 10_000 };
    pub const USB_20G: Speed = Speed::Usb { mbps: 20_000 };

    /// Usable bandwidth in megabits per second, for comparing two speeds of
    /// the same bus. PCIe counts every lane after line coding.
    pub fn mbps(self) -> u64 {
        match self {
            Speed::Usb { mbps } => u64::from(mbps),
            Speed::Pcie { generation, width } => {
                // Per lane, after 8b/10b (gen 1–2) or 128b/130b (gen 3+).
                let per_lane = match generation {
                    1 => 2_000,
                    2 => 4_000,
                    3 => 7_877,
                    4 => 15_754,
                    5 => 31_508,
                    6 => 63_015,
                    _ => 0,
                };
                per_lane * u64::from(width)
            }
            Speed::Sata { generation } => match generation {
                1 => 1_500,
                2 => 3_000,
                3 => 6_000,
                _ => 0,
            },
            // One 64-bit channel.
            Speed::Ram { mts } => u64::from(mts) * 64,
            // Not a bandwidth: only ever compared with another refresh rate.
            Speed::Refresh { hz } => u64::from(hz),
        }
    }

    /// Short label for tables and cards: "5 Gbps", "PCIe 4.0 x16", "6 Gb/s".
    pub fn short(self) -> String {
        match self {
            Speed::Usb { mbps: 1 } => "1.5 Mbps".into(),
            Speed::Usb { mbps } if mbps >= 1_000 => format!("{} Gbps", mbps / 1_000),
            Speed::Usb { mbps } => format!("{mbps} Mbps"),
            Speed::Pcie { generation, width } => {
                format!("PCIe {}.0 x{width}", generation.min(9))
            }
            Speed::Sata { generation } => match generation {
                1 => "1.5 Gb/s".into(),
                2 => "3 Gb/s".into(),
                _ => "6 Gb/s".into(),
            },
            Speed::Ram { mts } => format!("{mts} MT/s"),
            Speed::Refresh { hz } => format!("{hz} Hz"),
        }
    }

    /// The standard's own name: "USB 3.2 Gen 1", "USB 2.0 · High Speed".
    pub fn standard(self) -> String {
        match self {
            Speed::Usb { mbps } => match mbps {
                0..=1 => "USB 1.1 · Low Speed".into(),
                2..=12 => "USB 1.1 · Full Speed".into(),
                13..=480 => "USB 2.0 · High Speed".into(),
                481..=5_000 => "USB 3.2 Gen 1".into(),
                5_001..=10_000 => "USB 3.2 Gen 2".into(),
                10_001..=20_000 => "USB 3.2 Gen 2x2".into(),
                _ => "USB4".into(),
            },
            Speed::Pcie { generation, .. } => {
                let gts = match generation {
                    1 => "2.5",
                    2 => "5",
                    3 => "8",
                    4 => "16",
                    5 => "32",
                    _ => "64",
                };
                format!("{gts} GT/s per lane")
            }
            Speed::Ram { mts } => format!("{} MHz memory clock", mts / 2),
            Speed::Refresh { hz } => format!("{hz} refreshes a second"),
            Speed::Sata { generation } => format!(
                "SATA {}",
                ["I", "II", "III"][usize::from(generation.clamp(1, 3) - 1)]
            ),
        }
    }
}

impl fmt::Display for Speed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(Speed::USB_LOW.short(), "1.5 Mbps");
        assert_eq!(Speed::USB_HIGH.short(), "480 Mbps");
        assert_eq!(Speed::USB_10G.short(), "10 Gbps");
        assert_eq!(
            Speed::Pcie {
                generation: 4,
                width: 16
            }
            .short(),
            "PCIe 4.0 x16"
        );
        assert_eq!(Speed::USB_5G.standard(), "USB 3.2 Gen 1");
    }

    #[test]
    fn pcie_bandwidth_grows_with_generation_and_width() {
        let g3x4 = Speed::Pcie {
            generation: 3,
            width: 4,
        }
        .mbps();
        let g4x4 = Speed::Pcie {
            generation: 4,
            width: 4,
        }
        .mbps();
        let g4x2 = Speed::Pcie {
            generation: 4,
            width: 2,
        }
        .mbps();
        assert!(g4x4 > g3x4);
        assert!(g4x4 > g4x2);
    }
}
