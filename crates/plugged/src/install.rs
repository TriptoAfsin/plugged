// SPDX-License-Identifier: AGPL-3.0-or-later

//! Install an update from inside Plugged (F60): when the user presses
//! Install in Settings › Updates, or by itself once a check finds one while
//! "Install updates automatically" is on (the default). Download the
//! release's file for this computer from GitHub, check it against the
//! release's `SHA256SUMS.txt`, and keep it ready. It goes in when Plugged
//! quits (Restart now quits and opens the new version), so nothing is
//! replaced while Plugged runs.
//!
//! - Windows, installed with the setup program: the new setup runs silently
//!   over the old version, after Windows' administrator prompt (Plugged is
//!   in Program Files). Plugged itself never runs elevated: the setup asks.
//! - Windows, the portable zip: the new zip's files are copied over the old
//!   ones in that folder. Only where Plugged can write.
//! - macOS: the new `Plugged.app` from the release's disk image replaces the
//!   running one where it is (usually /Applications).
//! - Linux, the AppImage: the new AppImage takes the old file's place (and
//!   name), when Plugged can write to its folder.
//!
//! Elsewhere [`supported`] is `None`: Scoop and Homebrew offer their update
//! command, the .deb, .rpm and tarball the release page, and the Microsoft
//! Store and Flatpak update Plugged themselves (`update::Channel`).
//!
//! Nothing here touches hardware (AGENTS.md §1): it reads and writes only
//! the user's own download folder (`download_dir`) and, after Plugged has
//! quit, Plugged's own files. Downloads go through the system's `curl`, as
//! the update check does.

use plugged_core::{i18n::tr, msg};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Where a release's files are downloaded from.
const DOWNLOADS: &str = "https://github.com/TriptoAfsin/plugged/releases/download";
/// Larger than any Plugged download will be; curl stops past it.
const MAX_DOWNLOAD: &str = "524288000";

/// How this copy of Plugged can install an update, when it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    /// Windows: run the release's setup program silently.
    WindowsSetup { exe: PathBuf },
    /// Windows, the portable zip: copy the new files over this folder.
    WindowsPortable { exe: PathBuf, dir: PathBuf },
    /// macOS: replace this `.app` bundle with the release's.
    MacBundle { app: PathBuf },
    /// Linux: replace this AppImage file with the release's.
    AppImage { file: PathBuf },
}

impl Method {
    /// What "Install updates automatically" does here, for its row.
    pub fn hint(&self) -> &'static str {
        match self {
            Method::WindowsSetup { .. } => tr("setup-hint"),
            Method::WindowsPortable { .. } => tr("portable-hint"),
            Method::MacBundle { .. } | Method::AppImage { .. } => tr("install-hint"),
        }
    }
}

/// An update downloaded, checked and ready to go in when Plugged quits.
#[derive(Debug, Clone)]
pub struct Staged {
    method: Method,
    /// The setup program, the unpacked `Plugged` folder (portable), the
    /// unpacked `Plugged.app` or the new AppImage.
    payload: PathBuf,
    /// The download's checksum (lower case), for the helper to check the
    /// file it installs: it runs later, when Plugged quits.
    sha256: String,
}

/// The staged update, and whether to open Plugged again after installing it.
static STAGED: Mutex<Option<(Staged, bool)>> = Mutex::new(None);

/// How this copy of Plugged can update itself, or `None` when it can't.
/// Worked out once: the view asks on every frame.
pub fn supported() -> Option<Method> {
    static METHOD: std::sync::OnceLock<Option<Method>> = std::sync::OnceLock::new();
    METHOD
        .get_or_init(|| {
            if crate::update::Channel::current() != crate::update::Channel::Download {
                return None;
            }
            if cfg!(target_os = "linux") {
                // The AppImage runtime names its own file; anything else
                // (.deb, .rpm, tarball) is the package manager's or the user's.
                return appimage_method(&PathBuf::from(std::env::var_os("APPIMAGE")?));
            }
            let exe = std::env::current_exe().ok()?;
            method_for(&std::fs::canonicalize(&exe).unwrap_or(exe))
        })
        .clone()
}

