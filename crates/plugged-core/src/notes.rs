// SPDX-License-Identifier: AGPL-3.0-or-later

//! Notes on a device's speed: things that look slow but are normal, or that
//! Plugged can't judge for sure. They're information, not issues: they
//! show in the row's tooltip and the details panel, never in the tray or a
//! notification.

use crate::model::{Device, Kind};
use crate::speed::Speed;

/// The notes for one device, most useful first.
pub fn notes(d: &Device) -> Vec<String> {
    let mut out = Vec::new();
    if crate::board::is_integrated_graphics(d) {
        out.push(
            "Built into the CPU. Its PCIe link is the CPU's own internal connection: it takes no slot and none of the lanes your graphics card and drives use."
                .to_string(),
        );
    }
    if d.wifi_lanes_enough()
        && let (Some(Speed::Pcie { width: rw, .. }), Some(Speed::Pcie { width: cw, .. })) =
            (d.running, d.capable)
    {
        out.push(format!(
            "Runs on {rw} of the {cw} PCIe lanes it supports. M.2 Wi-Fi sockets usually have one lane, and at PCIe 3.0 or newer one lane carries about 7.9 Gbps, more than Wi-Fi delivers in practice. Nothing to fix."
        ));
    }
    if let Some(n) = idle_link(d) {
        out.push(n);
    }
    if let Some(n) = memory_base_speed(d) {
        out.push(n);
    }
    out
}

/// A PCIe link that slows to an older generation when there's little to
/// do (graphics cards, Wi-Fi and network adapters) and speeds up under load.
fn idle_link(d: &Device) -> Option<String> {
    let (
        Some(Speed::Pcie {
            generation: rg,
            width: rw,
        }),
        Some(Speed::Pcie {
            generation: cg,
            width: cw,
        }),
    ) = (d.running, d.capable)
    else {
        return None;
    };
    if !d.idles_down || rg >= cg || rw < cw {
        return None;
    }
    let who = match d.kind {
        Kind::Graphics => "Graphics cards",
        Kind::Network => "Wi-Fi and network adapters",
        _ => "Some devices",
    };
    Some(format!(
        "Runs at PCIe {rg}.0 now and can go up to {cg}.0. {who} lower their link speed when there's little to do, to save power, and raise it again under load. Nothing to fix."
    ))
}

/// The lowest standard speed of each memory generation: what a board runs
/// a kit at until its XMP or EXPO profile is turned on. DDR4 and DDR5 have
/// one clear base speed; DDR3 boards commonly start at 1333 or lower.
fn base_speed(generation: &str) -> Option<u32> {
    match generation {
        "DDR3" => Some(1333),
        "DDR4" => Some(2133),
        "DDR5" => Some(4800),
        _ => None,
    }
}

/// Speeds memory kits are sold at, for reading one out of a part number.
const KIT_SPEEDS: [u32; 30] = [
    1600, 1866, 2133, 2400, 2666, 2800, 2933, 3000, 3200, 3333, 3466, 3600, 3733, 3800, 3866, 4000,
    4133, 4266, 4400, 4600, 4800, 5200, 5600, 6000, 6200, 6400, 6600, 6800, 7200, 8000,
];

/// The rated speed written in a part number, when it has one as four
/// digits on their own: Corsair "CMK16GX4M2B3200C16", G.Skill
/// "F4-3200C16D-16GVK", Team "TF10D48G3200HC16C01". Codes like Kingston's
/// "KF432…" or Micron's "-3G2" are too ambiguous to read.
pub fn rated_from_part(part: &str) -> Option<u32> {
    let mut best = None;
    let b = part.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i - start == 4
                && let Ok(n) = part[start..i].parse::<u32>()
                && KIT_SPEEDS.contains(&n)
            {
                best = best.max(Some(n));
            }
        } else {
            i += 1;
        }
    }
    best
}

