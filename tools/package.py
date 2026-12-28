# SPDX-License-Identifier: AGPL-3.0-or-later
"""Lay out Plugged's downloads from a release build (release.yml runs this).

  Windows  dist/Plugged/ (for the Inno Setup installer,
           packaging/windows/plugged.iss) and dist/Plugged_<v>_x64_portable.zip,
           with the console command as bin/plugged.exe.
  macOS    dist/Plugged.app (Info.plist with the version, icon, ad-hoc
           signed) and dist/Plugged_<v>_<arch>.dmg.
  Linux    dist/Plugged_<v>_<arch>.tar.gz (binary, desktop entry, icons and
           install.sh for ~/.local), and the same files as
           Plugged_<v>_<arch>.deb (Debian, Ubuntu), .rpm (Fedora, openSUSE)
           and .AppImage (any distribution). The .deb's dependencies come
           from the libraries the binary loads (dpkg -S). The .rpm needs
           rpmbuild, the AppImage appimagetool (APPIMAGETOOL=path); each is
           skipped with a note when its tool is missing.

Adapted from Kitab Reader's tools/package.py.
Run after tools/build_release.py: python tools/package.py <version>
"""
import os
import pathlib
import platform
import shutil
import subprocess
import sys
import time
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
REL = ROOT / "target" / "release"
DIST = ROOT / "dist"
PKG = ROOT / "packaging"
APP_ID = "io.github.TriptoAfsin.Plugged"
SUMMARY = "See what's plugged in, how it's connected, and whether it runs at full speed"
DESCRIPTION = (
    " Plugged lists every device on the computer (USB, PCIe, NVMe and SATA\n"
    " storage, Bluetooth, displays, audio, network and memory) next to the\n"
    " link it actually uses, and says when something runs slower than it can.\n"
    " Read-only: it never changes drivers, devices or settings. No telemetry.\n"
)


def fresh(p: pathlib.Path) -> pathlib.Path:
    if p.exists():
        shutil.rmtree(p) if p.is_dir() else p.unlink()
    p.mkdir(parents=True)
    return p


def windows(v: str) -> None:
    app = fresh(DIST / "Plugged")
    shutil.copy2(REL / "plugged.exe", app / "plugged.exe")
    # The console command: the windowed plugged.exe can't print to a terminal.
    (app / "bin").mkdir()
    shutil.copy2(REL / "plugged-cli.exe", app / "bin" / "plugged.exe")
    shutil.copy2(ROOT / "README.md", app / "README.md")
    shutil.copy2(ROOT / "CHANGELOG.md", app / "CHANGELOG.md")
    shutil.copy2(ROOT / "LICENSE", app / "LICENSE.txt")
    shutil.copy2(ROOT / "NOTICE", app / "NOTICE.txt")
    zip_path = DIST / f"Plugged_{v}_x64_portable.zip"
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in sorted(p for p in app.rglob("*") if p.is_file()):
            z.write(f, f"Plugged/{f.relative_to(app).as_posix()}")
    print(zip_path)