fn method_for(exe: &Path) -> Option<Method> {
    if cfg!(windows) {
        let dir = strip_verbatim(exe.parent()?);
        let exe = dir.join(exe.file_name()?);
        // Installed by the setup program (Inno Setup's uninstaller beside it).
        if dir.join("unins000.exe").is_file() {
            return Some(Method::WindowsSetup { exe });
        }
        // The portable zip's layout (a build in target\ has neither file, so
        // it never overwrites itself). Its files are replaced in place, so
        // Plugged must be able to write in its folder.
        if dir.join("bin").join("plugged.exe").is_file() && dir.join("LICENSE.txt").is_file() {
            return writable(&dir).then_some(Method::WindowsPortable { exe, dir });
        }
        None
    } else if cfg!(target_os = "macos") {
        // …/Plugged.app/Contents/MacOS/plugged
        let app = exe.parent()?.parent()?.parent()?;
        if app.extension().is_none_or(|e| e != "app") {
            return None;
        }
        // The bundle is swapped inside its folder: that needs write access
        // (an admin account has it for /Applications; a standard one may not).
        writable(app.parent()?).then(|| Method::MacBundle {
            app: app.to_path_buf(),
        })
    } else {
        None
    }
}

/// `\\?\C:\…` (what canonicalize gives on Windows) as `C:\…`, which
/// PowerShell, robocopy and Start-Process all take.
fn strip_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => p.to_path_buf(),
    }
}

/// Linux: the AppImage at `file`, when the new one can take its place.
fn appimage_method(file: &Path) -> Option<Method> {
    let name = file.file_name()?.to_string_lossy().to_lowercase();
    if !name.ends_with(".appimage") || !file.is_file() {
        return None;
    }
    writable(file.parent()?).then(|| Method::AppImage {
        file: file.to_path_buf(),
    })
}

/// Whether Plugged can make and remove a file in `dir`.
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".plugged-update-probe");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The release file for this computer.
pub fn asset_name(version: &str, method: &Method) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    match method {
        Method::WindowsSetup { .. } => format!("Plugged_{version}_x64_setup.exe"),
        Method::WindowsPortable { .. } => format!("Plugged_{version}_x64_portable.zip"),
        Method::MacBundle { .. } => format!("Plugged_{version}_{arch}.dmg"),
        Method::AppImage { .. } => format!("Plugged_{version}_{arch}.AppImage"),
    }
}

/// The checksum for `name` in a `SHA256SUMS.txt` (`<hex>  <name>` per line,
/// `*<name>` in binary mode).
pub fn checksum_for<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then_some(hash)
    })
}

/// A version as Plugged's tags carry it, safe in a URL and a file name.
fn safe_version(v: &str) -> bool {
    v.starts_with(|c: char| c.is_ascii_digit())
        && v.len() <= 40
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c))
}

/// Download, check and unpack `version`. Blocks for as long as the download
/// takes: call it off the UI thread. On success the update is staged and
/// goes in when Plugged quits.
pub fn download(version: &str, method: &Method) -> Result<Staged, String> {
    if !safe_version(version) {
        return Err(tr("bad-version").into());
    }
    let dir = fresh_private_dir(&download_dir()).map_err(|_| tr("download-folder"))?;
    let name = asset_name(version, method);
    let base = format!("{DOWNLOADS}/v{version}");

    let sums_path = dir.join("SHA256SUMS.txt");
    fetch(&format!("{base}/SHA256SUMS.txt"), &sums_path)?;
    let sums = std::fs::read_to_string(&sums_path).map_err(|_| tr("checksum-read").to_string())?;
    let want = checksum_for(&sums, &name)
        .ok_or_else(|| msg!("checksum-missing", name = &name))?
        .to_ascii_lowercase();

    let file = dir.join(&name);
    fetch(&format!("{base}/{name}"), &file)?;
    if sha256_file(&file)? != want {
        let _ = std::fs::remove_file(&file);
        return Err(tr("checksum-failed").into());
    }

    let payload = match method {
        // The helpers check these two against `sha256` again.
        Method::WindowsSetup { .. } => file,
        Method::WindowsPortable { .. } => unpack_zip(&file, &dir)?,
        Method::MacBundle { .. } => unpack_dmg(&file, &dir)?,
        Method::AppImage { .. } => {
            make_executable(&file)?;
            file
        }
    };
    let staged = Staged {
        method: method.clone(),
        payload,
        sha256: want,
    };
    if let Ok(mut s) = STAGED.lock() {
        *s = Some((staged.clone(), false));
    }
    Ok(staged)
}

