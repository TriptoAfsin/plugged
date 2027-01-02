// SPDX-License-Identifier: AGPL-3.0-or-later

//! The processor and the firmware (BIOS, or a Mac's system firmware): what
//! the probes read and the rows they become, in the System group.

use crate::model::{Bus, Device, Kind, Port, PortKind, Snapshot};
use crate::{i18n::tr, msg};
use serde::{Deserialize, Serialize};

/// The CPU as the firmware or the OS describes it. 0 and "" mean "not
/// reported".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cpu {
    /// "AMD Ryzen 9 9900X 12-Core Processor", "Apple M3 Pro".
    pub name: String,
    pub maker: String,
    /// "AM5", "LGA1700"; empty on Macs and laptops that don't say.
    pub socket: String,
    pub cores: u32,
    pub threads: u32,
    /// Hybrid designs (Apple silicon, Intel 12th gen and later): the split.
    pub perf_cores: u32,
    pub eff_cores: u32,
    pub base_mhz: u32,
    pub max_mhz: u32,
    /// Total across cores, in KB.
    pub l1_kb: u32,
    pub l2_kb: u32,
    pub l3_kb: u32,
    /// Why there's no clock speed, when the system never gives one
    /// ("Not reported by macOS").
    pub clock_note: Option<String>,
    /// °C when it was scanned, where the system tells it without a driver.
    #[serde(default)]
    pub temperature_c: Option<i32>,
}

/// The firmware the machine booted from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Firmware {
    /// "BIOS" on PCs, "System firmware" on Macs.
    pub label: String,
    pub vendor: String,
    pub version: String,
    /// ISO date ("2025-03-14") when known.
    pub date: String,
}

/// "64 MB", "512 KB", "1.5 MB".
pub fn cache_size(kb: u32) -> String {
    if kb >= 1024 {
        let mb = f64::from(kb) / 1024.0;
        if mb.fract() == 0.0 {
            format!("{mb:.0} MB")
        } else {
            format!("{mb:.1} MB")
        }
    } else {
        format!("{kb} KB")
    }
}

