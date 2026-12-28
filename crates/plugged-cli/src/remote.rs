// SPDX-License-Identifier: AGPL-3.0-or-later

//! Terminal peers share the app's session and the CLI's read-only queries.

use std::{
    io::{self, IsTerminal},
    sync::mpsc,
    thread,
};

use plugged_core::i18n::tr;
use plugged_remote::{Error, Event, Session};

enum Input {
    Network(Event),
    Command(String),
    Changed,
    Stop,
}

// A slow probe can leave several changes or rescans queued ahead of Ctrl+C.
fn next_input(rx: &mpsc::Receiver<Input>) -> Result<Input, mpsc::RecvError> {
    let first = rx.recv()?;
    let scan = |event: &Input| matches!(event, Input::Changed | Input::Network(Event::Read));
    if scan(&first)
        && let Some(control) = rx.try_iter().find(|event| !scan(event))
    {
        return Ok(control);
    }
    Ok(first)
}

fn passcode() -> io::Result<String> {
    if io::stdin().is_terminal() {
        rpassword::prompt_password(format!("{}: ", tr("remote-code")))
    } else {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        Ok(line.trim_end_matches(['\r', '\n']).to_owned())
    }
}

fn query(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("summary" | "list" | "device" | "ports" | "issues" | "report")
    ) && !args.iter().any(|arg| {
        arg.starts_with("--")
            && !matches!(
                arg.as_str(),
                "--json" | "--all" | "--ids" | "--md" | "--csv"
            )
    })
}

pub(super) fn help() -> String {
    format!(
        "{}\n\n  plugged remote host [--passcode] [--relay HTTPS_URL]\n  plugged remote join <HOST_ID> [--relay HTTPS_URL] [COMMAND [OPTIONS]]\n\n{}\n{}\n{}\n\n{}\n{}\n{}\n  plugged remote join <HOST_ID> list --json\n\n{}\n{}\n{}\n",
        tr("remote-title"),
        tr("remote-cli-host"),
        tr("remote-error-code"),
        tr("remote-cli-join"),
        tr("remote-cli-commands"),
        tr("remote-cli-once"),
        tr("remote-cli-stop"),
        tr("remote-notice"),
        tr("remote-public"),
        tr("remote-custom")
    )
}

fn usage() -> u8 {
    eprint!("{}", help());
    2
}

