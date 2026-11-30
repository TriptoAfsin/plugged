// Fetches the latest GitHub release at build time and writes src/release.json,
// so download buttons link straight to the real files and the page shows real
// sizes. It also writes public/latest.json, which the app's update check asks
// for before GitHub's API (that one limits requests per address): the
// version, date, release page and that version's CHANGELOG.md section. If
// GitHub is unreachable, the last committed files are kept.
import { readFile, writeFile } from "node:fs/promises";

const REPO = "TriptoAfsin/plugged";
const OUT = new URL("../src/release.json", import.meta.url);
const LATEST = new URL("../public/latest.json", import.meta.url);

// Which asset is which download. First match wins.
const PICK = [
  ["windows", /_x64_setup\.exe$/],
  ["windowsPortable", /_x64_portable\.zip$/],
  ["macArm", /_aarch64\.dmg$/],
  ["macIntel", /_x86_64\.dmg$/],
  ["appimage", /_x86_64\.AppImage$/],
  ["appimageArm", /_aarch64\.AppImage$/],
  ["deb", /_amd64\.deb$/],
  ["debArm", /_arm64\.deb$/],
  ["rpm", /_x86_64\.rpm$/],
  ["rpmArm", /_aarch64\.rpm$/],
  ["tarball", /_x86_64\.tar\.gz$/],
  ["tarballArm", /_aarch64\.tar\.gz$/],
  ["flatpak", /_x86_64\.flatpak$/],
  ["checksums", /^SHA256SUMS\.txt$/],
];

async function main() {
  const headers = { "User-Agent": "plugged-landing-build", Accept: "application/vnd.github+json" };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers });
  if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
  const rel = await res.json();
  const assets = {};
  for (const [key, re] of PICK) {
    const a = rel.assets.find((x) => re.test(x.name));
    if (a) assets[key] = { name: a.name, url: a.browser_download_url, size: a.size };
  }
  const data = {
    version: rel.tag_name.replace(/^v/, ""),
    date: rel.published_at.slice(0, 10),
    page: rel.html_url,
    assets,
  };
  await writeFile(OUT, JSON.stringify(data, null, 2) + "\n");
  console.log(`release: v${data.version} (${Object.keys(assets).length} downloads)`);

  // That version's CHANGELOG.md section, read at its tag. The GitHub release
  // body also holds the download table and checksums, which the app doesn't show.
  const raw = await fetch(
    `https://api.github.com/repos/${REPO}/contents/CHANGELOG.md?ref=${encodeURIComponent(rel.tag_name)}`,
    { headers: { ...headers, Accept: "application/vnd.github.raw" } },
  );
  if (!raw.ok) throw new Error(`GitHub answered ${raw.status} for CHANGELOG.md`);
  const notes = changelogSection(await raw.text(), data.version);
  const latest = { version: data.version, published: data.date, url: data.page, notes };
  await writeFile(LATEST, JSON.stringify(latest, null, 2) + "\n");
  console.log(`latest.json: v${data.version} (${notes.length} characters of notes)`);

  // The one-line installers (curl -fsSL https://plugged.t21.dev/install.sh | sh,
  // irm https://plugged.t21.dev/install.ps1 | iex), from main, so a fix to
  // them reaches people without waiting for a release.
  for (const name of ["install.sh", "install.ps1"]) {
    const r = await fetch(`https://api.github.com/repos/${REPO}/contents/tools/${name}?ref=main`, {
      headers: { ...headers, Accept: "application/vnd.github.raw" },
    });
    if (!r.ok) throw new Error(`GitHub answered ${r.status} for tools/${name}`);
    await writeFile(new URL(`../public/${name}`, import.meta.url), await r.text());
    console.log(`${name}: from main`);
  }
}

/** The text under `## [version] - date`, up to the next section or the link list. */
function changelogSection(md, version) {
  const lines = md.replace(/\r\n/g, "\n").split("\n");
  const start = lines.findIndex((l) => l.startsWith(`## [${version}]`));
  if (start < 0) return "";
  const out = [];
  for (const l of lines.slice(start + 1)) {
    if (l.startsWith("## [") || /^\[[^\]]+\]: /.test(l)) break;
    out.push(l);
  }
  return out.join("\n").trim();
}

main().catch(async (err) => {
  try {
    await readFile(OUT);
    await readFile(LATEST);
    console.warn(`release: ${err.message}; keeping the committed release.json and latest.json`);
  } catch {
    console.error(`release: ${err.message} and no release.json or latest.json to fall back on`);
    process.exit(1);
  }
});
