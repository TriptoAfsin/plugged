// SPDX-License-Identifier: AGPL-3.0-or-later

//! Drive dropout detection (SPECIFICATION.md F05): a storage device that
//! disappears and comes back with the same identity within a minute, without
//! the user ejecting it.

use crate::model::{Kind, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// How soon a drive must return for its absence to count as a dropout.
pub const WINDOW_SECS: u64 = 60;

/// One dropout: when the drive went, and how long it was gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dropout {
    /// Unix seconds.
    pub at: u64,
    pub gap_secs: u64,
}

/// Dropouts per device ID.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DropoutLog(pub HashMap<String, Vec<Dropout>>);

impl DropoutLog {
    /// Dropouts since `since` (unix seconds), e.g. the start of today.
    pub fn since(&self, id: &str, since: u64) -> Vec<Dropout> {
        self.0
            .get(id)
            .map(|v| v.iter().copied().filter(|d| d.at >= since).collect())
            .unwrap_or_default()
    }

    /// Drop entries older than `keep_from`.
    pub fn prune(&mut self, keep_from: u64) {
        for v in self.0.values_mut() {
            v.retain(|d| d.at >= keep_from);
        }
        self.0.retain(|_, v| !v.is_empty());
    }
}

/// Watches successive snapshots and records dropouts.
#[derive(Default)]
pub struct DropoutTracker {
    /// Storage devices present in the last snapshot.
    present: HashSet<String>,
    /// Storage devices that left, and when (unix seconds).
    gone: HashMap<String, u64>,
    /// Ejected through Plugged or the OS: their absence isn't a dropout.
    ejected: HashSet<String>,
}

impl DropoutTracker {
    /// The user ejected this device on purpose.
    pub fn ejected(&mut self, id: &str) {
        self.ejected.insert(id.to_string());
    }

    /// Compare `snap` (taken at `now`, unix seconds) with the last one and
    /// add any dropouts to `log`. Returns the IDs that dropped out just now.
    pub fn observe(&mut self, snap: &Snapshot, now: u64, log: &mut DropoutLog) -> Vec<String> {
        let current: HashSet<String> = snap
            .devices
            .iter()
            .filter(|d| d.kind == Kind::Storage && d.removable)
            .map(|d| d.id.clone())
            .collect();
        let mut back = Vec::new();
        for id in self.present.difference(&current) {
            if !self.ejected.remove(id) {
                self.gone.insert(id.clone(), now);
            }
        }
        for id in current.difference(&self.present) {
            if let Some(left) = self.gone.remove(id) {
                let gap = now.saturating_sub(left);
                if gap <= WINDOW_SECS {
                    log.0.entry(id.clone()).or_default().push(Dropout {
                        at: left,
                        gap_secs: gap,
                    });
                    back.push(id.clone());
                }
            }
        }
        self.gone
            .retain(|_, left| now.saturating_sub(*left) <= WINDOW_SECS);
        self.present = current;
        back
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Device};

    fn snap(drives: &[&str]) -> Snapshot {
        Snapshot {
            devices: drives
                .iter()
                .map(|id| {
                    let mut d = Device::new(*id, *id, Kind::Storage, Bus::Usb);
                    d.removable = true;
                    d
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn quick_return_is_a_dropout() {
        let (mut t, mut log) = (DropoutTracker::default(), DropoutLog::default());
        t.observe(&snap(&["m"]), 100, &mut log);
        t.observe(&snap(&[]), 200, &mut log);
        assert_eq!(
            t.observe(&snap(&["m"]), 202, &mut log),
            vec!["m".to_string()]
        );
        assert_eq!(
            log.since("m", 0),
            vec![Dropout {
                at: 200,
                gap_secs: 2
            }]
        );
    }

    #[test]
    fn slow_return_or_eject_is_not() {
        let (mut t, mut log) = (DropoutTracker::default(), DropoutLog::default());
        t.observe(&snap(&["m"]), 100, &mut log);
        t.observe(&snap(&[]), 200, &mut log);
        assert!(t.observe(&snap(&["m"]), 400, &mut log).is_empty());
        t.ejected("m");
        t.observe(&snap(&[]), 500, &mut log);
        assert!(t.observe(&snap(&["m"]), 505, &mut log).is_empty());
        assert!(log.since("m", 0).is_empty());
    }
}
