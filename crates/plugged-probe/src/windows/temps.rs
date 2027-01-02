// SPDX-License-Identifier: AGPL-3.0-or-later

//! The processor's temperature for live stats (F66). On Windows only a
//! kernel driver can read it, and Plugged itself has none (SPECIFICATION.md
//! §2): it asks another program. In this order:
//!
//! - Plugged's own sensor, if the user added it (sensor.rs)
//! - Argus: its own read-only tool server (`argus.exe --mcp`), over pipes;
//!   the user turns on its AI access first. Also knows drive temperatures.
//! - HWiNFO: `Global\HWiNFO_SENS_SM2`, the memory it shares with other apps
//! - Core Temp: `CoreTempMappingObjectEx`, likewise
//!
//! Shared memory is opened with `FILE_MAP_READ`, so nothing can be written.

use super::sensor::{self, Reading};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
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

/// Start Argus again this long after it had nothing to say, and twice as long
/// each time after that, up to `SELDOM`: its AI access may just be off.
const AGAIN: Duration = Duration::from_secs(30);
const SELDOM: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub struct Reader {
    /// For Plugged's own sensor.
    wait: Wait,
    /// What it said last.
    last: Option<u32>,
    /// Another program was asked since `settle`.
    asked_others: bool,
    argus: Option<Argus>,
    /// When Argus had no answer, and how often in a row.
    failed: Option<(Instant, u32)>,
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
        // Don't start Argus's helper for the moment that takes.
        if self.pending() {
            return None;
        }
        self.read_others()
    }

    /// From other programs only.
    pub(super) fn read_others(&mut self) -> Option<(Temps, &'static str)> {
        self.asked_others = true;
        if self.argus.is_none() && self.failed.is_none_or(|(t, n)| t.elapsed() > pause(n)) {
            self.argus = Argus::start();
            if self.argus.is_none() {
                self.fail();
            }
        }
        if let Some(a) = &mut self.argus {
            match a.read() {
                Some(t) if t.cpu.is_some() => {
                    self.failed = None;
                    return Some((t, "Argus"));
                }
                Some(_) => {}
                None => {
                    self.argus = None;
                    self.fail();
                }
            }
        }
        let hwinfo = view(w!(r"Global\HWiNFO_SENS_SM2"), |b| hwinfo(b, now()));
        if let Some(t) = hwinfo.flatten() {
            return Some((t, "HWiNFO"));
        }
        let core_temp = view(w!("CoreTempMappingObjectEx"), core_temp).flatten()?;
        Some((core_temp, "Core Temp"))
    }

    /// Plugged's own sensor didn't answer yet: ask again soon.
    pub fn pending(&self) -> bool {
        self.wait.since.is_some() && self.wait.patient(Instant::now())
    }

    /// After a round of readings: end Argus's helper if it wasn't needed.
    pub fn settle(&mut self) {
        if !std::mem::take(&mut self.asked_others) {
            self.rest();
        }
    }

    fn fail(&mut self) {
        let n = self.failed.map_or(0, |(_, n)| n);
        self.failed = Some((Instant::now(), n.saturating_add(1)));
    }

    /// Nobody looks: end Argus's helper, but remember that it had no answer.
    pub fn rest(&mut self) {
        self.argus = None;
    }
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Argus's tool server as a child process, asked line by line.
struct Argus {
    child: Child,
    /// Ends the child when Plugged ends, however that happens.
    _job: Option<Job>,
    to: ChildStdin,
    from: mpsc::Receiver<String>,
    id: u64,
}

/// An answer takes a few milliseconds; the first one a little longer. So does
/// Plugged's own sensor's.
const PATIENCE: Duration = Duration::from_secs(3);

impl Argus {
    /// Only from Program Files, where changing it takes an administrator.
    fn start() -> Option<Argus> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let exe = PathBuf::from(std::env::var_os("ProgramFiles")?).join(r"Argus\argus.exe");
        if !exe.is_file() {
            return None;
        }
        let mut child = Command::new(exe)
            .arg("--mcp")
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let (Some(to), Some(out)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return None;
        };
        let (tx, from) = mpsc::channel();
        // Ends with the child's output.
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut a = Argus {
            _job: Job::around(&child),
            child,
            to,
            from,
            id: 0,
        };
        a.ask(
            "initialize",
            serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "Plugged", "version": env!("CARGO_PKG_VERSION") },
            }),
        )?;
        writeln!(
            a.to,
            r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
        )
        .ok()?;
        Some(a)
    }

    fn ask(&mut self, method: &str, params: serde_json::Value) -> Option<serde_json::Value> {
        self.id += 1;
        let ask = serde_json::json!({
            "jsonrpc": "2.0", "id": self.id, "method": method, "params": params,
        });
        writeln!(self.to, "{ask}").ok()?;
        let until = Instant::now() + PATIENCE;
        loop {
            let left = until.checked_duration_since(Instant::now())?;
            let line = self.from.recv_timeout(left).ok()?;
            let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            if v["id"] == self.id {
                return Some(v["result"].take());
            }
        }
    }

    fn read(&mut self) -> Option<Temps> {
        let answer = self.ask(
            "tools/call",
            serde_json::json!({ "name": "get_overview", "arguments": {} }),
        )?;
        argus(answer["content"][0]["text"].as_str()?)
    }
}

