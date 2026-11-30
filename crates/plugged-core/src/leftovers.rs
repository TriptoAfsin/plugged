// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a computer remembers but no longer uses: devices that were plugged
//! in once and aren't now ("ghosts", Device Manager's hidden devices) and
//! driver packages in the driver store. Plugged only lists them and says how
//! safe removing each one is. It never removes anything (AGENTS.md §1): the
//! user runs the command we show, or uses Device Manager.

use serde::{Deserialize, Serialize};

/// How safe it is to remove a leftover.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Care {
    /// Old USB sticks, phones, mice, headsets: Windows sets them up again
    /// if they come back.
    Safe,
    /// Removing it can lose a setting: a network adapter's fixed IP, a
    /// drive's letter, a COM port number, a printer's setup.
    Careful,
    /// Part of the computer or of Windows. Leave it.
    Leave,
}

impl Care {
    pub fn label(self) -> &'static str {
        match self {
            Care::Safe => "Safe to remove",
            Care::Careful => "Remove with care",
            Care::Leave => "Leave alone",
        }
    }
}

/// A device Windows remembers but that isn't connected.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ghost {
    pub instance_id: String,
    pub name: String,
    /// Device Manager's class name: "USB", "DiskDrive", "Net"…
    pub class: String,
    /// "2026-03-14": when it was last removed or last arrived, if known.
    pub last_seen: Option<String>,
    pub care: Care,
}

/// A third-party driver package in the driver store (`oem12.inf`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DriverPackage {
    /// The published name: "oem12.inf".
    pub inf: String,
    pub provider: Option<String>,
    pub class: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    /// Connected devices using it.
    pub in_use: usize,
    /// Devices that aren't connected using it (ghosts).
    pub ghosts: usize,
}

impl DriverPackage {
    /// No device at all uses it, connected or not.
    pub fn unused(&self) -> bool {
        self.in_use == 0 && self.ghosts == 0
    }

    /// How safe deleting it is. A package a connected device uses stays
    /// (pnputil refuses anyway). Extensions, software components, audio
    /// effects and system packages attach in ways a device's driver doesn't
    /// show, so Plugged can't tell they're unused: leave them.
    pub fn care(&self) -> Care {
        let class = self.class.as_deref().unwrap_or("").to_ascii_lowercase();
        if self.in_use > 0
            || matches!(
                class.as_str(),
                "extension"
                    | "softwarecomponent"
                    | "audioprocessingobject"
                    | "system"
                    | "firmware"
                    | "securitydevices"
                    | "display"
                    | "hdc"
                    | "scsiadapter"
                    | "computer"
                    | "processor"
                    | ""
            )
        {
            Care::Leave
        } else if self.ghosts > 0 {
            Care::Careful
        } else {
            Care::Safe
        }
    }

    /// Who uses it, in words.
    pub fn usage(&self) -> String {
        match (self.in_use, self.ghosts) {
            (0, 0) => "No device uses it".into(),
            (0, g) => format!(
                "Only {g} device{} that aren't connected",
                if g == 1 { "" } else { "s" }
            ),
            (n, _) => format!(
                "In use by {n} connected device{}",
                if n == 1 { "" } else { "s" }
            ),
        }
    }
}

/// A paired Bluetooth device that isn't connected now. Windows keeps a
/// pairing until it's removed, so its device counts as present and never
/// shows among the hidden devices, however long it's been dead.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paired {
    pub instance_id: String,
    pub name: String,
    /// "98:b6:ea:b1:b5:99": tells two devices with the same name apart.
    pub address: String,
    /// "Headphones", "Game controller", "Keyboard"… from its class of device.
    pub kind: Option<String>,
    /// "2026-03-14": when it last connected, if Windows knows.
    pub last_connected: Option<String>,
    pub care: Care,
}

