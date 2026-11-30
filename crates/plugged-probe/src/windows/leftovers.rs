// SPDX-License-Identifier: AGPL-3.0-or-later

//! Leftovers on Windows: devices that aren't connected (Device Manager's
//! hidden devices), paired Bluetooth devices that aren't connected, and the
//! third-party driver packages in the driver store.
//! Only queries: `CM_Get_Device_ID_ListW`, `CM_Locate_DevNodeW` (including
//! phantom nodes) and `CM_Get_DevNode_PropertyW`, plus reading the
//! published `oem*.inf` files in `%SystemRoot%\INF`. Nothing is removed or
//! changed; the app shows the commands for the user to run.

use super::cm;
use plugged_core::leftovers::{
    DriverPackage, Ghost, Leftovers, Paired, bt_kind, care_for, care_for_paired, is_hardware,
};
use std::collections::{HashMap, HashSet};

pub fn leftovers() -> Leftovers {
    let present: HashSet<String> = cm::present_ids()
        .into_iter()
        .map(|i| i.to_uppercase())
        .collect();
    // Which driver package each device uses, connected or not.
    let mut in_use: HashMap<String, usize> = HashMap::new();
    let mut by_ghosts: HashMap<String, usize> = HashMap::new();
    for id in &present {
        if let Some(inf) = cm::locate(id)
            .and_then(|n| cm::prop(n, &cm::DRIVER_INF))
            .and_then(Val::str)
        {
            *in_use.entry(inf.to_lowercase()).or_default() += 1;
        }
    }
    let mut ghosts = Vec::new();
    for id in cm::all_ids() {
        if present.contains(&id.to_uppercase()) {
            continue;
        }
        let Some(node) = cm::locate_phantom(&id) else {
            continue;
        };
        if let Some(inf) = cm::prop(node, &cm::DRIVER_INF).and_then(Val::str) {
            *by_ghosts.entry(inf.to_lowercase()).or_default() += 1;
        }
        if !is_hardware(&id) {
            continue;
        }
        let name = cm::prop(node, &cm::FRIENDLY_NAME)
            .or_else(|| cm::prop(node, &cm::DEVICE_DESC))
            .and_then(Val::str)
            .unwrap_or_else(|| id.clone());
        let class = cm::prop(node, &cm::CLASS)
            .and_then(Val::str)
            .unwrap_or_default();
        let last_seen = cm::prop(node, &cm::LAST_REMOVAL)
            .or_else(|| cm::prop(node, &cm::LAST_ARRIVAL))
            .and_then(Val::str);
        ghosts.push(Ghost {
            care: care_for(&id, &class),
            instance_id: id,
            name: crate::common::tidy(&name),
            class,
            last_seen,
        });
    }
    ghosts.sort_by(|a, b| {
        a.care
            .cmp(&b.care)
            .then_with(|| b.last_seen.cmp(&a.last_seen))
            .then_with(|| a.name.cmp(&b.name))
    });

    let paired = paired(&present);

    let mut notes = Vec::new();
    let mut packages = Vec::new();
    let dir = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| r"C:\Windows".into())
        .join("INF");
    match std::fs::read_dir(&dir) {
        Ok(entries) => {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if !(name.starts_with("oem") && name.ends_with(".inf")) {
                    continue;
                }
                let Ok(bytes) = std::fs::read(e.path()) else {
                    continue;
                };
                let info = inf_version(&decode(&bytes));
                packages.push(DriverPackage {
                    in_use: in_use.get(&name).copied().unwrap_or(0),
                    ghosts: by_ghosts.get(&name).copied().unwrap_or(0),
                    inf: name,
                    provider: info.provider,
                    class: info.class,
                    version: info.version,
                    date: info.date,
                });
            }
        }
        Err(_) => notes.push("Couldn't read the driver store's list of packages".into()),
    }
    packages.sort_by(|a, b| {
        (a.in_use > 0, a.ghosts > 0)
            .cmp(&(b.in_use > 0, b.ghosts > 0))
            .then_with(|| oem_number(&a.inf).cmp(&oem_number(&b.inf)))
    });
    Leftovers {
        ghosts,
        paired,
        packages,
        notes,
    }
}

use cm::Val;

