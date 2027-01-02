// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats readings (F66). Every call is a query: `GetSystemTimes` (CPU),
//! `GlobalMemoryStatusEx` (memory), IP Helper (bytes moved),
//! performance counters (`Pdh…`, how busy the drives are) and NVML's
//! `nvmlDeviceGet…` (an NVIDIA card, from the driver's own library in
//! System32). Readings that can take longer are in background.rs.

use plugged_core::stats::{CpuTimes, Item, NetCount, Options, Sample, cpu_percent, net_moved};
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{FILETIME, HMODULE};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfEntry2, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2,
};
use windows::Win32::NetworkManagement::Ndis::MediaConnectStateConnected;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{s, w};

/// Reads the values, and remembers the last counters to make rates of them.
#[derive(Default)]
pub struct Sampler {
    last: Option<(Instant, Option<CpuTimes>, Vec<NetCount>)>,
    net: Adapters,
    /// Opened the first time a GPU item is wanted; `Some(None)`: no card.
    gpu: Option<Option<Nvml>>,
    /// Likewise for the drives' counters.
    disk: Option<Option<Disks>>,
}

impl Sampler {
    /// Forget the counters: the next reading starts anew (after a pause).
    pub fn restart(&mut self) {
        self.last = None;
    }

    /// Let go of what no chosen item needs: the graphics driver, counters.
    pub fn close_unused(&mut self, o: &Options) {
        if !o.wants_gpu() {
            self.gpu = None;
        }
        if !o.has(Item::Disk) {
            self.disk = None;
        }
    }

    /// Whether there's a graphics card to read.
    pub fn has_gpu(&mut self) -> bool {
        self.gpu.get_or_insert_with(Nvml::open).is_some()
    }

    /// Read what the chosen items need, and nothing else.
    pub fn sample(&mut self, o: &Options) -> Sample {
        let now = Instant::now();
        let cpu = o.has(Item::Cpu).then(cpu_times).flatten();
        let net = if [Item::Upload, Item::Download, Item::Network]
            .iter()
            .any(|i| o.has(*i))
        {
            self.net.counts()
        } else {
            Vec::new()
        };
        let mut out = Sample::default();
        if o.has(Item::Memory)
            && let Some((percent, gb)) = memory()
        {
            (out.memory, out.memory_gb) = (Some(percent), Some(gb));
        }
        if let Some((at, cpu_before, net_before)) = &self.last {
            out.cpu = cpu_before.zip(cpu).and_then(|(b, n)| cpu_percent(b, n));
            let seconds = now.duration_since(*at).as_secs_f64();
            if seconds > 0.0
                && let Some((rx, tx)) = net_moved(net_before, &net)
            {
                out.download = Some(rx as f64 / seconds);
                out.upload = Some(tx as f64 / seconds);
            }
        }
        self.last = Some((now, cpu, net));
        if o.wants_gpu()
            && let Some(card) = self.gpu.get_or_insert_with(Nvml::open)
        {
            out.gpu = o.has(Item::Gpu).then(|| card.load()).flatten();
            out.gpu_temp = o.has(Item::GpuTemp).then(|| card.temperature()).flatten();
            if o.has(Item::GpuMemory)
                && let Some((percent, gb)) = card.memory()
            {
                (out.gpu_memory, out.gpu_memory_gb) = (Some(percent), Some(gb));
            }
        }
        if o.has(Item::Disk)
            && let Some(disks) = self.disk.get_or_insert_with(Disks::open)
        {
            out.disk = disks.busiest();
        }
        out
    }
}

/// `GetSystemTimes`: a query. Kernel time includes idle time.
#[allow(unsafe_code)]
fn cpu_times() -> Option<CpuTimes> {
    let (mut idle, mut kernel, mut user) = Default::default();
    // SAFETY: the three FILETIMEs are ours and only written to.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    let n = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    Some(CpuTimes {
        idle: n(idle),
        total: n(kernel) + n(user),
    })
}

const GIB: f32 = 1073741824.0;

/// In use: percent, and GiB. `GlobalMemoryStatusEx`: a query.
#[allow(unsafe_code)]
fn memory() -> Option<(u8, f32)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `m` is ours, with its size set as the API asks.
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    let used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys);
    Some((m.dwMemoryLoad.min(100) as u8, used as f32 / GIB))
}

/// The computer's own network adapters. Listing every one Windows knows
/// takes milliseconds (`GetIfTable2`), so that's done once a minute; each
/// reading asks only these (`GetIfEntry2`). Both are queries.
#[derive(Default)]
struct Adapters {
    ids: Vec<u64>,
    listed: Option<Instant>,
}

const LIST_EVERY: Duration = Duration::from_secs(60);

