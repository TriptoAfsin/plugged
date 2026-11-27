// SPDX-License-Identifier: AGPL-3.0-or-later

//! The SMBIOS table on Windows: GetSystemFirmwareTable returns a copy of the
//! tables the firmware wrote at boot. Read-only, no administrator rights.

use crate::smbios::{Memory, parse};
use windows::Win32::System::SystemInformation::{FIRMWARE_TABLE_PROVIDER, GetSystemFirmwareTable};

/// The raw SMBIOS table: an 8-byte header, then the structures.
#[allow(unsafe_code)]
fn raw() -> Option<Vec<u8>> {
    let rsmb = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    // SAFETY: a size query with no buffer.
    let size = unsafe { GetSystemFirmwareTable(rsmb, 0, None) };
    if size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    // SAFETY: `buf` has the size the call above asked for.
    let got = unsafe { GetSystemFirmwareTable(rsmb, 0, Some(&mut buf)) };
    (got == size).then_some(buf)
}

pub fn memory() -> Memory {
    raw()
        .map(|b| parse(b.get(8..).unwrap_or_default()))
        .unwrap_or_default()
}
