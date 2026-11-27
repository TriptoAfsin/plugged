// Plugged line icons (24 px grid) and the app glyph, for the mockups.
// The app's own copies live in assets/icons/ once the theme crate exists.
const ICON_PATHS = {
  ssd: 'M5 7h14a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2z M7 12h5 M17 12h.01',
  nvme: 'M2 9h20v6H2z M5 12h1 M9 11h5v2H9z M18 9v6',
  hdd: 'M6 3h12a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M12 6a4 4 0 1 0 0 8a4 4 0 1 0 0-8z M12 10h.01 M8 18h1',
  mic: 'M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3z M5 11a7 7 0 0 0 14 0 M12 18v3 M9 21h6',
  webcam: 'M12 4a6 6 0 1 0 0 12a6 6 0 1 0 0-12z M12 8a2 2 0 1 0 0 4a2 2 0 1 0 0-4z M12 16v4 M8 20h8',
  earbuds: 'M8 4H7a3 3 0 0 0-3 3v2a3 3 0 0 0 3 3h1z M8 12v7 M16 4h1a3 3 0 0 1 3 3v2a3 3 0 0 1-3 3h-1z M16 12v7',
  headphones: 'M4 15v-3a8 8 0 0 1 16 0v3 M4 15h3v5H5a1 1 0 0 1-1-1z M20 15h-3v5h2a1 1 0 0 0 1-1z',
  speaker: 'M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z M12 11.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z M12 6h.01',
  gpu: 'M2 6h20v11H2z M9 8.5a3 3 0 1 0 0 6a3 3 0 1 0 0-6z M16.5 9.5a2 2 0 1 0 0 4a2 2 0 1 0 0-4z M5 17v3h7v-3',
  cpu: 'M7 6h10a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z M10 10h4v4h-4z M9 2v4 M15 2v4 M9 18v4 M15 18v4 M2 9h4 M2 15h4 M18 9h4 M18 15h4',
  keyboard: 'M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z M6 10h.01 M10 10h.01 M14 10h.01 M18 10h.01 M7 14h10',
  mouse: 'M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6z M12 7v4',
  monitor: 'M4 4h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z M12 16v4 M8 20h8',
  bluetooth: 'M7 7l10 10-5 5V2l5 5L7 17',
  usb: 'M12 3v15 M9.5 5.5L12 3l2.5 2.5 M12 14l-4-2V9 M12 11l4-2V7 M12 18a1.75 1.75 0 1 0 0 3.5a1.75 1.75 0 1 0 0-3.5z',
  usbc: 'M7 9h10a3 3 0 0 1 0 6H7a3 3 0 0 1 0-6z M9 12h6',
  hub: 'M5 10h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2z M7 13.5h.01 M10.5 13.5h.01 M14 13.5h.01 M17 13.5h.01 M12 10V4 M10 6l2-2 2 2',
  pcie: 'M2 7h20v8H2z M4 15v3h7v-3 M13 15v3h7v-3 M6 11h4',
  sata: 'M4 8h16v8H4z M7 11h10v2H7z M8 16v3 M16 16v3',
  sound: 'M3 10v4 M7 7v10 M11 4v16 M15 8v8 M19 11v2',
  ethernet: 'M4 9h16v10H4z M9 9V5h6v4 M8 13v3 M12 13v3 M16 13v3',
  wifi: 'M2 9a15 15 0 0 1 20 0 M5.5 12.5a10 10 0 0 1 13 0 M9 16a5 5 0 0 1 6 0 M12 19.5h.01',
  gamepad: 'M6 9h12a4 4 0 0 1 4 4v1a3 3 0 0 1-5.4 1.8L15 14H9l-1.6 1.8A3 3 0 0 1 2 14v-1a4 4 0 0 1 4-4z M7 11v3 M5.5 12.5h3 M16 12h.01 M18 13.5h.01',
  printer: 'M7 9V3h10v6 M7 17H4v-7h16v7h-3 M7 14h10v7H7z',
  phone: 'M9 2h6a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z M11 18h2',
  battery: 'M3 8h15a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z M22 11v2 M5 11h6v2H5z',
  unknown: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z M9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .8-1 1.5v.7 M12 17h.01',
  search: 'M11 5a6 6 0 1 0 0 12a6 6 0 1 0 0-12z M20 20l-4.5-4.5',
  globe: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z M3 12h18 M12 3c3 3.5 3 14.5 0 18 M12 3c-3 3.5-3 14.5 0 18',
  cards: 'M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z',
  table: 'M4 6h16 M4 12h16 M4 18h16',
  warn: 'M12 4l9 16H3z M12 10v4 M12 17h.01',
  dropout: 'M9 3v4 M15 3v4 M6 7h12v3 M6 10a6 6 0 0 0 9.5 4.9 M12 17v4 M3 3l18 18',
  copy: 'M9 9h11v11H9z M5 15H4V4h11v1',
  sun: 'M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8z M12 2v2 M12 20v2 M4.9 4.9l1.4 1.4 M17.7 17.7l1.4 1.4 M2 12h2 M20 12h2 M4.9 19.1l1.4-1.4 M17.7 6.3l1.4-1.4',
  moon: 'M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z',
  plug: 'M9 2v5 M15 2v5 M6 7h12v4a6 6 0 0 1-12 0z M12 17v5',
  settings: 'M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M5 19l2-2 M17 7l2-2',
  history: 'M3 12a9 9 0 1 0 3-6.7 M3 4v5h5 M12 8v4l3 2',
  bolt: 'M13 2L4 14h7l-1 8 9-12h-7z',
  eject: 'M12 5l7 8H5z M5 18h14',
  filter: 'M4 5h16l-6 7v6l-4 2v-8z',
  chevron: 'M9 6l6 6-6 6',
  refresh: 'M20 12a8 8 0 1 1-2.3-5.6 M20 4v4h-4',
};
function icon(name, size, color) {
  const d = ICON_PATHS[name] || ICON_PATHS.unknown;
  const sw = size <= 16 ? 1.8 : 1.6;
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${d}"/></svg>`;
}
const GLYPH_INNER = '<path d="M512 360V500 M312 640V500H712V640 M512 500V640" fill="none" stroke="currentColor" stroke-width="84" stroke-linecap="round" stroke-linejoin="round"/><path d="M412 220H612V320A40 40 0 0 1 572 360H452A40 40 0 0 1 412 320Z M448 140H488V220H448Z M536 140H576V220H536Z" fill="currentColor"/><circle cx="312" cy="704" r="64" fill="currentColor"/><circle cx="512" cy="704" r="64" fill="currentColor"/><circle cx="712" cy="704" r="64" fill="currentColor"/>';
function glyph(size, color) {
  return `<svg width="${size}" height="${size}" viewBox="176 120 672 672" style="color:${color}" aria-hidden="true">${GLYPH_INNER}</svg>`;
}