impl Adapters {
    /// The byte counters of those that are connected.
    #[allow(unsafe_code)]
    fn counts(&mut self) -> Vec<NetCount> {
        if self.listed.is_none_or(|t| t.elapsed() > LIST_EVERY) {
            self.ids = adapters();
            self.listed = Some(Instant::now());
        }
        let mut gone = false;
        let counts = self
            .ids
            .iter()
            .filter_map(|id| {
                let mut row = MIB_IF_ROW2::default();
                row.InterfaceLuid.Value = *id;
                // SAFETY: a row of ours that names its adapter, as the API asks.
                if unsafe { GetIfEntry2(&mut row) }.is_err() {
                    gone = true;
                    return None;
                }
                (row.MediaConnectState == MediaConnectStateConnected).then_some(NetCount {
                    id: *id,
                    rx: row.InOctets,
                    tx: row.OutOctets,
                })
            })
            .collect();
        // Unplugged: another may have come. List them again next time.
        if gone {
            self.listed = None;
        }
        counts
    }
}

/// Hardware adapters only: virtual ones (VPN, Hyper-V, filters) would count
/// the same bytes again.
#[allow(unsafe_code)]
fn adapters() -> Vec<u64> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: GetIfTable2 allocates the table and stores its pointer in our
    // local; it's freed with FreeMibTable below.
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return Vec::new();
    }
    // SAFETY: the table holds NumEntries rows laid out after the count.
    let rows = unsafe {
        std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize)
    };
    let out = rows
        .iter()
        .filter(|r| {
            let flags = r.InterfaceAndOperStatusFlags._bitfield;
            // Bit 0: hardware; bit 1: a filter on top of another.
            flags & 0x1 != 0 && flags & 0x2 == 0
        })
        // SAFETY: both of the union's views are plain 64-bit values.
        .map(|r| unsafe { r.InterfaceLuid.Value })
        .collect();
    // SAFETY: the table GetIfTable2 gave us, freed once, after its last use.
    unsafe { FreeMibTable(table as *const c_void) };
    out
}

/// How long each drive was idle: Windows' own counters, as in Task Manager.
struct Disks {
    query: PDH_HQUERY,
    idle: PDH_HCOUNTER,
    /// Room for the counters' answers, kept between readings. In u64s, so
    /// that it's aligned for the structs in it.
    room: Vec<u64>,
}

impl Disks {
    #[allow(unsafe_code)]
    fn open() -> Option<Disks> {
        let (mut query, mut idle) = (PDH_HQUERY::default(), PDH_HCOUNTER::default());
        // SAFETY: opens a query of our own; both handles go into our locals
        // and the query is closed when `d` is dropped.
        unsafe {
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let d = |idle| Disks {
                query,
                idle,
                room: Vec::new(),
            };
            let path = w!(r"\PhysicalDisk(*)\% Idle Time");
            if PdhAddEnglishCounterW(query, path, 0, &mut idle) != 0 {
                drop(d(idle));
                return None;
            }
            // The first of the two readings a rate needs.
            PdhCollectQueryData(query);
            Some(d(idle))
        }
    }

    /// Percent of the time since the last reading that the busiest drive
    /// was busy.
    #[allow(unsafe_code)]
    fn busiest(&mut self) -> Option<u8> {
        let format = PDH_FMT_DOUBLE;
        let (mut bytes, mut count) = ((self.room.len() * 8) as u32, 0);
        // SAFETY: our own query and counter. The buffer is ours and passed
        // with its size; when it's too small, PDH says how much it needs.
        let items = unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let mut read = |room: &mut Vec<u64>| {
                PdhGetFormattedCounterArrayW(
                    self.idle,
                    format,
                    &mut bytes,
                    &mut count,
                    Some(room.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>()),
                )
            };
            let mut got = read(&mut self.room);
            if got == PDH_MORE_DATA {
                self.room = vec![0; (bytes as usize).div_ceil(8)];
                bytes = (self.room.len() * 8) as u32;
                got = PdhGetFormattedCounterArrayW(
                    self.idle,
                    format,
                    &mut bytes,
                    &mut count,
                    Some(self.room.as_mut_ptr().cast()),
                );
            }
            if got != 0 {
                return None;
            }
            std::slice::from_raw_parts(
                self.room.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(),
                count as usize,
            )
        };
        items
            .iter()
            // SAFETY: each name is a string PDH put in the same buffer; each
            // value was asked for as a double. Status 0 and 1: a new value.
            .filter(|i| {
                i.FmtValue.CStatus <= 1 && !unsafe { i.szName.as_wide() }.starts_with(&TOTAL)
            })
            .map(|i| 100.0 - unsafe { i.FmtValue.Anonymous.doubleValue })
            .max_by(f64::total_cmp)
            .map(|b| b.clamp(0.0, 100.0).round() as u8)
    }
}

/// "_T" of "_Total": all drives together.
const TOTAL: [u16; 2] = [b'_' as u16, b'T' as u16];