impl Paired {
    /// Its address from an instance ID like `BTHENUM\DEV_98B6EAB1B599\…`
    /// or `BTHLE\DEV_98B6EAB1B599\…`, as `98:b6:ea:b1:b5:99`.
    pub fn address_from_id(instance_id: &str) -> Option<String> {
        let part = instance_id.split('\\').nth(1)?;
        let hex = part.get(..4).filter(|p| p.eq_ignore_ascii_case("DEV_"))?;
        let hex = &part[hex.len()..];
        if hex.len() != 12 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(
            hex.to_ascii_lowercase()
                .as_bytes()
                .chunks(2)
                .map(|c| String::from_utf8_lossy(c).into_owned())
                .collect::<Vec<_>>()
                .join(":"),
        )
    }
}

/// What a Bluetooth class of device (major and minor class) says it is.
pub fn bt_kind(class_of_device: u32) -> Option<&'static str> {
    let major = (class_of_device >> 8) & 0x1f;
    let minor = (class_of_device >> 2) & 0x3f;
    Some(match major {
        0x01 => "Computer",
        0x02 => "Phone",
        0x03 => "Network access point",
        0x04 => match minor {
            0x01 | 0x02 => "Headset",
            0x05 => "Speaker",
            0x06 => "Headphones",
            0x08 => "Car audio",
            0x07 => "Portable audio",
            0x0b..=0x10 => "Video device",
            _ => "Audio device",
        },
        0x05 => match (minor >> 4, minor & 0x0f) {
            (1, _) => "Keyboard",
            (2, _) => "Mouse",
            (3, _) => "Keyboard and mouse",
            (_, 0x01 | 0x02) => "Game controller",
            (_, 0x05) => "Drawing tablet",
            (_, 0x03) => "Remote control",
            _ => "Input device",
        },
        0x06 => "Printer or camera",
        0x07 => "Wearable",
        0x08 => "Toy",
        0x09 => "Health device",
        _ => return None,
    })
}

