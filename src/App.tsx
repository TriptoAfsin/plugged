import { useEffect, useRef, useState } from "react";
import { RELEASE, SITE, SPECS, TOUR, NEVER, installerMB, mb, type Asset, PACKAGES } from "./content";
import { Mark, GitHub, ArrowRight, Download, Copy, Check } from "./components/Icons";
import { StarCount, repoLabel, useStars } from "./components/Stars";
import { useDownload, useSystem } from "./download";
import { AppSwitcher } from "./components/AppSwitcher";

function Nav() {
  const stars = useStars();
  const [scrolled, setScrolled] = useState(false);
  useEffect(() => {
    const on = () => setScrolled(window.scrollY > 8);
    on();
    window.addEventListener("scroll", on, { passive: true });
    return () => window.removeEventListener("scroll", on);
  }, []);
  return (
    <header className="nav" data-scrolled={scrolled}>
      <div className="nav-inner">
        <div className="brand-group">
          <a className="brand" href="#top" aria-label="Plugged, back to top">
            <Mark /> <span>Plugged</span>
          </a>
          <AppSwitcher current="plugged" />
        </div>
        <nav aria-label="Sections" className="nav-links">
          <a href="#tour">Tour</a>
          <a href="#safety">Safety</a>
          <a href="#privacy">Privacy</a>
          <a href="#support">Support</a>
          <a href={SITE.changelog}>Changelog</a>
        </nav>
        <a className="icon-link icon-link--stars" href={SITE.repo} aria-label={repoLabel("Plugged", stars)}>
          <GitHub />
          <StarCount stars={stars} />
        </a>
        <a className="btn btn-solid btn-sm" href="#download">
          Download
        </a>
      </div>
    </header>
  );
}

function Hero() {
  const stars = useStars();
  const dl = useDownload();
  return (
    <section className="hero wrap" id="top" aria-labelledby="hero-title">
      <div className="hero-copy">
        <a className="release-pill" href={RELEASE.page}>
          <span className="dot" aria-hidden="true" />v{RELEASE.version} · Windows, macOS, Linux · AGPL-3.0
        </a>
        <h1 id="hero-title" className="hero-title">
          See what's plugged in, how it's connected, and whether it runs at <em>full speed</em>.
        </h1>
        <p className="hero-sub">
          A small, fast, native hardware inspector for Windows, macOS and Linux, written in Rust with GPUI. It only
          reads.
        </p>
        <div className="cta-row">
          <a className="btn btn-solid" href={dl.href}>
            <Download />
            {dl.label}
            {dl.size && <span className="btn-meta">{dl.size} MB</span>}
          </a>
          <a className="btn btn-ghost" href={SITE.repo} aria-label={repoLabel("Plugged", stars)}>
            <GitHub /> View on GitHub
            <StarCount stars={stars} />
          </a>
        </div>
        {dl.href !== "#download" && (
          <p className="cta-note">
            Not your system? <a href="#download">All downloads</a>
          </p>
        )}
      </div>

      <div className="spec-card">
        <dl className="specs">
          <div className="spec">
            <dt>Windows installer</dt>
            <dd>
              <span className="mono">{installerMB}</span> MB
            </dd>
          </div>
          {SPECS.map((s) => (
            <div className="spec" key={s.label}>
              <dt>{s.label}</dt>
              <dd>
                <span className="mono">{s.value}</span> {s.unit}
              </dd>
            </div>
          ))}
        </dl>
        <p className="source">
          Installer size from the v{RELEASE.version} release. The rest are the project's targets, not measurements.{" "}
          <a href={SITE.spec}>Specification</a>
        </p>
      </div>
    </section>
  );
}

function Shot({ name, alt, eager, sizes = "(min-width: 1240px) 1200px, 100vw" }: { name: string; alt: string; eager?: boolean; sizes?: string }) {
  return (
    <img
      src={`/screenshots/${name}.webp`}
      srcSet={`/screenshots/${name}-1000.webp 1000w, /screenshots/${name}.webp 2000w`}
      sizes={sizes}
      width={2000}
      height={1296}
      alt={alt}
      loading={eager ? "eager" : "lazy"}
      decoding={eager ? "sync" : "async"}
    />
  );
}