/// Paired Bluetooth devices that aren't connected now. A pairing's node
/// (`BTHENUM\DEV_<address>` for Bluetooth, `BTHLE\DEV_<address>` for
/// Bluetooth LE) stays present until it's unpaired, however long the device
/// has been gone. Only `CM_Get_DevNode_PropertyW` reads; Plugged doesn't
/// unpair anything, the user does it in Settings.
fn paired(present: &HashSet<String>) -> Vec<Paired> {
    let mut out = Vec::new();
    for id in present {
        let Some(address) = (id.starts_with(r"BTHENUM\DEV_") || id.starts_with(r"BTHLE\DEV_"))
            .then(|| Paired::address_from_id(id))
            .flatten()
        else {
            continue;
        };
        let Some(node) = cm::locate(id) else {
            continue;
        };
        if matches!(cm::prop(node, &cm::IS_CONNECTED), Some(Val::Bool(true))) {
            continue;
        }
        let name = cm::prop(node, &cm::FRIENDLY_NAME)
            .or_else(|| cm::prop(node, &cm::DEVICE_DESC))
            .and_then(Val::str)
            .unwrap_or_else(|| address.clone());
        let kind = cm::prop(node, &cm::BT_CLASS_OF_DEVICE)
            .and_then(Val::num)
            .and_then(|c| bt_kind(c as u32));
        // present_ids are upper-cased for matching; show Windows' own ID.
        let instance_id = cm::prop(node, &cm::INSTANCE_ID)
            .and_then(Val::str)
            .unwrap_or_else(|| id.clone());
        out.push(Paired {
            instance_id,
            name: crate::common::tidy(&name),
            address,
            kind: kind.map(str::to_string),
            last_connected: cm::prop(node, &cm::BT_LAST_CONNECTED).and_then(Val::str),
            care: care_for_paired(kind),
        });
    }
    // Longest gone first; never connected (no date) before them all.
    out.sort_by(|a, b| {
        a.last_connected
            .cmp(&b.last_connected)
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

fn oem_number(inf: &str) -> u32 {
    inf.trim_start_matches("oem")
        .trim_end_matches(".inf")
        .parse()
        .unwrap_or(0)
}

/// INF files are UTF-16 (with a byte order mark) or 8-bit text.
fn decode(b: &[u8]) -> String {
    if b.starts_with(&[0xff, 0xfe]) {
        let words: Vec<u16> = b[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&words)
    } else {
        String::from_utf8_lossy(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b)).into_owned()
    }
}

#[derive(Default, Debug, PartialEq)]
struct InfInfo {
    provider: Option<String>,
    class: Option<String>,
    version: Option<String>,
    date: Option<String>,
}

/// The [Version] section's provider, class and DriverVer, with %strings%
/// filled in from [Strings].
fn inf_version(text: &str) -> InfInfo {
    let mut section = String::new();
    let mut version: HashMap<String, String> = HashMap::new();
    let mut strings: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_lowercase();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (
            k.trim().to_lowercase(),
            v.trim().trim_matches('"').to_string(),
        );
        match section.as_str() {
            "version" => {
                version.insert(k, v);
            }
            "strings" => {
                strings.insert(k, v);
            }
            _ => {}
        }
    }
    let fill = |v: &str| -> String {
        let t = v.trim();
        if t.starts_with('%') && t.ends_with('%') && t.len() > 2 {
            strings
                .get(&t[1..t.len() - 1].to_lowercase())
                .cloned()
                .unwrap_or_else(|| t.to_string())
        } else {
            t.to_string()
        }
    };
    let (date, ver) = version
        .get("driverver")
        .map(|d| {
            let mut it = d.splitn(2, ',');
            (
                it.next().map(|s| s.trim().to_string()),
                it.next().map(|s| s.trim().to_string()),
            )
        })
        .unwrap_or((None, None));
    InfInfo {
        provider: version
            .get("provider")
            .map(|v| fill(v))
            .filter(|s| !s.is_empty()),
        class: version
            .get("class")
            .map(|v| fill(v))
            .filter(|s| !s.is_empty()),
        version: ver.filter(|s| !s.is_empty()),
        date: date.filter(|s| !s.is_empty()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This computer's leftovers: `cargo test -p plugged-probe -- --ignored`.
    #[test]
    #[ignore = "reads this computer"]
    fn this_computer() {
        let t = std::time::Instant::now();
        let l = leftovers();
        println!(
            "{} ghosts, {} paired, {} packages in {:?}",
            l.ghosts.len(),
            l.paired.len(),
            l.packages.len(),
            t.elapsed()
        );
        for p in &l.paired {
            println!(
                "  paired {} [{:?}] {} last {:?} {:?}",
                p.name, p.kind, p.address, p.last_connected, p.care
            );
        }
        for c in [
            plugged_core::Care::Safe,
            plugged_core::Care::Careful,
            plugged_core::Care::Leave,
        ] {
            let g: Vec<_> = l.ghosts.iter().filter(|g| g.care == c).collect();
            println!("{:?}: {}", c, g.len());
            for x in g.iter().take(4) {
                println!("  {} [{}] {:?}", x.name, x.class, x.last_seen);
            }
        }
        let unused = l.packages.iter().filter(|p| p.unused()).count();
        let ghost_only = l
            .packages
            .iter()
            .filter(|p| p.in_use == 0 && p.ghosts > 0)
            .count();
        println!("packages unused {unused}, ghost-only {ghost_only}");
        for p in l.packages.iter().take(3) {
            println!(
                "  {} {:?} {:?} {:?} use={} ghosts={}",
                p.inf, p.provider, p.class, p.version, p.in_use, p.ghosts
            );
        }
    }

    #[test]
    fn reads_an_inf_version_section() {
        let inf = "; comment\r\n[Version]\r\nSignature=\"$WINDOWS NT$\"\r\nClass = Net\r\nProvider = %Rtk% ; who\r\nDriverVer = 08/10/2024,10.68.815.2024\r\n\r\n[Strings]\r\nRtk = \"Realtek\"\r\n";
        assert_eq!(
            inf_version(inf),
            InfInfo {
                provider: Some("Realtek".into()),
                class: Some("Net".into()),
                version: Some("10.68.815.2024".into()),
                date: Some("08/10/2024".into()),
            }
        );
        let utf16: Vec<u8> = [0xffu8, 0xfe]
            .into_iter()
            .chain(
                "[Version]\r\nClass=USB\r\n"
                    .encode_utf16()
                    .flat_map(|w| w.to_le_bytes()),
            )
            .collect();
        assert_eq!(inf_version(&decode(&utf16)).class.as_deref(), Some("USB"));
        assert_eq!(oem_number("oem42.inf"), 42);
    }
}
