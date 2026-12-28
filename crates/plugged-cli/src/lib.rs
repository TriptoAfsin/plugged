// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged` in a terminal (SPECIFICATION.md F50), for people, scripts and
//! AI agents. `plugged help` documents every command; `plugged agents` is a
//! guide for agents; `plugged mcp` serves the same data over MCP.
//!
//! On Windows this is the console `bin\plugged.exe` (the windowed app can't
//! print). On macOS and Linux the app binary runs these commands itself when
//! its first argument is one (`is_command`).

mod data;
mod help;
mod mcp;
mod remote;

use plugged_core::{DropoutLog, issues, report};

fn speed(s: Option<plugged_core::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

// Device strings may come from another computer. Keep control codes out of
// terminal fields without modifying the shared snapshot or its JSON.
fn terminal_field(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains(char::is_control) {
        s.replace(char::is_control, " ").into()
    } else {
        s.into()
    }
}

fn cut(s: &str, n: usize) -> String {
    let s = terminal_field(s);
    if s.chars().count() <= n {
        format!("{s:<n$}")
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    }
}

/// The overview, as `plugged help` prints it.
pub const HELP: &str = help::OVERVIEW;

const COMMANDS: [&str; 13] = [
    "summary",
    "list",
    "device",
    "ports",
    "issues",
    "leftovers",
    "report",
    "remote",
    "agents",
    "skill",
    "mcp",
    "help",
    "version",
];

/// A first argument this crate handles (the app binary hands these over).
pub fn is_command(arg: &std::ffi::OsStr) -> bool {
    arg.to_str()
        .is_some_and(|a| COMMANDS.contains(&a) || matches!(a, "--help" | "-h" | "--version" | "-V"))
}

/// The options every command understands. Anything else that starts with
/// `--` is a mistake; a single `-` starts a negated filter key.
const FLAGS: [&str; 9] = [
    "--json",
    "--all",
    "--ids",
    "--md",
    "--csv",
    "--to",
    "--help",
    "-h",
    "--version",
];

fn print_json(v: &serde_json::Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

/// Run a command; returns the process exit code.
pub fn run(args: Vec<String>) -> u8 {
    let cmd = args.first().map(String::as_str);
    let topic = if matches!(cmd, Some("help" | "--help" | "-h")) {
        args.get(1).map(String::as_str)
    } else {
        cmd
    };
    if matches!(topic, Some("remote" | "privacy")) {
        let saved = plugged_core::paths::settings();
        let language = saved.as_ref().and_then(|s| s["language"].as_str());
        plugged_core::i18n::MESSAGES.set_language(language, &plugged_probe::ui_languages());
    }
    match cmd {
        Some("--version" | "-V" | "version") => {
            println!("plugged {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        Some("help" | "--help" | "-h") => {
            return match args.get(1) {
                None => {
                    print!("{}", help::OVERVIEW);
                    0
                }
                Some(t) => match help::page(t) {
                    Some(p) => {
                        print!("{p}");
                        0
                    }
                    None => {
                        eprintln!(
                            "No help on \"{t}\". Commands and topics: {}, filter, json, privacy.\n",
                            COMMANDS.join(", ")
                        );
                        2
                    }
                },
            };
        }
        _ => {}
    }
    let has = |f: &str| args.iter().skip(1).any(|a| a == f);
    // `plugged <command> --help` shows that command's page.
    if let Some(c) = cmd
        && (has("--help") || has("-h"))
        && let Some(p) = help::page(c)
    {
        print!("{p}");
        return 0;
    }
    if cmd == Some("remote") {
        return remote::run(&args[1..]);
    }
    execute(&args, None)
}

fn execute(args: &[String], remote: Option<&plugged_core::Snapshot>) -> u8 {
    let cmd = args.first().map(String::as_str);
    let has = |f: &str| args.iter().skip(1).any(|a| a == f);
    if let Some(bad) = args
        .iter()
        .skip(1)
        .find(|a| a.starts_with("--") && !FLAGS.contains(&a.as_str()))
    {
        eprintln!(
            "Unknown option: {bad}. Options: --json, --all, --ids (and for report: --md, --csv, --to DIR).\nSee: plugged help {}",
            cmd.unwrap_or("")
        );
        return 2;
    }
    // Words after the command that aren't options (or --to's folder).
    let to_at = args.iter().position(|a| a == "--to");
    let words: Vec<&str> = args
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(i, a)| !FLAGS.contains(&a.as_str()) && Some(i - 1) != to_at)
        .map(|(_, a)| a.as_str())
        .collect();
    let json = has("--json");
    match cmd {
        Some("agents") => {
            print!("{}", help::AGENTS);
            return 0;
        }
        Some("skill") => {
            print!("{}", help::SKILL);
            return 0;
        }
        Some("mcp") => return mcp::serve(),
        Some("leftovers") => {
            let l = plugged_probe::leftovers();
            if json {
                print_json(&data::leftovers(&l, has("--ids")));
                return 0;
            }
            if !cfg!(windows) {
                println!(
                    "Nothing to list: only Windows keeps devices and drivers that aren't connected."
                );
                return 0;
            }
            println!("Devices that aren't connected: {}", l.ghosts.len());
            for g in &l.ghosts {
                println!(
                    "  {} {} {}{}",
                    cut(&format!("{:?}", g.care).to_lowercase(), 8),
                    cut(&g.name, 40),
                    cut(&g.class, 14),
                    g.last_seen
                        .as_deref()
                        .map(|d| format!(" last seen {d}"))
                        .unwrap_or_default()
                );
                if has("--ids") {
                    println!(
                        "           {}",
                        plugged_core::leftovers::remove_command(&g.instance_id)
                    );
                }
            }
            println!(
                "Bluetooth pairings that aren't connected: {}",
                l.paired.len()
            );
            for p in &l.paired {
                println!(
                    "  {} {} {}{}",
                    cut(&format!("{:?}", p.care).to_lowercase(), 8),
                    cut(&p.name, 40),
                    cut(p.kind.as_deref().unwrap_or("Bluetooth"), 14),
                    p.last_connected
                        .as_deref()
                        .map(|d| format!(" last connected {d}"))
                        .unwrap_or_default()
                );
            }
            println!("Driver packages: {}", l.packages.len());
            for p in &l.packages {
                println!(
                    "  {} {} {} {}",
                    cut(&format!("{:?}", p.care()).to_lowercase(), 8),
                    cut(&p.inf, 12),
                    cut(p.provider.as_deref().unwrap_or("Unknown maker"), 28),
                    p.usage()
                );
            }
            println!(
                "\nPlugged never removes anything. Remove commands for devices: plugged leftovers --ids\n(instance IDs can contain serial numbers). Bluetooth: Settings › Bluetooth & devices."
            );
            return 0;
        }
        _ => {}
    }
    let local;
    let snap = match remote {
        Some(snap) => snap,
        None => {
            local = plugged_probe::snapshot();
            &local
        }
    };
    let list = issues(snap, &DropoutLog::default(), 0);
    match cmd {
        None | Some("summary") => {
            if json {
                print_json(&data::summary(snap, &list));
                return 0;
            }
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
                println!("  {:<8} {}", i.kind.label(), terminal_field(&i.title));
            }
            if cmd.is_none() {
                println!("\nMore: plugged list, plugged issues, plugged help");
            }
        }
        Some("list") => {
            let devices = data::filtered(snap, &list, &words.join(" "), has("--all"));
            if json {
                print_json(&data::list(&devices, snap));
                return 0;
            }
            println!(
                "{} {} {} {} {} ID",
                cut("DEVICE", 38),
                cut("KIND", 13),
                cut("BUS", 22),
                cut("RUNNING", 14),
                cut("CAPABLE", 14),
            );
            for d in &devices {
                let extra = [
                    d.is_slow().then(|| "SLOW".to_string()),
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
                    "{} {} {} {} {} {}{}",
                    cut(&d.name, 38),
                    cut(&format!("{:?}", d.kind), 13),
                    cut(&d.bus_label, 22),
                    cut(&speed(d.running), 14),
                    cut(&speed(d.capable), 14),
                    data::handle(d),
                    if extra.is_empty() {
                        String::new()
                    } else {
                        format!("  {extra}")
                    }
                );
            }
            if devices.is_empty() {
                println!("Nothing matches. Filter syntax: plugged help filter");
            }
            for n in &snap.notes {
                println!("note: {}", terminal_field(n));
            }
        }
        Some("device") => {
            let key = words.join(" ");
            let d = match data::find(snap, &key) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("{}", terminal_field(&e));
                    return 2;
                }
            };
            let v = data::device_full(d, snap, &list, has("--ids"));
            if json {
                print_json(&v);
                return 0;
            }
            println!("{}  ({})", terminal_field(&d.name), data::handle(d));
            let line = |k: &str, val: &serde_json::Value| {
                let text = match val {
                    serde_json::Value::Null => return,
                    serde_json::Value::String(s) if s.is_empty() => return,
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Array(a) if a.is_empty() => return,
                    other => other.to_string(),
                };
                println!("  {} {}", cut(k, 14), terminal_field(&text));
            };
            for k in [
                "kind",
                "bus_label",
                "port",
                "running",
                "capable",
                "standard",
                "slow",
                "limit",
                "lanes_from",
                "slot",
                "maker",
                "vendor_id",
                "product_id",
                "problem_code",
                "battery_pct",
                "polling_hz",
                "power_ma",
                "os_ids",
            ] {
                line(k, &v[k]);
            }
            if let Some(dr) = &d.driver {
                println!(
                    "  {} {} {} {}",
                    cut("driver", 14),
                    terminal_field(dr.service.as_deref().unwrap_or("")),
                    terminal_field(dr.version.as_deref().unwrap_or("")),
                    terminal_field(dr.provider.as_deref().unwrap_or(""))
                );
            }
            for (k, val) in &d.extra {
                println!("  {} {}", cut(&k.to_lowercase(), 14), terminal_field(val));
            }
            for n in plugged_core::notes(d) {
                println!("  note           {}", terminal_field(&n));
            }
            for i in list.iter().filter(|i| i.device == d.id) {
                println!(
                    "  {} {}\n                 {}",
                    cut(&format!("{:?}", i.severity).to_lowercase(), 14),
                    terminal_field(&i.title),
                    terminal_field(&i.advice)
                );
            }
        }
        Some("ports") => {
            if json {
                print_json(&data::ports(snap));
                return 0;
            }
            for p in &snap.ports {
                println!(
                    "{}  [{}]  {}",
                    terminal_field(&p.name),
                    terminal_field(&p.spec),
                    speed(p.capable)
                );
                for d in snap.on_port(&p.id) {
                    println!(
                        "    {} — {}  {}",
                        terminal_field(&d.name),
                        speed(d.running),
                        data::handle(d)
                    );
                }
            }
        }
        Some("issues") => {
            if json {
                print_json(&data::issues(snap, &list));
            } else {
                for i in &list {
                    println!(
                        "{:<8} {}\n         {}",
                        i.kind.label(),
                        terminal_field(&i.title),
                        terminal_field(&i.advice)
                    );
                }
            }
            if !list.is_empty() {
                return 1;
            }
        }
        Some("report") => {
            if remote.is_some() && json {
                println!("{}", report::json(snap, &list));
                return 0;
            }
            let meta = || plugged_core::fleet::Meta {
                host: plugged_probe::host_name(),
                generated_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                plugged: env!("CARGO_PKG_VERSION").to_string(),
            };
            let to = to_at.and_then(|i| args.get(i + 1));
            if to_at.is_some() && to.is_none() {
                eprintln!("--to needs a folder: plugged report --json --to DIR");
                return 2;
            }
            if let Some(dir) = to {
                let meta = meta();
                let json = plugged_core::fleet::report_json(snap, &list, &meta);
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
            let mut out = if json {
                plugged_core::fleet::report_json(snap, &list, &meta())
            } else if has("--csv") {
                report::csv(snap)
            } else {
                report::markdown(snap, &list)
            };
            if remote.is_some() {
                out.retain(|ch| !ch.is_control() || ch == '\n');
            }
            print!("{out}");
        }
        Some(other) => {
            eprintln!("Unknown command: {other}.\n\n{}", help::OVERVIEW);
            return 2;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_fields_cannot_control_the_terminal() {
        assert_eq!(terminal_field("Unidade\x1b[2J\r\n\u{9b}"), "Unidade [2J   ");
        assert_eq!(terminal_field("ドライブ"), "ドライブ");
    }

    #[test]
    fn every_command_has_a_help_page() {
        for c in COMMANDS {
            if c != "help" && c != "version" {
                assert!(help::page(c).is_some(), "{c}");
                assert!(help::OVERVIEW.contains(c), "{c}");
            }
        }
        for t in ["filter", "json", "privacy"] {
            assert!(help::page(t).is_some());
        }
    }

    #[test]
    fn usage_errors_exit_2() {
        assert_eq!(run(vec!["help".into(), "nonsense".into()]), 2);
        assert_eq!(run(vec!["list".into(), "--bogus".into()]), 2);
        assert_eq!(run(vec!["help".into(), "filter".into()]), 0);
        assert_eq!(run(vec!["device".into(), "--help".into()]), 0);
    }
}
