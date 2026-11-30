# SPDX-License-Identifier: AGPL-3.0-or-later
"""Make the patched copy of gpui 0.2.2 that Plugged builds against.

Copies gpui-0.2.2 (from the cargo registry, or crates.io checked against its
SHA-256) into vendor/gpui-0.2.2 and applies Plugged's Windows patches. The
result is committed, so `cargo build` works straight from a clone; run this
again only to change the patches or after a gpui version bump. The patches
come from Kitab Reader (same author), where they were measured; Plugged's
numbers are in docs/perf.md.

  Frames   The vsync thread woke every window on every display refresh (60 to
           160 times a second) whether or not anything changed: 1.7 % of a
           core idle, 3.2 % minimised. Windows are now woken only when
           something changed or an animation waits for a frame. Same idea as
           zed#63182.
  Lean     2 swap-chain buffers instead of 3: less GPU memory per window.
           Off: PLUGGED_GPUI_FULL=1.
  Fonts    DirectWrite skips re-checking every installed font file at start-up
           (the not-found fallback still checks, so fonts installed later
           load). Off: PLUGGED_GPUI_FONT_UPDATE_CHECK=1.
  Fallback When Direct3D 11 can't start on the first adapter (an old GPU, a
           broken driver, some virtual machines and remote sessions), every
           other adapter is tried, then WARP (software Direct3D, part of
           Windows), instead of failing to open a window.
           PLUGGED_GPU=test-fallback goes straight to WARP, to test it.

gpui is Apache-2.0; its LICENSE file travels with the copy.
Run from the repository root: python tools/patch_gpui.py
"""
import glob
import hashlib
import os
import pathlib
import shutil
import sys
import tarfile
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEST = ROOT / "vendor" / "gpui-0.2.2"
GPUI_SHA256 = "979b45cfa6ec723b6f42330915a1b3769b930d02b2d505f9697f8ca602bee707"


def download_copy() -> pathlib.Path:
    data = urllib.request.urlopen("https://static.crates.io/crates/gpui/gpui-0.2.2.crate", timeout=120).read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != GPUI_SHA256:
        sys.exit(f"gpui-0.2.2.crate has SHA-256 {digest}, expected {GPUI_SHA256}")
    out = pathlib.Path(tempfile.mkdtemp(prefix="plugged-gpui-"))
    crate = out / "gpui-0.2.2.crate"
    crate.write_bytes(data)
    with tarfile.open(crate, "r:gz") as tar:
        tar.extractall(out, filter="data")
    return out / "gpui-0.2.2"


def registry_copy() -> pathlib.Path:
    home = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
    hits = glob.glob(str(home / "registry" / "src" / "*" / "gpui-0.2.2"))
    if not hits:
        print("gpui-0.2.2 isn't in the cargo registry; downloading it from crates.io")
        return download_copy()
    return pathlib.Path(hits[0])


def edit(rel: str, pairs: list[tuple[str, str]]) -> None:
    p = DEST / rel
    s = p.read_text(encoding="utf8")
    for old, new in pairs:
        if old not in s:
            sys.exit(f"{rel}: patch anchor not found (gpui changed?): {old[:80]!r}")
        s = s.replace(old, new, 1)
    p.write_text(s, encoding="utf8", newline="\n")


