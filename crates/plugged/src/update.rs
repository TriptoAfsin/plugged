// SPDX-License-Identifier: AGPL-3.0-or-later

//! The update check (F60, PRIVACY.md): at most once a day, and only while
//! About › "Check for updates once a day" is on, ask for the latest
//! release's number and notes in three places at once, and the newest answer
//! wins, so any one of them being down, busy or behind doesn't matter:
//!
//! - Plugged's website, `plugged.t21.dev/latest.json` (built from the
//!   release and its CHANGELOG.md section; no request limit);
//! - GitHub's API (limits requests per address);
//! - where github.com's latest-release page redirects to (no limit, never
//!   behind, but only the number).
//!
//! The requests carry nothing about the user or their devices. Plugged never
//! downloads or installs anything (AGENTS.md §2 rule 11): Download opens the
//! release page in the browser, and Scoop and Homebrew copies offer their
//! update command to copy. The Microsoft Store and Flatpak update Plugged
//! themselves, so those copies never ask.
//!
//! The requests go through the system's `curl` (Windows 10 1803 and later,
//! macOS and Linux) rather than an HTTP and TLS stack in the app: no size
//! cost, and the system's own certificate store. Nothing here touches
//! hardware.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// The running version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The project on GitHub.
pub const REPO: &str = "https://github.com/TriptoAfsin/plugged";
/// The latest release's page, where Download goes.
pub const RELEASES_PAGE: &str = "https://github.com/TriptoAfsin/plugged/releases/latest";
const LATEST_API: &str = "https://api.github.com/repos/TriptoAfsin/plugged/releases/latest";
const SITE_LATEST: &str = "https://plugged.t21.dev/latest.json";
/// The answers are a few kilobytes; anything near this is something else.
const MAX_BYTES: usize = 1 << 20;
/// How often the check runs: once a day.
pub const EVERY_SECS: u64 = 24 * 3600;

/// A published release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// "0.4.0", without the tag's "v".
    pub version: String,
    /// The release's page on GitHub.
    pub url: String,
    /// The release notes (Markdown), or empty.
    #[serde(default)]
    pub notes: String,
    /// "2026-12-01", or empty.
    #[serde(default)]
    pub published: String,
}

/// Who brings new versions of this copy of Plugged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// The release page (installer, portable zip, dmg, deb, rpm, AppImage,
    /// tarball).
    Download,
    /// Scoop: `scoop update plugged`.
    Scoop,
    /// Homebrew: `brew upgrade --cask plugged`.
    Homebrew,
    /// The Microsoft Store installs updates itself; no check.
    Store,
    /// Flatpak (software centre or `flatpak update`); no check.
    Flatpak,
}

impl Channel {
    /// This copy's channel, from where it runs.
    pub fn current() -> Channel {
        static C: std::sync::OnceLock<Channel> = std::sync::OnceLock::new();
        *C.get_or_init(|| {
            if std::env::var_os("FLATPAK_ID").is_some() {
                return Channel::Flatpak;
            }
            let exe = std::env::current_exe()
                .ok()
                .map(|p| std::fs::canonicalize(&p).unwrap_or(p))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let scoop_roots: Vec<String> = ["SCOOP", "SCOOP_GLOBAL"]
                .iter()
                .filter_map(|v| std::env::var(v).ok())
                .collect();
            from_path(&exe, &scoop_roots, homebrew_cask_installed())
        })
    }

    /// Whether Plugged looks for new versions itself.
    pub fn checks(self) -> bool {
        !matches!(self, Channel::Store | Channel::Flatpak)
    }

    /// The command that updates this copy, for the terminal.
    pub fn command(self) -> Option<&'static str> {
        match self {
            Channel::Scoop => Some("scoop update plugged"),
            Channel::Homebrew => Some("brew upgrade --cask plugged"),
            _ => None,
        }
    }

    /// For the About card, where Plugged doesn't check itself.
    pub fn hint(self) -> Option<&'static str> {
        match self {
            Channel::Store => Some("The Microsoft Store installs new versions by itself."),
            Channel::Flatpak => {
                Some("Your software centre installs new versions, or run: flatpak update")
            }
            _ => None,
        }
    }
}

