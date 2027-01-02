// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats readings that can take a while (F66, F67), on two threads of
//! their own, so the strip never waits: one for temperatures, Bluetooth and
//! free space, one for the connection check. A thread is only there while a
//! chosen item needs it, and sleeps while the strip is hidden. Queries only:
//! temps.rs, echo.rs, CfgMgr32 properties and `GetDiskFreeSpaceExW`.

use super::cm::{self, Val};
use super::drive_temps::Drives;
use super::{echo, temps};
use plugged_core::ping::{Choice, Recent, Target, wait_seconds};
use plugged_core::stats::{BtDevice, Item, Options, Sample};
use std::net::IpAddr;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::core::PCWSTR;

/// A battery level changes slowly, and a device that comes or goes says so.
const BLUETOOTH_EVERY: Duration = Duration::from_secs(60);
const SPACE_EVERY: Duration = Duration::from_secs(60);
/// Look an address up again after this many requests without an answer.
const LOOK_UP_AFTER: u32 = 3;

#[derive(Clone, Default, PartialEq)]
struct Wants {
    cpu_temp: bool,
    drive_temp: bool,
    bluetooth: bool,
    space: bool,
    every: Duration,
    ping: Option<Choice>,
}

impl Wants {
    fn of(o: &Options) -> Wants {
        Wants {
            cpu_temp: o.has(Item::CpuTemp),
            drive_temp: o.has(Item::DriveTemp),
            bluetooth: o.has(Item::Bluetooth),
            space: o.has(Item::FreeSpace),
            every: Duration::from_millis(o.interval_ms().into()),
            ping: o.has(Item::Ping).then(|| o.ping.clone()),
        }
    }

    fn temps(&self) -> bool {
        self.cpu_temp || self.drive_temp
    }

    fn slow(&self) -> bool {
        self.temps() || self.bluetooth || self.space
    }
}

/// What the threads found, and what the strip wants of them.
#[derive(Default)]
struct Board {
    wants: Wants,
    /// The strip can be seen.
    shown: bool,
    stop: bool,
    /// A device came or went since Bluetooth was last read.
    devices: bool,
    found: Sample,
    source: Option<&'static str>,
    slow_runs: bool,
    ping_runs: bool,
}

#[derive(Default)]
struct Shared {
    board: Mutex<Board>,
    wake: Condvar,
}

impl Shared {
    fn board(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Sleep until `at`, or until something changed.
    fn sleep_until<'a>(
        &self,
        b: MutexGuard<'a, Board>,
        at: Option<Instant>,
    ) -> MutexGuard<'a, Board> {
        match at {
            None => self.wake.wait(b).unwrap_or_else(|e| e.into_inner()),
            Some(at) => {
                let left = at.saturating_duration_since(Instant::now());
                self.wake
                    .wait_timeout(b, left)
                    .unwrap_or_else(|e| e.into_inner())
                    .0
            }
        }
    }
}

/// The threads. Dropping it ends them after what they're at.
#[derive(Default)]
pub struct Background(Arc<Shared>);

impl Background {
    /// New settings: start what's needed now, and end what isn't.
    pub fn set(&self, o: &Options) {
        let mut b = self.0.board();
        let wants = Wants::of(o);
        if wants == b.wants {
            return;
        }
        if wants.ping != b.wants.ping {
            (b.found.ping, b.found.ping_lost, b.found.router) = (None, None, None);
        }
        b.wants = wants;
        b.devices = true;
        if b.wants.slow() && !b.slow_runs {
            b.slow_runs = spawn("live-stats-slow", &self.0, slow);
        }
        if b.wants.ping.is_some() && !b.ping_runs {
            b.ping_runs = spawn("live-stats-ping", &self.0, ping);
        }
        self.0.wake.notify_all();
    }

    /// The strip came into view, or went.
    pub fn show(&self, shown: bool) {
        let mut b = self.0.board();
        if b.shown != shown {
            b.shown = shown;
            self.0.wake.notify_all();
        }
    }

    /// A device was connected or removed.
    pub fn devices_changed(&self) {
        self.0.board().devices = true;
        self.0.wake.notify_all();
    }

