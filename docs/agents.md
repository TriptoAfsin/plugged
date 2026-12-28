# Using Plugged from an AI agent or a script

Plugged shows every port, link and device on this computer, and whether each
runs as fast as it can. The `plugged` command gives the same data in a
terminal, and `plugged mcp` serves it to AI apps over the Model Context
Protocol. Everything here is read-only: no command or tool changes a driver,
a setting or a device. These local queries and MCP never use the network.
The separate `plugged remote` command starts a peer session. It is not an MCP tool.

## Which command answers which question

| Question | Command | MCP tool |
|---|---|---|
| Is anything wrong? | `plugged summary --json` | `summary` |
| What's connected, and how fast? | `plugged list --json` | `list_devices` |
| Is my drive / dock / GPU running at full speed? | `plugged list <name> --json`, then `plugged device <id> --json` | `list_devices`, then `device` |
| Why is something slow? | `plugged device <id> --json` (`limit`, `lanes_from`, `notes`, `issues`) | `device` |
| What should I fix? | `plugged issues --json` (exit code 1 when there are any) | `issues` |
| Which port or slot is free / fastest? | `plugged ports --json` | `ports` |
| What old devices and drivers can I clean up? (Windows) | `plugged leftovers --json` | `leftovers` |

Start with `summary`. Use `list` with a filter to find devices, then
`device` with a handle (`d-3f2a1b9c`) for the full story.

## Filters

`plugged list` and `list_devices` take plain words and field keys; all must
match. Keys: `bus:usb`, `kind:storage`, `is:slow`, `is:problem`,
`is:removable`, `is:connected`, `is:off`, `speed:<5g` (also `<=`, `=`, `>=`,
`>`, with `g` or `m`). A `-` in front turns a key round: `-bus:bluetooth`.
Examples: `bus:usb is:slow`, `kind:storage speed:<10g`, `samsung`.

## Reading the answers

- `running` is the speed the link runs at now, `capable` the best the device
  or its port could do; `slow` is true when running is below capable.
- `notes` are things that look slow but are normal (a GPU or Wi-Fi card
  idling at an older PCIe generation; memory at its DDR generation's base
  speed). Mention them, but don't call them problems.
- Issues have a severity: `bad` (broken), `warn` (slower or worse than it
  should be), `info` (worth knowing, often expected). Each has `advice`
  written for a person: pass it on.
- `limit` says what holds a slow link back: `port`, `hub`, `cableoradapter`
  or `unknown`. `lanes_from: chipset` means a PCIe device shares the
  chipset's single link to the CPU.
- Speeds are text in the bus's own units: `10 Gbps`, `PCIe 4.0 x4`,
  `6000 MT/s`, `165 Hz`. `null` means the OS doesn't report it.

Every field: `plugged help json`.

## Things Plugged won't do, and what to say instead

- It never installs, updates, disables or removes drivers or devices, and
  never asks for administrator rights. To remove a leftover device, give the
  user the `remove_command` (ask for it with `--ids` / `include_ids`) to run
  in an administrator terminal, or point them to Device Manager.
- It doesn't change speeds or settings. Explain what to change (a port, a
  cable, a BIOS memory profile, the display's refresh rate) and where.

## Privacy

What you read may be sent to your model's provider, so the agent output
leaves out OS device IDs and raw OS properties, which can contain serial
numbers. Ask for them with `--ids` (MCP: `include_ids: true`) only when the
task needs them, and don't put them in web searches. `plugged help privacy`
has the details.

## MCP setup

The server is off until the user turns it on in Plugged: Settings › AI
agents › Let AI apps read Plugged. While it's off, `plugged mcp` answers the
handshake with that message. The command-line tools work either way.

```
claude mcp add plugged -- plugged mcp
```

Or in a client's JSON config:

```json
{ "mcpServers": { "plugged": { "command": "plugged", "args": ["mcp"] } } }
```

On Windows use `plugged.exe` from Plugged's `bin` folder (on `PATH` after
the installer) or its full path.

## Exit codes

`0` done; `1` issues found (`plugged issues`) or a file couldn't be written;
`2` wrong usage (unknown command, missing argument, no such device).