def macos(v: str) -> None:
    import json
    from xml.sax.saxutils import escape
    from check_locales import DIR, read

    app = DIST / "Plugged.app"
    if app.exists():
        shutil.rmtree(app)
    contents = app / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    res = contents / "Resources"
    res.mkdir()
    shutil.copy2(REL / "plugged", contents / "MacOS" / "plugged")
    plist = (PKG / "macos" / "Info.plist").read_text(encoding="utf8").replace("@VERSION@", v)
    # macOS asks before a direct connection on the LAN. It reads the prompt
    # from the app bundle, not the running app's Fluent bundle.
    prompts = {p.stem: read(p)[0]["remote-lan"] for p in DIR.glob("*.ftl")}
    plist = plist.replace("@REMOTE_LAN@", escape(prompts["en"]))
    (contents / "Info.plist").write_text(plist, encoding="utf8")
    for tag, prompt in prompts.items():
        lang = {"zh-CN": "zh-Hans", "zh-TW": "zh-Hant"}.get(tag, tag)
        folder = res / f"{lang}.lproj"
        folder.mkdir()
        (folder / "InfoPlist.strings").write_text(
            f'"NSLocalNetworkUsageDescription" = {json.dumps(prompt, ensure_ascii=False)};\n',
            encoding="utf8",
        )
    shutil.copy2(PKG / "macos" / "Plugged.icns", res / "Plugged.icns")
    shutil.copy2(ROOT / "LICENSE", res / "LICENSE.txt")
    shutil.copy2(ROOT / "NOTICE", res / "NOTICE.txt")
    # Ad-hoc signature: Apple silicon refuses unsigned code; Gatekeeper still
    # asks the first time (no Developer ID yet). Copied files can carry
    # extended attributes (Finder info, provenance), which codesign rejects as
    # "detritus", so the bundle is cleared first; the signature is then
    # verified so a broken bundle fails the build, not the user's first launch.
    subprocess.check_call(["xattr", "-cr", str(app)])
    subprocess.check_call(["codesign", "--force", "--deep", "--sign", "-", str(app)])
    subprocess.check_call(["codesign", "--verify", "--deep", "--strict", "--verbose=2", str(app)])
    arch = "aarch64" if platform.machine() == "arm64" else "x86_64"
    dmg = DIST / f"Plugged_{v}_{arch}.dmg"
    stage = fresh(DIST / "dmg")
    shutil.copytree(app, stage / "Plugged.app", symlinks=True)
    (stage / "Applications").symlink_to("/Applications")
    if dmg.exists():
        dmg.unlink()
    # hdiutil on GitHub's macOS runners sometimes fails with "Resource busy":
    # wait and try again.
    for attempt in range(5):
        try:
            subprocess.check_call([
                "hdiutil", "create", "-volname", "Plugged", "-srcfolder", str(stage),
                "-ov", "-format", "UDZO", str(dmg),
            ])
            break
        except subprocess.CalledProcessError:
            if attempt == 4:
                raise
            time.sleep(10 * (attempt + 1))
    shutil.rmtree(stage)
    print(dmg)


INSTALL_SH = f"""#!/bin/sh
# Install Plugged for this user (~/.local). Run ./install.sh again to
# update; ./install.sh --remove takes it away.
set -e
here=$(cd "$(dirname "$0")" && pwd)
bin="${{XDG_BIN_HOME:-$HOME/.local/bin}}"
data="${{XDG_DATA_HOME:-$HOME/.local/share}}"
if [ "$1" = "--remove" ]; then
  rm -f "$bin/plugged" "$data/applications/{APP_ID}.desktop"
  find "$data/icons/hicolor" -name '{APP_ID}.*' -delete 2>/dev/null || true
  echo "Plugged removed."
  exit 0
fi
mkdir -p "$bin" "$data/applications"
install -m 755 "$here/plugged" "$bin/plugged"
sed "s|^Exec=plugged|Exec=$bin/plugged|" "$here/share/applications/{APP_ID}.desktop" > "$data/applications/{APP_ID}.desktop"
cp -r "$here/share/icons" "$data/"
update-desktop-database "$data/applications" 2>/dev/null || true
gtk-update-icon-cache -q "$data/icons/hicolor" 2>/dev/null || true
echo "Plugged is installed: $bin/plugged, and in your applications menu."
"""


def linux_arch() -> str:
    return "aarch64" if platform.machine().lower() in ("aarch64", "arm64") else "x86_64"


def linux(v: str) -> None:
    name = f"Plugged_{v}_{linux_arch()}"
    top = fresh(DIST / name)
    shutil.copy2(REL / "plugged", top / "plugged")
    share = top / "share"
    (share / "applications").mkdir(parents=True)
    shutil.copy2(PKG / "linux" / f"{APP_ID}.desktop", share / "applications")
    shutil.copytree(PKG / "linux" / "icons", share / "icons")
    (top / "install.sh").write_text(INSTALL_SH, encoding="utf8")
    (top / "install.sh").chmod(0o755)
    shutil.copy2(ROOT / "README.md", top / "README.md")
    shutil.copy2(ROOT / "LICENSE", top / "LICENSE")
    shutil.copy2(ROOT / "NOTICE", top / "NOTICE")
    tar = DIST / f"{name}.tar.gz"
    subprocess.check_call(["tar", "-czf", str(tar), "-C", str(DIST), name])
    print(tar)
    root = system_tree()
    deb(v, root)
    rpm(v, root)
    appimage(v, root)


