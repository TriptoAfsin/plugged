# SPDX-License-Identifier: AGPL-3.0-or-later
"""End-to-end checks for the `plugged` command, the same on every system.

    python tools/e2e_cli.py path/to/plugged[.exe]

Runs every command a person or a script uses and checks what comes back:
exit codes, that the reports parse and hold what they should, and that
`report --json --to DIR` writes a Fleet report a reader can parse. It reads
this computer only; nothing is changed or sent anywhere.
"""
import csv
import io
import json
import os
import pathlib
import subprocess
import sys
import tempfile

BIN = sys.argv[1] if len(sys.argv) > 1 else "plugged"
if pathlib.Path(BIN).exists():
    BIN = str(pathlib.Path(BIN).resolve())
failures = []


def run(*args, ok=(0,)):
    p = subprocess.run([BIN, *args], capture_output=True, text=True, encoding="utf-8", timeout=120)
    if p.returncode not in ok:
        failures.append(f"`plugged {' '.join(args)}` exited {p.returncode}: {p.stderr.strip()[:300]}")
    return p.stdout


def check(cond, what):
    print(("ok   " if cond else "FAIL ") + what)
    if not cond:
        failures.append(what)


version = run("--version").strip()
check(version.startswith("plugged ") and version[8:9].isdigit(), f"--version says a version ({version!r})")

summary = run("summary")
check(" devices" in summary and "issues" in summary, "summary prints devices and issues")
check(run() == summary or " devices" in run(), "no arguments prints the summary")

lst = run("list")
check(lst.startswith("DEVICE"), "list prints its header")
check(len(run("list", "--all").splitlines()) >= len(lst.splitlines()), "list --all lists at least as many rows")

run("ports")
run("issues", ok=(0, 1))  # 1 = there are issues, by design

report = json.loads(run("report", "--json"))
for key in ("host", "generated_at", "plugged", "devices", "ports", "issues"):
    check(key in report, f"report --json has {key!r}")
check(isinstance(report.get("devices"), list), "report --json devices is a list")
check(report.get("plugged") == version[8:], "report --json names the running version")
for d in report.get("devices", []):
    for key in ("id", "name", "kind", "bus"):
        if key not in d:
            failures.append(f"device without {key!r}: {d.get('name')}")
            break
    link = d.get("link")
    if link is not None:
        check(isinstance(link.get("up"), bool), f"network link of {d['name']!r} says up or down")

rows = list(csv.reader(io.StringIO(run("report", "--csv"))))
check(rows and rows[0][:2] == ["name", "kind"], "report --csv has its header")
check(len(rows) - 1 == len(report.get("devices", [])), "report --csv has a row per device")

md = run("report", "--md")
check(md.startswith("# Plugged report"), "report --md starts with its title")

with tempfile.TemporaryDirectory() as d:
    out = run("report", "--json", "--to", d).strip()
    files = list(pathlib.Path(d).glob("*.json"))
    check(len(files) == 1, "report --json --to writes one file")
    check(not list(pathlib.Path(d).glob("*.tmp")), "report --json --to leaves no temporary file")
    if files:
        fleet = json.loads(files[0].read_text(encoding="utf-8"))
        check(fleet.get("host") == report.get("host"), "the Fleet report names this computer")
        check(str(files[0]) == out or files[0].name in out, "report --to prints the file it wrote")

p = subprocess.run([BIN, "no-such-command"], capture_output=True, text=True)
check(p.returncode == 2 and "Usage" in p.stderr, "an unknown command exits 2 with the usage")

# --json everywhere, for scripts and agents (plugged help json).
s = json.loads(run("summary", "--json"))
check(s.get("schema") == 1 and isinstance(s.get("devices"), int), "summary --json has schema 1 and a device count")
devs = json.loads(run("list", "--json"))
check(devs.get("count") == len(devs.get("devices", [])), "list --json counts its devices")
check(all(d["id"].startswith("d-") for d in devs["devices"]), "every device has a d- handle")
json.loads(run("ports", "--json"))
json.loads(run("issues", "--json", ok=(0, 1)))
json.loads(run("leftovers", "--json"))
if devs["devices"]:
    one = json.loads(run("device", devs["devices"][0]["id"], "--json"))
    check(one.get("id") == devs["devices"][0]["id"], "device <handle> --json finds that device")
    check("os_ids" not in one, "device --json leaves OS IDs out unless --ids")
p = subprocess.run([BIN, "device", "no such device at all"], capture_output=True, text=True)
check(p.returncode == 2, "device with no match exits 2")
p = subprocess.run([BIN, "list", "--bogus"], capture_output=True, text=True)
check(p.returncode == 2, "an unknown option exits 2")

# Help: every command has a page, by both spellings.
for c in ["summary", "list", "device", "ports", "issues", "leftovers", "report", "remote", "agents", "skill", "mcp", "filter", "json", "privacy"]:
    check(len(run("help", c)) > 80, f"plugged help {c} has a page")
check(run("list", "--help") == run("help", "list"), "plugged list --help is the list page")

# MCP: handshake, tools, one call (newline-delimited JSON-RPC on stdio).
msgs = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "e2e", "version": "1"}}},
    {"jsonrpc": "2.0", "method": "notifications/initialized"},
    {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
    {"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "summary", "arguments": {}}},
]
# A fresh settings folder, so this machine's own Settings › AI agents doesn't count.
fresh = tempfile.mkdtemp()
off_env = {k: v for k, v in os.environ.items() if k != "PLUGGED_MCP"}
off_env.update({"APPDATA": fresh, "HOME": fresh, "XDG_CONFIG_HOME": fresh})
off = subprocess.run([BIN, "mcp"], input=json.dumps(msgs[0]) + "\n", capture_output=True, text=True,
                     encoding="utf-8", timeout=120, env=off_env)
check(off.returncode == 1 and "off" in off.stdout, "mcp is off until Settings turns it on")
p = subprocess.run([BIN, "mcp"], input="\n".join(json.dumps(m) for m in msgs) + "\n",
                   capture_output=True, text=True, encoding="utf-8", timeout=120,
                   env={**os.environ, "PLUGGED_MCP": "on"})
answers = {a["id"]: a for a in map(json.loads, p.stdout.splitlines())}
check(answers.get(1, {}).get("result", {}).get("serverInfo", {}).get("name") == "plugged", "mcp answers initialize")
names = [t["name"] for t in answers.get(2, {}).get("result", {}).get("tools", [])]
check({"summary", "list_devices", "device", "issues", "ports"} <= set(names), f"mcp lists its tools ({names})")
check(answers.get(3, {}).get("result", {}).get("isError") is False, "mcp runs the summary tool")
check(len(answers) == 3, "mcp doesn't answer notifications")

if failures:
    print(f"\n{len(failures)} failed:")
    for f in failures:
        print("  - " + f)
    sys.exit(1)
print("\nall command checks passed")