function Stage() {
  return (
    <div className="stage wrap">
      <figure className="stage-shot">
        <Shot
          name="main-dark-cards"
          eager
          alt="Plugged main window in the dark theme: KPI tiles, filter chips, port cards with lane bars, and the detail panel for a sound card with a Windows problem code"
        />
      </figure>
    </div>
  );
}

function Principles() {
  return (
    <section className="wrap principles" aria-label="Why Plugged">
      <div className="rise">
        <h2>Running at, next to capable of.</h2>
        <p>
          Device Manager lists your hardware but never tells you that your 10 Gbps SSD is stuck at 5 Gbps because of the
          port it's in. Plugged puts every device next to the link it's actually using.
        </p>
      </div>
      <div className="rise">
        <h2>One plain sentence.</h2>
        <p>
          It says what's wrong and what to try: which part limits the speed (port, hub, slot or device) and which free
          port would do better.
        </p>
      </div>
      <div className="rise">
        <h2>Event-driven.</h2>
        <p>
          No web view, and nothing polls your devices. Scan with F5, and the list also updates live whenever something is
          plugged in or removed. Only live stats read on a timer, when you turn them on.
        </p>
      </div>
    </section>
  );
}

function Tour() {
  const [active, setActive] = useState(TOUR[0].id);
  const refs = useRef<(HTMLElement | null)[]>([]);
  useEffect(() => {
    const io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) if (e.isIntersecting) setActive((e.target as HTMLElement).dataset.id!);
      },
      { rootMargin: "-45% 0px -50% 0px" },
    );
    refs.current.forEach((el) => el && io.observe(el));
    return () => io.disconnect();
  }, []);
  return (
    <section className="tour wrap" id="tour" aria-labelledby="tour-title">
      <div className="section-head rise">
        <h2 id="tour-title">Every device, and the link it uses.</h2>
        <p>The real app, on a Windows desktop. Scroll through it.</p>
      </div>
      <div className="tour-grid">
        <div className="tour-steps">
          {TOUR.map((t, i) => (
            <article
              key={t.id}
              data-id={t.id}
              ref={(el) => {
                refs.current[i] = el;
              }}
              className="tour-step"
              data-active={active === t.id}
            >
              <figure className="tour-inline">
                <Shot name={t.shot} alt={t.alt} sizes="100vw" />
              </figure>
              <h3>{t.title}</h3>
              <p>{t.body}</p>
              <ul>
                {t.points.map((p) => (
                  <li key={p}>{p}</li>
                ))}
              </ul>
            </article>
          ))}
        </div>
        <div className="tour-viewer" aria-hidden="true">
          <div className="tour-frame">
            {TOUR.map((t) => (
              <img
                key={t.id}
                src={`/screenshots/${t.shot}.webp`}
                srcSet={`/screenshots/${t.shot}-1000.webp 1000w, /screenshots/${t.shot}.webp 2000w`}
                sizes="(min-width: 1240px) 760px, 62vw"
                width={2000}
                height={1296}
                alt=""
                loading="lazy"
                decoding="async"
                data-on={active === t.id}
              />
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}

function Safety() {
  return (
    <section className="wrap safety" id="safety" aria-labelledby="safety-title">
      <div className="safety-copy rise">
        <h2 id="safety-title">It only reads.</h2>
        <p>
          Drive health is read with read-only queries. The one action Plugged can take is Safe eject, through your
          operating system's own eject, the same as the system tray. Anything riskier opens Device Manager (or its macOS
          and Linux equivalents) so you do it there on purpose.
        </p>
        <p>
          One optional part is different. To show the CPU temperature on Windows, you can add Plugged's sensor: a small
          service with the PawnIO driver, signed by Microsoft. It asks first, only reads that temperature, and isn't in
          the Microsoft Store version.
        </p>
        <p className="hint">
          <a href={SITE.safety}>The full rule, in the specification</a>
        </p>
      </div>
      <div className="never rise">
        <p className="label">Plugged never</p>
        <ul>
          {NEVER.map((n) => (
            <li key={n}>{n}</li>
          ))}
        </ul>
      </div>
    </section>
  );
}

function CopyLine({ text }: { text: string }) {
  const [done, setDone] = useState(false);
  const t = useRef<number>(undefined);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setDone(true);
      window.clearTimeout(t.current);
      t.current = window.setTimeout(() => setDone(false), 1600);
    } catch {
      /* clipboard refused; the text stays selectable */
    }
  };
  return (
    <div className="copy-line">
      <code>{text}</code>
      <button type="button" className="copy-btn" onClick={copy} aria-label={done ? "Copied" : "Copy command"} data-done={done}>
        <span className="copy-icons" aria-hidden="true">
          <Copy />
          <Check />
        </span>
      </button>
    </div>
  );
}

