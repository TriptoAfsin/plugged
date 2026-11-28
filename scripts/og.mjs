// Renders public/og.png (1200x630) from an SVG with resvg: the app icon, the
// README's one-line description and the real main-window screenshot.
// Run `npm run og` when the screenshot or the wording changes.
import { readFile, writeFile, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createRequire } from "node:module";
import { Resvg } from "@resvg/resvg-js";
import wawoff2 from "wawoff2";

const require = createRequire(import.meta.url);
const root = new URL("..", import.meta.url);
const release = JSON.parse(await readFile(new URL("src/release.json", root), "utf8"));

// resvg needs TTF; fontsource ships WOFF2.
const dir = join(tmpdir(), "plugged-og-fonts");
await mkdir(dir, { recursive: true });
const fonts = [];
for (const f of [
  "inter/files/inter-latin-500-normal",
  "inter/files/inter-latin-600-normal",
  "jetbrains-mono/files/jetbrains-mono-latin-400-normal",
]) {
  const src = require.resolve(`@fontsource/${f}.woff2`);
  const out = join(dir, f.split("/").pop() + ".ttf");
  await writeFile(out, await wawoff2.decompress(await readFile(src)));
  fonts.push(out);
}

const b64 = async (p) => (await readFile(new URL(p, root))).toString("base64");
const shot = await b64("scripts/assets/og-shot.jpg");
const icon = await b64("public/icon-192.png");

const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1200" height="630" viewBox="0 0 1200 630">
  <defs>
    <clipPath id="c"><rect x="650" y="110" width="820" height="560" rx="18"/></clipPath>
    <linearGradient id="fade" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0.45" stop-color="#131418" stop-opacity="0"/>
      <stop offset="1" stop-color="#131418" stop-opacity="1"/>
    </linearGradient>
  </defs>
  <rect width="1200" height="630" fill="#131418"/>
  <image x="650" y="110" width="820" height="531" clip-path="url(#c)" xlink:href="data:image/jpeg;base64,${shot}" preserveAspectRatio="xMinYMin slice"/>
  <rect x="650" y="110" width="820" height="560" rx="18" fill="none" stroke="#ffffff" stroke-opacity="0.08"/>
  <rect x="630" y="300" width="640" height="330" fill="url(#fade)"/>
  <image x="66" y="62" width="52" height="52" xlink:href="data:image/png;base64,${icon}"/>
  <text x="132" y="98" font-family="Inter" font-weight="600" font-size="30" fill="#e9eaee" letter-spacing="-0.4">Plugged</text>
  <text font-family="Inter" font-weight="600" font-size="48" fill="#e9eaee" letter-spacing="-1.6">
    <tspan x="70" y="254">See what's plugged in,</tspan>
    <tspan x="70" y="312">how it's connected,</tspan>
    <tspan x="70" y="370">and whether it runs</tspan>
    <tspan x="70" y="428">at <tspan fill="#4cc38a">full speed</tspan>.</tspan>
  </text>
  <text x="70" y="520" font-family="Inter" font-weight="500" font-size="24" fill="#a3a6ae">A hardware inspector that only reads.</text>
  <text x="70" y="580" font-family="JetBrains Mono" font-size="19" fill="#868993">plugged.t21.dev · v${release.version} · Windows · macOS · Linux</text>
</svg>`;

const png = new Resvg(svg, {
  fitTo: { mode: "width", value: 1200 },
  font: { fontFiles: fonts, loadSystemFonts: false, defaultFontFamily: "Inter" },
})
  .render()
  .asPng();
await writeFile(new URL("public/og.png", root), png);
console.log(`og: public/og.png (${(png.length / 1024).toFixed(0)} KB, v${release.version})`);
