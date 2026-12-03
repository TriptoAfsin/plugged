// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged mcp`: a Model Context Protocol server on stdin/stdout
//! (JSON-RPC 2.0, one message per line). Read-only like the rest of
//! Plugged: every tool reads a fresh snapshot and changes nothing; none
//! uses the network; Safe eject isn't offered. stdout carries only
//! protocol messages.

use crate::data;
use plugged_core::{DropoutLog, issues};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// Protocol versions this server speaks, newest first.
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Plugged reports every port, link and device on this computer and whether each runs as fast as it can. It is read-only: it can't change drivers, settings or devices. Start with `summary`; find devices with `list_devices` (filter syntax: words plus keys like bus:usb, kind:storage, is:slow, is:problem, speed:<5g, and - to negate); then `device` with a handle (d-…) for the full story, including why a link is slow (`limit`, `lanes_from`), `notes` (normal things that look slow: don't call them problems) and `issues` with advice to pass on. OS device IDs are left out because they can contain serial numbers; ask for them with include_ids only when a task needs them.";

fn tool(name: &str, title: &str, description: &str, properties: Value) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "additionalProperties": false },
        "annotations": {
            "title": title,
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false,
        },
    })
}

fn tools() -> Vec<Value> {
    let ids = json!({ "type": "boolean", "description": "Also return OS device IDs. They can contain serial numbers: use only when the task needs them.", "default": false });
    let mut t = vec![
        tool(
            "summary",
            "Summary",
            "Counts (devices, ports, links at full speed) and every issue found, worst first. Start here.",
            json!({}),
        ),
        tool(
            "list_devices",
            "List devices",
            "Connected devices with the speed each runs at and its best, and a handle (id) for `device`. Narrow with a filter.",
            json!({
                "filter": { "type": "string", "description": "Plain words (matched in name, kind, bus, port, maker, IDs, part number) and keys, all must match: bus:usb|pcie|sata|nvme|bluetooth|display|audio|network|memory|system, kind:storage|display|audio|input|network|memory|system|camera|printer, is:slow|problem|removable|connected|off, speed:<5g|>=10g|480m. Prefix a key with - to negate. Empty: every device." },
                "include_hidden": { "type": "boolean", "description": "Include virtual and software devices.", "default": false },
            }),
        ),
        tool(
            "device",
            "Device details",
            "Everything about one device: port, speeds, standard, what limits a slow link (limit, lanes_from), driver, link or drive health, facts, notes and issues with advice.",
            json!({
                "id": { "type": "string", "description": "A handle from list_devices (d-3f2a1b9c), the full name, or part of a name that matches one device." },
                "include_ids": ids.clone(),
            }),
        ),
        tool(
            "issues",
            "Issues",
            "Only the problems: missing drivers, OS-reported problems, slow links, dropouts, network and drive health. Each has severity (bad, warn, info) and advice for the user.",
            json!({}),
        ),
        tool(
            "ports",
            "Ports and slots",
            "Every port and slot (USB ports, PCIe and M.2 slots, memory slots, display outputs), its best speed, and the devices on it. Useful to suggest a faster free port.",
            json!({}),
        ),
    ];
    if cfg!(windows) {
        t.push(tool("leftovers", "Leftovers (Windows)",
            "What Windows remembers but doesn't use: devices not connected, Bluetooth pairings not connected, driver packages, each marked safe, careful or leave, with how the user can remove them. Plugged never removes anything.",
            json!({ "include_ids": ids })));
    }
    t
}

/// Run one tool. Err: a message for the model (isError).
fn call(name: &str, args: &Value) -> Result<Value, String> {
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    if name == "leftovers" {
        if !cfg!(windows) {
            return Err("Leftovers is Windows only: other systems don't keep a list of devices that aren't connected.".into());
        }
        return Ok(data::leftovers(
            &plugged_probe::leftovers(),
            flag("include_ids"),
        ));
    }
    let snap = plugged_probe::snapshot();
    let list = issues(&snap, &DropoutLog::default(), 0);
    Ok(match name {
        "summary" => data::summary(&snap, &list),
        "list_devices" => {
            let filter = args.get("filter").and_then(Value::as_str).unwrap_or("");
            data::list(
                &data::filtered(&snap, &list, filter, flag("include_hidden")),
                &snap,
            )
        }
        "device" => {
            let id = args.get("id").and_then(Value::as_str).unwrap_or("");
            let d = data::find(&snap, id)?;
            data::device_full(d, &snap, &list, flag("include_ids"))
        }
        "issues" => data::issues(&snap, &list),
        "ports" => data::ports(&snap),
        other => return Err(format!("No tool named {other}.")),
    })
}

