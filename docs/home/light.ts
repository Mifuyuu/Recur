import { GRAIN } from "./grain.ts";

// The sides of the slabs: light that leans like the leg of the R, made of soft waves like the background (Beams.tsx).
const [WIDE, LEAN, STOPS] = [390, 0.6, 260];

let seed = 11;
const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
/** How far apart the waves are, and how strong. They end as they begin, so that the light can go on and on. */
const waves = [[60, 0.46], [21, 0.26], [8, 0.16], [3, 0.12]].map(([step, strong]) => {
  const at = Array.from({ length: Math.round(WIDE / step) }, random);
  return (x: number) => {
    const i = Math.floor(x * at.length);
    const f = x * at.length - i;
    return strong * (at[i % at.length] + (at[(i + 1) % at.length] - at[i % at.length]) * f * f * (3 - 2 * f));
  };
});
const COLOURS = [[15, 34, 138], [33, 78, 234], [118, 157, 255], [228, 236, 255]];
const stops = Array.from({ length: STOPS + 1 }, (_, i) => {
  const light = Math.min(1, Math.max(0, (waves.reduce((sum, wave) => sum + wave(i / STOPS), 0) - 0.29) / 0.52)) * 2.999;
  const [from, to] = [COLOURS[Math.floor(light)], COLOURS[Math.floor(light) + 1]];
  return `<stop offset="${(i / STOPS).toFixed(4)}" stop-color="rgb(${from.map((c, k) => Math.round(c + (to[k] - c) * (light % 1)))})"/>`;
}).join("");
const across = WIDE / (1 + LEAN * LEAN);

/** For `<defs>`. Those of SIDES fill a side, one on the other, and `rim` is the line around the top. */
export const LIGHT =
  `<linearGradient id="streaks" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="${across}" y2="${-LEAN * across}" spreadMethod="repeat">${stops}</linearGradient>` +
  '<radialGradient id="shine" cx=".4" cy=".68" r=".34"><stop offset="0" stop-color="#7fa6ff" stop-opacity=".7"/><stop offset=".5" stop-color="#5a88ff" stop-opacity=".35"/><stop offset="1" stop-color="#4d79ff" stop-opacity="0"/></radialGradient>' +
  '<linearGradient id="shade"><stop offset="0" stop-color="#1b3fd0" stop-opacity=".55"/><stop offset=".25" stop-color="#1b3fd0" stop-opacity="0"/><stop offset=".6" stop-color="#0a1660" stop-opacity="0"/><stop offset="1" stop-color="#0a1660" stop-opacity=".8"/></linearGradient>' +
  `<pattern id="grain" patternUnits="userSpaceOnUse" width="72" height="72"><image href="${GRAIN}" width="72" height="72"/></pattern>` +
  '<linearGradient id="rim" x2="1" y2="1"><stop offset="0" stop-color="#5f86ff"/><stop offset=".14" stop-color="#dfe8ff"/><stop offset=".34" stop-color="#3a62ee"/><stop offset=".56" stop-color="#2f55dc"/><stop offset=".72" stop-color="#c6d5ff"/><stop offset=".88" stop-color="#3a62ee"/><stop offset="1" stop-color="#5f86ff"/></linearGradient>';
export const SIDES = ["streaks", "shine", "grain", "shade"];

/** The outline of what is below a square with round corners that lies at `x`, `y` and is `high` thick. */
export function side(x: number, y: number, size: number, high: number) {
  const r = size * 0.14;
  const arc = (toX: number, toY: number) => `A${(1.2247 * r).toFixed(2)} ${(0.7071 * r).toFixed(2)} 0 0 0 ${(x + toX).toFixed(2)} ${(y + high + toY).toFixed(2)}`;
  const line = (toX: number, toY: number) => `L${(x + toX).toFixed(2)} ${(y + high + toY).toFixed(2)}`;
  const [end, far, near] = [0.866 * (size - 0.5858 * r), 0.866 * (size - r), 0.866 * r];
  return `M${(x - end).toFixed(2)} ${y}v${high}${arc(-far, r / 2)}${line(-near, (size - r) / 2)}${arc(near, (size - r) / 2)}${line(far, r / 2)}${arc(end, 0)}v${-high}z`;
}

// Turned to whoever looks at them, like the logo.
export const MARKS = {
  mac: '<path d="M-5-5V-9a4 4 0 1 0-4 4H9a4 4 0 1 0-4-4V9a4 4 0 1 0 4-4H-9a4 4 0 1 0 4 4z" fill="none" stroke="#9db5ff" stroke-width="2.4"/>',
  win: '<path d="M-17-12h34v24h-34zM-17-4.500h34" fill="none" stroke="#9db5ff" stroke-width="2.4"/>',
  linux: '<path d="M-15-9l9 9-9 9M0 10h15" fill="none" stroke="#9db5ff" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>',
};

/** Beats of light along the line `d`, one `every` so many seconds: many strokes that end at the same point, so that together they fade out behind it. */
export function beat(d: string, every = 2.2, late = 0) {
  const apart = every * 68;
  const strokes = [
    ...Array.from({ length: 12 }, (_, i) => [6 + i * 8, 2.4, 0.17, i < 4 ? "#fff" : "#a9c2ff"]),
    // Dots, one in the other: a soft light around the front.
    ...Array.from({ length: 9 }, (_, i) => [0, 4 + i * 2.2, 0.075, "#a9c2ff"]),
  ] as [number, number, number, string][];
  const paths = strokes.map(([long, wide, strong, colour]) => `<path d="${d}" stroke="${colour}" stroke-width="${wide.toFixed(1)}" stroke-opacity="${strong}" stroke-dasharray="0 ${(apart - long).toFixed(1)} ${long} 0"/>`);
  return `<g class="beat" style="--apart:${apart.toFixed(1)};animation-duration:${every}s;animation-delay:${late}s">${paths.join("")}</g>`;
}
export const BEAT = ".beat{fill:none;stroke-linecap:round;animation:beat linear infinite}@keyframes beat{from{stroke-dashoffset:var(--apart)}to{stroke-dashoffset:0}}@media (prefers-reduced-motion:reduce){.beat{display:none}}";
