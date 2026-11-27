//! Reads the devices the OS knows about and watches for changes.
//!
//! Read-only by design (SPECIFICATION.md §3, AGENTS.md §1): every OS call in
//! here is a query, and each one says which API it is and why it can't
//! change anything. No call re-enumerates, resets or configures a device.

use plugged_core::Snapshot;

#[cfg(windows)]
mod windows;

/// Everything the OS reports right now. Never fails: values that can't be
/// read are left out and named in `Snapshot::notes`.
pub fn snapshot() -> Snapshot {
    #[cfg(windows)]
    {
        windows::snapshot()
    }
    #[cfg(not(windows))]
    {
        Snapshot {
            notes: vec![
                "This system isn't supported yet: macOS and Linux come in milestone M3.".into(),
            ],
            ..Default::default()
        }
    }
}

/// Calls `on_change` (from an OS thread) whenever a device arrives or leaves.
/// Keep the returned watcher alive; dropping it stops the notifications.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) -> Option<Watcher> {
    #[cfg(windows)]
    {
        windows::watch(Box::new(on_change)).map(|w| Watcher { _inner: w })
    }
    #[cfg(not(windows))]
    {
        let _ = on_change;
        None
    }
}

pub struct Watcher {
    #[cfg(windows)]
    _inner: windows::Watch,
}
