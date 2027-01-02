// SPDX-License-Identifier: AGPL-3.0-or-later

//! A small picture with an alpha channel for the live stats strip (F66):
//! GDI text, and bars and lines drawn pixel by pixel. In main memory only,
//! so it takes none of the graphics card's.

use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, FF_DONTCARE, FF_MODERN, FIXED_PITCH, FW_NORMAL, GdiFlush, GetTextExtentPoint32W,
    GetTextMetricsW, HBITMAP, HDC, HFONT, OUT_DEFAULT_PRECIS, SelectObject, SetBkMode,
    SetTextColor, TEXTMETRICW, TRANSPARENT, TextOutW, VARIABLE_PITCH,
};
use windows::core::w;

/// Which of the canvas's fonts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Text = 0,
    /// Labels beside and under bars.
    Small = 1,
    /// Windows' own icon font.
    Icon = 2,
}

/// A piece of text to draw: where, and in what colour.
struct Run {
    font: Font,
    x: i32,
    y: i32,
    w: i32,
    text: Vec<u16>,
    colour: u32,
}

enum Shape {
    /// x, y, width, height, corner radius.
    Rect([f32; 5], u32),
    /// Points and the line's width.
    Line(Vec<(f32, f32)>, f32, u32),
}

pub struct Canvas {
    pub dc: HDC,
    pub size: SIZE,
    fonts: [HFONT; 3],
    /// Each font's line height.
    lines: [i32; 3],
    /// Freed with the DC.
    bitmap: HBITMAP,
    runs: Vec<Run>,
    shapes: Vec<Shape>,
}

impl Drop for Canvas {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: our own objects, each freed once; the DC goes first, as an
        // object can't be deleted while it's selected in one.
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap.into());
            for f in self.fonts {
                let _ = DeleteObject(f.into());
            }
        }
    }
}

impl Canvas {
    /// `px`: the text's height; `sans`: the system's interface font.
    #[allow(unsafe_code)]
    pub fn new(px: i32, sans: bool) -> Canvas {
        let (mono, ui) = (w!("Cascadia Mono"), w!("Segoe UI Variable Text"));
        let small = (px * 4 / 5).max(9);
        // SAFETY: makes a memory DC and three fonts, owned by the canvas and
        // freed when it's dropped. The names are static strings; a font
        // that isn't there is replaced with the nearest one.
        let (dc, fonts) = unsafe {
            let font = |px: i32, name, pitch: u8| {
                CreateFontW(
                    -px,
                    0,
                    0,
                    0,
                    FW_NORMAL.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    // Grey, not ClearType: its coverage becomes the alpha.
                    ANTIALIASED_QUALITY,
                    u32::from(pitch),
                    name,
                )
            };
            let (name, pitch) = if sans {
                (ui, VARIABLE_PITCH.0 | FF_DONTCARE.0)
            } else {
                (mono, FIXED_PITCH.0 | FF_MODERN.0)
            };
            (
                CreateCompatibleDC(None),
                [
                    font(px, name, pitch),
                    font(small, name, pitch),
                    font(px, w!("Segoe MDL2 Assets"), FF_DONTCARE.0),
                ],
            )
        };
        let lines = fonts.map(|f| {
            let mut m = TEXTMETRICW::default();
            // SAFETY: our DC, font and struct.
            unsafe {
                SelectObject(dc, f.into());
                let _ = GetTextMetricsW(dc, &mut m);
            }
            m.tmHeight
        });
        Canvas {
            dc,
            size: SIZE::default(),
            fonts,
            lines,
            bitmap: Default::default(),
            runs: Vec::new(),
            shapes: Vec::new(),
        }
    }

    pub fn line(&self, font: Font) -> i32 {
        self.lines[font as usize]
    }

    pub fn width(&self, font: Font, text: &str) -> i32 {
        self.measure(font, &text.encode_utf16().collect::<Vec<_>>())
    }

    #[allow(unsafe_code)]
    fn measure(&self, font: Font, text: &[u16]) -> i32 {
        if text.is_empty() {
            return 0;
        }
        let mut s = SIZE::default();
        // SAFETY: our DC and font, a slice with its length, and our struct.
        unsafe {
            SelectObject(self.dc, self.fonts[font as usize].into());
            let _ = GetTextExtentPoint32W(self.dc, text, &mut s);
        }
        s.cx
    }

