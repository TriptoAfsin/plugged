// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged` in a terminal (SPECIFICATION.md F50).
//!
//! On Windows this is the console `bin\plugged.exe` (the windowed app can't
//! print). On macOS and Linux the app binary runs these commands itself when
//! its first argument is one (`is_command`).
//!
//! plugged summary         summary and issues (also: no arguments, here)
//! plugged list [--all]    every device (--all: hidden ones too)
//! plugged ports           ports and what's on them
//! plugged issues          issues only; exit code 1 when there are any
//! plugged report --md | --json | --csv
//! plugged report --json --to DIR   this computer's report into a shared
//!                                  folder, as DIR/<host>.json (Fleet, F44)

use plugged_core::{DropoutLog, issues, report};

fn speed(s: Option<plugged_core::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        format!("{s:<n$}")
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    }
}

pub const HELP: &str = "Usage: plugged <command>

  summary              devices, links at full speed, issues
  list [--all]         every device (--all: hidden ones too)
  ports                ports and slots, and what's on them
  issues               issues only; exit code 1 when there are any
  report [--md|--json|--csv]
  report --json --to DIR   write DIR/<this computer>.json for Fleet
                           (a shared folder; run it from cron or Task Scheduler)
  --version            the version
";

/// A first argument this crate handles (the app binary hands these over).
pub fn is_command(arg: &std::ffi::OsStr) -> bool {
    matches!(
        arg.to_str(),
        Some(
            "summary"
                | "list"
                | "ports"
                | "issues"
                | "report"
                | "help"
                | "--help"
                | "-h"
                | "--version"
                | "-V"
        )
    )
}

/// Run a command; returns the process exit code.
pub fn run(args: Vec<String>) -> u8 {
    match args.first().map(String::as_str) {
        Some("help" | "--help" | "-h") => {
            print!("{HELP}");
            return 0;
        }
        Some("--version" | "-V") => {
            println!("plugged {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        _ => {}
    }
    let has = |f: &str| args.iter().any(|a| a == f);
    let snap = plugged_probe::snapshot();
    let list = issues(&snap, &DropoutLog::default(), 0);
    match args.first().map(String::as_str) {
        None | Some("summary") => {
            let visible: Vec<_> = snap.connected().collect();
            let full = visible
                .iter()
                .filter(|d| d.running.is_some() && !d.is_slow())
                .count();
            let linked = visible.iter().filter(|d| d.running.is_some()).count();
            println!(
                "{} devices · {} of {} links at full speed · {} issues",
                visible.len(),
                full,
                linked,
                list.len()
            );
            for i in &list {
                println!("  {:<8} {}", i.kind.label(), i.title);
            }
        }
        Some("list") => {
            println!(
                "{} {} {} {} CAPABLE",
                cut("DEVICE", 38),
                cut("KIND", 13),
                cut("BUS", 22),
                cut("RUNNING", 14),
            );
            for d in snap.devices.iter().filter(|d| has("--all") || !d.hidden) {
                let extra = [
                    d.polling_hz.map(|h| format!("{h} Hz")),
                    d.battery.map(|b| format!("battery {b} %")),
                    (!d.has_driver).then(|| "NO DRIVER".to_string()),
                    (d.problem != 0).then(|| format!("problem {}", d.problem)),
                    d.hidden.then(|| "(hidden)".to_string()),
                    (!d.connected).then(|| "not connected".to_string()),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                println!(
                    "{} {} {} {} {} {}",
                    cut(&d.name, 38),
                    cut(&format!("{:?}", d.kind), 13),
                    cut(&d.bus_label, 22),
                    cut(&speed(d.running), 14),
                    cut(&speed(d.capable), 14),
                    extra
                );
            }
            for n in &snap.notes {
                println!("note: {n}");
            }
        }
        Some("ports") => {
            for p in &snap.ports {
                println!("{}  [{}]  {}", p.name, p.spec, speed(p.capable));
                for d in snap.on_port(&p.id) {
                    println!("    {} — {}", d.name, speed(d.running));
                }
            }
        }
        Some("issues") => {
            for i in &list {
                println!("{:<8} {}\n         {}", i.kind.label(), i.title, i.advice);
            }
            if !list.is_empty() {
                return 1;
            }
        }
        Some("report") => {
            let meta = plugged_core::fleet::Meta {
                host: plugged_probe::host_name(),
                generated_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                plugged: env!("CARGO_PKG_VERSION").to_string(),
            };
            let to = args
                .iter()
                .position(|a| a == "--to")
                .and_then(|i| args.get(i + 1));
            if let Some(dir) = to {
                let json = plugged_core::fleet::report_json(&snap, &list, &meta);
                let path =
                    std::path::Path::new(dir).join(plugged_core::fleet::file_name(&meta.host));
                let tmp = path.with_extension("json.tmp");
                // Written beside it, then renamed: a reader never sees half a file.
                let r = std::fs::write(&tmp, json).and_then(|()| std::fs::rename(&tmp, &path));
                return match r {
                    Ok(()) => {
                        println!("{}", path.display());
                        0
                    }
                    Err(e) => {
                        eprintln!("Couldn't write {}: {e}", path.display());
                        1
                    }
                };
            }
            let out = if has("--json") {
                plugged_core::fleet::report_json(&snap, &list, &meta)
            } else if has("--csv") {
                report::csv(&snap)
            } else {
                report::markdown(&snap, &list)
            };
            print!("{out}");
        }
        Some(other) => {
            eprintln!(
                "Unknown command: {other}.

{HELP}"
            );
            return 2;
        }
    }
    0
}