pub fn run(args: &[String]) -> u8 {
    let (host, mut rest) = match args {
        [cmd, rest @ ..] if cmd == "host" => (None, rest),
        [cmd, id, rest @ ..] if cmd == "join" => (Some(id.as_str()), rest),
        _ => return usage(),
    };
    let mut relay = None;
    let mut custom = false;
    loop {
        match rest {
            [flag, url, tail @ ..]
                if flag == "--relay" && relay.is_none() && !url.trim().is_empty() =>
            {
                relay = Some(url.as_str());
                rest = tail;
            }
            [flag, tail @ ..] if flag == "--passcode" && host.is_none() && !custom => {
                custom = true;
                rest = tail;
            }
            _ => break,
        }
    }
    let summary = ["summary".to_owned(), "--json".to_owned()];
    if rest == ["--json"] {
        rest = &summary;
    }
    if !rest.is_empty() && (host.is_none() || !query(rest)) {
        return usage();
    }
    eprintln!("{}", tr("remote-notice"));
    eprintln!(
        "{}",
        if relay.is_none() {
            tr("remote-public")
        } else {
            tr("remote-custom")
        }
    );
    let code = if host.is_some() || custom {
        match passcode() {
            Ok(code) if !code.is_empty() => code,
            _ => {
                eprintln!("{}", tr("remote-cli-read"));
                return 2;
            }
        }
    } else {
        String::new()
    };
    let (tx, rx) = mpsc::channel();
    let network = tx.clone();
    let session = match Session::start(host, &code, relay.unwrap_or_default(), move |event| {
        let _ = network.send(Input::Network(event));
    }) {
        Ok(session) => session,
        Err(e) => {
            eprintln!("{}", e.message());
            return 2;
        }
    };
    drop(code);
    if ctrlc::set_handler(session.interrupt_handler()).is_err() {
        eprintln!("{}", tr("remote-cli-interrupt"));
        session.finish();
        return 3;
    }
    let mut watcher = None;
    let mut snapshot = None;
    let status = loop {
        match next_input(&rx) {
            Ok(Input::Network(Event::Waiting { id, passcode })) => {
                println!("{}: {id}", tr("remote-id"));
                if !custom {
                    println!("{}: {passcode}", tr("remote-code"));
                }
                eprintln!("{}. {}", tr("remote-waiting"), tr("remote-cli-stop"));
            }
            Ok(Input::Network(Event::Connected(_))) => {
                if host.is_none() {
                    eprintln!("{}. {}", tr("connected"), tr("remote-cli-stop"));
                    let changes = tx.clone();
                    watcher = plugged_probe::watch(move || {
                        let _ = changes.send(Input::Changed);
                    });
                }
            }
            Ok(Input::Network(Event::Read) | Input::Changed) => {
                session.publish(plugged_probe::snapshot(), watcher.is_some());
            }
            Ok(Input::Network(Event::Snapshot(snap, live))) => {
                if !rest.is_empty() {
                    break super::execute(rest, Some(&snap));
                }
                if snapshot.is_none() {
                    eprintln!("{}", tr("remote-cli-commands"));
                    if !live {
                        eprintln!("{}", tr("remote-cli-live"));
                    }
                    let keyboard = tx.clone();
                    thread::spawn(move || {
                        for line in io::stdin().lines().map_while(Result::ok) {
                            if keyboard.send(Input::Command(line)).is_err() {
                                return;
                            }
                        }
                        let _ = keyboard.send(Input::Stop);
                    });
                }
                super::execute(&summary[..1], Some(&snap));
                snapshot = Some(snap);
                eprint!("remote> ");
            }
            Ok(Input::Command(line)) => {
                let args: Vec<_> = line.split_whitespace().map(String::from).collect();
                match args.first().map(String::as_str) {
                    Some("quit" | "exit") => break 0,
                    Some("scan") => {
                        session.rescan();
                        continue;
                    }
                    _ if query(&args) => {
                        super::execute(&args, snapshot.as_deref());
                    }
                    _ => {
                        eprintln!("{}", tr("remote-cli-commands"))
                    }
                }
                eprint!("remote> ");
            }
            Ok(Input::Network(Event::Ended(Err(e)))) => {
                eprintln!("{}", e.message());
                break if e == Error::Disconnected && (snapshot.is_some() || host.is_none()) {
                    0
                } else {
                    3
                };
            }
            Ok(Input::Stop | Input::Network(Event::Ended(Ok(())))) | Err(_) => break 0,
        }
    };
    session.finish();
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_scans_merge_and_never_delay_stop() {
        let (tx, rx) = mpsc::channel();
        tx.send(Input::Changed).unwrap();
        tx.send(Input::Network(Event::Read)).unwrap();
        assert!(matches!(next_input(&rx), Ok(Input::Changed)));
        assert!(rx.try_recv().is_err());
        tx.send(Input::Network(Event::Read)).unwrap();
        tx.send(Input::Changed).unwrap();
        tx.send(Input::Network(Event::Ended(Ok(())))).unwrap();
        assert!(matches!(
            next_input(&rx),
            Ok(Input::Network(Event::Ended(_)))
        ));
    }

    #[test]
    fn only_hardware_reads_are_available_to_guests() {
        for cmd in ["summary", "list", "device", "ports", "issues", "report"] {
            assert!(query(&[cmd.into(), "--json".into()]));
        }
        for cmd in ["leftovers", "mcp", "remote", "eject", "agents"] {
            assert!(!query(&[cmd.into()]));
        }
        assert!(!query(&["report".into(), "--to".into(), "share".into()]));
    }
}