function Privacy() {
  return (
    <section className="wrap perf" id="privacy" aria-labelledby="privacy-title">
      <div className="section-head rise">
        <h2 id="privacy-title">Nothing leaves your computer.</h2>
        <p>
          No telemetry, no accounts, nothing uploaded. Plugged only goes online for a daily update check, which you can
          turn off, when you click Search online or a link, and for two things you add yourself: the ping in live stats
          and the temperature sensor's driver.
        </p>
      </div>
      <div className="perf-notes rise">
        <p>
          Searches use the product model and hardware IDs, never serial numbers, drive labels or user names. Reports you
          export leave out serials and volume labels unless you tick "Include serial numbers". <a href={SITE.privacy}>Privacy policy</a>
        </p>
        <p>
          Device reading works on Windows, macOS and Linux; Windows has the most detail so far. Bluetooth devices, Windows
          problem codes and free-port listing are Windows-only for now. On Linux, memory modules need root (<code>sudo plugged list</code>);
          otherwise Plugged shows the total.
        </p>
      </div>
    </section>
  );
}

function DlLink({ a, label }: { a?: Asset; label: string }) {
  if (!a) return null;
  return (
    <a className="dl" href={a.url}>
      <span className="dl-label">{label}</span>
      <span className="dl-meta mono">{mb(a.size)} MB</span>
      <ArrowRight />
    </a>
  );
}

