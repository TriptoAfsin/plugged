// SPDX-License-Identifier: AGPL-3.0-or-later

//! The processor's temperature through PawnIO (https://pawnio.eu), a driver
//! signed by Microsoft that only runs small modules its author signed. Of
//! those two are here (../modules), and of them only their reading functions
//! are called, with fixed registers:
//!
//! - AMD, families 17h to 1Ah: SMN 0x59800, as Linux's `k10temp`
//! - Intel: `IA32_PACKAGE_THERM_STATUS`, below `MSR_TEMPERATURE_TARGET`

use crate::answer::Answer;
use crate::service::rules;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0,
};
use windows::Win32::Security::SECURITY_ATTRIBUTES;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::core::{PCWSTR, w};

const AMD: &[u8] = include_bytes!("../modules/AMDFamily17.bin");
const INTEL: &[u8] = include_bytes!("../modules/IntelMSR.bin");

/// From PawnIO's own library: device type 41394, functions 0x821 and 0x841.
const LOAD: u32 = (41394 << 16) | (0x821 << 2);
const EXECUTE: u32 = (41394 << 16) | (0x841 << 2);

const THM_TCON_CUR_TMP: u64 = 0x0005_9800;
const TEMPERATURE_TARGET: u64 = 0x1a2;
const PACKAGE_THERM_STATUS: u64 = 0x1b1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cpu {
    /// Degrees that some early Ryzens add to what they report.
    Amd {
        offset: i32,
    },
    Intel,
}

/// Which way this processor is read; none when it can't be.
pub fn cpu() -> Option<Cpu> {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::__cpuid;
        let text = |parts: &[u32]| -> String {
            let bytes: Vec<u8> = parts.iter().flat_map(|p| p.to_le_bytes()).collect();
            String::from_utf8_lossy(&bytes).into_owned()
        };
        let first = __cpuid(0);
        let maker = text(&[first.ebx, first.edx, first.ecx]);
        let fms = __cpuid(1).eax;
        let power = if first.eax >= 6 { __cpuid(6).eax } else { 0 };
        let mut name = String::new();
        if __cpuid(0x8000_0000).eax >= 0x8000_0004 {
            for leaf in 0x8000_0002..=0x8000_0004_u32 {
                let r = __cpuid(leaf);
                name += &text(&[r.eax, r.ebx, r.ecx, r.edx]);
            }
        }
        which(&maker, fms, power, &name)
    }
    #[cfg(not(target_arch = "x86_64"))]
    None
}

#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
fn which(maker: &str, fms: u32, power: u32, name: &str) -> Option<Cpu> {
    let family = match (fms >> 8) & 0xf {
        0xf => 0xf + ((fms >> 20) & 0xff),
        f => f,
    };
    match maker {
        "AuthenticAMD" if (0x17..=0x1a).contains(&family) => {
            // k10temp's table.
            let offset = [
                ("1600X", 20),
                ("1700X", 20),
                ("1800X", 20),
                ("2700X", 10),
                ("Threadripper 19", 27),
                ("Threadripper 29", 27),
            ]
            .iter()
            .find(|(n, _)| name.contains(n))
            .map_or(0, |(_, o)| *o);
            Some(Cpu::Amd { offset })
        }
        // CPUID 6, EAX bit 6: it has a sensor for the whole package.
        "GenuineIntel" if power & (1 << 6) != 0 => Some(Cpu::Intel),
        _ => None,
    }
}

fn sane(tenths: i32) -> Answer {
    match u16::try_from(tenths) {
        Ok(t) if (10..1500).contains(&t) => Answer::Tenths(t),
        _ => Answer::NoValue,
    }
}

/// Bits 31–21 in eighths of a degree; two flags say it starts at −49.
fn amd(v: u32, offset: i32) -> Answer {
    let low = v & (1 << 19) != 0 || v & (3 << 16) == 3 << 16;
    let tenths = (v >> 21) as i32 * 10 / 8;
    sane(tenths - if low { 490 } else { 0 } - offset * 10)
}

/// Degrees below the processor's own limit. Bit 31, "valid", is left alone as
/// in Linux's coretemp: it also goes out when the processor is cool.
fn intel(status: u32, target: u32) -> Answer {
    let (limit, below) = ((target >> 16) & 0xff, (status >> 16) & 0x7f);
    sane((limit as i32 - below as i32) * 10)
}

struct Handle(HANDLE);

// SAFETY: a kernel handle isn't tied to a thread.
#[allow(unsafe_code)]
unsafe impl Send for Handle {}

