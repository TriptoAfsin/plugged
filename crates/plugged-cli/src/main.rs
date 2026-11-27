//! `plugged` in a terminal (SPECIFICATION.md F50).
//!
//! plugged                 summary and issues
//! plugged list [--all]    every device (--all: hidden ones too)
//! plugged ports           ports and what's on them
//! plugged issues          issues only; exit code 1 when there are any
//! plugged report --md | --json | --csv

use plugged_core::{DropoutLog, issues, report};
use std::process::ExitCode;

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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let snap = plugged_probe::snapshot();
    let list = issues(&snap, &DropoutLog::default(), 0);
    match args.first().map(String::as_str) {
        None => {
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
                return ExitCode::from(1);
            }
        }
        Some("report") => {
            let out = if has("--json") {
                report::json(&snap, &list)
            } else if has("--csv") {
                report::csv(&snap)
            } else {
                report::markdown(&snap, &list)
            };
            print!("{out}");
        }
        Some(other) => {
            eprintln!("Unknown command: {other}. Try: list, ports, issues, report.");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
