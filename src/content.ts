import release from "./release.json";

const GH = "https://github.com/TriptoAfsin/plugged";

export const SITE = {
  url: "https://plugged.t21.dev",
  repo: GH,
  readme: `${GH}#readme`,
  spec: `${GH}/blob/main/SPECIFICATION.md`,
  safety: `${GH}/blob/main/SPECIFICATION.md#3-safety-plugged-never-harms-the-computer`,
  changelog: `${GH}/blob/main/CHANGELOG.md`,
  privacy: `${GH}/blob/main/PRIVACY.md`,
  terms: `${GH}/blob/main/TERMS.md`,
  signing: `${GH}/blob/main/CODE_SIGNING.md`,
  license: `${GH}/blob/main/LICENSE`,
  issues: `${GH}/issues`,
  store: "https://apps.microsoft.com/detail/9P38FWN441Z7",
  patreon: "https://www.patreon.com/triptex",
  patreonOnce: "https://www.patreon.com/triptex/posts/support-plugged-179593328",
  supportkori: "https://www.supportkori.com/triptex",
};

export type Asset = { name: string; url: string; size: number };
type Assets = Partial<Record<
  | "windows"
  | "windowsPortable"
  | "macArm"
  | "macIntel"
  | "appimage"
  | "appimageArm"
  | "deb"
  | "debArm"
  | "rpm"
  | "rpmArm"
  | "tarball"
  | "tarballArm"
  | "flatpak"
  | "checksums",
  Asset
>>;
export const RELEASE = release as { version: string; date: string; page: string; assets: Assets };

/** Bytes to MB the way Windows Explorer shows it (MiB), one decimal. */
export const mb = (bytes: number) => (bytes / 1048576).toFixed(1);

export const installerMB = RELEASE.assets.windows ? mb(RELEASE.assets.windows.size) : "4.3";

// Targets from the README's "Fast and light" section and SPECIFICATION.md §2. Budgets, not measurements.
export const SPECS: { label: string; value: string; unit: string }[] = [
  { label: "Cold start to a full window", value: "< 400", unit: "ms" },
  { label: "CPU when idle", value: "0", unit: "%" },
  { label: "Memory with the window open", value: "< 40", unit: "MB" },
];

export type TourItem = {
  id: string;
  shot: string;
  alt: string;
  title: string;
  body: string;
  points: string[];
};

// Copy from the README and SPECIFICATION.md on main. Screenshots are docs/screenshots/*.png.
export const TOUR: TourItem[] = [
  {
    id: "cards",
    shot: "main-light-cards",
    alt: "Plugged main window in the light theme: KPI tiles, port cards with lane bars, and the detail panel",
    title: "Cards and the KPI strip",
    body: "Devices, how many run at full speed, slow links, dropouts and missing drivers, at the top. Click one to see the issues behind it.",
    points: [
      "Grouped by connection or by kind",
      "Mice, keyboards, controllers, monitors, headsets, webcams and printers included",
      "Virtual and software devices hidden unless you ask for them",
    ],
  },
  {
    id: "table",
    shot: "main-dark-table",
    alt: "Plugged main window in the dark theme, table view: running speed against rated speed for every device",
    title: "Running at, capable of",
    body: "Every link next to the speed it could do. Switch between cards and the table with Ctrl+1 and Ctrl+2.",
    points: [
      "USB 1.1 to USB4",
      "PCIe generation and lane width, SATA, display modes",
      "Bluetooth codec and battery where the system reports them",
    ],
  },
  {
    id: "issues",
    shot: "main-dark-issues",
    alt: "Plugged Issues tab, dark theme: a problem code and four NVMe drives and a Wi-Fi card on narrow PCIe links",
    title: "Issues",
    body: "One line per problem, with what to try. Plugged names the part that limits the speed: port, hub, slot or device.",
    points: [
      "Drives that disconnect and come back on their own, counted with times",
      "Missing drivers and Windows problem codes",
      "Search online by model and hardware ID, never your drive labels or serials",
    ],
  },
  {
    id: "stats",
    shot: "live-stats",
    alt: "Live stats in the Windows taskbar: the Classic preset with its details above it, and eight more presets: Colour Values, Meters, Columns, Colour Columns, Quiet, Just Bars, Network, and Classic + Bluetooth",
    title: "Live stats in the taskbar",
    body: "Network, CPU, memory, temperatures, an NVIDIA card and Bluetooth batteries beside the clock. Windows only, and off until you turn it on.",
    points: [
      "20 presets, or your own mix of values, colours and sizes",
      "Runs without the rest of Plugged if that's all you want",
      "Hides behind full-screen games and reads nothing while hidden",
    ],
  },
  {
    id: "lanes",
    shot: "board-dark-lanes",
    alt: "Board view, dark theme, lane map: the CPU's lanes to the graphics card and two NVMe drives, and six devices sharing the chipset's PCIe 4.0 x4 link",
    title: "Board: lane map",
    body: "Which devices get PCIe lanes from the CPU and which share the chipset's link. Ctrl+3 opens the Board view.",
    points: ["The board's PCIe and M.2 slots", "Slow slots are marked, and their tooltips say why"],
  },
  {
    id: "placement",
    shot: "board-dark-placement",
    alt: "Board view, dark theme, placement: devices on the back panel, the front panel and on the board",
    title: "Board: placement",
    body: "Whether each device is on the back panel, the front panel or the board itself.",
    points: ["Tell Plugged where a device is plugged in from the detail panel", "It's remembered per port"],
  },
  {
    id: "drawing",
    shot: "board-light-drawing",
    alt: "Board view, light theme, drawing of the board with the back panel, CPU, memory, PCIe and M.2 slots, SATA and the chipset",
    title: "Board: drawing",
    body: "An optional drawing of the board: back panel, CPU, memory, PCIe and M.2 slots, SATA and the chipset.",
    points: ["Dark and light themes, or follow the system", "Memory: each stick's size, type, slot, and speed against its rating"],
  },
];

// Things Plugged never does. README "Safe by design" and SPECIFICATION.md §3.
export const NEVER: string[] = [
  "Install, update, disable or uninstall a driver for your devices",
  "Change power, USB or PCIe settings",
  "Reset, power-cycle or re-enumerate a port or device",
  "Write to a disk, firmware or the registry",
  "Run as administrator (only the Windows installer and the optional sensor ask, once)",
];

// Package managers. Flip `live` once a package installs for real; only live ones render.
export const PACKAGES: { name: string; os: string; live: boolean; commands: string[] }[] = [
  { name: "Homebrew", os: "macOS", live: true, commands: ["brew install --cask triptoafsin/tap/plugged"] },
];
