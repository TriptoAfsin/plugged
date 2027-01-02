// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    std::process::exit(plugged_sensor::main());
}
