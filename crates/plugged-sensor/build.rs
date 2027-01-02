// SPDX-License-Identifier: AGPL-3.0-or-later

//! The program installs a service, so Windows asks for administrator rights
//! when it's started.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let var = |k| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo::rustc-link-arg-bins=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'"
        );
    }
}