    /// Returns where the text ends.
    pub fn text(&mut self, font: Font, x: i32, y: i32, text: &str, colour: u32) -> i32 {
        let text: Vec<u16> = text.encode_utf16().collect();
        let w = self.measure(font, &text);
        if w > 0 {
            self.runs.push(Run {
                font,
                x,
                y,
                w,
                text,
                colour,
            });
        }
        x + w
    }

    pub fn rect(&mut self, at: [f32; 5], colour: u32) {
        if at[2] > 0.0 && at[3] > 0.0 {
            self.shapes.push(Shape::Rect(at, colour));
        }
    }

    pub fn polyline(&mut self, points: Vec<(f32, f32)>, width: f32, colour: u32) {
        if points.len() > 1 {
            self.shapes.push(Shape::Line(points, width, colour));
        }
    }

    /// The finished picture's size and pixels.
    #[allow(unsafe_code)]
    pub fn pixels(&self) -> (i32, i32, Vec<u32>) {
        use windows::Win32::Graphics::Gdi::GetBitmapBits;
        let (w, h) = (self.size.cx, self.size.cy);
        let mut p = vec![0u32; (w * h) as usize];
        // SAFETY: our own bitmap, copied into a buffer of its size.
        unsafe { GetBitmapBits(self.bitmap, w * h * 4, p.as_mut_ptr().cast()) };
        (w, h, p)
    }

    /// Cut to what fits, with "…" at the end.
    pub fn fit(&self, font: Font, text: &str, most: i32) -> String {
        if self.width(font, text) <= most {
            return text.into();
        }
        let mut t: Vec<char> = text.chars().collect();
        while t.pop().is_some() {
            let cut = format!("{}…", t.iter().collect::<String>().trim_end());
            if self.width(font, &cut) <= most {
                return cut;
            }
        }
        String::new()
    }

    /// Draw everything into a `w` × `h` picture, over `ground` if given (a
    /// card's colour and corner radius). GDI knows no alpha: the text is
    /// drawn white on black, and each pixel's brightness becomes its
    /// coverage in the colour of its run.
    #[allow(unsafe_code)]
    pub fn finish(&mut self, w: i32, h: i32, ground: Option<(u32, f32)>) -> Option<()> {
        if w <= 0 || h <= 0 {
            return None;
        }
        self.size = SIZE { cx: w, cy: h };
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // Negative: the first row is the top one.
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: GDI makes the bitmap and points `bits` at its w × h pixels,
        // which live as long as `self.bitmap`. GdiFlush finishes the drawing
        // before they're read.
        let pixels = unsafe {
            self.bitmap =
                CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            if bits.is_null() {
                return None;
            }
            SelectObject(self.dc, self.bitmap.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, COLORREF(0x00ff_ffff));
            for r in &self.runs {
                SelectObject(self.dc, self.fonts[r.font as usize].into());
                let _ = TextOutW(self.dc, r.x, r.y, &r.text);
            }
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(bits.cast::<u32>(), (w * h) as usize)
        };
        for r in &self.runs {
            let bottom = (r.y + self.lines[r.font as usize]).min(h);
            for y in r.y.max(0)..bottom {
                for x in r.x.max(0)..(r.x + r.w).min(w) {
                    let p = &mut pixels[(y * w + x) as usize];
                    // Once: where two runs meet, the first one's alpha is set.
                    if *p >> 24 == 0 {
                        *p = tint(*p & 0xff, r.colour);
                    }
                }
            }
        }
        for s in &self.shapes {
            paint(pixels, w, h, s);
        }
        if let Some((colour, radius)) = ground {
            let card = [0.0, 0.0, w as f32, h as f32, radius];
            for y in 0..h {
                for x in 0..w {
                    let p = &mut pixels[(y * w + x) as usize];
                    *p = over(*p, tint(cover(&card, x, y), colour));
                }
            }
        } else {
            for p in pixels {
                // Not quite clear: a clear pixel lets clicks through.
                if *p >> 24 == 0 {
                    *p = 0x0100_0000;
                }
            }
        }
        Some(())
    }
}

