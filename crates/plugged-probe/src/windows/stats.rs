// SPDX-License-Identifier: AGPL-3.0-or-later

//! Live stats readings (F66). Every call is a query: `GetSystemTimes` (CPU),
//! `GlobalMemoryStatusEx` (memory), IP Helper's `GetIfTable2` (bytes moved)
//! and NVML's `nvmlDeviceGet…` (an NVIDIA card's load and temperature, from
//! the driver's own library in System32). CPU temperature isn't read: on
//! Windows that takes a kernel driver (SPECIFICATION.md §2).

use plugged_core::stats::{CpuTimes, NetCount, Sample, cpu_percent, net_moved};
use std::ffi::c_void;
use std::time::Instant;
use windows::Win32::Foundation::{FILETIME, HMODULE};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::MediaConnectStateConnected;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{s, w};

/// Reads the values, and remembers the last counters to make rates of them.
#[derive(Default)]
pub struct Sampler {
    last: Option<(Instant, Option<CpuTimes>, Vec<NetCount>)>,
    /// Opened the first time a GPU item is wanted; `Some(None)`: no card.
    gpu: Option<Option<Nvml>>,
}

impl Sampler {
    /// Forget the counters: the next reading starts anew (after a pause).
    pub fn restart(&mut self) {
        self.last = None;
    }

    /// Let go of the graphics driver while no GPU item is shown.
    pub fn close_gpu(&mut self) {
        self.gpu = None;
    }

    /// Whether there's a graphics card to read.
    pub fn has_gpu(&mut self) -> bool {
        self.gpu.get_or_insert_with(Nvml::open).is_some()
    }

    pub fn sample(&mut self, gpu: bool) -> Sample {
        let now = Instant::now();
        let (cpu, net) = (cpu_times(), net_counts());
        let mut out = Sample {
            memory: memory_percent(),
            ..Default::default()
        };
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
        if gpu && let Some(card) = self.gpu.get_or_insert_with(Nvml::open) {
            out.gpu = card.load();
            out.gpu_temp = card.temperature();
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

/// `GlobalMemoryStatusEx`: a query.
#[allow(unsafe_code)]
fn memory_percent() -> Option<u8> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `m` is ours, with its size set as the API asks.
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    u8::try_from(m.dwMemoryLoad).ok()
}

/// The byte counters of every connected hardware adapter: virtual ones (VPN,
/// Hyper-V, filters) would count the same bytes again. `GetIfTable2`: a query.
#[allow(unsafe_code)]
fn net_counts() -> Vec<NetCount> {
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
            flags & 0x1 != 0
                && flags & 0x2 == 0
                && r.MediaConnectState == MediaConnectStateConnected
        })
        .map(|r| NetCount {
            // SAFETY: both of the union's views are plain 64-bit values.
            id: unsafe { r.InterfaceLuid.Value },
            rx: r.InOctets,
            tx: r.OutOctets,
        })
        .collect();
    // SAFETY: the table GetIfTable2 gave us, freed once, after its last use.
    unsafe { FreeMibTable(table as *const c_void) };
    out
}

/// What GetProcAddress gives.
type Proc = unsafe extern "system" fn() -> isize;
type Plain = unsafe extern "C" fn() -> i32;
type ByIndex = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type Load = unsafe extern "C" fn(*mut c_void, *mut Utilization) -> i32;
type Temperature = unsafe extern "C" fn(*mut c_void, i32, *mut u32) -> i32;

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
        let (init, by_index, load, temperature, shutdown) = unsafe {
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

    #[test]
    fn reads_this_computer() {
        let mut s = Sampler::default();
        let first = s.sample(false);
        // Rates need two readings.
        assert!(first.cpu.is_none() && first.upload.is_none());
        assert!(first.memory.is_some_and(|m| m <= 100));
        std::thread::sleep(std::time::Duration::from_millis(60));
        let second = s.sample(false);
        assert!(second.cpu.is_some_and(|c| c <= 100));
        assert!(second.gpu.is_none());
        s.restart();
        assert!(s.sample(false).cpu.is_none());
    }
}
