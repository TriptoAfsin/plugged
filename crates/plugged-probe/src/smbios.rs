// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory modules from the SMBIOS tables (DMTF DSP0134, types 16 and 17).
//! The parser is shared: Windows reads the table with GetSystemFirmwareTable,
//! Linux from /sys/firmware/dmi/tables/DMI. Serial numbers are in the table
//! but never read out (SPECIFICATION.md §7).

// macOS reads modules from system_profiler instead of the raw table.
#![cfg_attr(target_os = "macos", allow(dead_code))]

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    pub slot: String,
    pub bank: String,
    pub size_mb: u64,
    pub kind: &'static str,
    /// The module's rated speed as the firmware reports it (JEDEC), MT/s.
    pub rated_mts: u32,
    /// The speed it runs at now, MT/s.
    pub configured_mts: u32,
    pub manufacturer: String,
    pub part: String,
    pub form: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    pub modules: Vec<Module>,
    pub slots: usize,
    /// The board, CPU, expansion slots and internal connectors (types 2,
    /// 4, 8 and 9). Lane sources are filled in later from the PCI tree.
    pub board: plugged_core::Board,
}

fn memory_type(code: u8) -> &'static str {
    match code {
        0x12 => "DDR",
        0x13 => "DDR2",
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1B => "LPDDR",
        0x1C => "LPDDR2",
        0x1D => "LPDDR3",
        0x1E => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        _ => "RAM",
    }
}

fn form_factor(code: u8) -> &'static str {
    match code {
        0x09 => "DIMM",
        0x0D => "SO-DIMM",
        0x0F => "FB-DIMM",
        0x10 => "Die",
        0x11 => "CAMM",
        _ => "",
    }
}

/// The maker from a JEDEC code or a well-known part-number prefix, when
/// the firmware says "Unknown" (common on desktop boards).
pub fn maker(manufacturer: &str, part: &str) -> String {
    let m = manufacturer.trim();
    let jedec = match m.to_uppercase().as_str() {
        "04CD" | "CD04" => Some("G.Skill"),
        "0198" | "9801" | "017A" => Some("Kingston"),
        "029E" | "9E02" => Some("Corsair"),
        "859B" | "9B85" | "059B" => Some("Crucial"),
        "80CE" | "CE00" | "00CE" => Some("Samsung"),
        "80AD" | "AD00" | "00AD" => Some("SK hynix"),
        "802C" | "2C00" | "002C" => Some("Micron"),
        "0B4F" | "4F0B" => Some("Team Group"),
        "06C1" | "C106" => Some("ADATA"),
        _ => None,
    };
    if let Some(j) = jedec {
        return j.to_string();
    }
    if !m.is_empty() {
        return m.to_string();
    }
    let p = part.trim().to_uppercase();
    let prefixes: [(&str, &str); 12] = [
        ("F5-", "G.Skill"),
        ("F4-", "G.Skill"),
        ("F3-", "G.Skill"),
        ("KF", "Kingston"),
        ("KVR", "Kingston"),
        ("HX", "Kingston"),
        ("CM", "Corsair"),
        ("BL", "Crucial"),
        ("CT", "Crucial"),
        ("TF", "Team Group"),
        ("AX", "ADATA"),
        ("M3", "Samsung"),
    ];
    prefixes
        .iter()
        .find(|(pre, _)| p.starts_with(pre))
        .map(|(_, n)| n.to_string())
        .unwrap_or_default()
}