function Packages() {
  const live = PACKAGES.filter((p) => p.live);
  if (!live.length) return null;
  return (
    <div className="pkgs rise">
      <h3>Or use a package manager</h3>
      <div className="pkg-grid">
        {live.map((p) => (
          <div className="pkg" key={p.name}>
            <p className="label">
              {p.name} · {p.os}
            </p>
            {p.commands.map((c) => (
              <CopyLine key={c} text={c} />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}

function Downloads() {
  const a = RELEASE.assets;
  const sys = useSystem();
  const yours = (os: string) => (sys?.os === os ? { "data-yours": "" } : {});
  const date = new Date(RELEASE.date + "T00:00:00Z").toLocaleDateString("en-GB", {
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  });
  return (
    <section className="wrap downloads" id="download" aria-labelledby="dl-title">
      <div className="section-head rise">
        <h2 id="dl-title">Download Plugged.</h2>
        <p>
          Version {RELEASE.version}, released {date}. Free software under the GNU AGPL v3.0 or later.{" "}
          <a href={RELEASE.page}>Release notes</a>
        </p>
      </div>
      <div className="unsigned rise">
        <h3>These downloads aren't code-signed yet</h3>
        <p>
          Signing certificates cost money every year, and Plugged is free. Because of that, Windows, macOS or your
          antivirus may warn you about a download.
        </p>
        <p>
          On Windows, the <a href={SITE.store}>Microsoft Store version</a> is signed by Microsoft, though it can be a few
          versions behind.
          {a.checksums && (
            <>
              {" "}
              You can check any file from this page against its SHA-256 in{" "}
              <a href={a.checksums.url}>SHA256SUMS.txt</a>.
            </>
          )}
        </p>
        <p>
          We're applying to the <a href="https://signpath.org">SignPath Foundation</a> for free signing of the Windows
          downloads. See the <a href={SITE.signing}>Code signing policy</a>.
        </p>
      </div>
      <div className="dl-grid">
        <div className="dl-col rise" {...yours("windows")}>
          <h3>
            Windows
            {sys?.os === "windows" && <span className="yours-tag">Your system</span>}
          </h3>
          <p className="dl-sub">Windows 10 and 11, x64 (Arm runs x64)</p>
          <DlLink a={a.windows} label="Installer (.exe)" />
          <DlLink a={a.windowsPortable} label="Portable (.zip)" />
          <p className="dl-note">
            The installer puts Plugged in Program Files and asks for administrator rights once, to install. The portable
            .zip needs no install and no admin. If SmartScreen warns, click More info, then Run anyway.
          </p>
        </div>
        <div className="dl-col rise" {...yours("mac")}>
          <h3>
            macOS
            {sys?.os === "mac" && <span className="yours-tag">Your system</span>}
          </h3>
          <p className="dl-sub">macOS 13 and later</p>
          <DlLink a={a.macArm} label="Apple silicon (.dmg)" />
          <DlLink a={a.macIntel} label="Intel (.dmg)" />
          <p className="dl-note">
            Not notarised yet. If macOS says Plugged is damaged or can't be verified, run{" "}
            <code>xattr -cr /Applications/Plugged.app</code> once, or use Open Anyway in Privacy &amp; Security. The
            Homebrew cask does this for you.
          </p>
        </div>
        <div className="dl-col rise" {...yours("linux")}>
          <h3>
            Linux
            {sys?.os === "linux" && <span className="yours-tag">Your system</span>}
          </h3>
          <p className="dl-sub">x86_64</p>
          <DlLink a={a.appimage} label="AppImage" />
          <DlLink a={a.deb} label="Debian, Ubuntu (.deb)" />
          <DlLink a={a.rpm} label="Fedora, openSUSE (.rpm)" />
          <DlLink a={a.flatpak} label="Flatpak" />
          <DlLink a={a.tarball} label="Archive (.tar.gz)" />
          <p className="dl-sub dl-sub-gap">ARM64 (aarch64)</p>
          <DlLink a={a.appimageArm} label="AppImage" />
          <DlLink a={a.debArm} label="Debian, Ubuntu (.deb)" />
          <DlLink a={a.rpmArm} label="Fedora, openSUSE (.rpm)" />
          <DlLink a={a.tarballArm} label="Archive (.tar.gz)" />
          <p className="dl-note">
            <code>chmod +x</code> the AppImage and run it. The .tar.gz installs for your user with{" "}
            <code>./install.sh</code>.
          </p>
        </div>
      </div>
      <Packages />
    </section>
  );
}

function Support() {
  return (
    <section className="wrap support" id="support" aria-labelledby="support-title">
      <div className="support-copy rise">
        <h2 id="support-title">Plugged is free. You can help keep it going.</h2>
        <p>
          If it saves you time, you can support the work. It pays for code signing, app store fees and servers.
        </p>
      </div>
      <div className="dl-col rise">
        <a className="dl" href={SITE.patreon}>
          <span className="dl-label">Patreon</span>
          <span className="dl-meta">Monthly</span>
          <ArrowRight />
        </a>
        <a className="dl" href={SITE.patreonOnce}>
          <span className="dl-label">Patreon</span>
          <span className="dl-meta">One-time</span>
          <ArrowRight />
        </a>
        <a className="dl" href={SITE.supportkori}>
          <span className="dl-label">SupportKori</span>
          <span className="dl-meta">In taka</span>
          <ArrowRight />
        </a>
        <a className="dl" href={SITE.repo}>
          <span className="dl-label">Star it on GitHub</span>
          <span className="dl-meta">Free</span>
          <ArrowRight />
        </a>
      </div>
    </section>
  );
}

function Footer() {
  return (
    <footer className="footer">
      <div className="wrap footer-inner">
        <p className="footer-statement">
          <Mark /> Plugged
        </p>
        <p className="footer-by">
          By <a href="https://github.com/TriptoAfsin">TriptoAfsin</a>. Inspired by{" "}
          <a href="https://www.whatcable.uk/">WhatCable</a> for macOS and by Windows Device Manager. Not affiliated with
          either.
        </p>
        <nav className="footer-links" aria-label="Footer">
          <a href={SITE.repo}>GitHub</a>
          <a href={SITE.changelog}>Changelog</a>
          <a href={SITE.issues}>Report an issue</a>
          <a href="#support">Support</a>
          <a href={SITE.privacy}>Privacy</a>
          <a href={SITE.terms}>Terms</a>
          <a href={SITE.signing}>Code signing policy</a>
          <a href={SITE.license}>AGPL-3.0 licence</a>
          <a href="https://t21.dev">t21.dev</a>
        </nav>
      </div>
    </footer>
  );
}

export default function App() {
  return (
    <>
      <a className="skip" href="#main">
        Skip to content
      </a>
      <Nav />
      <main id="main">
        <Hero />
        <Stage />
        <Principles />
        <Tour />
        <Safety />
        <Privacy />
        <Downloads />
        <Support />
      </main>
      <Footer />
    </>
  );
}