def system_tree() -> pathlib.Path:
    """The files as a distribution installs them, under dist/root/usr."""
    root = fresh(DIST / "root")
    usr = root / "usr"
    (usr / "bin").mkdir(parents=True)
    shutil.copy2(REL / "plugged", usr / "bin" / "plugged")
    share = usr / "share"
    for sub, f in [("applications", f"{APP_ID}.desktop"), ("metainfo", f"{APP_ID}.metainfo.xml")]:
        (share / sub).mkdir(parents=True, exist_ok=True)
        shutil.copy2(PKG / "linux" / f, share / sub / f)
    shutil.copytree(PKG / "linux" / "icons", share / "icons")
    doc = share / "doc" / "plugged"
    doc.mkdir(parents=True)
    shutil.copy2(ROOT / "README.md", doc / "README.md")
    shutil.copy2(ROOT / "LICENSE", doc / "copyright")
    shutil.copy2(ROOT / "NOTICE", doc / "NOTICE")
    shutil.copy2(ROOT / "CHANGELOG.md", doc / "CHANGELOG.md")
    return root


def deb_depends(binary: pathlib.Path) -> str:
    """The Debian packages that hold the libraries `binary` loads."""
    out = subprocess.run(["objdump", "-p", str(binary)], capture_output=True, text=True).stdout
    needed = [line.split()[1] for line in out.splitlines() if line.strip().startswith("NEEDED")]
    known = subprocess.run(["ldconfig", "-p"], capture_output=True, text=True).stdout
    where = {}
    for line in known.splitlines():
        left, _, path = line.strip().partition(" => ")
        if path and ("x86-64" in left or "AArch64" in left):
            where.setdefault(left.split()[0], path.strip())
    pkgs = set()
    for lib in needed:
        for path in [where[lib]] if lib in where else []:
            real = str(pathlib.Path(path).resolve())
            for cand in (path, real):
                r = subprocess.run(["dpkg", "-S", cand], capture_output=True, text=True)
                if r.returncode == 0:
                    pkgs.add(r.stdout.split(":")[0].strip())
                    break
    return ", ".join(sorted(pkgs))


def deb(v: str, root: pathlib.Path) -> None:
    if not shutil.which("dpkg-deb"):
        print("no dpkg-deb: .deb skipped")
        return
    arch = "arm64" if linux_arch() == "aarch64" else "amd64"
    stage = fresh(DIST / "deb")
    shutil.copytree(root / "usr", stage / "usr")
    (stage / "DEBIAN").mkdir()
    size = sum(f.stat().st_size for f in stage.rglob("*") if f.is_file()) // 1024
    depends = deb_depends(REL / "plugged") if shutil.which("dpkg") else ""
    (stage / "DEBIAN" / "control").write_text(
        "Package: plugged\n"
        f"Version: {v}\n"
        f"Architecture: {arch}\n"
        "Maintainer: Plugged contributors <noreply@github.com>\n"
        f"Installed-Size: {size}\n"
        + (f"Depends: {depends}\n" if depends else "")
        + "Section: utils\nPriority: optional\n"
        "Homepage: https://github.com/TriptoAfsin/plugged\n"
        f"Description: {SUMMARY}\n" + DESCRIPTION,
        encoding="utf8",
    )
    out = DIST / f"Plugged_{v}_{arch}.deb"
    subprocess.check_call(["dpkg-deb", "--root-owner-group", "--build", "-Zxz", str(stage), str(out)])
    shutil.rmtree(stage)
    print(out)