/// Homebrew's cask record for Plugged, in either of Homebrew's homes.
fn homebrew_cask_installed() -> bool {
    cfg!(target_os = "macos")
        && [
            "/opt/homebrew/Caskroom/plugged",
            "/usr/local/Caskroom/plugged",
        ]
        .iter()
        .any(|p| std::path::Path::new(p).is_dir())
}

/// The channel for an executable at `exe`.
fn from_path(exe: &str, scoop_roots: &[String], brew_cask: bool) -> Channel {
    let win = exe.to_lowercase().replace('/', "\\");
    // MSIX packages always run from Program Files\WindowsApps.
    if win.contains("\\windowsapps\\") {
        return Channel::Store;
    }
    if win.contains("\\scoop\\apps\\")
        || scoop_roots.iter().any(|root| {
            let root = root
                .trim_end_matches(['\\', '/'])
                .to_lowercase()
                .replace('/', "\\");
            !root.is_empty() && win.starts_with(&format!("{root}\\apps\\"))
        })
    {
        return Channel::Scoop;
    }
    // The cask puts Plugged.app in /Applications (or ~/Applications) and
    // keeps its record in the Caskroom.
    if brew_cask && exe.contains("/Applications/Plugged.app/") {
        return Channel::Homebrew;
    }
    Channel::Download
}

/// Compare dotted versions ("v1.2.3", "1.2.3-beta.1"): numbers part by part,
/// and a pre-release sorts before the release it leads to.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn split(v: &str) -> (Vec<u64>, Option<&str>) {
        let v = v.trim().trim_start_matches(['v', 'V']);
        let v = v.split('+').next().unwrap_or(v);
        let (core, pre) = match v.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (v, None),
        };
        let nums = core
            .split('.')
            .map(|n| n.trim().parse::<u64>().unwrap_or(0))
            .collect();
        (nums, pre)
    }
    let (na, pa) = split(a);
    let (nb, pb) = split(b);
    for i in 0..na.len().max(nb.len()) {
        let (x, y) = (
            na.get(i).copied().unwrap_or(0),
            nb.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x.cmp(&y);
        }
    }
    match (pa, pb) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => x.cmp(y),
    }
}

/// The running version. Debug builds can pretend to be another with
/// PLUGGED_PRETEND_VERSION=0.1.0, to see an update offered.
pub fn running() -> String {
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("PLUGGED_PRETEND_VERSION") {
        return v;
    }
    VERSION.to_string()
}

/// Whether `release` is newer than the running version.
pub fn is_newer(release: &Release) -> bool {
    !release.version.is_empty()
        && compare_versions(&release.version, &running()) == Ordering::Greater
}

/// A release page on the project's own site, or the latest-release page:
/// nothing else is ever opened.
fn own_page(url: String) -> String {
    if url.starts_with(&format!("{REPO}/releases/")) {
        url
    } else {
        RELEASES_PAGE.to_string()
    }
}

fn text(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

/// A version number as GitHub tags carry it: digits first, then only
/// letters, digits and `.-+`.
fn clean_version(v: &str) -> Option<String> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    (v.starts_with(|c: char| c.is_ascii_digit())
        && v.len() <= 40
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c)))
    .then(|| v.to_string())
}

/// GitHub's API answer for the latest release.
fn parse_github(json: &str) -> Result<Release, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "GitHub sent something unexpected".to_string())?;
    let version = clean_version(&text(&v, "tag_name")).ok_or("GitHub has no release yet")?;
    // The release body also has the download table and checksums: keep only
    // what comes before them.
    let body = text(&v, "body");
    let notes = body
        .split("\n## Downloads")
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    Ok(Release {
        version,
        url: own_page(text(&v, "html_url")),
        notes,
        published: text(&v, "published_at").chars().take(10).collect(),
    })
}