/// How careful to be unpairing a device of this kind: a keyboard or mouse
/// that's only asleep may be the one in use, and pairing it again needs
/// another way to type or click.
pub fn care_for_paired(kind: Option<&str>) -> Care {
    match kind {
        Some("Keyboard" | "Mouse" | "Keyboard and mouse") => Care::Careful,
        _ => Care::Safe,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Leftovers {
    pub ghosts: Vec<Ghost>,
    /// Paired Bluetooth devices that aren't connected, oldest first.
    #[serde(default)]
    pub paired: Vec<Paired>,
    pub packages: Vec<DriverPackage>,
    /// Why something couldn't be read.
    pub notes: Vec<String>,
}

/// How careful to be with a ghost, from its instance ID and class.
pub fn care_for(instance_id: &str, class: &str) -> Care {
    let enumerator = instance_id
        .split('\\')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    let class = class.to_ascii_lowercase();
    // Parts of the computer and of Windows itself.
    if matches!(
        enumerator.as_str(),
        "ROOT" | "ACPI" | "ACPI_HAL" | "SW" | "SWD" | "UEFI" | "HTREE"
    ) || matches!(
        class.as_str(),
        "system"
            | "computer"
            | "processor"
            | "firmware"
            | "softwaredevice"
            | "softwarecomponent"
            | "extension"
            | "volumesnapshot"
            | "hdc"
            | "scsiadapter"
            | "display"
            | "battery"
            | "securitydevices"
    ) {
        return Care::Leave;
    }
    // Things that carry a setting with them.
    if matches!(
        class.as_str(),
        "net" | "diskdrive" | "volume" | "ports" | "printer" | "printqueue" | "cdrom" | "modem"
    ) {
        return Care::Careful;
    }
    if matches!(enumerator.as_str(), "PCI" | "HDAUDIO" | "STORAGE" | "SCSI") {
        return Care::Careful;
    }
    Care::Safe
}

/// Whether a device ID names hardware someone plugged in (USB, Bluetooth,
/// a disk…), rather than something Windows made up.
pub fn is_hardware(instance_id: &str) -> bool {
    let e = instance_id
        .split('\\')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    matches!(
        e.as_str(),
        "USB"
            | "USBSTOR"
            | "HID"
            | "BTHENUM"
            | "BTHLE"
            | "BTHLEDEVICE"
            | "BTHHFENUM"
            | "SCSI"
            | "STORAGE"
            | "DISPLAY"
            | "MONITOR"
            | "PCI"
            | "HDAUDIO"
            | "WPDBUSENUM"
            | "USBPRINT"
    )
}

/// The command that removes a ghost, for an administrator terminal.
pub fn remove_command(instance_id: &str) -> String {
    format!("pnputil /remove-device \"{instance_id}\"")
}

/// The command that deletes a driver package. pnputil refuses one that a
/// connected device uses.
pub fn delete_command(inf: &str) -> String {
    format!("pnputil /delete-driver {inf}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn care_by_kind() {
        assert_eq!(
            care_for(r"USB\VID_0781&PID_5581\4C530001", "USB"),
            Care::Safe
        );
        assert_eq!(
            care_for(r"USBSTOR\DISK&VEN_SANDISK\4C53&0", "DiskDrive"),
            Care::Careful
        );
        assert_eq!(
            care_for(r"USB\VID_0BDA&PID_8153\000001", "Net"),
            Care::Careful
        );
        assert_eq!(care_for(r"ROOT\VMS_MP\0000", "Net"), Care::Leave);
        assert_eq!(
            care_for(r"PCI\VEN_10DE&DEV_2684\4&1", "Display"),
            Care::Leave
        );
        assert_eq!(
            care_for(r"SWD\WPDBUSENUM\_??_USBSTOR#DISK", "WPD"),
            Care::Leave
        );
        assert!(is_hardware(r"USB\VID_1&PID_2\3"));
        assert!(!is_hardware(r"ROOT\LEGACY_X\0000"));
    }

    #[test]
    fn package_care() {
        let p = |class: &str, in_use, ghosts| DriverPackage {
            inf: "oem1.inf".into(),
            provider: None,
            class: Some(class.into()),
            version: None,
            date: None,
            in_use,
            ghosts,
        };
        assert_eq!(p("Printer", 0, 0).care(), Care::Safe);
        assert_eq!(p("Net", 0, 2).care(), Care::Careful);
        assert_eq!(p("Net", 1, 2).care(), Care::Leave);
        assert_eq!(p("Extension", 0, 0).care(), Care::Leave);
        assert_eq!(
            p("USB", 0, 3).usage(),
            "Only 3 devices that aren't connected"
        );
    }

    #[test]
    fn bluetooth_pairings() {
        // Read off this computer: an Xbox controller and a pair of earbuds.
        assert_eq!(bt_kind(1288), Some("Game controller"));
        assert_eq!(bt_kind(2_360_324), Some("Headset"));
        assert_eq!(bt_kind(0x0540), Some("Keyboard"));
        assert_eq!(bt_kind(0x0580), Some("Mouse"));
        assert_eq!(bt_kind(0x0418), Some("Headphones"));
        assert_eq!(bt_kind(0), None);
        assert_eq!(care_for_paired(Some("Mouse")), Care::Careful);
        assert_eq!(care_for_paired(Some("Headset")), Care::Safe);
        assert_eq!(care_for_paired(None), Care::Safe);
        assert_eq!(
            Paired::address_from_id(
                r"BTHENUM\DEV_98B6EAB1B599\A&222E5DBA&0&BLUETOOTHDEVICE_98B6EAB1B599"
            )
            .as_deref(),
            Some("98:b6:ea:b1:b5:99")
        );
        assert_eq!(
            Paired::address_from_id(r"BTHLE\Dev_f8ba989e1360\8&1").as_deref(),
            Some("f8:ba:98:9e:13:60")
        );
        assert_eq!(Paired::address_from_id(r"BTH\MS_BTHBRB\9&1"), None);
    }

    #[test]
    fn older_reports_without_pairings_still_read() {
        let l: Leftovers =
            serde_json::from_str(r#"{"ghosts":[],"packages":[],"notes":[]}"#).unwrap();
        assert!(l.paired.is_empty());
    }

    #[test]
    fn commands_quote_the_id() {
        assert_eq!(
            remove_command(r"USB\VID_1&PID_2\3"),
            r#"pnputil /remove-device "USB\VID_1&PID_2\3""#
        );
        assert_eq!(
            delete_command("oem12.inf"),
            "pnputil /delete-driver oem12.inf"
        );
    }
}
