// SPDX-License-Identifier: AGPL-3.0-or-later

//! The find box's filter syntax (SPECIFICATION.md F53). Plain words match
//! anywhere in a device's text; these narrow by field:
//!
//! - `bus:usb`, `bus:pcie`, `bus:bluetooth`… (the start of the bus name)
//! - `kind:storage`, `kind:audio`… (the start of the kind)
//! - `is:slow`, `is:problem`, `is:removable`, `is:connected`, `is:off`
//! - `speed:<5g`, `speed:>=10g`, `speed:480m` (the link it runs at)
//!
//! A leading `-` turns any of them round: `-bus:bluetooth`. Anything that
//! isn't one of these keys is a plain word.

use crate::model::Device;

#[derive(Clone, Debug, PartialEq)]
enum Key {
    Bus(String),
    Kind(String),
    Slow,
    Problem,
    Removable,
    Connected,
    Off,
    /// Compare the running link in Mbps: (op, value).
    Speed(Op, u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

/// A parsed find box.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// Plain words, lower case: each must appear in the device's text.
    pub words: Vec<String>,
    keys: Vec<(bool, Key)>,
}

/// "5g", "5gbps", "480m", "480mbps", "12" (Mbps) → Mbps.
fn mbps(v: &str) -> Option<u64> {
    let v = v.trim_end_matches("bps").trim_end_matches("b/s");
    let (num, mult) = if let Some(n) = v.strip_suffix('g') {
        (n, 1000.0)
    } else if let Some(n) = v.strip_suffix('m') {
        (n, 1.0)
    } else {
        (v, 1.0)
    };
    let n: f64 = num.parse().ok()?;
    (n >= 0.0).then(|| (n * mult).round() as u64)
}

fn key(k: &str, v: &str) -> Option<Key> {
    Some(match k {
        "bus" if !v.is_empty() => Key::Bus(v.to_string()),
        "kind" if !v.is_empty() => Key::Kind(v.to_string()),
        "is" => match v {
            "slow" => Key::Slow,
            "problem" | "problems" | "issue" => Key::Problem,
            "removable" => Key::Removable,
            "connected" | "on" => Key::Connected,
            "off" | "disconnected" => Key::Off,
            _ => return None,
        },
        "speed" => {
            let (op, rest) = [
                ("<=", Op::Le),
                (">=", Op::Ge),
                ("<", Op::Lt),
                (">", Op::Gt),
                ("=", Op::Eq),
            ]
            .iter()
            .find_map(|(p, op)| v.strip_prefix(p).map(|r| (*op, r)))
            .unwrap_or((Op::Eq, v));
            Key::Speed(op, mbps(rest)?)
        }
        _ => return None,
    })
}

impl Query {
    pub fn parse(text: &str) -> Query {
        let mut q = Query::default();
        for w in text.to_lowercase().split_whitespace() {
            let (neg, body) = match w.strip_prefix('-') {
                Some(b) if b.contains(':') => (true, b),
                _ => (false, w),
            };
            match body.split_once(':').and_then(|(k, v)| key(k, v)) {
                Some(k) => q.keys.push((neg, k)),
                None => q.words.push(w.to_string()),
            }
        }
        q
    }

    /// Whether the field keys match `d`. `problem`: it has a driver issue.
    /// The plain words are the caller's to match against its text.
    pub fn keys_match(&self, d: &Device) -> bool {
        self.keys.iter().all(|(neg, k)| {
            let hit = match k {
                Key::Bus(b) => d.bus.label().to_lowercase().starts_with(b.as_str()),
                Key::Kind(x) => d.kind.group().to_lowercase().starts_with(x.as_str()),
                Key::Slow => d.is_slow(),
                Key::Problem => !d.has_driver || d.problem != 0,
                Key::Removable => d.removable,
                Key::Connected => d.connected,
                Key::Off => !d.connected,
                Key::Speed(op, v) => d.running.is_some_and(|r| {
                    let r = r.mbps();
                    match op {
                        Op::Lt => r < *v,
                        Op::Le => r <= *v,
                        Op::Eq => r == *v,
                        Op::Ge => r >= *v,
                        Op::Gt => r > *v,
                    }
                }),
            };
            hit != *neg
        })
    }

    pub fn has_keys(&self) -> bool {
        !self.keys.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Kind};
    use crate::speed::Speed;

    fn drive(speed: Speed) -> Device {
        let mut d = Device::new("x", "SanDisk Extreme", Kind::Storage, Bus::Usb);
        d.running = Some(speed);
        d.capable = Some(Speed::USB_10G);
        d.removable = true;
        d
    }

    #[test]
    fn keys_and_words() {
        let q = Query::parse("sandisk bus:usb -is:problem speed:<5g");
        assert_eq!(q.words, vec!["sandisk".to_string()]);
        let slow = drive(Speed::USB_HIGH);
        let fast = drive(Speed::USB_10G);
        assert!(q.keys_match(&slow));
        assert!(!q.keys_match(&fast));
        assert!(Query::parse("is:slow").keys_match(&slow));
        assert!(!Query::parse("-is:removable").keys_match(&slow));
        assert!(Query::parse("kind:stor").keys_match(&slow));
        assert!(!Query::parse("bus:pcie").keys_match(&slow));
        assert!(Query::parse("speed:>=10gbps").keys_match(&fast));
        assert!(Query::parse("speed:480m").keys_match(&slow));
        // Not a key: a plain word.
        let w = Query::parse("is:fancy 12:34");
        assert_eq!(w.words, vec!["is:fancy".to_string(), "12:34".to_string()]);
        assert!(!w.has_keys());
    }
}