/// The website's `latest.json`: `{"version", "published", "url", "notes"}`.
fn parse_site(json: &str) -> Result<Release, String> {
    let bad = || "The website sent something unexpected".to_string();
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| bad())?;
    let version = clean_version(&text(&v, "version")).ok_or_else(bad)?;
    Ok(Release {
        version,
        url: own_page(text(&v, "url")),
        notes: text(&v, "notes"),
        published: text(&v, "published").chars().take(10).collect(),
    })
}

/// The release github.com's latest-release page redirected to:
/// `…/releases/tag/v0.4.0` is 0.4.0 (no notes).
fn release_from_page(url: &str) -> Option<Release> {
    let tag = url.strip_prefix(&format!("{REPO}/releases/tag/"))?;
    Some(Release {
        version: clean_version(tag)?,
        url: url.to_string(),
        notes: String::new(),
        published: String::new(),
    })
}

/// The newest answer, preferring one with notes when two give the same
/// version; the first error when none came.
fn newest(answers: Vec<Result<Release, String>>) -> Result<Release, String> {
    let mut error = None;
    let mut best: Option<Release> = None;
    for a in answers {
        match a {
            Ok(r) => {
                let better =
                    best.as_ref()
                        .is_none_or(|b| match compare_versions(&r.version, &b.version) {
                            Ordering::Greater => true,
                            Ordering::Equal => b.notes.is_empty() && !r.notes.is_empty(),
                            Ordering::Less => false,
                        });
                if better {
                    best = Some(r);
                }
            }
            Err(e) => {
                if error.is_none() && !e.is_empty() {
                    error = Some(e);
                }
            }
        }
    }
    best.ok_or_else(|| {
        error.unwrap_or_else(|| {
            "Couldn't check for updates. Check the connection and try again.".into()
        })
    })
}

/// Ask all three places at once. Blocks for up to ~15 s: call it off the UI
/// thread.
pub fn fetch_latest() -> Result<Release, String> {
    let (site, github, page) = std::thread::scope(|s| {
        let site = s.spawn(|| get(SITE_LATEST, "application/json"));
        let page = s.spawn(|| redirect_of(RELEASES_PAGE));
        let github = get(LATEST_API, "application/vnd.github+json");
        (
            site.join().unwrap_or(Err(Failed::Status(0))),
            github,
            page.join().unwrap_or(None),
        )
    });
    let site = site.map_err(|_| String::new()).and_then(|j| parse_site(&j));
    let page = page
        .and_then(|url| release_from_page(&url))
        .ok_or_else(String::new);
    let github = match github {
        Ok(j) => parse_github(&j),
        Err(Failed::NoCurl) => Err("Couldn't check for updates: curl isn't available".into()),
        Err(Failed::Status(404)) => Err("GitHub has no release yet".into()),
        Err(Failed::Status(403 | 429)) => {
            Err("GitHub is busy and asked Plugged to wait. Try again in an hour.".into())
        }
        Err(_) => Err("Couldn't check for updates. Check the connection and try again.".into()),
    };
    newest(vec![github, site, page])
}

enum Failed {
    /// curl isn't there.
    NoCurl,
    /// The HTTP error status (404, 403, 429…), or 0 when none came back.
    Status(u16),
}

