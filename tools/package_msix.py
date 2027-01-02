# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build Plugged's MSIX package for the Microsoft Store (release.yml runs this).

  dist/msix/                    the package layout; `Add-AppxPackage -Register
                                dist\\msix\\AppxManifest.xml` installs it as it
                                is (Developer Mode on) to try it without signing.
  dist/Plugged_<v>_<arch>.msix  the file to upload in Partner Center. It is not
                                signed: the Store signs it after certification.

The manifest is packaging/windows/msix/AppxManifest.xml. bin\\plugged.exe
(plugged-cli.exe) is the plugged command, with an app execution alias so
terminals find it. The tile and Store icons are drawn from
assets/brand/png/plugged-1024.png. makepri and makeappx come from the
Windows SDK; the images need Pillow.

Adapted from Kitab Reader's tools/package_msix.py.
Run after tools/build_release.py: python tools/package_msix.py <version>
"""
import pathlib
import re
import shutil
import struct
import subprocess
import sys

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
REL = ROOT / "target" / "release"
DIST = ROOT / "dist"
WIN = ROOT / "packaging" / "windows"
BRAND = ROOT / "assets" / "brand" / "png" / "plugged-1024.png"


def sdk_tool(name: str) -> pathlib.Path:
    """The newest Windows SDK's x64 copy of `name`."""
    found = shutil.which(name)
    if found:
        return pathlib.Path(found)
    bins = pathlib.Path(r"C:\Program Files (x86)\Windows Kits\10\bin")
    versions = sorted(
        (p for p in bins.glob("10.*") if (p / "x64" / name).is_file()),
        key=lambda p: [int(x) for x in p.name.split(".")],
    )
    if not versions:
        sys.exit(f"{name} not found: install the Windows SDK")
    return versions[-1] / "x64" / name


def msix_version(v: str) -> str:
    """0.2.1 or 0.2.1-dev -> 0.2.1.0 (the Store owns the fourth number)."""
    nums = [int(n) for n in re.findall(r"\d+", v.split("-")[0])[:3]]
    nums += [0] * (3 - len(nums))
    return ".".join(map(str, nums)) + ".0"


def arch() -> str:
    """The architecture plugged.exe was built for, from its PE header (not
    this machine's: an x64 Python also runs on Windows on Arm)."""
    data = (REL / "plugged.exe").read_bytes()[:4096]
    machine = struct.unpack_from("<H", data, struct.unpack_from("<I", data, 0x3C)[0] + 4)[0]
    names = {0x8664: "x64", 0xAA64: "arm64"}
    if machine not in names:
        sys.exit(f"plugged.exe is for an unknown architecture ({machine:#x})")
    return names[machine]


# ── images ──────────────────────────────────────────────────────────────

def fit(src: Image.Image, w: int, h: int, scale: float) -> Image.Image:
    """`src` centred on a transparent w×h canvas, its side `scale` of the
    shorter edge."""
    side = max(1, round(min(w, h) * scale))
    canvas = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    icon = src.resize((side, side), Image.LANCZOS)
    canvas.alpha_composite(icon, ((w - side) // 2, (h - side) // 2))
    return canvas


def assets(out: pathlib.Path) -> None:
    """The app's tile, list and Store icons at the scales and target sizes
    Windows asks for (resources.pri picks one)."""
    out.mkdir(parents=True)
    brand = Image.open(BRAND).convert("RGBA")
    for scale in (100, 125, 150, 200, 400):
        f = scale / 100
        fit(brand, round(44 * f), round(44 * f), 1.0).save(out / f"Square44x44Logo.scale-{scale}.png")
        fit(brand, round(150 * f), round(150 * f), 0.66).save(out / f"Square150x150Logo.scale-{scale}.png")
        fit(brand, round(310 * f), round(150 * f), 0.66).save(out / f"Wide310x150Logo.scale-{scale}.png")
        fit(brand, round(50 * f), round(50 * f), 1.0).save(out / f"StoreLogo.scale-{scale}.png")
    # Taskbar, Start's list, Explorer: target sizes. The icon carries its own
    # plate, so the unplated forms are the same picture.
    for size in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
        img = fit(brand, size, size, 1.0)
        img.save(out / f"Square44x44Logo.targetsize-{size}.png")
        img.save(out / f"Square44x44Logo.targetsize-{size}_altform-unplated.png")
        img.save(out / f"Square44x44Logo.targetsize-{size}_altform-lightunplated.png")


# ── manifest ────────────────────────────────────────────────────────────

def manifest(version: str) -> str:
    text = (WIN / "msix" / "AppxManifest.xml").read_text(encoding="utf8")
    return text.replace("@VERSION@", msix_version(version)).replace("@ARCH@", arch())


# ── package ─────────────────────────────────────────────────────────────

def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    version = sys.argv[1].lstrip("v")
    layout = DIST / "msix"
    if layout.exists():
        shutil.rmtree(layout)
    layout.mkdir(parents=True)
    shutil.copy2(REL / "plugged.exe", layout / "plugged.exe")
    # Without plugged-sensor.exe: the Store doesn't allow drivers, or what
    # installs them (Store Policies 10.2.4).
    # The plugged command: bin\plugged.exe, which terminals reach through the
    # application's plugged.exe app execution alias.
    (layout / "bin").mkdir()
    shutil.copy2(REL / "plugged-cli.exe", layout / "bin" / "plugged.exe")
    shutil.copy2(ROOT / "LICENSE", layout / "LICENSE.txt")
    shutil.copy2(ROOT / "NOTICE", layout / "NOTICE.txt")
    assets(layout / "Assets")
    (layout / "AppxManifest.xml").write_text(manifest(version), encoding="utf8")

    # resources.pri: lets Windows pick each icon's scale and target size.
    work = DIST / "msix-work"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir()
    makepri = sdk_tool("makepri.exe")
    config = work / "priconfig.xml"
    subprocess.check_call([
        str(makepri), "createconfig", "/cf", str(config), "/dq", "en-US", "/pv", "10.0.0", "/o",
    ])
    # One resources.pri: the default config splits scales into resource
    # packages, which only a bundle carries.
    text = config.read_text(encoding="utf8")
    config.write_text(re.sub(r"<packaging>.*?</packaging>", "", text, flags=re.S), encoding="utf8")
    subprocess.check_call([
        str(makepri), "new", "/pr", str(layout), "/cf", str(config),
        "/mn", str(layout / "AppxManifest.xml"), "/of", str(layout / "resources.pri"), "/o",
    ])
    shutil.rmtree(work)

    out = DIST / f"Plugged_{version}_{arch()}.msix"
    subprocess.check_call([
        str(sdk_tool("makeappx.exe")), "pack", "/d", str(layout), "/p", str(out), "/o",
    ])
    print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