/// Where updates are downloaded: a folder of the user's own. Linux's temp
/// folder is shared by every user, so there it's the cache folder; the
/// others have a temp folder per user.
fn download_dir() -> PathBuf {
    if cfg!(target_os = "linux") {
        // A relative XDG_CACHE_HOME is to be ignored (the XDG spec).
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join(".cache"))
                    .filter(|p| p.is_absolute())
            });
        if let Some(cache) = cache {
            return cache.join("plugged").join("update");
        }
    }
    std::env::temp_dir().join("plugged-update")
}

/// `dir`, empty and just made by this user, closed to others. An error when
/// something is there that can't be removed: a folder another user made is
/// never used, because they could swap the files in it.
fn fresh_private_dir(dir: &Path) -> std::io::Result<PathBuf> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent)?;
    }
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut make = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    // Not recursive: this fails if somebody made it in the meantime.
    make.create(dir)?;
    Ok(dir.to_path_buf())
}

/// Open the new version once it's installed (Restart now), rather than only
/// installing it when Plugged quits.
pub fn relaunch_after_install() {
    if let Ok(mut s) = STAGED.lock()
        && let Some((_, relaunch)) = s.as_mut()
    {
        *relaunch = true;
    }
}

/// The live stats go on alone after this (monitor.rs).
#[cfg(windows)]
static TO_TRAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// If an update waits to go in, have its installer start Plugged again, in
/// the tray. Returns whether one does.
#[cfg(windows)]
pub fn to_tray_after_install() -> bool {
    let staged = STAGED.lock().is_ok_and(|s| s.is_some());
    TO_TRAY.store(staged, std::sync::atomic::Ordering::Relaxed);
    staged
}

/// Whether the installer was to start Plugged again for the live stats.
#[cfg(windows)]
pub fn goes_to_tray() -> bool {
    TO_TRAY.load(std::sync::atomic::Ordering::Relaxed)
}

/// Plugged is quitting: start installing the staged update, if there is one.
/// A helper waits for this process to end, installs, and opens Plugged again
/// when Restart now asked for it.
pub fn install_staged() -> std::io::Result<()> {
    let Some((staged, relaunch)) = STAGED.lock().ok().and_then(|mut s| s.take()) else {
        return Ok(());
    };
    spawn_installer(&staged, relaunch)
}

fn fetch(url: &str, to: &Path) -> Result<(), String> {
    let mut cmd = std::process::Command::new(crate::update::curl());
    cmd.args([
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--max-time",
        "900",
        "--max-filesize",
        MAX_DOWNLOAD,
        "-H",
        "User-Agent: Plugged",
        "--output",
    ])
    .arg(to)
    .arg(url);
    no_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|_| tr("download-no-curl").to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(tr("download-failed").into())
    }
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|_| tr("download-read").to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|_| tr("download-read").to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// The portable zip: unpack it into `dir` with Windows' own `tar.exe` (in
/// Windows 10 1803 and later, like curl) and return its `Plugged` folder.
/// bsdtar refuses entries that would land outside `dir`.
fn unpack_zip(zip: &Path, dir: &Path) -> Result<PathBuf, String> {
    let out = dir.join("unpacked");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).map_err(|_| tr("update-folder"))?;
    let tar = std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join("tar.exe"))
        .filter(|p| p.is_file())
        .ok_or_else(|| tr("update-no-tar").to_string())?;
    let mut cmd = std::process::Command::new(tar);
    cmd.arg("-xf").arg(zip).arg("-C").arg(&out);
    no_window(&mut cmd);
    let ok = cmd.status().is_ok_and(|s| s.success());
    let _ = std::fs::remove_file(zip);
    let app = out.join("Plugged");
    if ok && app.join("plugged.exe").is_file() {
        Ok(app)
    } else {
        Err(tr("unpack-failed").into())
    }
}

