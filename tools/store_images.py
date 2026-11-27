# SPDX-License-Identifier: AGPL-3.0-or-later
"""Microsoft Store listing images: framed screenshots and Store logos
(adapted from Kitab Reader's store_images.py). Windows only: it uses the
Segoe UI fonts in C:\\Windows\\Fonts. Needs Pillow.

  packaging/store/logos/        poster art, box art and tile icons (optional
                                Store logos), drawn from the app icon
  packaging/store/screenshots/  2560×1440 framed screenshots, from the
                                captures in docs/screenshots (SCREENS below)

The Store's screenshots must show the real app. docs/screenshots are still
mockups with sample data, so take real captures first, put them in
docs/screenshots (or point SCREENS at them), then run with --screenshots.

Run from the repo root: python tools/store_images.py [--screenshots]
"""
import pathlib
import shutil
import sys

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "packaging" / "store"
BRAND = Image.open(ROOT / "assets/brand/png/plugged-1024.png").convert("RGBA")
SHOTS = ROOT / "docs/screenshots"
F = r"C:\Windows\Fonts"
BG = (18, 19, 24)  # the icon's glyph colour (assets/brand/plugged.svg)
GLOW = (139, 124, 246)  # the icon's plate


def font(name, size):
    return ImageFont.truetype(f"{F}\\{name}", size)


def backdrop(w, h, cx, cy, radius, strength=0.16):
    """Near-black with a soft violet glow centred at (cx, cy)."""
    img = Image.new("RGB", (w, h), BG)
    glow = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(glow)
    d.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=int(255 * strength))
    glow = glow.filter(ImageFilter.GaussianBlur(radius * 0.45))
    tint = Image.new("RGB", (w, h), GLOW)
    return Image.composite(tint, img, glow).convert("RGBA")


def rounded(im, r):
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, im.size[0] - 1, im.size[1] - 1), r, fill=255)
    out = im.convert("RGBA")
    out.putalpha(mask)
    return out


def paste_window(canvas, shot, x, y, w):
    h = round(shot.size[1] * w / shot.size[0])
    win = rounded(shot.resize((w, h), Image.LANCZOS), 18)
    # Shadow, then a hairline border.
    sh = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    ImageDraw.Draw(sh).rounded_rectangle((x, y + 24, x + w, y + h + 24), 18, fill=(0, 0, 0, 170))
    canvas.alpha_composite(sh.filter(ImageFilter.GaussianBlur(40)))
    canvas.alpha_composite(win, (x, y))
    line = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    ImageDraw.Draw(line).rounded_rectangle((x, y, x + w - 1, y + h - 1), 18, outline=(255, 255, 255, 30), width=2)
    canvas.alpha_composite(line)
    return h


def wrap(draw, text, fnt, width):
    lines, line = [], ""
    for word in text.split():
        trial = f"{line} {word}".strip()
        if draw.textlength(trial, font=fnt) <= width:
            line = trial
        else:
            lines.append(line)
            line = word
    lines.append(line)
    return lines


# (output, capture in docs/screenshots, heading, line). The captions for
# Partner Center are in packaging/store/05-store-listing.md.
SCREENS = [
    ("01-cards.png", "main-dark-cards.png", "Every device, and the link it really uses.",
     "USB, PCIe, NVMe, SATA, Bluetooth, displays and memory, each next to the speed it runs at."),
    ("02-issues.png", "main-dark-issues.png", "What's wrong, in one sentence.",
     "Slow links, narrow PCIe slots, missing drivers and drive dropouts, with what to try."),
    ("03-table.png", "main-dark-table.png", "Running at, against capable of.",
     "The table view lines up every device's running speed beside its rated speed."),
    ("04-board.png", "board-dark-lanes.png", "CPU lanes or chipset lanes.",
     "See which devices share the chipset's one link to the CPU, and which slots run narrow."),
    ("05-placement.png", "board-dark-placement.png", "Back, front or on the board.",
     "Where each device is plugged in, and the slot or port it uses."),
    ("06-light.png", "main-light-cards.png", "Light or dark.",
     "Dark and light themes that follow Windows, with a toggle."),
]


def screenshots():
    out = OUT / "screenshots"
    raw = out / "raw-captures"
    raw.mkdir(parents=True, exist_ok=True)
    W, H = 2560, 1440
    head, sub = font("seguisb.ttf", 92), font("segoeui.ttf", 46)
    for name, src, title, line in SCREENS:
        shot = Image.open(SHOTS / src).convert("RGB")
        shutil.copy2(SHOTS / src, raw / name)
        canvas = backdrop(W, H, 1720, 760, 900)
        d = ImageDraw.Draw(canvas)
        x, width = 150, 820
        tl = wrap(d, title, head, width)
        sl = wrap(d, line, sub, width - 40)
        block = len(tl) * 112 + 36 + len(sl) * 66
        y = (H - block) // 2
        for t in tl:
            d.text((x, y), t, font=head, fill=(244, 242, 238))
            y += 112
        y += 36
        for s in sl:
            d.text((x, y), s, font=sub, fill=(160, 158, 154))
            y += 66
        ww = 1440
        wh = round(shot.size[1] * ww / shot.size[0])
        paste_window(canvas, shot, W - ww - 110, (H - wh) // 2, ww)
        canvas.convert("RGB").save(out / name, optimize=True)
        print(out / name)


def emblem(w, h, icon_frac, title=True):
    """Icon over a violet glow, with the name and tagline under it."""
    s = min(w, h)
    cy = h * (0.40 if title else 0.5)
    canvas = backdrop(w, h, w // 2, int(cy), int(s * 0.55), 0.20)
    side = int(s * icon_frac)
    canvas.alpha_composite(BRAND.resize((side, side), Image.LANCZOS), ((w - side) // 2, int(cy - side / 2)))
    if title:
        d = ImageDraw.Draw(canvas)
        name, tag = font("seguisb.ttf", int(s * 0.115)), font("segoeui.ttf", int(s * 0.042))
        y = cy + side / 2 + s * 0.08
        for text, f, fill in (("Plugged", name, (244, 242, 238)),
                              ("See what's plugged in and how fast it runs.", tag, (160, 158, 154))):
            tw = d.textlength(text, font=f)
            d.text(((w - tw) / 2, y), text, font=f, fill=fill)
            y += f.size * 1.35
    return canvas.convert("RGB")


def logos():
    out = OUT / "logos"
    out.mkdir(parents=True, exist_ok=True)
    for w, h in ((720, 1080), (1440, 2160)):
        emblem(w, h, 0.34).save(out / f"poster-art-{w}x{h}.png", optimize=True)
    for s in (1080, 2160):
        emblem(s, s, 0.34).save(out / f"box-art-{s}x{s}.png", optimize=True)
    # Tiles: the icon itself on transparency, as the package uses.
    for s, name in ((300, "app-icon-300x300.png"), (150, "app-tile-150x150.png"), (71, "app-tile-71x71.png")):
        BRAND.resize((s, s), Image.LANCZOS).save(out / name, optimize=True)
    print(out)


if __name__ == "__main__":
    logos()
    if "--screenshots" in sys.argv[1:]:
        screenshots()