impl Drop for Disks {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own query, closed once, with its counter.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// What GetProcAddress gives.
type Proc = unsafe extern "system" fn() -> isize;
type Plain = unsafe extern "C" fn() -> i32;
type ByIndex = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type Load = unsafe extern "C" fn(*mut c_void, *mut Utilization) -> i32;
type Temperature = unsafe extern "C" fn(*mut c_void, i32, *mut u32) -> i32;

type Memory = unsafe extern "C" fn(*mut c_void, *mut MemoryInfo) -> i32;

/// nvmlMemory_t, in bytes.
#[repr(C)]
#[derive(Default)]
struct MemoryInfo {
    total: u64,
    free: u64,
    used: u64,
}

/// nvmlUtilization_t.
#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: u32,
    memory: u32,
}

/// The first NVIDIA card, through the driver's management library. Only its
/// `Get` functions are looked up. The library stays loaded until Plugged
/// quits; `shutdown` ends our use of it.
struct Nvml {
    card: *mut c_void,
    load: Load,
    temperature: Temperature,
    memory: Memory,
    shutdown: Plain,
}

impl Nvml {
    #[allow(unsafe_code)]
    fn open() -> Option<Nvml> {
        // SAFETY: System32 only, so nothing beside plugged.exe is loaded.
        let lib: HMODULE =
            unsafe { LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.ok()?;
        // SAFETY: each name is looked up in the library loaded above and
        // given the signature nvml.h declares for it.
        let (init, by_index, load, temperature, memory, shutdown) = unsafe {
            (
                std::mem::transmute::<Proc, Plain>(GetProcAddress(lib, s!("nvmlInit_v2"))?),
                std::mem::transmute::<Proc, ByIndex>(GetProcAddress(
                    lib,
                    s!("nvmlDeviceGetHandleByIndex_v2"),
                )?),
                std::mem::transmute::<Proc, Load>(GetProcAddress(
                    lib,
                    s!("nvmlDeviceGetUtilizationRates"),
                )?),
                std::mem::transmute::<Proc, Temperature>(GetProcAddress(
                    lib,
                    s!("nvmlDeviceGetTemperature"),
                )?),
                std::mem::transmute::<Proc, Memory>(GetProcAddress(
                    lib,
                    s!("nvmlDeviceGetMemoryInfo"),
                )?),
                std::mem::transmute::<Proc, Plain>(GetProcAddress(lib, s!("nvmlShutdown"))?),
            )
        };
        // SAFETY: nvmlInit_v2 takes nothing; 0 is success.
        if unsafe { init() } != 0 {
            return None;
        }
        let mut card = std::ptr::null_mut();
        // SAFETY: after a successful init; the handle goes into our local.
        if unsafe { by_index(0, &mut card) } != 0 || card.is_null() {
            // SAFETY: undoes the init above.
            unsafe { shutdown() };
            return None;
        }
        Some(Nvml {
            card,
            load,
            temperature,
            memory,
            shutdown,
        })
    }

    #[allow(unsafe_code)]
    fn load(&self) -> Option<u8> {
        let mut u = Utilization::default();
        // SAFETY: a handle from NVML, and a struct of the size it writes.
        let ok = unsafe { (self.load)(self.card, &mut u) } == 0;
        ok.then_some(u.gpu.min(100) as u8)
    }

    #[allow(unsafe_code)]
    fn temperature(&self) -> Option<u32> {
        let mut t = 0;
        // SAFETY: a handle from NVML; 0 is NVML_TEMPERATURE_GPU.
        let ok = unsafe { (self.temperature)(self.card, 0, &mut t) } == 0;
        ok.then_some(t)
    }

    /// In use: percent, and GiB.
    #[allow(unsafe_code)]
    fn memory(&self) -> Option<(u8, f32)> {
        let mut m = MemoryInfo::default();
        // SAFETY: a handle from NVML, and a struct of the size it writes.
        let ok = unsafe { (self.memory)(self.card, &mut m) } == 0 && m.total > 0;
        ok.then(|| {
            let part = (m.used * 100 / m.total).min(100) as u8;
            (part, m.used as f32 / GIB)
        })
    }
}

impl Drop for Nvml {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: pairs with the init in `open`; the handle isn't used again.
        unsafe { (self.shutdown)() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(items: &[Item]) -> Options {
        let mut o = Options {
            items: Vec::new(),
            ..Default::default()
        };
        items.iter().for_each(|i| o.set(*i, true));
        o
    }

    #[test]
    fn reads_this_computer() {
        let o = only(&[Item::Cpu, Item::Memory, Item::Disk, Item::Upload]);
        let mut s = Sampler::default();
        let first = s.sample(&o);
        // Rates need two readings.
        assert!(first.cpu.is_none() && first.upload.is_none());
        assert!(first.memory.is_some_and(|m| m <= 100));
        std::thread::sleep(std::time::Duration::from_millis(60));
        let second = s.sample(&o);
        assert!(second.cpu.is_some_and(|c| c <= 100));
        // Nothing that wasn't asked for.
        assert!(second.gpu.is_none());
        s.restart();
        assert!(s.sample(&o).cpu.is_none());
        assert_eq!(s.sample(&only(&[])), Sample::default());
    }
}