    /// Put the latest findings into a reading.
    /// Returns who told the temperatures.
    pub fn fill(&self, s: &mut Sample) -> Option<&'static str> {
        let b = self.0.board();
        let f = &b.found;
        (s.cpu_temp, s.drive_temp, s.free_gb) = (f.cpu_temp, f.drive_temp, f.free_gb);
        (s.ping, s.ping_lost, s.router) = (f.ping, f.ping_lost, f.router);
        s.bluetooth.clone_from(&f.bluetooth);
        b.source
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        self.0.board().stop = true;
        self.0.wake.notify_all();
    }
}

fn spawn(name: &str, shared: &Arc<Shared>, run: fn(&Shared)) -> bool {
    let shared = shared.clone();
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || run(&shared))
        .is_ok()
}

/// Ask Plugged's own sensor again this soon while it starts.
const SOON: Duration = Duration::from_millis(300);

/// Temperatures, Bluetooth and free space.
fn slow(shared: &Shared) {
    let mut reader = temps::Reader::default();
    let mut drives = Drives::default();
    let (mut temps_at, mut space_at, mut bluetooth_at) = (None, None, None);
    let due = |at: Option<Instant>| at.is_none_or(|at| at <= Instant::now());
    let mut b = shared.board();
    loop {
        if b.stop || !b.wants.slow() {
            b.slow_runs = false;
            return;
        }
        if !b.shown {
            // Argus's helper goes too: nothing runs while nobody looks.
            reader.rest();
            temps_at = None;
            b = shared.sleep_until(b, None);
            continue;
        }
        let w = b.wants.clone();
        if w.bluetooth && (std::mem::take(&mut b.devices) || due(bluetooth_at)) {
            drop(b);
            let list = bluetooth();
            bluetooth_at = Some(Instant::now() + BLUETOOTH_EVERY);
            b = shared.board();
            b.found.bluetooth = list;
            continue;
        }
        if w.space && due(space_at) {
            drop(b);
            let free = free_gb();
            space_at = Some(Instant::now() + SPACE_EVERY);
            b = shared.board();
            b.found.free_gb = free;
            continue;
        }
        if w.temps() && due(temps_at) {
            drop(b);
            let t = if w.cpu_temp { reader.read() } else { None };
            let mut drive = t.and_then(|(t, _)| t.drive);
            if w.drive_temp {
                // Windows doesn't know it for every drive.
                let others = |r: &mut temps::Reader| r.read_others().and_then(|(t, _)| t.drive);
                drive = drives.hottest().or(drive).or_else(|| others(&mut reader));
            }
            reader.settle();
            let soon = w.cpu_temp && reader.pending();
            temps_at = Some(Instant::now() + if soon { w.every.min(SOON) } else { w.every });
            b = shared.board();
            b.source = t.map(|(_, from)| from);
            (b.found.cpu_temp, b.found.drive_temp) = (t.and_then(|(t, _)| t.cpu), drive);
            continue;
        }
        let next = [
            w.bluetooth.then_some(bluetooth_at),
            w.space.then_some(space_at),
            w.temps().then_some(temps_at),
        ];
        b = shared.sleep_until(b, next.into_iter().flatten().flatten().min());
    }
}

/// The connection check: one request, then a wait, for as long as it's
/// chosen and can be seen.
fn ping(shared: &Shared) {
    let mut asked: Option<Choice> = None;
    let mut to: Vec<IpAddr> = Vec::new();
    let mut recent = Recent::default();
    let mut next = None;
    let mut b = shared.board();
    loop {
        let Some(choice) = b.wants.ping.clone().filter(|_| !b.stop) else {
            b.ping_runs = false;
            return;
        };
        if !b.shown {
            b = shared.sleep_until(b, None);
            continue;
        }
        let changed = asked.as_ref() != Some(&choice);
        if !changed && next.is_some_and(|at| at > Instant::now()) {
            b = shared.sleep_until(b, next);
            continue;
        }
        // None: an address of the user's own that isn't confirmed.
        let Some(target) = choice.target() else {
            asked = Some(choice);
            next = None;
            b = shared.sleep_until(b, None);
            continue;
        };
        drop(b);
        if changed {
            recent = Recent::default();
            to.clear();
        }
        let missed = recent.missed();
        if to.is_empty() || (missed > 0 && missed.is_multiple_of(LOOK_UP_AFTER)) {
            to = echo::addresses(&target);
        }
        // Valve has several at each place: another one when one is silent.
        let ip = to.get(missed as usize % to.len().max(1)).copied();
        recent.add(ip.and_then(echo::echo));
        let router = match target {
            Target::Router => recent.now(),
            _ => echo::router().and_then(echo::echo),
        };
        let wait = wait_seconds(choice.seconds, choice.is_custom(), recent.missed());
        next = Some(Instant::now() + Duration::from_secs(wait.into()));
        b = shared.board();
        // Another one may have been chosen meanwhile.
        if b.wants.ping.as_ref() == Some(&choice) {
            b.found.ping = recent.now();
            b.found.ping_lost = recent.lost();
            b.found.router = router;
        }
        asked = Some(choice);
    }
}

