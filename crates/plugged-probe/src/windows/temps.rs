// SPDX-License-Identifier: AGPL-3.0-or-later

//! The processor's temperature for live stats (F66). On Windows only a
//! kernel driver can read it, and Plugged itself has none (SPECIFICATION.md
//! §2): it asks one of two programs, in this order:
//!
//! - Plugged's own sensor, if the user added it (sensor.rs)
//! - HWiNFO: `Global\HWiNFO_SENS_SM2`, the memory it shares with other apps.
//!   Also knows drive temperatures.
//!
//! Its memory is opened with `FILE_MAP_READ`, so nothing can be written.

use super::sensor::{self, Reading};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    OpenFileMappingW, UnmapViewOfFile, VirtualQuery,
};
use windows::core::{PCWSTR, w};

/// °C.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Temps {
    pub cpu: Option<u32>,
    /// The hottest drive.
    pub drive: Option<u32>,
}

/// Ask a sensor that doesn't answer again this long after, and twice as long
/// each time after that, up to `SELDOM`.
const AGAIN: Duration = Duration::from_secs(30);
const SELDOM: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub struct Reader {
    /// For Plugged's own sensor.
    wait: Wait,
    /// What it said last.
    last: Option<u32>,
}

fn pause(failures: u32) -> Duration {
    (AGAIN * 2u32.saturating_pow(failures.saturating_sub(1).min(8))).min(SELDOM)
}

/// Plugged's own sensor gets a moment to start. If it still has no answer, it
/// is asked again only now and then: each time would start it once more.
#[derive(Default)]
struct Wait {
    /// Since when this try has had no answer.
    since: Option<Instant>,
    /// Tries that came to nothing.
    failures: u32,
}

impl Wait {
    fn ask(&mut self, now: Instant) -> bool {
        let Some(since) = self.since else { return true };
        let waited = now.saturating_duration_since(since);
        if waited <= PATIENCE {
            return true;
        }
        if waited < pause(self.failures + 1) {
            return false;
        }
        self.failures = (self.failures + 1).min(10);
        self.since = Some(now);
        true
    }

    fn missed(&mut self, now: Instant) {
        self.since.get_or_insert(now);
    }

    /// Nothing is wrong yet.
    fn patient(&self, now: Instant) -> bool {
        self.since
            .is_none_or(|t| self.failures == 0 && now.saturating_duration_since(t) <= PATIENCE)
    }
}

impl Reader {
    /// The temperatures, and who they came from.
    pub fn read(&mut self) -> Option<(Temps, &'static str)> {
        if self.wait.ask(Instant::now()) {
            match sensor::read() {
                Reading::Degrees(c) => {
                    self.wait = Wait::default();
                    self.last = Some(c);
                }
                Reading::Absent => (self.wait, self.last) = (Wait::default(), None),
                Reading::Soon => self.wait.missed(Instant::now()),
            }
        }
        if !self.wait.patient(Instant::now()) {
            self.last = None;
        }
        if self.last.is_some() {
            let cpu = self.last;
            return Some((Temps { cpu, drive: None }, "Plugged"));
        }
        if self.pending() {
            return None;
        }
        Some((hwinfo_now()?, "HWiNFO"))
    }

    /// Plugged's own sensor didn't answer yet: ask again soon.
    pub fn pending(&self) -> bool {
        self.wait.since.is_some() && self.wait.patient(Instant::now())
    }
}