def main() -> None:
    src = registry_copy()
    if DEST.exists():
        shutil.rmtree(DEST)
    shutil.copytree(src, DEST, ignore=shutil.ignore_patterns("examples", "docs", "tests", ".cargo-ok", ".cargo_vcs_info.json"))
    # Fonts: the start-up system font collection skips the per-file check.
    edit("src/platform/windows/direct_write.rs", [(
        """                .GetSystemFontCollection(false, &mut result, true)?;""",
        """                // Plugged patch (tools/patch_gpui.py): checkForUpdates = true
                // re-reads every system font file on each launch. The not-found
                // fallback below still checks.
                .GetSystemFontCollection(
                    false,
                    &mut result,
                    std::env::var_os("PLUGGED_GPUI_FONT_UPDATE_CHECK").is_some(),
                )?;""",
    )])

    # Lean: 2 swap-chain buffers instead of 3.
    p = DEST / "src/platform/windows/directx_renderer.rs"
    s = p.read_text(encoding="utf8")
    if s.count("BUFFER_COUNT as u32") != 3:
        sys.exit("directx_renderer.rs: expected 3 uses of BUFFER_COUNT as u32")
    s = s.replace("BUFFER_COUNT as u32", "plugged_buffer_count()")
    s += """

/// Plugged patch (tools/patch_gpui.py): one back buffer fewer, for less GPU
/// memory. PLUGGED_GPUI_FULL=1 keeps gpui's three.
fn plugged_buffer_count() -> u32 {
    if std::env::var_os("PLUGGED_GPUI_FULL").is_none() {
        2
    } else {
        BUFFER_COUNT as u32
    }
}
"""
    p.write_text(s, encoding="utf8", newline="\n")

    # Fallback: try every adapter, then WARP.
    edit("src/platform/windows/directx_devices.rs", [
        ("""        let adapter =
            get_adapter(&dxgi_factory, debug_layer_available).context("Getting DXGI adapter")?;
        let (device, device_context) = {
            let mut context: Option<ID3D11DeviceContext> = None;
            let mut feature_level = D3D_FEATURE_LEVEL::default();
            let device = get_device(
                &adapter,
                Some(&mut context),
                Some(&mut feature_level),
                debug_layer_available,
            )
            .context("Creating Direct3D device")?;
            match feature_level {""",
         """        let first = get_adapter(&dxgi_factory, debug_layer_available)
            .context("Getting DXGI adapter")
            .log_err();
        let (adapter, device, context, feature_level) =
            plugged_open_device(&dxgi_factory, first, debug_layer_available)?;
        let (device, device_context) = {
            match feature_level {"""),
        ("""            (device, context.unwrap())
        };""",
         """            (device, context)
        };"""),
        ("""#[inline]
fn check_debug_layer_available() -> bool {""",
         """/// Plugged patch (tools/patch_gpui.py): Direct3D 11 on the first adapter
/// that can run it: the chosen one, then every other, then WARP (software,
/// always present), instead of failing to open a window.
fn plugged_open_device(
    factory: &IDXGIFactory6,
    first: Option<IDXGIAdapter1>,
    debug_layer_available: bool,
) -> Result<(IDXGIAdapter1, ID3D11Device, ID3D11DeviceContext, D3D_FEATURE_LEVEL)> {
    let skip_hardware = std::env::var("PLUGGED_GPU").is_ok_and(|v| v == "test-fallback");
    // Adapters are told apart by LUID: each enumeration returns new objects.
    let mut tried: Vec<(u32, i32)> = Vec::new();
    let mut candidates: Vec<IDXGIAdapter1> = Vec::new();
    if !skip_hardware {
        candidates.extend(first);
        for i in 0..16 {
            match unsafe { factory.EnumAdapters(i) }.and_then(|a| a.cast::<IDXGIAdapter1>()) {
                Ok(a) => candidates.push(a),
                Err(_) => break,
            }
        }
    }
    if let Ok(warp) = unsafe { factory.EnumWarpAdapter::<IDXGIAdapter1>() } {
        candidates.push(warp);
    }
    let mut last = anyhow::anyhow!("No graphics adapter");
    for adapter in candidates {
        let desc = unsafe { adapter.GetDesc1() }.unwrap_or_default();
        let luid = (desc.AdapterLuid.LowPart, desc.AdapterLuid.HighPart);
        if tried.contains(&luid) {
            continue;
        }
        tried.push(luid);
        let name = String::from_utf16_lossy(&desc.Description)
            .trim_matches(char::from(0))
            .to_string();
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut feature_level = D3D_FEATURE_LEVEL::default();
        match get_device(
            &adapter,
            Some(&mut context),
            Some(&mut feature_level),
            debug_layer_available,
        ) {
            Ok(device) => {
                if let Some(context) = context {
                    if tried.len() > 1 {
                        log::warn!("Using GPU {name} after the first one failed");
                    }
                    return Ok((adapter, device, context, feature_level));
                }
            }
            Err(e) => {
                log::warn!("Direct3D 11 failed on {name}: {e:#}");
                last = e;
            }
        }
    }
    Err(last.context("Creating Direct3D device"))
}

#[inline]
fn check_debug_layer_available() -> bool {"""),
    ])

    # Frames on demand.
    edit("src/window.rs", [
        ("""struct WindowInvalidatorInner {""",
         """/// Plugged patch (tools/patch_gpui.py): a window changed or waits for a
/// frame; the vsync thread wakes windows only while this is set.
pub(crate) static PLUGGED_FRAME_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
/// The vsync thread, woken when a frame is wanted while it rests.
pub(crate) static PLUGGED_VSYNC_THREAD: std::sync::OnceLock<std::thread::Thread> =
    std::sync::OnceLock::new();

/// Plugged patch: ask the vsync thread for a frame.
pub(crate) fn plugged_want_frame() {
    if !PLUGGED_FRAME_WANTED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        if let Some(t) = PLUGGED_VSYNC_THREAD.get() {
            t.unpark();
        }
    }
}

struct WindowInvalidatorInner {"""),
        ("""        if inner.draw_phase == DrawPhase::None {
            inner.dirty = true;
            cx.push_effect(Effect::Notify { emitter: entity });""",
         """        if inner.draw_phase == DrawPhase::None {
            inner.dirty = true;
            plugged_want_frame();
            cx.push_effect(Effect::Notify { emitter: entity });"""),
        ("""    pub fn set_dirty(&self, dirty: bool) {
        self.inner.borrow_mut().dirty = dirty
    }""",
         """    pub fn set_dirty(&self, dirty: bool) {
        if dirty {
            plugged_want_frame();
        }
        self.inner.borrow_mut().dirty = dirty
    }"""),
        ("""    pub fn on_next_frame(&self, callback: impl FnOnce(&mut Window, &mut App) + 'static) {
        RefCell::borrow_mut(&self.next_frame_callbacks).push(Box::new(callback));""",
         """    pub fn on_next_frame(&self, callback: impl FnOnce(&mut Window, &mut App) + 'static) {
        plugged_want_frame();
        RefCell::borrow_mut(&self.next_frame_callbacks).push(Box::new(callback));"""),
        ("""                let needs_present = request_frame_options.require_presentation
                    || needs_present.get()
                    || (active.get()
                        && last_input_timestamp.get().elapsed() < Duration::from_secs(1));""",
         """                let needs_present = request_frame_options.require_presentation
                    || needs_present.get()
                    || (active.get()
                        && last_input_timestamp.get().elapsed() < Duration::from_secs(1));
                // Plugged patch: presents still to come need frames too.
                if needs_present {
                    plugged_want_frame();
                }"""),
    ])
    edit("src/platform/windows/platform.rs", [
        ("""                let vsync_provider = VSyncProvider::new();
                loop {
                    vsync_provider.wait_for_vsync();""",
         """                let vsync_provider = VSyncProvider::new();
                let _ = crate::window::PLUGGED_VSYNC_THREAD.set(std::thread::current());
                loop {
                    // Plugged patch: rest until a frame is wanted (looking a
                    // few times a second meanwhile).
                    if !crate::window::PLUGGED_FRAME_WANTED.load(std::sync::atomic::Ordering::Acquire) {
                        std::thread::park_timeout(std::time::Duration::from_millis(250));
                    }
                    vsync_provider.wait_for_vsync();"""),
        ("""                    for hwnd in all_windows.read().iter() {
                        unsafe {
                            let _ = RedrawWindow(Some(hwnd.as_raw()), None, None, RDW_INVALIDATE);
                        }
                    }""",
         """                    if !crate::window::PLUGGED_FRAME_WANTED
                        .swap(false, std::sync::atomic::Ordering::AcqRel)
                    {
                        continue;
                    }
                    for hwnd in all_windows.read().iter() {
                        unsafe {
                            let _ = RedrawWindow(Some(hwnd.as_raw()), None, None, RDW_INVALIDATE);
                        }
                    }"""),
    ])
    # The window is marked painted before its frame is drawn: a repaint asked
    # for while a slow frame draws must not be wiped out by a late ValidateRect.
    edit("src/platform/windows/events.rs", [
        ("""        let mut request_frame = self.state.borrow_mut().callbacks.request_frame.take()?;
        request_frame(RequestFrameOptions {
            require_presentation: false,
            force_render,
        });
        self.state.borrow_mut().callbacks.request_frame = Some(request_frame);
        unsafe { ValidateRect(Some(handle), None).ok().log_err() };
        Some(0)""",
         """        let mut request_frame = self.state.borrow_mut().callbacks.request_frame.take()?;
        // Plugged patch: painted first, so a repaint asked for meanwhile stands.
        unsafe { ValidateRect(Some(handle), None).ok().log_err() };
        request_frame(RequestFrameOptions {
            require_presentation: false,
            force_render,
        });
        self.state.borrow_mut().callbacks.request_frame = Some(request_frame);
        Some(0)"""),
    ])
    print(f"patched gpui in {DEST.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
