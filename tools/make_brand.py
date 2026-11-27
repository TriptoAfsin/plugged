# SPDX-License-Identifier: AGPL-3.0-or-later
"""Platform app icons from assets/brand (run after tools/screenshots.sh has
rendered assets/brand/png/*.png):

  packaging/windows/plugged.ico           Windows exe, installer
  packaging/macos/Plugged.icns            macOS app bundle
  packaging/linux/icons/hicolor/...       Linux desktop entry, Flatpak, AppImage

Run from the repo root: python tools/make_brand.py   (needs Pillow)
"""

import shutil
from pathlib import Path

from PIL import Image

APP_ID = "io.github.TriptoAfsin.Plugged"
SRC = Path("assets/brand/png")
big = Image.open(SRC / "plugged-1024.png").convert("RGBA")


def at(size: int) -> Image.Image:
    p = SRC / f"plugged-{size}.png"
    return Image.open(p).convert("RGBA") if p.exists() else big.resize((size, size), Image.LANCZOS)


# Windows
sizes = [256, 128, 64, 48, 32, 24, 16]
at(256).save("packaging/windows/plugged.ico", sizes=[(s, s) for s in sizes], append_images=[at(s) for s in sizes[1:]])

# macOS (Pillow writes every size an .icns needs from the 1024 image)
Path("packaging/macos").mkdir(parents=True, exist_ok=True)
big.save("packaging/macos/Plugged.icns")

# Linux hicolor theme
hicolor = Path("packaging/linux/icons/hicolor")
if hicolor.exists():
    shutil.rmtree(hicolor)
for s in [16, 24, 32, 48, 64, 128, 256, 512]:
    d = hicolor / f"{s}x{s}" / "apps"
    d.mkdir(parents=True)
    at(s).save(d / f"{APP_ID}.png")
d = hicolor / "scalable" / "apps"
d.mkdir(parents=True)
shutil.copy2("assets/brand/plugged.svg", d / f"{APP_ID}.svg")
print("icons written")
