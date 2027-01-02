# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build Plugged for release, the same way locally and in release.yml.

Windows: the C runtime is linked in (Rust `+crt-static`), so plugged.exe
needs no Visual C++ Redistributable. Builds the app and the console command
(plugged-cli.exe, shipped as bin\\plugged.exe), and the optional temperature
sensor (plugged-sensor.exe, never in the Store package). On macOS and Linux the app
binary runs the commands itself, so only the app is built.

Run: python tools/build_release.py [extra cargo args]
"""
import os
import subprocess
import sys


def main() -> int:
    env = dict(os.environ)
    packages = ["-p", "plugged"]
    if sys.platform == "win32":
        packages += ["-p", "plugged-cli", "-p", "plugged-sensor"]
        flags = env.get("RUSTFLAGS", "")
        if "crt-static" not in flags:
            env["RUSTFLAGS"] = (flags + " -C target-feature=+crt-static").strip()
    cmd = ["cargo", "build", "--release", "--locked", *packages, *sys.argv[1:]]
    print(" ".join(cmd), flush=True)
    return subprocess.call(cmd, env=env)


if __name__ == "__main__":
    sys.exit(main())