/// Parse the SMBIOS structures in `table` (without the 8-byte header).
pub fn parse(table: &[u8]) -> Memory {
    let mut out = Memory::default();
    let mut at = 0usize;
    while at + 4 <= table.len() {
        let ty = table[at];
        let len = usize::from(table[at + 1]);
        if len < 4 || at + len > table.len() {
            break;
        }
        let f = &table[at..at + len];
        // The strings follow the formatted area and end with two NULs.
        let mut end = at + len;
        while end + 1 < table.len() && !(table[end] == 0 && table[end + 1] == 0) {
            end += 1;
        }
        let strings: Vec<String> = table[at + len..end]
            .split(|&b| b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).trim().to_string())
            .collect();
        let s = |off: usize| -> String {
            f.get(off)
                .and_then(|&i| usize::from(i).checked_sub(1))
                .and_then(|i| strings.get(i).cloned())
                .unwrap_or_default()
        };
        let u16_at = |off: usize| {
            f.get(off..off + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
        };
        let u32_at = |off: usize| {
            f.get(off..off + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        match ty {
            16 => {
                out.slots += usize::from(u16_at(0x0D).unwrap_or(0));
            }
            17 => {
                let size = u16_at(0x0C).unwrap_or(0);
                let size_mb = match size {
                    0 | 0xFFFF => 0,
                    0x7FFF => u64::from(u32_at(0x1C).unwrap_or(0) & 0x7FFF_FFFF),
                    s if s & 0x8000 != 0 => u64::from(s & 0x7FFF) / 1024,
                    s => u64::from(s),
                };
                if size_mb > 0 {
                    let speed = |base: usize, ext: usize| match u16_at(base).unwrap_or(0) {
                        0xFFFF => u32_at(ext).unwrap_or(0),
                        v => u32::from(v),
                    };
                    let junk = |v: String| {
                        let l = v.to_lowercase();
                        if l.is_empty()
                            || l.contains("unknown")
                            || l.starts_with("not specified")
                            || l.chars().all(|c| c == '0')
                        {
                            String::new()
                        } else {
                            v
                        }
                    };
                    let part = junk(s(0x1A));
                    out.modules.push(Module {
                        slot: s(0x10),
                        bank: s(0x11),
                        size_mb,
                        kind: memory_type(f.get(0x12).copied().unwrap_or(0)),
                        rated_mts: speed(0x15, 0x54),
                        configured_mts: speed(0x20, 0x58),
                        manufacturer: maker(&junk(s(0x17)), &part),
                        part,
                        form: form_factor(f.get(0x0E).copied().unwrap_or(0)),
                    });
                }
            }
            2 => {
                out.board.maker = clean(s(0x04));
                out.board.model = clean(s(0x05));
                out.board.chipset = plugged_core::board::chipset_from_model(&out.board.model);
            }
            3 => {
                out.board.portable =
                    plugged_core::board::chassis_portable(f.get(0x05).copied().unwrap_or(0));
            }
            4 if out.board.cpu.is_empty() => {
                out.board.cpu = clean(s(0x10));
            }
            8 => {
                // Internal connectors: the internal reference designator,
                // or the external one when it names a header.
                let name = clean(s(0x06));
                let internal = f.get(0x05).copied().unwrap_or(0);
                if !name.is_empty() && internal == 0 {
                    out.board.headers.push(name);
                }
            }
            9 => {
                let code = f.get(0x05).copied().unwrap_or(0);
                let kind = plugged_core::board::slot_kind(code);
                if kind != plugged_core::board::SlotKind::Other {
                    // Bus and device/function arrived in SMBIOS 2.6.
                    let root = match (f.get(0x0F), f.get(0x10)) {
                        (Some(&bus), Some(&devfn)) if devfn != 0xFF && bus != 0xFF => {
                            Some((bus, devfn >> 3, devfn & 7))
                        }
                        _ => None,
                    };
                    out.board.slots.push(plugged_core::board::Slot {
                        name: s(0x04),
                        kind,
                        width: plugged_core::board::slot_width(f.get(0x06).copied().unwrap_or(0)),
                        in_use: f.get(0x07) == Some(&4),
                        root,
                        lanes_from: None,
                    });
                }
            }
            127 => break,
            _ => {}
        }
        at = end + 2;
    }
    out
}

/// Firmware placeholders ("To be filled by O.E.M.", "Default string") and
/// padding become empty.
fn clean(v: String) -> String {
    let t = v.trim();
    let l = t.to_lowercase();
    if l.contains("o.e.m") || l.starts_with("default string") || l == "unknown" || l.is_empty() {
        String::new()
    } else {
        t.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makers_from_codes_and_parts() {
        assert_eq!(maker("", "F5-6000J3238G32G"), "G.Skill");
        assert_eq!(maker("04CD", ""), "G.Skill");
        assert_eq!(maker("Kingston", "KF560C36-16"), "Kingston");
        assert_eq!(maker("", "XYZ"), "");
    }

    #[test]
    fn parses_a_ddr5_module() {
        let mut f = vec![0u8; 0x5C];
        f[0] = 17;
        f[1] = 0x5C;
        f[0x0C..0x0E].copy_from_slice(&16384u16.to_le_bytes());
        f[0x0E] = 0x09;
        f[0x10] = 1;
        f[0x11] = 2;
        f[0x12] = 0x22;
        f[0x15..0x17].copy_from_slice(&4800u16.to_le_bytes());
        f[0x17] = 3;
        f[0x1A] = 4;
        f[0x20..0x22].copy_from_slice(&6000u16.to_le_bytes());
        let mut t = f;
        t.extend_from_slice(b"DIMM_A1\0P0 CHANNEL A\0Kingston\0KF560C36-16\0\0");
        t.extend_from_slice(&[127, 4, 0, 0, 0, 0]);
        let m = parse(&t);
        assert_eq!(
            m.modules,
            vec![Module {
                slot: "DIMM_A1".into(),
                bank: "P0 CHANNEL A".into(),
                size_mb: 16384,
                kind: "DDR5",
                rated_mts: 4800,
                configured_mts: 6000,
                manufacturer: "Kingston".into(),
                part: "KF560C36-16".into(),
                form: "DIMM",
            }]
        );
    }
}
