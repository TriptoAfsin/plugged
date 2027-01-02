// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hottest drive's temperature for live stats (F66), from Windows:
//! `IOCTL_STORAGE_QUERY_PROPERTY` with `StorageDeviceTemperatureProperty`,
//! on a handle opened without any access, which takes no rights and can't
//! change anything. Only drives without moving parts: asking a hard drive
//! could wake it, and USB adapters often answer badly.

use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    BusTypeNvme, BusTypeSata, CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ,
    FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::core::HSTRING;

/// winioctl.h, as the `windows` crate keeps them behind another feature.
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002d_1400;
const DEVICE: u32 = 0;
const SEEK_PENALTY: u32 = 7;
const TEMPERATURE: u32 = 52;

/// Look for drives again this often, and ask them this often.
const LIST_EVERY: Duration = Duration::from_secs(60);
const ASK_EVERY: Duration = Duration::from_secs(5);

struct Drive(HANDLE);

// SAFETY: a kernel handle isn't tied to a thread.
#[allow(unsafe_code)]
unsafe impl Send for Drive {}

impl Drop for Drive {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

impl Drive {
    #[allow(unsafe_code)]
    fn open(n: u32) -> Option<Drive> {
        let name = HSTRING::from(format!(r"\\.\PhysicalDrive{n}"));
        // SAFETY: a name that outlives the call; access 0 only allows
        // queries.
        let h = unsafe {
            CreateFileW(
                &name,
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        };
        h.ok().map(Drive)
    }

    #[allow(unsafe_code)]
    fn ask(&self, property: u32) -> Option<Vec<u8>> {
        // STORAGE_PROPERTY_QUERY: the property, a standard query, no more.
        let mut query = [0u8; 12];
        query[..4].copy_from_slice(&property.to_le_bytes());
        let (mut out, mut got) = (vec![0u8; 1024], 0u32);
        // SAFETY: both buffers are ours, with their own lengths.
        unsafe {
            DeviceIoControl(
                self.0,
                IOCTL_STORAGE_QUERY_PROPERTY,
                Some(query.as_ptr().cast()),
                query.len() as u32,
                Some(out.as_mut_ptr().cast()),
                out.len() as u32,
                Some(&mut got),
                None,
            )
        }
        .ok()?;
        out.truncate(got as usize);
        Some(out)
    }

    /// An SSD inside the computer.
    fn fits(&self) -> bool {
        // STORAGE_DEVICE_DESCRIPTOR.BusType; DEVICE_SEEK_PENALTY_DESCRIPTOR.
        let bus = self.ask(DEVICE).and_then(|b| b.get(28).copied());
        let bus = bus.map(i32::from);
        bus == Some(BusTypeNvme.0)
            || (bus == Some(BusTypeSata.0)
                && self.ask(SEEK_PENALTY).and_then(|b| b.get(8).copied()) == Some(0))
    }
}

/// STORAGE_TEMPERATURE_DATA_DESCRIPTOR: how many sensors at 12, then 16
/// bytes for each from 24, its °C two bytes in. The first is the drive's own.
fn celsius(b: &[u8]) -> Option<u32> {
    let i16_at = |at: usize| Some(i16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?));
    if i16_at(12)? < 1 {
        return None;
    }
    u32::try_from(i16_at(26)?)
        .ok()
        .filter(|c| (1..150).contains(c))
}

#[derive(Default)]
pub struct Drives {
    list: Vec<Drive>,
    listed: Option<Instant>,
    asked: Option<Instant>,
    hottest: Option<u32>,
}

impl Drives {
    pub fn hottest(&mut self) -> Option<u32> {
        let due = |at: Option<Instant>, every| at.is_none_or(|t| t.elapsed() >= every);
        if due(self.listed, LIST_EVERY) {
            self.listed = Some(Instant::now());
            self.list = (0..32)
                .filter_map(Drive::open)
                .filter(Drive::fits)
                .collect();
            self.asked = None;
        }
        if due(self.asked, ASK_EVERY) {
            self.asked = Some(Instant::now());
            let all = self.list.iter();
            self.hottest = all.filter_map(|d| celsius(&d.ask(TEMPERATURE)?)).max();
        }
        self.hottest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_first_sensor() {
        let mut b = vec![0u8; 40];
        assert_eq!(celsius(&b), None);
        (b[12], b[26]) = (1, 47);
        assert_eq!(celsius(&b), Some(47));
        b[26..28].copy_from_slice(&i16::MIN.to_le_bytes());
        assert_eq!(celsius(&b), None);
        assert_eq!(celsius(&b[..20]), None);
    }

    #[test]
    #[ignore]
    fn drives_here() {
        let mut d = Drives::default();
        let t = Instant::now();
        println!(
            "{:?} °C, {} drives, {:?}",
            d.hottest(),
            d.list.len(),
            t.elapsed()
        );
        let t = Instant::now();
        d.asked = None;
        println!("{:?} again in {:?}", d.hottest(), t.elapsed());
        assert!(d.hottest.is_some());
    }
}