RPM_SPEC = """Name: plugged
Version: {version}
Release: 1
Summary: {summary}
License: AGPL-3.0-or-later
URL: https://github.com/TriptoAfsin/plugged
BuildArch: {arch}

%description
{description}

%install
cp -a {root}/usr %{{buildroot}}/

%files
/usr/bin/plugged
/usr/share/applications/{app_id}.desktop
/usr/share/metainfo/{app_id}.metainfo.xml
/usr/share/icons/hicolor/*/apps/{app_id}*
%doc /usr/share/doc/plugged
"""


def rpm(v: str, root: pathlib.Path) -> None:
    if not shutil.which("rpmbuild"):
        print("no rpmbuild: .rpm skipped")
        return
    arch = linux_arch()
    top = fresh(DIST / "rpmbuild")
    spec = top / "plugged.spec"
    spec.write_text(
        RPM_SPEC.format(
            version=v.replace("-", "~"), arch=arch, root=root, app_id=APP_ID,
            summary=SUMMARY, description=DESCRIPTION.replace("\n ", "\n").strip(),
        ),
        encoding="utf8",
    )
    subprocess.check_call([
        "rpmbuild", "-bb", "--define", f"_topdir {top}",
        "--define", "_build_id_links none", str(spec),
    ])
    built = next((top / "RPMS" / arch).glob("*.rpm"))
    out = DIST / f"Plugged_{v}_{arch}.rpm"
    shutil.copy2(built, out)
    shutil.rmtree(top)
    print(out)


APPRUN = """#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The window needs Vulkan. A system with no Vulkan driver at all (no GPU, a
# virtual machine, a bare server) gets the bundled software one, Mesa's
# lavapipe; any real driver on the system is always used instead.
if [ -z "${VK_ICD_FILENAMES:-}${VK_DRIVER_FILES:-}" ] && [ -f "$here/usr/share/plugged/lvp_icd.json" ]; then
    found=""
    for d in /usr/share/vulkan/icd.d /usr/local/share/vulkan/icd.d /etc/vulkan/icd.d \
        "${XDG_DATA_HOME:-$HOME/.local/share}/vulkan/icd.d"; do
        for f in "$d"/*.json; do [ -e "$f" ] && found=1; done
    done
    if [ -z "$found" ]; then
        export VK_ICD_FILENAMES="$here/usr/share/plugged/lvp_icd.json"
        export LD_LIBRARY_PATH="$here/usr/lib/lavapipe:$LD_LIBRARY_PATH"
    fi
fi
exec "$here/usr/bin/plugged" "$@"
"""

# Libraries every Linux desktop has, which an AppImage must take from the
# system (AppImage's excludelist): never bundled with lavapipe.
SYSTEM_LIBS = (
    "linux-vdso", "ld-linux", "libc.so", "libm.so", "libdl.so", "libpthread.so", "librt.so",
    "libresolv.so", "libgcc_s.so", "libstdc++.so", "libX11.so", "libxcb.so", "libX11-xcb.so",
    "libz.so", "libexpat.so", "libGL", "libEGL",
)