/// The AppImage: make the download runnable.
fn make_executable(file: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755))
            .map_err(|_| tr("make-runnable").to_string())
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        Ok(())
    }
}

/// macOS: copy `Plugged.app` out of the disk image into `dir`.
fn unpack_dmg(dmg: &Path, dir: &Path) -> Result<PathBuf, String> {
    let mount = dir.join("mnt");
    let _ = std::fs::create_dir_all(&mount);
    let ok = std::process::Command::new("/usr/bin/hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-quiet"])
        .arg("-mountpoint")
        .arg(&mount)
        .arg(dmg)
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        return Err(tr("dmg-open").into());
    }
    let app = dir.join("Plugged.app");
    let copied = std::process::Command::new("/usr/bin/ditto")
        .arg(mount.join("Plugged.app"))
        .arg(&app)
        .status()
        .is_ok_and(|s| s.success());
    let _ = std::process::Command::new("/usr/bin/hdiutil")
        .args(["detach", "-quiet"])
        .arg(&mount)
        .status();
    let _ = std::fs::remove_file(dmg);
    if copied && app.join("Contents").is_dir() {
        Ok(app)
    } else {
        Err(tr("dmg-copy").into())
    }
}

/// Windows setup helper: wait for Plugged to close, run the setup silently
/// (it asks for administrator permission; Plugged never does), open Plugged
/// again if asked, as the user (this helper isn't elevated). It holds the
/// file open, so nothing can write to it or swap it, checks it again and only
/// then runs it: the setup gets administrator rights. Paths come in as
/// environment variables, so nothing needs quoting.
const SETUP_HELPER: &str = "$p = Get-Process -Id $env:PLUGGED_PID -ErrorAction SilentlyContinue; \
if ($p) { $p.WaitForExit(60000) | Out-Null }; \
try { \
$f = [IO.File]::Open($env:PLUGGED_SETUP, 'Open', 'Read', 'Read'); \
$h = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($f)).Replace('-', ''); \
if ($h -eq $env:PLUGGED_SHA256) { Start-Process -FilePath $env:PLUGGED_SETUP -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/NOCANCEL' -Wait } \
} catch { } finally { if ($f) { $f.Close() } }; \
Remove-Item -LiteralPath $env:PLUGGED_SETUP -ErrorAction SilentlyContinue; \
if ($env:PLUGGED_RELAUNCH -eq '1') { Start-Process -FilePath $env:PLUGGED_EXE } \
elseif ($env:PLUGGED_RELAUNCH -eq 'tray') { Start-Process -FilePath $env:PLUGGED_EXE -ArgumentList '--tray' }";

/// Windows portable helper: wait for Plugged to close, copy the new files
/// over the old ones, open Plugged again if asked. robocopy retries a file
/// that is still in use (`bin\plugged.exe` in an open terminal); /E adds and
/// replaces but never deletes; /IS /IT replace a file even when its size
/// and time match the old one's.
const PORTABLE_HELPER: &str = "$p = Get-Process -Id $env:PLUGGED_PID -ErrorAction SilentlyContinue; \
if ($p) { $p.WaitForExit(60000) | Out-Null }; \
& (Join-Path $env:SystemRoot 'System32\\robocopy.exe') $env:PLUGGED_NEW $env:PLUGGED_DIR /E /IS /IT /R:30 /W:1 /NFL /NDL /NJH /NJS /NP | Out-Null; \
if ($LASTEXITCODE -lt 8) { Remove-Item -LiteralPath $env:PLUGGED_NEW -Recurse -Force -ErrorAction SilentlyContinue }; \
if ($env:PLUGGED_RELAUNCH -eq '1') { Start-Process -FilePath $env:PLUGGED_EXE } \
elseif ($env:PLUGGED_RELAUNCH -eq 'tray') { Start-Process -FilePath $env:PLUGGED_EXE -ArgumentList '--tray' }";