fn curl_command() -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(curl());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// GET `url` with the system's curl, HTTPS only.
fn get(url: &str, accept: &str) -> Result<String, Failed> {
    let accept = format!("Accept: {accept}");
    let out = curl_command()
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--max-time",
            "15",
            "--max-filesize",
            "1048576",
            "-H",
            &accept,
            "-H",
            "User-Agent: Plugged",
            url,
        ])
        .output()
        .map_err(|_| Failed::NoCurl)?;
    if !out.status.success() {
        return Err(Failed::Status(status_of(&String::from_utf8_lossy(
            &out.stderr,
        ))));
    }
    if out.stdout.len() > MAX_BYTES {
        return Err(Failed::Status(0));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Where `url` redirects to, without following it (a HEAD request).
fn redirect_of(url: &str) -> Option<String> {
    let out = curl_command()
        .args([
            "--silent",
            "--head",
            "--proto",
            "=https",
            "--max-time",
            "15",
            "-H",
            "User-Agent: Plugged",
            "--write-out",
            "\nPLUGGED-REDIRECT:%{redirect_url}",
            url,
        ])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let target = text.rsplit_once("PLUGGED-REDIRECT:")?.1.trim().to_string();
    (!target.is_empty()).then_some(target)
}

/// The HTTP status in curl's "The requested URL returned error: 403".
fn status_of(stderr: &str) -> u16 {
    stderr
        .split("error: ")
        .nth(1)
        .and_then(|t| t.get(..3))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// The system's curl: by full path, so a `curl.exe` in the working folder
/// is never the one that runs.
fn curl() -> std::path::PathBuf {
    #[cfg(windows)]
    {
        if let Some(root) = std::env::var_os("SystemRoot") {
            let p = std::path::PathBuf::from(root)
                .join("System32")
                .join("curl.exe");
            if p.is_file() {
                return p;
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        return "/usr/bin/curl".into();
    }
    #[allow(unreachable_code)]
    "curl".into()
}

/// A line of release notes, for the About card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Heading(String),
    Bullet(String),
    Text(String),
}

/// The notes as headings, bullets and paragraphs with inline Markdown
/// (links, bold, code) reduced to text. Code blocks and tables are left out.
/// At most `max` lines.
pub fn notes(md: &str, max: usize) -> Vec<Note> {
    let mut out = Vec::new();
    let mut in_code = false;
    for line in md.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code || t.is_empty() || t.starts_with('|') || t.starts_with("<!--") {
            continue;
        }
        out.push(if let Some(h) = t.strip_prefix('#') {
            Note::Heading(plain(h.trim_start_matches('#').trim()))
        } else if let Some(b) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            Note::Bullet(plain(b))
        } else {
            Note::Text(plain(t.strip_prefix("> ").unwrap_or(t)))
        });
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Inline Markdown to plain text: `[text](url)` → text, no `**`, `__`, `` ` ``.
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find("](") {
            Some(close) if after[close + 2..].contains(')') => {
                out.push_str(&after[..close]);
                let tail = &after[close + 2..];
                let end = tail.find(')').map_or(tail.len(), |e| e + 1);
                rest = &tail[end..];
            }
            _ => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace("__", "").replace('`', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number_and_pre_release() {
        assert_eq!(compare_versions("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("v0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("0.1", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("0.2.0-beta.1", "0.2.0"), Ordering::Less);
        assert_eq!(compare_versions("0.2.0-beta.1", "0.1.9"), Ordering::Greater);
    }

    #[test]
    fn github_answer_keeps_only_the_changes() {
        let json = serde_json::json!({
            "tag_name": "v9.0.0",
            "html_url": "https://github.com/TriptoAfsin/plugged/releases/tag/v9.0.0",
            "body": "### Added\n- **Fast**\n\n## Downloads\n| a | b |\n",
            "published_at": "2026-12-01T10:00:00Z",
        })
        .to_string();
        let r = parse_github(&json).unwrap();
        assert_eq!(r.version, "9.0.0");
        assert_eq!(r.notes, "### Added\n- **Fast**");
        assert_eq!(r.published, "2026-12-01");
        assert_eq!(compare_versions(&r.version, VERSION), Ordering::Greater);
    }

    #[test]
    fn only_the_projects_own_pages_open() {
        let r = parse_site(r#"{"version":"1.0.0","url":"https://evil.example/x"}"#).unwrap();
        assert_eq!(r.url, RELEASES_PAGE);
        assert!(release_from_page("https://evil.example/releases/tag/v9.9.9").is_none());
        assert!(
            release_from_page("https://github.com/TriptoAfsin/plugged/releases/tag/v1;rm")
                .is_none()
        );
        assert!(parse_site("{}").is_err());
        assert!(parse_site("<html>").is_err());
        assert!(parse_github("{}").is_err());
    }

    #[test]
    fn the_newest_answer_wins() {
        let site = parse_site(
            r#"{"version":"0.8.0","url":"https://github.com/TriptoAfsin/plugged/releases/tag/v0.8.0","notes":"- X"}"#,
        )
        .unwrap();
        let page = release_from_page("https://github.com/TriptoAfsin/plugged/releases/tag/v0.9.0")
            .unwrap();
        let busy: Result<Release, String> = Err("GitHub is busy".into());
        assert_eq!(
            newest(vec![busy.clone(), Ok(site.clone())])
                .unwrap()
                .version,
            "0.8.0"
        );
        // A website not yet redeployed loses to the release page.
        assert_eq!(
            newest(vec![busy.clone(), Ok(site), Ok(page.clone())])
                .unwrap()
                .version,
            "0.9.0"
        );
        // The same version: the one with notes.
        let noted = Release {
            notes: "- Y".into(),
            ..page.clone()
        };
        assert_eq!(newest(vec![Ok(page), Ok(noted)]).unwrap().notes, "- Y");
        assert_eq!(
            newest(vec![busy, Err(String::new())]).unwrap_err(),
            "GitHub is busy"
        );
        assert_eq!(
            status_of("curl: (22) The requested URL returned error: 403"),
            403
        );
        assert_eq!(status_of("curl: (6) Could not resolve host: x"), 0);
    }

    #[test]
    fn channels_come_from_the_install_path() {
        let none: &[String] = &[];
        assert_eq!(
            from_path(
                r"C:\Users\a\scoop\apps\plugged\current\plugged.exe",
                none,
                false
            ),
            Channel::Scoop
        );
        assert_eq!(
            from_path(
                r"D:\tools\apps\plugged\current\plugged.exe",
                &[r"D:\tools".into()],
                false
            ),
            Channel::Scoop
        );
        assert_eq!(
            from_path(
                r"C:\Program Files\WindowsApps\Plugged_0.3.2.0_x64__abc\plugged.exe",
                none,
                false
            ),
            Channel::Store
        );
        assert_eq!(
            from_path(r"C:\Program Files\Plugged\plugged.exe", none, false),
            Channel::Download
        );
        assert_eq!(
            from_path(
                "/Applications/Plugged.app/Contents/MacOS/plugged",
                none,
                true
            ),
            Channel::Homebrew
        );
        assert_eq!(
            from_path(
                "/Applications/Plugged.app/Contents/MacOS/plugged",
                none,
                false
            ),
            Channel::Download
        );
        assert!(!Channel::Store.checks() && !Channel::Flatpak.checks());
        assert!(Channel::Scoop.checks() && Channel::Homebrew.command().is_some());
    }

    /// Asks the real sources: `cargo test -p plugged -- --ignored`.
    #[test]
    #[ignore = "network"]
    fn asks_the_real_sources() {
        let site = get(SITE_LATEST, "application/json").map(|j| parse_site(&j));
        let page = redirect_of(RELEASES_PAGE).and_then(|u| release_from_page(&u));
        let r = fetch_latest().unwrap();
        println!("site: {:?}", site.ok());
        println!("page: {page:?}");
        println!(
            "newest: {} {} ({} chars of notes)",
            r.version,
            r.url,
            r.notes.len()
        );
        assert!(page.is_some());
    }

    #[test]
    fn notes_become_plain_lines() {
        let n = notes(
            "### Added\n\n- **Fast** [find](https://x.y) in `PDF`\n```\ncode\n```\n| a |\nThanks",
            10,
        );
        assert_eq!(
            n,
            vec![
                Note::Heading("Added".into()),
                Note::Bullet("Fast find in PDF".into()),
                Note::Text("Thanks".into()),
            ]
        );
        assert_eq!(notes("- a\n- b\n- c", 2).len(), 2);
    }
}