fn reply(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// The answer to one message, or None for a notification.
pub fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let asked = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("");
            let version = VERSIONS
                .iter()
                .find(|v| **v == asked)
                .unwrap_or(&VERSIONS[0]);
            reply(
                &id,
                json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": "plugged", "title": "Plugged", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": INSTRUCTIONS,
                }),
            )
        }
        "ping" => reply(&id, json!({})),
        "tools/list" => reply(&id, json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            if !tools().iter().any(|t| t["name"] == name) {
                return Some(error(&id, -32602, &format!("Unknown tool: {name}")));
            }
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call(name, &args) {
                Ok(v) => reply(
                    &id,
                    json!({
                        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default() }],
                        "structuredContent": v,
                        "isError": false,
                    }),
                ),
                Err(e) => reply(
                    &id,
                    json!({
                        "content": [{ "type": "text", "text": e }],
                        "isError": true,
                    }),
                ),
            }
        }
        _ => error(&id, -32601, &format!("Method not found: {method}")),
    })
}

/// What a client sees after Plugged ended its session.
pub const ENDED: &str = "Plugged restarted or turned off its MCP server (tray menu or Settings › AI agents). Reconnect to start a new session.";

/// This process's entry in `mcp-sessions`, so Plugged's tray can list it
/// and end it. Removed when the server stops.
struct Session {
    file: Option<std::path::PathBuf>,
    stop: Option<std::path::PathBuf>,
    info: plugged_core::paths::McpSession,
}

impl Session {
    fn start() -> Session {
        let pid = std::process::id();
        let dir = plugged_core::paths::mcp_sessions_dir();
        let mut s = Session {
            file: dir.as_ref().map(|d| d.join(format!("{pid}.json"))),
            stop: dir.as_ref().map(|d| d.join(format!("{pid}.stop"))),
            info: plugged_core::paths::McpSession {
                pid,
                client: String::new(),
                started: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
            },
        };
        if let Some(d) = &dir {
            let _ = std::fs::create_dir_all(d);
        }
        s.write();
        s
    }

    fn write(&mut self) {
        if let Some(f) = &self.file {
            let _ = std::fs::write(f, serde_json::to_string(&self.info).unwrap_or_default());
        }
    }

    fn client(&mut self, name: &str) {
        self.info.client = name.chars().take(60).collect();
        self.write();
    }

    /// Asked to stop, or the switch is off now.
    fn ended(&self) -> bool {
        self.stop.as_ref().is_some_and(|p| p.exists()) || !plugged_core::paths::mcp_enabled()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for p in [&self.file, &self.stop].into_iter().flatten() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// What a client sees while Settings › AI agents is off.
pub const OFF: &str = "Plugged's MCP server is off. Turn it on in Plugged: Settings › AI agents › Let AI apps read Plugged. It's read-only and uses no network.";

/// Serve until stdin closes. While the user hasn't turned it on, answer
/// the handshake with how to turn it on, and stop.
pub fn serve() -> u8 {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    if !plugged_core::paths::mcp_enabled() {
        eprintln!("{OFF}");
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            let Ok(msg) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if let Some(id) = msg.get("id") {
                let _ = writeln!(out, "{}", error(id, -32001, OFF));
                let _ = out.flush();
                break;
            }
        }
        return 1;
    }
    let mut session = Session::start();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let msg = serde_json::from_str::<Value>(&line);
        // Ended from Plugged's tray, or switched off in Settings: say so to
        // the next request and stop.
        if session.ended() {
            if let Ok(m) = &msg
                && let Some(id) = m.get("id")
            {
                let _ = writeln!(out, "{}", error(id, -32002, ENDED));
                let _ = out.flush();
            }
            break;
        }
        if let Ok(m) = &msg
            && m.get("method").and_then(Value::as_str) == Some("initialize")
        {
            let info = m.pointer("/params/clientInfo");
            let name = info
                .and_then(|i| i.get("title").or_else(|| i.get("name")))
                .and_then(Value::as_str)
                .unwrap_or("");
            session.client(name);
        }
        let answer = match msg {
            Ok(msg) => handle(&msg),
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(a) = answer
            && (writeln!(out, "{a}").is_err() || out.flush().is_err())
        {
            break;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_and_listing() {
        let init = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"t","version":"1"}}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "plugged");
        let newer = handle(&json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2099-01-01"}})).unwrap();
        assert_eq!(newer["result"]["protocolVersion"], VERSIONS[0]);
        // Notifications get no answer.
        assert!(handle(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        let list = handle(&json!({"jsonrpc":"2.0","id":3,"method":"tools/list"})).unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        assert!(tools.len() >= 5);
        assert!(
            tools
                .iter()
                .all(|t| t["annotations"]["readOnlyHint"] == true)
        );
        assert_eq!(
            handle(&json!({"jsonrpc":"2.0","id":4,"method":"nope"})).unwrap()["error"]["code"],
            -32601
        );
        assert_eq!(
            handle(
                &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"eject"}})
            )
            .unwrap()["error"]["code"],
            -32602
        );
    }
}