/// What HWiNFO tells right now, if it runs and shares its memory.
pub fn hwinfo_now() -> Option<Temps> {
    view(w!(r"Global\HWiNFO_SENS_SM2"), |b| hwinfo(b, now())).flatten()
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Plugged's own sensor starts within this.
const PATIENCE: Duration = Duration::from_secs(3);

/// A temperature a sensor can really have.
fn degrees(c: f64) -> Option<u32> {
    (1.0..150.0).contains(&c).then_some(c.round() as u32)
}

/// Read another app's shared memory, if it's there. The bytes are copied, as
/// the app goes on writing them.
#[allow(unsafe_code)]
pub(super) fn view<T>(name: PCWSTR, read: impl FnOnce(&[u8]) -> T) -> Option<T> {
    /// More than either app shares.
    const MOST: usize = 4 * 1024 * 1024;
    struct Mapping(HANDLE);
    impl Drop for Mapping {
        fn drop(&mut self) {
            // SAFETY: our own handle, closed once.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
    struct View(MEMORY_MAPPED_VIEW_ADDRESS);
    impl Drop for View {
        fn drop(&mut self) {
            // SAFETY: our own view, unmapped once, after its last use.
            let _ = unsafe { UnmapViewOfFile(self.0) };
        }
    }
    // SAFETY: a static name, opened for reading only.
    let mapping = Mapping(unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, name) }.ok()?);
    // SAFETY: maps the whole section for reading.
    let view = View(unsafe { MapViewOfFile(mapping.0, FILE_MAP_READ, 0, 0, 0) });
    if view.0.Value.is_null() {
        return None;
    }
    let mut info = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: a query about the view's own pages, into our struct.
    let got = unsafe {
        VirtualQuery(
            Some(view.0.Value),
            &mut info,
            size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got == 0 {
        return None;
    }
    let mut copy = vec![0u8; info.RegionSize.min(MOST)];
    // SAFETY: the region VirtualQuery gave starts at the view and is mapped
    // for RegionSize bytes; `copy` is ours and as long as what's copied.
    unsafe {
        std::ptr::copy_nonoverlapping(view.0.Value.cast::<u8>(), copy.as_mut_ptr(), copy.len());
    }
    Some(read(&copy))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn text_at(b: &[u8], at: usize, len: usize) -> Option<String> {
    let t = b.get(at..at.checked_add(len)?)?;
    let end = t.iter().position(|c| *c == 0).unwrap_or(len);
    Some(String::from_utf8_lossy(&t[..end]).to_lowercase())
}

/// HWiNFO's readings: a header with where they start, how long each is and
/// how many there are. Nothing when it stopped updating them (the free
/// version does after 12 hours).
fn hwinfo(b: &[u8], now: i64) -> Option<Temps> {
    const TEMPERATURE: u32 = 1;
    const STALE_SECONDS: i64 = 60;
    if b.get(..4)? != b"HWiS" {
        return None;
    }
    let updated = i64::from_le_bytes(b.get(12..20)?.try_into().ok()?);
    if (now - updated).abs() > STALE_SECONDS {
        return None;
    }
    let (start, size, count) = (u32_at(b, 32)?, u32_at(b, 36)?, u32_at(b, 40)?);
    if size < 292 {
        return None;
    }
    let mut best: Option<(usize, u32)> = None;
    let mut drive = None;
    for i in 0..(count as usize).min(20_000) {
        let at = (start as usize).checked_add(i.checked_mul(size as usize)?)?;
        let Some(kind) = u32_at(b, at) else { break };
        if kind != TEMPERATURE {
            continue;
        }
        let label = text_at(b, at + 12, 128)?;
        let value = f64::from_le_bytes(b.get(at + 284..at + 292)?.try_into().ok()?);
        let Some(value) = degrees(value) else {
            continue;
        };
        if label.starts_with("drive temperature") {
            drive = drive.max(Some(value));
        }
        // AMD's own reading, then Intel's, then the cores' together.
        let rank = ["cpu (tctl/tdie)", "cpu package", "cpu die (average)"]
            .iter()
            .position(|l| label == *l);
        if let Some(r) = rank
            && best.is_none_or(|(b, _)| r < b)
        {
            best = Some((r, value));
        }
    }
    best.map(|(_, cpu)| Temps {
        cpu: Some(cpu),
        drive,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_sensor_is_left_alone() {
        let start = Instant::now();
        let mut w = Wait::default();
        let mut asked = Vec::new();
        for s in 0..3600 {
            let now = start + Duration::from_secs(s);
            if w.ask(now) {
                asked.push(s);
                w.missed(now);
            }
            assert_eq!(w.patient(now), s <= 3, "{s}");
        }
        assert_eq!(asked[..8], [0, 1, 2, 3, 30, 31, 32, 33]);
        assert_eq!(asked[8], 90);
        // Ever more seldom, down to once in 15 minutes.
        assert!(asked.len() < 40, "{}", asked.len());
    }

    #[test]
    fn asks_a_silent_sensor_ever_less_often() {
        let s = |n| pause(n).as_secs();
        assert_eq!([s(1), s(2), s(3)], [30, 60, 120]);
        assert_eq!([s(6), s(u32::MAX)], [900, 900]);
    }

    fn hwinfo_block(now: i64, readings: &[(u32, &str, f64)]) -> Vec<u8> {
        let mut b = vec![0u8; 44 + 316 * readings.len()];
        b[..4].copy_from_slice(b"HWiS");
        b[12..20].copy_from_slice(&now.to_le_bytes());
        for (at, v) in [(32, 44), (36, 316), (40, readings.len() as u32)] {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (i, (kind, label, value)) in readings.iter().enumerate() {
            let at = 44 + 316 * i;
            b[at..at + 4].copy_from_slice(&kind.to_le_bytes());
            b[at + 12..at + 12 + label.len()].copy_from_slice(label.as_bytes());
            b[at + 284..at + 292].copy_from_slice(&value.to_le_bytes());
        }
        b
    }

    #[test]
    fn reads_hwinfo() {
        let b = hwinfo_block(
            1000,
            &[
                (2, "CPU Package", 12.0),
                (1, "CPU Die (average)", 70.0),
                (1, "CPU (Tctl/Tdie)", 74.6),
                (1, "Drive Temperature", 41.0),
                (1, "Drive Temperature 2", 55.0),
            ],
        );
        assert_eq!(
            hwinfo(&b, 1010),
            Some(Temps {
                cpu: Some(75),
                drive: Some(55)
            })
        );
        // Stopped, cut short, or something else.
        assert_eq!(hwinfo(&b, 2000), None);
        assert_eq!(hwinfo(&b[..30], 1010), None);
        assert_eq!(hwinfo(&[0; 400], 1010), None);
        // A count that isn't true must not read past the end.
        let mut wild = b.clone();
        wild[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(hwinfo(&wild, 1010).is_some());
    }
}
