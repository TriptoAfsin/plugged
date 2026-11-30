// SPDX-License-Identifier: AGPL-3.0-or-later

//! Drive health on Windows (F32): MSFT_PhysicalDisk's health status and
//! media type (readable by everyone), and MSFT_StorageReliabilityCounter's
//! temperature, wear and power-on hours, which Windows only gives to
//! administrators: without them the panel says so. WMI SELECTs only.

use super::wmi::query;
use plugged_core::health::{DriveHealth, HealthStatus};
use plugged_core::{Device, Kind};

const NS: &str = r"ROOT\Microsoft\Windows\Storage";

fn key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn attach(devices: &mut [Device]) {
    if !devices.iter().any(|d| d.kind == Kind::Storage) {
        return;
    }
    let disks = query(
        NS,
        "SELECT DeviceId, FriendlyName, HealthStatus, MediaType FROM MSFT_PhysicalDisk",
        &["DeviceId", "FriendlyName", "HealthStatus", "MediaType"],
    );
    let counters = query(
        NS,
        "SELECT DeviceId, Temperature, Wear, PowerOnHours FROM MSFT_StorageReliabilityCounter",
        &["DeviceId", "Temperature", "Wear", "PowerOnHours"],
    );
    let admin_only = counters.is_empty();
    for d in devices.iter_mut().filter(|d| d.kind == Kind::Storage) {
        let k = key(&d.name);
        let Some(disk) = disks
            .iter()
            .find(|r| r[1].str().is_some_and(|n| key(n) == k))
        else {
            continue;
        };
        let status = match disk[2].int() {
            Some(0) => HealthStatus::Healthy,
            Some(1) => HealthStatus::Warning,
            Some(2) => HealthStatus::Failing,
            _ => HealthStatus::Unknown,
        };
        let media = match disk[3].int() {
            Some(3) => Some("HDD".to_string()),
            Some(4) => Some("SSD".to_string()),
            _ => None,
        };
        let c = counters.iter().find(|r| r[0] == disk[0]);
        let num = |i: usize| c.and_then(|r| r[i].int()).filter(|n| *n > 0);
        d.health = Some(DriveHealth {
            status,
            media,
            temperature_c: num(1).map(|t| t as i32),
            wear_pct: num(2).map(|w| w.min(255) as u8),
            power_on_hours: num(3).map(|h| h as u64),
            note: admin_only.then(|| {
                "Temperature, wear and hours of use: Windows only shows them to administrators"
                    .to_string()
            }),
        });
    }
}