/// A job object that holds only our own child, and ends it with its handle.
struct Job(HANDLE);

// SAFETY: a kernel handle isn't tied to a thread.
#[allow(unsafe_code)]
unsafe impl Send for Job {}

impl Job {
    #[allow(unsafe_code)]
    fn around(child: &Child) -> Option<Job> {
        use std::os::windows::io::AsRawHandle;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: a new job without a name; the struct is ours and as big as
        // said; the child's handle is open for as long as `child` lives.
        unsafe {
            let job = Job(CreateJobObjectW(None, PCWSTR::null()).ok()?);
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )
            .ok()?;
            AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())).ok()?;
            Some(job)
        }
    }
}

impl Drop for Job {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

impl Drop for Argus {
    fn drop(&mut self) {
        // Our own child; it holds nothing that could be lost.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A temperature a sensor can really have.
fn degrees(c: f64) -> Option<u32> {
    (1.0..150.0).contains(&c).then_some(c.round() as u32)
}

/// None: no answer to use (its AI access is off, say).
fn argus(text: &str) -> Option<Temps> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let cpu = v.get("cpu")?;
    Some(Temps {
        cpu: cpu["packageCelsius"].as_f64().and_then(degrees),
        drive: v["disks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| d["celsius"].as_f64().and_then(degrees))
            .max(),
    })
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

/// Core Temp's block: 256 loads, 128 limits, the core count, the processor
/// count, then a temperature for each core. The hottest core.
fn core_temp(b: &[u8]) -> Option<Temps> {
    let cores = (u32_at(b, 1536)? as usize).min(256);
    let (fahrenheit, below_limit) = (*b.get(2684)? != 0, *b.get(2685)? != 0);
    let hottest = (0..cores)
        .filter_map(|i| {
            let mut t = f64::from(f32::from_bits(u32_at(b, 1544 + 4 * i)?));
            if below_limit {
                t = f64::from(u32_at(b, 1024)?) - t;
            }
            degrees(if fahrenheit { (t - 32.0) / 1.8 } else { t })
        })
        .max()?;
    Some(Temps {
        cpu: Some(hottest),
        drive: None,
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
    fn asks_a_silent_argus_ever_less_often() {
        let s = |n| pause(n).as_secs();
        assert_eq!([s(1), s(2), s(3)], [30, 60, 120]);
        assert_eq!([s(6), s(u32::MAX)], [900, 900]);
    }

    #[test]
    fn reads_argus() {
        let t = argus(
            r#"{"cpu":{"packageCelsius":78.4},"disks":[{"celsius":null},{"celsius":51.2},{"celsius":44}]}"#,
        );
        assert_eq!(
            t,
            Some(Temps {
                cpu: Some(78),
                drive: Some(51)
            })
        );
        assert_eq!(argus("AI access is turned off"), None);
        assert_eq!(argus("{}"), None);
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

    #[test]
    fn reads_core_temp() {
        let mut b = vec![0u8; 2686];
        b[1024..1028].copy_from_slice(&100u32.to_le_bytes());
        b[1536..1540].copy_from_slice(&2u32.to_le_bytes());
        b[1544..1548].copy_from_slice(&61f32.to_le_bytes());
        b[1548..1552].copy_from_slice(&66f32.to_le_bytes());
        let cpu = |b: &[u8]| core_temp(b).and_then(|t| t.cpu);
        assert_eq!(cpu(&b), Some(66));
        b[2685] = 1;
        assert_eq!(cpu(&b), Some(39));
        b[2685] = 0;
        b[2684] = 1;
        b[1548..1552].copy_from_slice(&149f32.to_le_bytes());
        assert_eq!(cpu(&b), Some(65));
        assert_eq!(cpu(&b[..2000]), None);
        b[1536] = 0;
        assert_eq!(cpu(&b), None);
    }

    /// Needs Argus with its AI access on: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn asks_argus_here() {
        let (t, from) = Reader::default().read_others().unwrap();
        println!("{t:?} from {from}");
        assert!(t.cpu.is_some());
    }
}