/// Memory running at its generation's base speed. Plugged can't see the
/// speed on the kit's label (the firmware reports the base speed too), so
/// it says what it knows: the part number's speed when it has one.
fn memory_base_speed(d: &Device) -> Option<String> {
    let Some(Speed::Ram { mts }) = d.running else {
        return None;
    };
    if d.kind != Kind::Memory || d.is_slow() {
        return None;
    }
    // bus_label is "DDR4 · DIMM 1".
    let generation = d.bus_label.split(" · ").next().unwrap_or("");
    if mts > base_speed(generation)? {
        return None;
    }
    let part = d
        .extra
        .iter()
        .find(|(k, _)| k == "Part number")
        .map(|(_, v)| v.as_str())
        .unwrap_or("");
    Some(match rated_from_part(part).filter(|r| *r > mts) {
        Some(rated) => format!(
            "Runs at {mts} MT/s, the base speed of {generation}, but its part number ({part}) says it's rated for {rated} MT/s. Turn on the memory profile in the BIOS (XMP, or EXPO on AMD boards) to run it at its rated speed."
        ),
        None => format!(
            "Runs at {mts} MT/s, the base speed of {generation}. Many kits are rated faster: the label says, as in {generation}-{}. If yours is, turn on the memory profile in the BIOS (XMP, or EXPO on AMD boards). Laptops and some boards don't offer one.",
            match generation {
                "DDR3" => 1600,
                "DDR4" => 3200,
                _ => 6000,
            }
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Bus;

    fn stick(mts: u32, generation: &str, part: &str) -> Device {
        let mut d = Device::new("mem:0", "Corsair 8 GB DDR4", Kind::Memory, Bus::Memory);
        d.bus_label = format!("{generation} · DIMM 1");
        d.running = Some(Speed::Ram { mts });
        d.capable = Some(Speed::Ram { mts });
        if !part.is_empty() {
            d.extra.push(("Part number".into(), part.into()));
        }
        d
    }

    #[test]
    fn memory_at_base_speed() {
        // The screenshot from Reddit: DDR4 at 2133, no part number read.
        let n = notes(&stick(2133, "DDR4", ""));
        assert_eq!(n.len(), 1);
        assert!(n[0].contains("base speed of DDR4"), "{}", n[0]);
        assert!(n[0].contains("DDR4-3200"));
        // The part number says what it's rated for.
        let n = notes(&stick(2133, "DDR4", "CMK16GX4M2B3200C16"));
        assert!(n[0].contains("rated for 3200 MT/s"), "{}", n[0]);
        // Faster than base, or a generation without one: nothing to say.
        assert!(notes(&stick(3200, "DDR4", "")).is_empty());
        assert!(notes(&stick(6000, "DDR5", "")).is_empty());
        assert!(!notes(&stick(4800, "DDR5", "")).is_empty());
        assert!(notes(&stick(6400, "LPDDR5", "")).is_empty());
        // Already flagged as slow: the issue says it, not a note.
        let mut slow = stick(2133, "DDR4", "");
        slow.capable = Some(Speed::Ram { mts: 2666 });
        assert!(notes(&slow).is_empty());
    }

    #[test]
    fn part_numbers() {
        assert_eq!(rated_from_part("CMK16GX4M2B3200C16"), Some(3200));
        assert_eq!(rated_from_part("F4-3600C16D-16GVKC"), Some(3600));
        assert_eq!(rated_from_part("TF10D48G3200HC16C01"), Some(3200));
        assert_eq!(rated_from_part("KF432C16BBK2/16"), None);
        assert_eq!(rated_from_part("8ATF1G64AZ-3G2E1"), None);
        assert_eq!(rated_from_part("M378A1K43CB2-CTD"), None);
        assert_eq!(rated_from_part("CMK32GX5M2B6000C36"), Some(6000));
    }

    #[test]
    fn wifi_idling_on_an_older_generation() {
        // The Reddit comment: built-in Wi-Fi at PCIe 1.0 that can do 2.0.
        let mut wifi = Device::new("wifi", "Intel Wi-Fi 6 AX200", Kind::Network, Bus::Pcie);
        wifi.running = Some(Speed::Pcie {
            generation: 1,
            width: 1,
        });
        wifi.capable = Some(Speed::Pcie {
            generation: 2,
            width: 1,
        });
        wifi.idles_down = true;
        assert!(!wifi.is_slow());
        let n = notes(&wifi);
        assert!(n[0].contains("Wi-Fi and network adapters"), "{}", n[0]);
        // Fewer lanes than it can use is a real limit, not idling.
        wifi.capable = Some(Speed::Pcie {
            generation: 2,
            width: 2,
        });
        assert!(wifi.is_slow());
        assert!(notes(&wifi).is_empty());
        // At PCIe 3.0, one lane is plenty for Wi-Fi: a note, not slow.
        let mut be = Device::new(
            "be",
            "Qualcomm FastConnect 7800 Wi-Fi 7",
            Kind::Network,
            Bus::Pcie,
        );
        be.running = Some(Speed::Pcie {
            generation: 3,
            width: 1,
        });
        be.capable = Some(Speed::Pcie {
            generation: 3,
            width: 2,
        });
        assert!(!be.is_slow());
        assert!(notes(&be)[0].contains("1 of the 2 PCIe lanes"));
        // A wired card on fewer lanes is still slow.
        be.name = "Realtek 10GbE".into();
        assert!(be.is_slow());
    }
}