impl Drop for Handle {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The driver with the module for this processor.
pub struct Pawn {
    device: Handle,
    /// Others that read SMN take turns with this mutex.
    turn: Option<Handle>,
    cpu: Cpu,
}

/// Is the driver there, and may we use it?
pub fn driver() -> bool {
    device().is_some()
}

#[allow(unsafe_code)]
fn device() -> Option<Handle> {
    let name: Vec<u16> = std::ffi::OsStr::new(r"\\?\GLOBALROOT\Device\PawnIO")
        .encode_wide()
        .chain([0])
        .collect();
    // SAFETY: a name that ends in zero and outlives the call.
    let h = unsafe {
        CreateFileW(
            PCWSTR(name.as_ptr()),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    h.ok().map(Handle)
}

impl Pawn {
    #[allow(unsafe_code)]
    pub fn open(cpu: Cpu) -> Option<Pawn> {
        let device = device()?;
        let module = match cpu {
            Cpu::Amd { .. } => AMD,
            Cpu::Intel => INTEL,
        };
        // SAFETY: the driver copies the module from a slice of this length.
        unsafe {
            DeviceIoControl(
                device.0,
                LOAD,
                Some(module.as_ptr().cast()),
                module.len() as u32,
                None,
                0,
                None,
                None,
            )
        }
        .ok()?;
        // Everyone may use it, as the other programs that make it allow.
        let everyone = rules(w!("D:(A;;0x1f0001;;;WD)"))?;
        let all = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: everyone.0.0,
            bInheritHandle: false.into(),
        };
        // SAFETY: a static name, and rights that outlive the call.
        let turn = unsafe { CreateMutexW(Some(&all), false, w!(r"Global\Access_PCI")) };
        Some(Pawn {
            device,
            turn: turn.ok().map(Handle),
            cpu,
        })
    }

    /// One of a module's reading functions: one number in, one out.
    #[allow(unsafe_code)]
    fn ask(&self, function: &str, register: u64) -> Option<u64> {
        // The name in 32 bytes, then the numbers.
        let mut input = [0u8; 40];
        input[..function.len()].copy_from_slice(function.as_bytes());
        input[32..].copy_from_slice(&register.to_le_bytes());
        let (mut out, mut got) = ([0u8; 8], 0u32);
        // SAFETY: both buffers are ours, with their own lengths.
        unsafe {
            DeviceIoControl(
                self.device.0,
                EXECUTE,
                Some(input.as_ptr().cast()),
                input.len() as u32,
                Some(out.as_mut_ptr().cast()),
                out.len() as u32,
                Some(&mut got),
                None,
            )
        }
        .ok()?;
        (got == 8).then(|| u64::from_le_bytes(out))
    }

    #[allow(unsafe_code)]
    fn smn(&self, register: u64) -> Result<u64, Answer> {
        let turn = self.turn.as_ref().ok_or(Answer::NoDriver)?;
        // SAFETY: our own handle; given back below on this same thread.
        let waited = unsafe { WaitForSingleObject(turn.0, 100) };
        if waited != WAIT_OBJECT_0 && waited != WAIT_ABANDONED {
            return Err(Answer::Busy);
        }
        let v = self.ask("ioctl_read_smn", register);
        // SAFETY: as above.
        let _ = unsafe { ReleaseMutex(turn.0) };
        v.ok_or(Answer::NoDriver)
    }

    pub fn read(&self) -> Answer {
        let value = match self.cpu {
            Cpu::Amd { offset } => {
                return match self.smn(THM_TCON_CUR_TMP) {
                    Ok(v) => amd(v as u32, offset),
                    Err(why) => why,
                };
            }
            Cpu::Intel => self
                .ask("ioctl_read_msr", PACKAGE_THERM_STATUS)
                .zip(self.ask("ioctl_read_msr", TEMPERATURE_TARGET))
                .map(|(s, t)| intel(s as u32, t as u32)),
        };
        value.unwrap_or(Answer::NoDriver)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn knows_the_processors_it_can_read() {
        // Ryzen 9 9900X: family 1Ah.
        let zen5 = which("AuthenticAMD", 0x00b4_0f40, 0, "AMD Ryzen 9 9900X");
        assert_eq!(zen5, Some(Cpu::Amd { offset: 0 }));
        let first = which("AuthenticAMD", 0x0080_0f11, 0, "AMD Ryzen 7 1800X");
        assert_eq!(first, Some(Cpu::Amd { offset: 20 }));
        assert_eq!(which("AuthenticAMD", 0x0060_0f20, 0, "AMD FX"), None);
        assert_eq!(
            which("GenuineIntel", 0x000b_0671, 1 << 6, ""),
            Some(Cpu::Intel)
        );
        assert_eq!(which("GenuineIntel", 0x000b_0671, 0, ""), None);
    }

    #[test]
    fn reads_amds_register() {
        // 84.5 °C in eighths; then the same with the −49 flag.
        assert_eq!(amd(676 << 21, 0), Answer::Tenths(845));
        assert_eq!(amd((1068 << 21) | (1 << 19), 0), Answer::Tenths(845));
        assert_eq!(amd((1068 << 21) | (3 << 16), 0), Answer::Tenths(845));
        assert_eq!(amd(676 << 21, 20), Answer::Tenths(645));
        assert_eq!(amd(0, 0), Answer::NoValue);
        assert_eq!(amd(u32::MAX, 0), Answer::NoValue);
    }

    #[test]
    fn reads_intels_registers() {
        assert_eq!(
            intel((1 << 31) | (38 << 16), 100 << 16),
            Answer::Tenths(620)
        );
        assert_eq!(intel(38 << 16, 100 << 16), Answer::Tenths(620));
        assert_eq!(intel(1 << 31, 0), Answer::NoValue);
    }

    #[test]
    fn the_modules_are_the_published_ones() {
        let hex = |b: &[u8]| format!("{:x}", Sha256::digest(b));
        let list = include_str!("../modules/README.md");
        assert!(list.contains(&hex(AMD)) && list.contains(&hex(INTEL)));
    }
}