/// "4.4 GHz", "800 MHz".
pub fn clock(mhz: u32) -> String {
    if mhz >= 1000 {
        let ghz = f64::from(mhz) / 1000.0;
        let s = format!("{ghz:.2}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        format!("{s} GHz")
    } else {
        format!("{mhz} MHz")
    }
}

/// An SMBIOS BIOS date ("03/14/2025", "03/14/25") as "2025-03-14".
pub fn iso_date(mmddyyyy: &str) -> String {
    let parts: Vec<&str> = mmddyyyy.trim().split('/').collect();
    if let [m, d, y] = parts.as_slice()
        && let (Ok(m), Ok(d), Ok(y)) = (m.parse::<u32>(), d.parse::<u32>(), y.parse::<u32>())
        && (1..=12).contains(&m)
        && (1..=31).contains(&d)
    {
        let y = if y < 100 {
            1900 + y + if y < 80 { 100 } else { 0 }
        } else {
            y
        };
        return format!("{y:04}-{m:02}-{d:02}");
    }
    mmddyyyy.trim().to_string()
}

impl Cpu {
    /// "12 cores · 24 threads", "12 cores (8P + 4E)".
    pub fn cores_line(&self) -> String {
        let mut s = match self.cores {
            0 => String::new(),
            n => msg!("count-cores", count = n),
        };
        if self.perf_cores > 0 && self.eff_cores > 0 {
            s.push_str(&format!(" ({}P + {}E)", self.perf_cores, self.eff_cores));
        }
        if self.threads > 0 && self.threads != self.cores {
            if !s.is_empty() {
                s.push_str(" · ");
            }
            s.push_str(&msg!("count-threads", count = self.threads));
        }
        s
    }

    /// One line for the card: "AM5 · 12 cores · 24 threads · 5.6 GHz".
    pub fn spec(&self) -> String {
        let mut parts = Vec::new();
        if !self.socket.is_empty() {
            parts.push(self.socket.clone());
        }
        let cores = self.cores_line();
        if !cores.is_empty() {
            parts.push(cores);
        }
        if let Some(mhz) = [self.max_mhz, self.base_mhz].into_iter().find(|&v| v > 0) {
            parts.push(clock(mhz));
        }
        if parts.is_empty() {
            tr("processor").into()
        } else {
            parts.join(" · ")
        }
    }
}

/// Add the CPU and firmware rows, each on its own card. `board` names the
/// motherboard for the firmware's search ("MSI MAG B850 TOMAHAWK BIOS").
pub fn add_system(snap: &mut Snapshot, cpu: Option<&Cpu>, fw: Option<&Firmware>) {
    if let Some(c) = cpu.filter(|c| !c.name.is_empty()) {
        let port_id = "sys:cpu".to_string();
        snap.ports.push(Port {
            id: port_id.clone(),
            name: if c.socket.is_empty() {
                tr("processor").into()
            } else {
                msg!("cpu-socket", socket = &c.socket)
            },
            kind: PortKind::CpuSocket,
            bus: Bus::System,
            capable: None,
            user_visible: false,
            on_usb2_hub: false,
            spec: c.spec(),
            place: None,
            number: None,
        });
        let mut d = Device::new("sys:cpu", c.name.clone(), Kind::Processor, Bus::System);
        d.port = Some(port_id);
        d.bus_label = if c.socket.is_empty() {
            tr("processor").into()
        } else {
            msg!("cpu-processor", socket = &c.socket)
        };
        d.manufacturer = Some(c.maker.clone()).filter(|m| !m.is_empty());
        let x = &mut d.extra;
        if !c.socket.is_empty() {
            x.push(("Socket".into(), c.socket.clone()));
        }
        if c.cores > 0 {
            x.push(("Cores".into(), c.cores.to_string()));
        }
        if c.perf_cores > 0 && c.eff_cores > 0 {
            x.push(("Performance cores".into(), c.perf_cores.to_string()));
            x.push(("Efficiency cores".into(), c.eff_cores.to_string()));
        }
        if c.threads > 0 {
            x.push(("Threads".into(), c.threads.to_string()));
        }
        if c.base_mhz > 0 {
            x.push(("Base clock".into(), clock(c.base_mhz)));
        }
        if c.max_mhz > 0 && c.max_mhz != c.base_mhz {
            x.push(("Max clock".into(), clock(c.max_mhz)));
        }
        if c.base_mhz == 0
            && c.max_mhz == 0
            && let Some(n) = &c.clock_note
        {
            x.push(("Clock speed".into(), n.clone()));
        }
        if let Some(t) = c.temperature_c {
            x.push(("Temperature".into(), format!("{t} °C")));
        }
        for (label, kb) in [
            ("L1 cache", c.l1_kb),
            ("L2 cache", c.l2_kb),
            ("L3 cache", c.l3_kb),
        ] {
            if kb > 0 {
                x.push((label.into(), cache_size(kb)));
            }
        }
        snap.devices.push(d);
    }
    if let Some(f) = fw.filter(|f| !f.version.is_empty()) {
        let port_id = "sys:firmware".to_string();
        snap.ports.push(Port {
            id: port_id.clone(),
            name: tr("firmware").into(),
            kind: PortKind::Firmware,
            bus: Bus::System,
            capable: None,
            user_visible: false,
            on_usb2_hub: false,
            spec: if f.date.is_empty() {
                f.label.clone()
            } else {
                format!("{} · {}", f.label, f.date)
            },
            place: None,
            number: None,
        });
        let mut d = Device::new(
            "sys:firmware",
            format!("{} {}", f.label, f.version),
            Kind::Firmware,
            Bus::System,
        );
        d.port = Some(port_id);
        d.bus_label = f.label.clone();
        d.manufacturer = Some(f.vendor.clone()).filter(|v| !v.is_empty());
        d.extra.push(("Version".into(), f.version.clone()));
        if !f.date.is_empty() {
            d.extra.push(("Release date".into(), f.date.clone()));
        }
        // Searching for the board's BIOS finds its update page.
        d.search_query = match &snap.board {
            Some(b) if !b.model.is_empty() => format!("{} {} {}", b.maker, b.model, f.label)
                .trim()
                .to_string(),
            _ => format!("{} {}", f.label, f.version),
        };
        snap.devices.push(d);
    }
}

/// The everyday name of a board or computer maker: "Micro-Star
/// International Co., Ltd." -> "MSI".
pub fn short_maker(maker: &str) -> String {
    let m = maker.to_lowercase();
    let known = [
        ("micro-star", "MSI"),
        ("asustek", "ASUS"),
        ("asus", "ASUS"),
        ("gigabyte", "Gigabyte"),
        ("asrock", "ASRock"),
        ("apple", "Apple"),
        ("dell", "Dell"),
        ("hewlett", "HP"),
        ("lenovo", "Lenovo"),
        ("intel", "Intel"),
        ("biostar", "Biostar"),
        ("supermicro", "Supermicro"),
        ("framework", "Framework"),
    ];
    known
        .iter()
        .find(|(k, _)| m.contains(k))
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| maker.trim().to_string())
}

