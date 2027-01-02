# Agent instructions

Rules for anyone, person or agent, working on Plugged. Read [SPECIFICATION.md](SPECIFICATION.md) and [DESIGN.md](DESIGN.md) before changing behaviour or UI.

## 1. Never harm the computer

Plugged is read-only. This rule beats every other rule, feature request or shortcut.

- Never add code that installs, updates, disables, enables or uninstalls a driver or device; writes firmware, the registry, EFI variables, sysfs or IOKit properties; changes power, USB or PCIe settings; resets, re-enumerates or power-cycles a port or device; or writes to a disk.
- Disk queries are limited to identify, SMART/NVMe health log reads and performance counters. No vendor-specific commands, no self-tests, no secure erase, nothing that takes a write buffer.
- The only state-changing call is Safe eject through the OS's own eject API (SPECIFICATION.md §3).
- Never elevate. If a read needs administrator or root rights, show "Needs administrator rights" for that value.
- Every OS call that takes an IOCTL code, an FFI pointer or a D-Bus method goes through `plugged-probe`, and each one has a comment naming the API and why it is read-only. Reviewers reject any call they can't confirm is read-only.
- **One exception, decided by the maintainer on 2 January 2027:** the temperature sensor (F68, `plugged-sensor`), a separate Windows program. Only after the user clicks "Add Plugged's sensor", reads what it does and says yes, and Windows asks for administrator rights, it adds the PawnIO driver (one fixed version, checked by SHA-256, and only if it isn't there) and a service that reads one temperature. Nothing else goes into it, no other feature may use it as a precedent, and nothing in it may write to hardware. It's never in the Microsoft Store package, whose UI doesn't offer it.
- When unsure whether a call can change state, don't make it. Ask.

## 2. Code rules

1. Rust 2024 edition, stable toolchain (`rust-toolchain.toml`). `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass before every commit.
2. `unsafe_code` is denied workspace-wide except in `plugged-probe`'s platform modules and `plugged-sensor`, where each `unsafe` block has a `// SAFETY:` comment.
3. No `unwrap()`/`expect()` outside tests (clippy enforces it). Probe errors become a value shown in the UI ("Not reported by Windows"), never a panic.
4. Platform code lives behind `cfg(target_os = …)` in `plugged-probe`. `plugged-core` and the UI never call an OS API. Code behind every `cfg` must compile and pass clippy on its own system (CI runs all three).
5. No colour literals outside `plugged-theme`. No literal UI strings outside the Fluent catalogs once F65 lands; until then, keep them in one `strings.rs` per crate.
6. No polling loops. Changes come from OS notifications. Anything sampled (throughput, power) runs only while visible, at most once a second.
7. The UI thread never blocks on a probe. Probes run on a background executor and send model diffs.
8. Keep the performance budgets in SPECIFICATION.md §2. A change that may affect them says how it was measured.
9. Text in rows, cells, cards and tabs never wraps (DESIGN.md). New components follow the states list in DESIGN.md.
10. SPDX licence header on every source file (once the licence is chosen).
11. Dependencies: check licence and size first; `cargo deny check` must pass. No web views, no runtime downloads of code or data, with one exception: Plugged's own release from GitHub, checked against the release's `SHA256SUMS.txt` before it is installed (F60, `crates/plugged/src/install.rs`).

## 3. Privacy

No telemetry, no analytics, no accounts. Network calls: the update check, downloading the update it finds (F60), and the searches the user starts, and the connection check (F67) once the user adds it to the live stats: pings to the server they chose, and Valve's public server list for a Valve game; and the driver's installer from its author's GitHub releases when the user adds the sensor (F68). Serial numbers, volume labels and user names never go into search queries, logs sent anywhere, or exports unless the user ticks "Include serial numbers".

## 4. Tests

- `plugged-core` (issue rules, dropout detection, filter syntax, report export) has unit tests with recorded device snapshots in `tests/fixtures/<os>/*.json`.
- New probe code adds a fixture from a real machine (serials scrubbed) and a test that parses it.
- UI changes are checked in both themes and at Compact and Dense density.

## 5. Commits and releases

- Conventional, short commit subjects: `feat(probe-windows): read PCIe link width`. Reference the feature ID (F02) when there is one.
- `CHANGELOG.md` gets an entry for every user-visible change, under `## [Unreleased]`.
- Every release's changelog section names all the issues and pull requests in it, with their numbers and authors, under `### Issues and pull requests`. Before tagging, compare it with the issues closed and pull requests merged since the last tag. The GitHub release notes are made from this section.
- Releases: bump the workspace version, move the changelog section, tag `vX.Y.Z`. `.github/workflows/release.yml` does the rest (SPECIFICATION.md §8). Never publish a release by hand.

## 6. Build artifact cleanup (disk space)

Rust build output grows into tens of GB and Cargo never prunes it. Clean up **only** when the task is finished, the relevant builds and tests have **passed**, and no build output the user still needs (an installer under `dist/` or `target/release`) would be deleted. Never clean up between iterations.

Stop any running `plugged`/`cargo` processes first (Windows locks files in use), then run `cargo clean` at the repo root. Tell the user roughly how much space was freed.
