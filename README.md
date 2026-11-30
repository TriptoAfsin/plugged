# Plugged website

This is the `landing` branch of [TriptoAfsin/plugged](https://github.com/TriptoAfsin/plugged). It holds **only** the website at <https://plugged.t21.dev>. The app lives on `main`.

This branch is an orphan. Never merge it with `main`.

## Stack

- React 19 + TypeScript + Vite, prerendered to static HTML at build time (`src/entry-server.tsx` → `scripts/prerender.mjs`), then hydrated.
- Plain CSS with tokens in `src/styles/tokens.css`, taken from the app's Dark theme in `DESIGN.md` on `main`. Inter and JetBrains Mono are bundled, so the page makes no third-party requests.
- Cloudflare Workers static assets (`wrangler.jsonc`), custom domain `plugged.t21.dev`.

## Commands

```bash
npm install
npm run dev       # local dev server
npm run build     # fetch latest release, typecheck, build, prerender
npm run check     # verify SEO tags, OG image, sitemap, alt text in dist/
npm run og        # re-render public/og.png
npm run deploy    # build and `wrangler deploy` (needs `wrangler login`)
```

## Content that comes from the app

- **Release data.** `scripts/release.mjs` asks the GitHub API for the latest release at build time and writes `src/release.json`: the version, date, and every download link and size (Windows x64, macOS Apple silicon and Intel, Linux x86_64 and aarch64, checksums). The hero's download button and the installer size come from there. If GitHub is unreachable, the committed `release.json` is used.
- **The app's update check.** The same script writes `public/latest.json` (`version`, `published`, `url` and that version's `CHANGELOG.md` section, read at the release tag), served at <https://plugged.t21.dev/latest.json>. Plugged asks it alongside GitHub's rate-limited API and github.com's latest-release redirect, and the newest answer wins, so a site that hasn't redeployed yet does no harm. The release workflow on `main` (`website` job) reruns the script and pushes the result here after every release.
- **Copy.** Every claim is from `README.md` or `SPECIFICATION.md` on `main`. The speed and memory figures in the hero are the project's targets and are labelled as such. Do not add a number that is not in those files.
- **Icons.** `public/favicon.ico`, `favicon-32.png`, `icon-192.png`, `icon-512.png`, `apple-touch-icon.png` and `icon.svg` come from `assets/brand/` on `main`.
- **Screenshots.** `public/screenshots/*.webp` are WebP copies of `docs/screenshots/*.png` on `main` (2000px and 1000px wide). When those change, re-export them with ffmpeg:
  `ffmpeg -i main-dark-cards.png -vf "scale='min(2000,iw)':-2" -c:v libwebp -quality 82 main-dark-cards.webp`
  `ffmpeg -i main-dark-cards.png -vf "scale=1000:-2" -c:v libwebp -quality 82 main-dark-cards-1000.webp`

## Deploying

Workers Builds: connect this repository, set the production branch to `landing`, build command `npm run build`, deploy command `npx wrangler deploy`. A push here deploys. Re-run the build after each app release so the version and download links update (or trigger a deploy hook from the release workflow on `main`).

## SEO

`index.html` carries the title, description, canonical, Open Graph and Twitter tags and a JSON-LD `SoftwareApplication`; `scripts/prerender.mjs` fills in the version and size, and writes `404.html` and `sitemap.xml`. `public/robots.txt` points at the sitemap. `npm run check` fails if any of that is missing.
