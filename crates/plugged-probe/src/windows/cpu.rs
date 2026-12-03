// SPDX-License-Identifier: AGPL-3.0-or-later

//! Cores, threads and the performance/efficiency split from Windows'
//! processor topology: GetLogicalProcessorInformationEx with
//! RelationProcessorCore. A read-only query of what the kernel found at
//! boot; no administrator rights.

use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, RelationProcessorCore,
    SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};

/// One core: its efficiency class (higher is faster) and how many logical
/// processors (threads) it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Core {
    class: u8,
    threads: u32,
}

/// The core records in the buffer. Each record: Relationship (u32), Size
/// (u32), then PROCESSOR_RELATIONSHIP: Flags (u8), EfficiencyClass (u8),
/// 20 reserved bytes, GroupCount (u16) at 30, and GROUP_AFFINITY entries
/// from 32, each a pointer-sized mask, a u16 group and 6 reserved bytes.
fn parse(buf: &[u8]) -> Vec<Core> {
    let mask_len = std::mem::size_of::<usize>();
    let entry = mask_len + 8;
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + 32 <= buf.len() {
        let u32_at = |o: usize| {
            buf.get(at + o..at + o + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .unwrap_or(0)
        };
        let size = u32_at(4) as usize;
        if size < 32 || at + size > buf.len() {
            break;
        }
        if u32_at(0) == RelationProcessorCore.0 as u32 {
            let groups = u16::from_le_bytes([buf[at + 30], buf[at + 31]]) as usize;
            let threads = (0..groups.max(1))
                .filter_map(|g| {
                    let o = at + 32 + g * entry;
                    buf.get(o..o + mask_len)
                })
                .map(|m| m.iter().map(|b| b.count_ones()).sum::<u32>())
                .sum();
            out.push(Core {
                class: buf[at + 9],
                threads,
            });
        }
        at += size;
    }
    out
}

#[allow(unsafe_code)]
fn read() -> Vec<u8> {
    let mut len = 0u32;
    // SAFETY: a size query with no buffer; it fails with
    // ERROR_INSUFFICIENT_BUFFER and sets `len`.
    let _ = unsafe { GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut len) };
    if len == 0 {
        return Vec::new();
    }
    // u64s keep the records 8-byte aligned, as the API expects.
    let mut buf = vec![0u64; (len as usize).div_ceil(8)];
    // SAFETY: `buf` holds at least `len` bytes, the size asked for above.
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            Some(
                buf.as_mut_ptr()
                    .cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>(),
            ),
            &mut len,
        )
    };
    if ok.is_err() {
        return Vec::new();
    }
    let bytes: Vec<u8> = buf.iter().flat_map(|w| w.to_le_bytes()).collect();
    bytes.into_iter().take(len as usize).collect()
}

/// Fill in cores, threads and the hybrid split from `cores`.
fn apply(cpu: &mut plugged_core::Cpu, cores: &[Core]) {
    if cores.is_empty() {
        return;
    }
    cpu.cores = cores.len() as u32;
    cpu.threads = cores.iter().map(|c| c.threads).sum();
    let top = cores.iter().map(|c| c.class).max().unwrap_or(0);
    let perf = cores.iter().filter(|c| c.class == top).count() as u32;
    if perf < cpu.cores {
        cpu.perf_cores = perf;
        cpu.eff_cores = cpu.cores - perf;
    }
}

pub fn topology(cpu: &mut plugged_core::Cpu) {
    apply(cpu, &parse(&read()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(class: u8, mask: u64) -> Vec<u8> {
        let mut r = vec![0u8; 48];
        r[0..4].copy_from_slice(&0u32.to_le_bytes());
        r[4..8].copy_from_slice(&48u32.to_le_bytes());
        r[9] = class;
        r[30..32].copy_from_slice(&1u16.to_le_bytes());
        r[32..40].copy_from_slice(&mask.to_le_bytes());
        r
    }

    #[test]
    fn hybrid_split() {
        // 2 performance cores with two threads each, 2 efficiency cores.
        let buf: Vec<u8> = [
            record(1, 0b11),
            record(1, 0b1100),
            record(0, 0x10),
            record(0, 0x20),
        ]
        .concat();
        let mut cpu = plugged_core::Cpu::default();
        apply(&mut cpu, &parse(&buf));
        assert_eq!((cpu.cores, cpu.threads), (4, 6));
        assert_eq!((cpu.perf_cores, cpu.eff_cores), (2, 2));
    }

    #[test]
    fn same_class_has_no_split() {
        let buf: Vec<u8> = [record(0, 0b11), record(0, 0b1100)].concat();
        let mut cpu = plugged_core::Cpu::default();
        apply(&mut cpu, &parse(&buf));
        assert_eq!((cpu.cores, cpu.threads, cpu.perf_cores), (2, 4, 0));
    }

    #[test]
    fn reads_this_machine() {
        let mut cpu = plugged_core::Cpu::default();
        topology(&mut cpu);
        assert!(cpu.cores > 0 && cpu.threads >= cpu.cores);
    }
}