def bundle_lavapipe(app: pathlib.Path) -> None:
    """Mesa's software Vulkan driver (lavapipe) and what it loads, plus the
    Vulkan loader, for systems without any Vulkan driver. AppRun uses it only
    then. Skipped when the build machine has no lavapipe (mesa-vulkan-drivers)."""
    import json

    icds = sorted(pathlib.Path("/usr/share/vulkan/icd.d").glob("lvp_icd*.json"))
    if not icds:
        print("no lavapipe on this machine: the AppImage needs a Vulkan driver on the system")
        return
    lib = json.loads(icds[0].read_text(encoding="utf8"))["ICD"]["library_path"]
    if not lib.startswith("/"):
        hits = [p for p in ("/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/usr/lib64", "/usr/lib")
                if (pathlib.Path(p) / lib).exists()]
        lib = str(pathlib.Path(hits[0]) / lib) if hits else lib
    dest = app / "usr" / "lib" / "lavapipe"
    dest.mkdir(parents=True, exist_ok=True)
    shutil.copy2(pathlib.Path(lib).resolve(), dest / pathlib.Path(lib).name)
    out = subprocess.run(["ldd", lib], capture_output=True, text=True).stdout
    for line in out.splitlines():
        name, _, rest = line.strip().partition(" => ")
        path = rest.split(" (")[0].strip()
        if path.startswith("/") and not name.startswith(SYSTEM_LIBS):
            shutil.copy2(pathlib.Path(path).resolve(), dest / name)
    # The Vulkan loader, for systems that don't have it either.
    for cand in ("/usr/lib/x86_64-linux-gnu/libvulkan.so.1", "/usr/lib/aarch64-linux-gnu/libvulkan.so.1"):
        if pathlib.Path(cand).exists():
            shutil.copy2(pathlib.Path(cand).resolve(), dest / "libvulkan.so.1")
    share = app / "usr" / "share" / "plugged"
    share.mkdir(parents=True, exist_ok=True)
    icd = json.loads(icds[0].read_text(encoding="utf8"))
    # A relative path is read from the manifest's own folder.
    icd["ICD"]["library_path"] = "../../lib/lavapipe/" + pathlib.Path(lib).name
    (share / "lvp_icd.json").write_text(json.dumps(icd, indent=2), encoding="utf8")
    size = sum(f.stat().st_size for f in dest.iterdir()) / 1e6
    print(f"bundled lavapipe ({size:.0f} MB before compression)")

# Libraries the AppImage carries: keyboard handling and Wayland, which not
# every system has (the AppImage catalog's test system lacks
# libxkbcommon-x11). glibc, X11/xcb, fontconfig, freetype, GL and Vulkan
# stay the system's, as AppImage's excludelist says they must.
BUNDLE = ("libxkbcommon.so", "libxkbcommon-x11.so", "libxcb-xkb.so", "libwayland-")


def bundle_libs(binary: pathlib.Path, dest: pathlib.Path) -> None:
    """Copy the libraries in BUNDLE that `binary` loads (directly or through
    another library) into `dest`, under their soname."""
    out = subprocess.run(["ldd", str(binary)], capture_output=True, text=True).stdout
    dest.mkdir(parents=True, exist_ok=True)
    for line in out.splitlines():
        name, _, rest = line.strip().partition(" => ")
        path = rest.split(" (")[0].strip()
        if not path.startswith("/") or not name.startswith(BUNDLE):
            continue
        shutil.copy2(pathlib.Path(path).resolve(), dest / name)
        print("bundled", name)


def appimage(v: str, root: pathlib.Path) -> None:
    tool = os.environ.get("APPIMAGETOOL") or shutil.which("appimagetool")
    if not tool:
        print("no appimagetool: .AppImage skipped")
        return
    arch = linux_arch()
    app = fresh(DIST / "Plugged.AppDir")
    shutil.copytree(root / "usr", app / "usr")
    bundle_libs(app / "usr" / "bin" / "plugged", app / "usr" / "lib")
    bundle_lavapipe(app)
    (app / "AppRun").write_text(APPRUN, encoding="utf8")
    (app / "AppRun").chmod(0o755)
    shutil.copy2(PKG / "linux" / f"{APP_ID}.desktop", app / f"{APP_ID}.desktop")
    shutil.copy2(PKG / "linux" / "icons" / "hicolor" / "256x256" / "apps" / f"{APP_ID}.png", app / f"{APP_ID}.png")
    out = DIST / f"Plugged_{v}_{arch}.AppImage"
    env = dict(os.environ, ARCH=arch)
    subprocess.check_call([tool, "--appimage-extract-and-run", "--no-appstream", str(app), str(out)], env=env)
    shutil.rmtree(app)
    print(out)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    v = sys.argv[1].lstrip("v")
    DIST.mkdir(exist_ok=True)
    if sys.platform == "win32":
        windows(v)
    elif sys.platform == "darwin":
        macos(v)
    else:
        linux(v)
    return 0


if __name__ == "__main__":
    sys.exit(main())
