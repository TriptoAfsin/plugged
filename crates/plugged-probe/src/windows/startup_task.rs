// SPDX-License-Identifier: AGPL-3.0-or-later

//! "Start when I sign in" for the Store's copy (F61): the startup task its
//! package declares (packaging/windows/msix/AppxManifest.xml), turned on and
//! off through Windows' own `StartupTask` API. It's listed in Settings ›
//! Apps › Startup, and what the user sets there wins. Plugged's own entry
//! only, and only when the user asks; nothing else changes.

use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask, StartupTaskState};
use windows::core::h;

/// Whether Plugged starts at sign-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    /// Turned off in Windows' own settings (or by an administrator): only
    /// they can turn it on again.
    Blocked,
}

fn state_of(s: StartupTaskState) -> State {
    match s {
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => State::On,
        StartupTaskState::Disabled => State::Off,
        _ => State::Blocked,
    }
}

/// Waits for Windows' answer: call it off the UI thread.
fn task() -> windows::core::Result<StartupTask> {
    StartupTask::GetAsync(h!("PluggedStartup"))?.get()
}

/// None for a copy without a package, which has no startup task.
pub fn state() -> Option<State> {
    Some(state_of(task().ok()?.State().ok()?))
}

/// Turn it on or off, and say how it is then.
pub fn set(on: bool) -> Result<State, String> {
    let change = || {
        let t = task()?;
        if on {
            t.RequestEnableAsync()?.get()
        } else {
            t.Disable()?;
            t.State()
        }
    };
    change()
        .map(state_of)
        .map_err(|e: windows::core::Error| e.message())
}

/// Whether Windows started this copy at sign-in, not the user: it stays in
/// the tray then. A query; false for a copy without a package.
pub fn started_by_it() -> bool {
    AppInstance::GetActivatedEventArgs()
        .and_then(|a| a.Kind())
        .is_ok_and(|k| k == ActivationKind::StartupTask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_without_a_package_has_none() {
        assert_eq!(state(), None);
        assert!(!started_by_it());
    }

    /// Run inside a registered package (Invoke-CommandInDesktopPackage), not
    /// by hand: it turns that package's startup task on and off.
    #[test]
    #[ignore = "needs a package"]
    fn a_package_turns_it_on_and_off() {
        assert_eq!(state(), Some(State::Off));
        assert_eq!(set(true), Ok(State::On));
        assert_eq!(state(), Some(State::On));
        assert_eq!(set(false), Ok(State::Off));
        assert_eq!(state(), Some(State::Off));
        assert!(!started_by_it());
    }

    #[test]
    fn what_the_user_set_in_windows_wins() {
        assert_eq!(state_of(StartupTaskState::DisabledByUser), State::Blocked);
        assert_eq!(state_of(StartupTaskState::DisabledByPolicy), State::Blocked);
        assert_eq!(state_of(StartupTaskState::Enabled), State::On);
    }
}
