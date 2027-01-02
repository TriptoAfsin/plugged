// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the service tells: one number of 64 bits in shared memory, so it's
//! always read whole. From the top: 8 bits of format, 8 of state, 16 of
//! temperature in tenths of a degree, 32 of time.

pub const SERVICE: &str = "PluggedSensor";
/// The shared memory; only the service may write it.
pub const MEMORY: &str = r"Global\PluggedSensor";
/// "Read now": the only thing it can be asked (`ControlService`).
pub const READ_NOW: u32 = 128;
/// Raised when the service itself changes, so that Plugged offers to replace
/// an older one. Under the sensor's entry in Installed apps, as `REVISION_IN`.
pub const REVISION: u32 = 1;
pub const ENTRY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PluggedSensor";
pub const REVISION_IN: &str = "Revision";
const FORMAT: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Tenths of a degree Celsius.
    Tenths(u16),
    /// The driver isn't there or doesn't answer.
    NoDriver,
    /// The value makes no sense.
    NoValue,
    /// Another program is reading right now: what was told before stays.
    Busy,
}

/// `now`: `GetTickCount64` in seconds.
pub fn pack(a: Answer, now: u32) -> u64 {
    let (state, tenths) = match a {
        Answer::Tenths(t) => (1, t),
        Answer::NoDriver => (2, 0),
        Answer::NoValue => (3, 0),
        Answer::Busy => (4, 0),
    };
    (FORMAT << 56) | (state << 48) | (u64::from(tenths) << 32) | u64::from(now)
}

/// None: another format, nothing yet, or older than a few seconds.
pub fn unpack(v: u64, now: u32) -> Option<Answer> {
    if v >> 56 != FORMAT || now.wrapping_sub(v as u32) > 5 {
        return None;
    }
    match (v >> 48) & 0xff {
        1 => Some(Answer::Tenths((v >> 32) as u16)),
        2 => Some(Answer::NoDriver),
        3 => Some(Answer::NoValue),
        4 => Some(Answer::Busy),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_as_it_went() {
        for a in [Answer::Tenths(843), Answer::NoDriver, Answer::NoValue] {
            assert_eq!(unpack(pack(a, 1000), 1003), Some(a));
            assert_eq!(unpack(pack(a, 1000), 1006), None);
            assert_eq!(unpack(pack(a, u32::MAX), 1), Some(a));
        }
        assert_eq!(unpack(0, 0), None);
        assert_eq!(unpack(u64::MAX, 0), None);
    }
}