/// AppImage helper: wait for Plugged to close, copy the new AppImage next to
/// the old one, check that copy, and rename it into its place (so the old
/// file is never half replaced), then open it if asked. Arguments: pid, new
/// file, installed file, relaunch, SHA-256.
const APPIMAGE_HELPER: &str = r#"pid=$1; new=$2; file=$3; relaunch=$4; sha=$5
while kill -0 "$pid" 2>/dev/null; do sleep 0.2; done
next="$file.plugged-update"
rm -f "$next"
if cp "$new" "$next" && [ "$(sha256sum < "$next" | cut -d' ' -f1)" = "$sha" ] && chmod 755 "$next" && mv -f "$next" "$file"; then rm -f "$new"; else rm -f "$next"; exit 1; fi
[ "$relaunch" = 1 ] && setsid "$file" >/dev/null 2>&1 < /dev/null &
exit 0"#;

/// macOS helper: wait for Plugged to close, put the new bundle in the old
/// one's place (the old one is moved aside first and put back if that
/// fails), then open it if asked. Arguments: pid, new bundle, installed
/// bundle, relaunch.
const MAC_HELPER: &str = r#"pid=$1; new=$2; app=$3; relaunch=$4
while kill -0 "$pid" 2>/dev/null; do sleep 0.2; done
dir=$(dirname "$app"); next="$dir/.Plugged-update.app"; old="$dir/.Plugged-old.app"
rm -rf "$next" "$old"
/usr/bin/ditto "$new" "$next" || exit 1
/usr/bin/xattr -cr "$next" 2>/dev/null
if mv "$app" "$old"; then
  if mv "$next" "$app"; then rm -rf "$old"; else mv "$old" "$app"; rm -rf "$next"; exit 1; fi
else
  rm -rf "$next"; exit 1
fi
rm -rf "$new"
[ "$relaunch" = 1 ] && /usr/bin/open "$app"
exit 0"#;

fn spawn_installer(staged: &Staged, relaunch: bool) -> std::io::Result<()> {
    let pid = std::process::id().to_string();
    #[cfg(windows)]
    let to_tray = goes_to_tray();
    #[cfg(not(windows))]
    let to_tray = false;
    let relaunch = match (relaunch, to_tray) {
        (true, _) => "1",
        (false, true) => "tray",
        (false, false) => "0",
    };
    let sh = |script: &str, target: &Path| {
        std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .arg("plugged-update")
            .arg(&pid)
            .arg(&staged.payload)
            .arg(target)
            .arg(relaunch)
            .arg(&staged.sha256)
            .spawn()
            .map(|_| ())
    };
    match &staged.method {
        Method::WindowsSetup { exe } => {
            let mut cmd = powershell(SETUP_HELPER);
            cmd.env("PLUGGED_PID", &pid)
                .env("PLUGGED_SETUP", &staged.payload)
                .env("PLUGGED_SHA256", &staged.sha256)
                .env("PLUGGED_EXE", exe)
                .env("PLUGGED_RELAUNCH", relaunch);
            cmd.spawn().map(|_| ())
        }
        Method::WindowsPortable { exe, dir } => {
            let mut cmd = powershell(PORTABLE_HELPER);
            cmd.env("PLUGGED_PID", &pid)
                .env("PLUGGED_NEW", &staged.payload)
                .env("PLUGGED_DIR", dir)
                .env("PLUGGED_EXE", exe)
                .env("PLUGGED_RELAUNCH", relaunch);
            cmd.spawn().map(|_| ())
        }
        Method::MacBundle { app } => sh(MAC_HELPER, app),
        Method::AppImage { file } => sh(APPIMAGE_HELPER, file),
    }
}

/// Windows PowerShell, by full path, running `script` hidden.
fn powershell(script: &str) -> std::process::Command {
    let exe = std::env::var_os("SystemRoot")
        .map(|r| {
            PathBuf::from(r)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe")
        })
        .unwrap_or_else(|| "powershell.exe".into());
    let mut cmd = std::process::Command::new(exe);
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-Command",
        script,
    ]);
    no_window(&mut cmd);
    cmd
}