/// Connected Bluetooth devices by name. CfgMgr32 properties: queries of what
/// Windows already knows; nothing is sent to a device.
pub fn bluetooth() -> Vec<BtDevice> {
    let mut list: Vec<BtDevice> = Vec::new();
    for id in cm::present_ids() {
        let u = id.to_uppercase();
        if !u.starts_with(r"BTHENUM\DEV_") && !u.starts_with(r"BTHLE\DEV_") {
            continue;
        }
        let Some(node) = cm::locate(&id) else {
            continue;
        };
        if !matches!(cm::prop(node, &cm::IS_CONNECTED), Some(Val::Bool(true))) {
            continue;
        }
        let Some(name) = [&cm::FRIENDLY_NAME, &cm::DEVICE_DESC]
            .iter()
            .find_map(|k| cm::prop(node, k)?.str())
        else {
            continue;
        };
        let battery = cm::prop(node, &cm::BT_BATTERY)
            .and_then(Val::num)
            .map(|b| b.min(100) as u8);
        let class = cm::prop(node, &cm::BT_CLASS_OF_DEVICE).and_then(Val::num);
        // One device can be there twice, as Classic and as Low Energy.
        if let Some(d) = list.iter_mut().find(|d| d.name == name) {
            d.battery = d.battery.or(battery);
            continue;
        }
        list.push(BtDevice {
            kind: crate::bt_common::kind(class.map_or("", word), &name),
            name,
            battery,
        });
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

/// The Bluetooth class of device (bits 8 to 12: what it is; 2 to 7: which
/// of those) in the words bt_common knows.
fn word(class: u64) -> &'static str {
    let (major, minor) = ((class >> 8) & 0x1f, (class >> 2) & 0x3f);
    match (major, minor) {
        (2, _) => "phone",
        (4, 1 | 2) => "headset",
        (4, 4) => "microphone",
        (4, 5 | 7 | 10) => "speaker",
        (4, 6) => "headphones",
        (5, m) if m & 0xf == 1 || m & 0xf == 2 => "gamepad",
        (5, m) if m & 0x10 != 0 => "keyboard",
        (5, m) if m & 0x20 != 0 => "mouse",
        _ => "",
    }
}

/// Free on the drive Windows is on, for this user. A query.
#[allow(unsafe_code)]
pub fn free_gb() -> Option<f32> {
    let drive = std::env::var("SystemDrive").ok()?;
    let path: Vec<u16> = format!("{drive}\\\0").encode_utf16().collect();
    let mut free = 0u64;
    // SAFETY: a NUL-terminated path and a number of ours.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(path.as_ptr()), Some(&mut free), None, None) }.ok()?;
    Some(free as f32 / 1073741824.0)
}

/// Who would tell the temperatures now, if anyone. Blocks for a moment.
pub fn temperature_source() -> Option<&'static str> {
    let mut r = temps::Reader::default();
    // Plugged's own sensor takes a moment to start.
    (0..25)
        .find_map(|i| {
            if i > 0 {
                std::thread::sleep(Duration::from_millis(150));
            }
            let found = r.read();
            (found.is_some() || !r.pending()).then_some(found)
        })?
        .map(|(_, from)| from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::ping::CUSTOM;

    fn with(items: &[Item]) -> Options {
        let mut o = Options {
            items: Vec::new(),
            ..Default::default()
        };
        items.iter().for_each(|i| o.set(*i, true));
        o
    }

    fn wait_for(f: impl Fn() -> bool) -> bool {
        (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            f()
        })
    }

    #[test]
    fn threads_come_and_go_with_the_items() {
        let b = Background::default();
        b.set(&with(&[Item::Cpu]));
        b.show(true);
        assert!(!b.0.board().slow_runs && !b.0.board().ping_runs);
        b.set(&with(&[Item::FreeSpace]));
        assert!(wait_for(|| b.0.board().found.free_gb.is_some()));
        b.set(&with(&[]));
        assert!(wait_for(|| !b.0.board().slow_runs));
    }

    #[test]
    fn nothing_is_read_while_hidden() {
        let b = Background::default();
        b.set(&with(&[Item::FreeSpace]));
        std::thread::sleep(Duration::from_millis(120));
        assert!(b.0.board().found.free_gb.is_none());
    }

    #[test]
    fn an_unconfirmed_address_is_never_asked() {
        let mut o = with(&[Item::Ping]);
        o.ping.server = CUSTOM.into();
        o.ping.custom.host = "192.0.2.77".into();
        let b = Background::default();
        b.set(&o);
        b.show(true);
        std::thread::sleep(Duration::from_millis(200));
        let board = b.0.board();
        assert!(board.ping_runs && board.found.ping_lost.is_none());
    }

    #[test]
    fn classes_of_device() {
        assert_eq!(word(0x240404), "headset");
        assert_eq!(word(0x240414), "speaker");
        assert_eq!(word(0x002508), "gamepad");
        assert_eq!(word(0x002540), "keyboard");
        assert_eq!(word(0x002580), "mouse");
        assert_eq!(word(0x5a020c), "phone");
    }

    /// What each item costs, to judge whether it's worth it. In release, on
    /// one thread: `cargo test --release -p plugged-probe costs -- --ignored
    /// --nocapture --test-threads 1`. Uses the network for the ping.
    #[test]
    #[ignore]
    fn costs() {
        use crate::windows::stats::Sampler;
        /// This process's processor time, in microseconds.
        #[allow(unsafe_code)]
        fn cpu_us() -> f64 {
            use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
            let (mut a, mut b, mut kernel, mut user) = Default::default();
            // SAFETY: our own process, and four FILETIMEs of ours.
            unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user) }
                .unwrap();
            [kernel, user]
                .map(|f: windows::Win32::Foundation::FILETIME| {
                    ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64
                })
                .iter()
                .sum::<f64>()
                / 10.0
        }
        /// Repeats for two seconds: processor time only counts in ticks.
        fn cost(name: &str, each_s: f64, mut f: impl FnMut()) {
            f();
            let (start, cpu) = (Instant::now(), cpu_us());
            let mut n = 0.0;
            while start.elapsed() < Duration::from_secs(2) {
                f();
                n += 1.0;
            }
            let (took, cpu) = (start.elapsed().as_micros() as f64 / n, (cpu_us() - cpu) / n);
            // Microseconds of a core each second, as a percentage.
            let share = cpu / each_s / 10_000.0;
            println!("{name:<12} {took:>9.1} us taken {cpu:>9.1} us cpu {share:>8.4}% of a core");
        }
        for i in [
            Item::Cpu,
            Item::Memory,
            Item::Network,
            Item::Gpu,
            Item::GpuTemp,
            Item::GpuMemory,
            Item::Disk,
        ] {
            let (o, mut s) = (with(&[i]), Sampler::default());
            cost(&format!("{i:?}"), 1.0, || {
                s.sample(&o);
            });
        }
        let mut r = temps::Reader::default();
        cost("CpuTemp", 1.0, || {
            r.read();
        });
        cost("Bluetooth", BLUETOOTH_EVERY.as_secs_f64(), || {
            bluetooth();
        });
        cost("FreeSpace", SPACE_EVERY.as_secs_f64(), || {
            free_gb();
        });
        let ip = "1.1.1.1".parse().unwrap();
        cost("Ping", 5.0, || {
            // Not a flood: a few requests a second.
            std::thread::sleep(Duration::from_millis(200));
            echo::echo(ip);
        });
    }
}