fn paint(pixels: &mut [u32], w: i32, h: i32, shape: &Shape) {
    let mut put = |l: f32, t: f32, r: f32, b: f32, colour, cover: &dyn Fn(i32, i32) -> u32| {
        for y in (t.floor() as i32).max(0)..(b.ceil() as i32).min(h) {
            for x in (l.floor() as i32).max(0)..(r.ceil() as i32).min(w) {
                let c = cover(x, y);
                if c > 0 {
                    let p = &mut pixels[(y * w + x) as usize];
                    *p = over(tint(c, colour), *p);
                }
            }
        }
    };
    match shape {
        Shape::Rect(a, colour) => put(a[0], a[1], a[0] + a[2], a[1] + a[3], *colour, &|x, y| {
            cover(a, x, y)
        }),
        Shape::Line(points, width, colour) => {
            let half = width / 2.0;
            let edge = |f: fn(f32, f32) -> f32, pick: fn(&(f32, f32)) -> f32, from| {
                points.iter().map(pick).fold(from, f)
            };
            let (l, r) = (
                edge(f32::min, |p| p.0, f32::MAX),
                edge(f32::max, |p| p.0, f32::MIN),
            );
            let (t, b) = (
                edge(f32::min, |p| p.1, f32::MAX),
                edge(f32::max, |p| p.1, f32::MIN),
            );
            let pad = half + 1.0;
            put(l - pad, t - pad, r + pad, b + pad, *colour, &|x, y| {
                let at = (x as f32 + 0.5, y as f32 + 0.5);
                let near = points
                    .windows(2)
                    .map(|s| distance(at, s[0], s[1]))
                    .fold(f32::MAX, f32::min);
                coverage(half - near)
            });
        }
    }
}

/// How much of a pixel a rounded rectangle covers, 0 to 255.
fn cover(&[l, t, w, h, r]: &[f32; 5], x: i32, y: i32) -> u32 {
    let r = r.min(w / 2.0).min(h / 2.0);
    let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
    // Distance to the edge, from the rectangle's middle.
    let dx = (x - l - w / 2.0).abs() - (w / 2.0 - r);
    let dy = (y - t - h / 2.0).abs() - (h / 2.0 - r);
    let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0);
    coverage(r - outside)
}

/// From how far inside an edge a pixel's middle is.
fn coverage(inside: f32) -> u32 {
    ((inside + 0.5).clamp(0.0, 1.0) * 255.0).round() as u32
}

fn distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// `colour` (0xRRGGBB) at `coverage` of 255, as premultiplied ARGB.
fn tint(coverage: u32, colour: u32) -> u32 {
    let part = |shift: u32| (((colour >> shift) & 0xff) * coverage + 127) / 255;
    (coverage << 24) | (part(16) << 16) | (part(8) << 8) | part(0)
}

/// One premultiplied pixel over another.
fn over(top: u32, under: u32) -> u32 {
    let rest = 255 - (top >> 24);
    let part = |shift: u32| {
        let v = ((top >> shift) & 0xff) + (((under >> shift) & 0xff) * rest + 127) / 255;
        v.min(255) << shift
    };
    part(24) | part(16) | part(8) | part(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_is_premultiplied() {
        assert_eq!(tint(255, 0xf7cd45), 0xfff7_cd45);
        assert_eq!(tint(0, 0xf7cd45), 0);
        assert_eq!(tint(128, 0xffffff), 0x8080_8080);
    }

    #[test]
    fn over_keeps_what_shows_through() {
        assert_eq!(over(0xff11_2233, 0xffff_ffff), 0xff11_2233);
        assert_eq!(over(0, 0xff11_2233), 0xff11_2233);
        assert_eq!(over(tint(128, 0xffffff), 0xff00_0000), 0xff80_8080);
    }

    #[test]
    fn corners_are_round_and_the_middle_full() {
        let r = [0.0, 0.0, 20.0, 20.0, 6.0];
        assert_eq!(cover(&r, 10, 10), 255);
        assert_eq!(cover(&r, 0, 10), 255);
        assert_eq!(cover(&r, 0, 0), 0);
        assert_eq!(cover(&r, 25, 10), 0);
    }

    #[test]
    fn long_names_are_cut() {
        let c = Canvas::new(12, true);
        let t = c.fit(Font::Text, "A very long device name indeed", 80);
        assert!(t.ends_with('…') && c.width(Font::Text, &t) <= 80, "{t}");
        assert_eq!(c.fit(Font::Text, "Short", 80), "Short");
    }
}