#[cfg_attr(not(windows), allow(unused_variables))]
fn no_window(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn checksums_are_found_by_file_name() {
        let a = "a".repeat(64);
        let b = "B".repeat(64);
        let sums = format!(
            "{a}  Plugged_0.9.0_x64_setup.exe\n{b} *Plugged_0.9.0_aarch64.dmg\nshort  Plugged_0.9.0_x86_64.dmg\n"
        );
        assert_eq!(
            checksum_for(&sums, "Plugged_0.9.0_x64_setup.exe"),
            Some(a.as_str())
        );
        assert_eq!(
            checksum_for(&sums, "Plugged_0.9.0_aarch64.dmg"),
            Some(b.as_str())
        );
        // Not a SHA-256: refused.
        assert_eq!(checksum_for(&sums, "Plugged_0.9.0_x86_64.dmg"), None);
        assert_eq!(checksum_for(&sums, "Plugged_0.9.0_x64_portable.zip"), None);
    }

    #[test]
    fn asset_names_match_the_release() {
        let setup = Method::WindowsSetup {
            exe: "plugged.exe".into(),
        };
        assert_eq!(asset_name("0.9.0", &setup), "Plugged_0.9.0_x64_setup.exe");
        let portable = Method::WindowsPortable {
            exe: "plugged.exe".into(),
            dir: ".".into(),
        };
        assert_eq!(
            asset_name("0.9.0", &portable),
            "Plugged_0.9.0_x64_portable.zip"
        );
        let mac = Method::MacBundle {
            app: "/Applications/Plugged.app".into(),
        };
        assert!(asset_name("0.9.0", &mac).ends_with(".dmg"));
        let appimage = Method::AppImage {
            file: "Plugged.AppImage".into(),
        };
        assert!(asset_name("0.9.0", &appimage).ends_with(".AppImage"));
    }

    #[test]
    fn odd_versions_are_refused() {
        assert!(safe_version("0.9.0"));
        assert!(safe_version("1.0.0-beta.1"));
        assert!(!safe_version("../../evil"));
        assert!(!safe_version("v0.9.0"));
        assert!(!safe_version("0.9.0/x"));
        assert!(download("../x", &Method::AppImage { file: "x".into() }).is_err());
    }

    #[test]
    fn sha256_of_a_file() {
        let dir = std::env::temp_dir().join(format!("plugged-sha-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(
            sha256_file(&f).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_an_appimage_replaces_itself() {
        let dir = std::env::temp_dir().join(format!("plugged-appimage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Plugged_0.9.0_x86_64.AppImage");
        assert_eq!(appimage_method(&file), None);
        std::fs::write(&file, b"").unwrap();
        assert_eq!(
            appimage_method(&file),
            Some(Method::AppImage { file: file.clone() })
        );
        let other = dir.join("plugged");
        std::fs::write(&other, b"").unwrap();
        assert_eq!(appimage_method(&other), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn installed_and_portable_copies_update_themselves() {
        let dir = std::env::temp_dir().join(format!("plugged-portable-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        let exe = dir.join("plugged.exe");
        // A bare plugged.exe (a build in target\): left alone.
        assert_eq!(method_for(&exe), None);
        // The portable zip's layout.
        std::fs::write(dir.join("bin").join("plugged.exe"), b"").unwrap();
        std::fs::write(dir.join("LICENSE.txt"), b"").unwrap();
        assert_eq!(
            method_for(&exe),
            Some(Method::WindowsPortable {
                exe: exe.clone(),
                dir: dir.clone()
            })
        );
        // The setup's uninstaller beside it: installed.
        std::fs::write(dir.join("unins000.exe"), b"").unwrap();
        assert_eq!(
            method_for(&exe),
            Some(Method::WindowsSetup { exe: exe.clone() })
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_download_folder_is_new_and_private() {
        let base = std::env::temp_dir().join(format!("plugged-dir-{}", std::process::id()));
        let dir = base.join("plugged").join("update");
        fresh_private_dir(&dir).unwrap();
        std::fs::write(dir.join("old"), b"x").unwrap();
        fresh_private_dir(&dir).unwrap();
        assert!(!dir.join("old").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
            // A link somebody planted is removed, never followed.
            let theirs = base.join("theirs");
            std::fs::create_dir(&theirs).unwrap();
            std::fs::write(theirs.join("keep"), b"x").unwrap();
            std::fs::remove_dir_all(&dir).unwrap();
            std::os::unix::fs::symlink(&theirs, &dir).unwrap();
            if fresh_private_dir(&dir).is_ok() {
                assert!(!std::fs::symlink_metadata(&dir).unwrap().is_symlink());
            }
            assert!(theirs.join("keep").exists());
        }
        // Something in the way that isn't a folder to empty.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::write(&dir, b"x").unwrap();
        assert!(fresh_private_dir(&dir).is_err() || dir.is_dir());
        if cfg!(target_os = "linux") {
            assert!(!download_dir().starts_with(std::env::temp_dir()));
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The setup helper with a stand-in for the setup program: it runs the
    /// file that was checked, and nothing that took its place.
    #[cfg(windows)]
    #[test]
    fn only_the_checked_setup_runs() {
        let dir = std::env::temp_dir().join(format!("plugged-setup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let setup = dir.join("setup.cmd");
        let ran = dir.join("ran.txt");
        let run = |sha: &str| {
            // A pid that can't exist: Plugged has quit. The exit code only
            // says how the clean-up went, so it isn't checked.
            powershell(SETUP_HELPER)
                .env("PLUGGED_PID", "999999999")
                .env("PLUGGED_SETUP", &setup)
                .env("PLUGGED_SHA256", sha)
                .env("PLUGGED_RELAUNCH", "0")
                .status()
                .unwrap();
        };
        // It also tries to change itself: held open, it can't.
        let script = "@echo off\r\necho x>>\"%~f0\" 2>nul && echo changed>\"%~dp0ran.txt\" || echo %1>\"%~dp0ran.txt\"\r\n";
        std::fs::write(&setup, script).unwrap();
        let sha = sha256_file(&setup).unwrap();
        run(&sha);
        assert_eq!(std::fs::read_to_string(&ran).unwrap().trim(), "/VERYSILENT");
        std::fs::remove_file(&ran).unwrap();
        // Swapped after the check.
        std::fs::write(&setup, format!("{script}rem swapped\r\n")).unwrap();
        run(&sha);
        assert!(!ran.exists());
        // Gone: nothing runs, nothing hangs.
        run(&sha);
        assert!(!ran.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_the_checked_appimage_is_installed() {
        let dir = std::env::temp_dir().join(format!("plugged-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (new, file) = (dir.join("new"), dir.join("It's Plugged.AppImage"));
        let run = |sha: &str| {
            std::process::Command::new("/bin/sh")
                // A pid that can't exist: Plugged has quit.
                .args(["-c", APPIMAGE_HELPER, "plugged-update", "999999999"])
                .args([&new, &file])
                .args(["0", sha])
                .status()
                .unwrap()
                .success()
        };
        std::fs::write(&file, b"old").unwrap();
        std::fs::write(&new, b"abc").unwrap();
        let sha = sha256_file(&new).unwrap();
        std::fs::write(&new, b"swapped").unwrap();
        assert!(!run(&sha));
        assert_eq!(std::fs::read(&file).unwrap(), b"old");
        std::fs::write(&new, b"abc").unwrap();
        assert!(run(&sha));
        assert_eq!(std::fs::read(&file).unwrap(), b"abc");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn verbatim_paths_lose_their_prefix() {
        assert_eq!(
            strip_verbatim(Path::new(r"\\?\C:\Tools\Plugged")),
            PathBuf::from(r"C:\Tools\Plugged")
        );
        assert_eq!(
            strip_verbatim(Path::new(r"C:\Tools\Plugged")),
            PathBuf::from(r"C:\Tools\Plugged")
        );
    }

    /// Downloads a real release's portable zip from GitHub and unpacks it.
    /// Run by hand: `cargo test -p plugged -- --ignored real_portable`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn a_real_portable_release_downloads_and_unpacks() {
        let method = Method::WindowsPortable {
            exe: "plugged.exe".into(),
            dir: ".".into(),
        };
        let staged = download("0.8.1", &method).unwrap();
        assert!(staged.payload.join("plugged.exe").is_file());
        assert!(staged.payload.join("bin").join("plugged.exe").is_file());
        STAGED.lock().unwrap().take();
        let _ = std::fs::remove_dir_all(download_dir());
    }
}