/// Add the motherboard row (a Mac's model on macOS), on its own card.
pub fn add_motherboard(snap: &mut Snapshot, board: Option<&crate::Board>) {
    let Some(b) = board.filter(|b| !b.model.is_empty()) else {
        return;
    };
    let maker = short_maker(&b.maker);
    let name = if maker.is_empty() || b.model.to_lowercase().starts_with(&maker.to_lowercase()) {
        b.model.clone()
    } else {
        format!("{maker} {}", b.model)
    };
    let pcie = b
        .slots
        .iter()
        .filter(|s| s.kind != crate::board::SlotKind::Other)
        .count();
    let mut spec = Vec::new();
    if let Some(c) = &b.chipset {
        spec.push(msg!("chipset-name", name = c));
    }
    if pcie > 0 {
        spec.push(msg!("count-slots", count = pcie));
    }
    let port_id = "sys:board".to_string();
    snap.ports.push(Port {
        id: port_id.clone(),
        name: if b.portable {
            tr("computer").into()
        } else {
            tr("motherboard").into()
        },
        kind: PortKind::Motherboard,
        bus: Bus::System,
        capable: None,
        user_visible: false,
        on_usb2_hub: false,
        spec: if spec.is_empty() {
            maker.clone()
        } else {
            spec.join(" · ")
        },
        place: None,
        number: None,
    });
    let mut d = Device::new("sys:board", name.clone(), Kind::Motherboard, Bus::System);
    d.port = Some(port_id);
    d.bus_label = if b.portable {
        tr("computer").into()
    } else {
        tr("motherboard").into()
    };
    d.manufacturer = Some(b.maker.clone()).filter(|m| !m.is_empty());
    d.extra.push(("Model".into(), b.model.clone()));
    if !b.version.is_empty() {
        d.extra.push(("Revision".into(), b.version.clone()));
    }
    if let Some(c) = &b.chipset {
        d.extra.push(("Chipset".into(), c.clone()));
    }
    if let Some(l) = b.chipset_link {
        d.extra.push(("Chipset link".into(), l.short()));
    }
    if pcie > 0 {
        d.extra.push(("Expansion slots".into(), pcie.to_string()));
    }
    d.search_query = name;
    snap.devices.push(d);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motherboard_row() {
        let mut snap = Snapshot::default();
        let b = crate::Board {
            maker: "Micro-Star International Co., Ltd.".into(),
            model: "MAG B850 TOMAHAWK MAX WIFI (MS-7E62)".into(),
            version: "1.0".into(),
            chipset: Some("B850".into()),
            ..Default::default()
        };
        add_motherboard(&mut snap, Some(&b));
        let d = &snap.devices[0];
        assert_eq!(d.name, "MSI MAG B850 TOMAHAWK MAX WIFI (MS-7E62)");
        assert_eq!(d.kind, Kind::Motherboard);
        assert!(d.extra.contains(&("Chipset".into(), "B850".into())));
        assert_eq!(snap.ports[0].spec, "B850 chipset");
        // A Mac: the model already starts with the maker.
        let mut snap = Snapshot::default();
        let mac = crate::Board {
            maker: "Apple".into(),
            model: "Apple MacBook Pro (Mac15,3)".into(),
            portable: true,
            ..Default::default()
        };
        add_motherboard(&mut snap, Some(&mac));
        assert_eq!(snap.devices[0].name, "Apple MacBook Pro (Mac15,3)");
        assert_eq!(snap.ports[0].name, "Computer");
    }

    fn ryzen() -> Cpu {
        Cpu {
            name: "AMD Ryzen 9 9900X 12-Core Processor".into(),
            maker: "Advanced Micro Devices, Inc.".into(),
            socket: "AM5".into(),
            cores: 12,
            threads: 24,
            base_mhz: 4400,
            max_mhz: 5650,
            l1_kb: 960,
            l2_kb: 12288,
            l3_kb: 65536,
            ..Default::default()
        }
    }

    #[test]
    fn formats() {
        assert_eq!(cache_size(65536), "64 MB");
        assert_eq!(cache_size(1536), "1.5 MB");
        assert_eq!(cache_size(960), "960 KB");
        assert_eq!(clock(4400), "4.4 GHz");
        assert_eq!(clock(5650), "5.65 GHz");
        assert_eq!(clock(3000), "3 GHz");
        assert_eq!(clock(800), "800 MHz");
        assert_eq!(iso_date("03/14/2025"), "2025-03-14");
        assert_eq!(iso_date("11/02/19"), "2019-11-02");
        assert_eq!(iso_date("2025-03-14"), "2025-03-14");
    }

    #[test]
    fn cpu_row() {
        let mut snap = Snapshot::default();
        add_system(&mut snap, Some(&ryzen()), None);
        let d = &snap.devices[0];
        assert_eq!(d.kind, Kind::Processor);
        assert_eq!(d.bus, Bus::System);
        // Not plugged in anywhere: no Back / Front / Board.
        assert_eq!(d.placement, None);
        assert_eq!(snap.ports[0].spec, "AM5 · 12 cores · 24 threads · 5.65 GHz");
        let get = |k: &str| {
            d.extra
                .iter()
                .find(|(l, _)| l == k)
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(get("L3 cache"), Some("64 MB"));
        assert_eq!(get("Base clock"), Some("4.4 GHz"));
        assert_eq!(get("Threads"), Some("24"));
    }

    #[test]
    fn apple_silicon_row() {
        let m3 = Cpu {
            name: "Apple M3 Pro".into(),
            maker: "Apple".into(),
            cores: 12,
            threads: 12,
            perf_cores: 6,
            eff_cores: 6,
            l2_kb: 20480,
            clock_note: Some("Not reported by macOS".into()),
            ..Default::default()
        };
        assert_eq!(m3.spec(), "12 cores (6P + 6E)");
        let mut snap = Snapshot::default();
        add_system(&mut snap, Some(&m3), None);
        let d = &snap.devices[0];
        assert!(
            d.extra
                .contains(&("Clock speed".into(), "Not reported by macOS".into()))
        );
        assert!(d.extra.contains(&("Efficiency cores".into(), "6".into())));
        assert_eq!(snap.ports[0].name, "Processor");
    }

    #[test]
    fn firmware_row_searches_for_the_board() {
        let mut snap = Snapshot {
            board: Some(crate::Board {
                maker: "Micro-Star International Co., Ltd.".into(),
                model: "MAG B850 TOMAHAWK MAX WIFI (MS-7E62)".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let fw = Firmware {
            label: "BIOS".into(),
            vendor: "American Megatrends International, LLC.".into(),
            version: "1.A0".into(),
            date: "2025-03-14".into(),
        };
        add_system(&mut snap, None, Some(&fw));
        let d = &snap.devices[0];
        assert_eq!(d.name, "BIOS 1.A0");
        assert!(
            d.search_query
                .ends_with("MAG B850 TOMAHAWK MAX WIFI (MS-7E62) BIOS")
        );
        assert_eq!(snap.ports[0].spec, "BIOS · 2025-03-14");
    }

    #[test]
    fn nothing_without_a_name_or_version() {
        let mut snap = Snapshot::default();
        add_system(&mut snap, Some(&Cpu::default()), Some(&Firmware::default()));
        assert!(snap.devices.is_empty() && snap.ports.is_empty());
    }
}
