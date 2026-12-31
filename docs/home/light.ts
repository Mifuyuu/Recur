// The sides of the slabs: streaks of light that lean like the leg of the R, and like the background.
const [WIDE, HIGH, LEAN] = [340, 150, 0.6];

let seed = 11;
const random = (from: number, to: number) => from + (to - from) * ((seed = (seed * 16807) % 2147483647) / 2147483647);
/** How many, how wide, how strong, and in which colours. The later ones are on top. */
const KINDS: [number, [number, number], [number, number], string[]][] = [
  [9, [22, 52], [0.35, 0.75], ["low", "mid"]],
  [16, [5, 13], [0.3, 0.8], ["mid", "low", "high"]],
  [46, [0.6, 2.4], [0.35, 1], ["high", "mid", "high", "low"]],
];
const streaks = KINDS.flatMap(([many, wide, strong, colours]) =>
  Array.from({ length: many }, (_, i) => {
    const [w, long] = [random(...wide), random(55, HIGH)];
    const [x, y] = [((i + random(0, 1)) / many) * WIDE, random(0, HIGH)];
    const paint = `fill="url(#${colours[i % colours.length]})" opacity="${random(...strong).toFixed(2)}"`;
    // What sticks out on the right or below comes in again on the other side.
    const at = (left: number, top: number) => `M${left.toFixed(1)} ${top.toFixed(1)}h${w.toFixed(1)}l${(LEAN * long).toFixed(1)} ${long.toFixed(1)}h${(-w).toFixed(1)}z`;
    const row = (top: number) => `<path d="${at(x, top)}${x + w + LEAN * long > WIDE ? at(x - WIDE, top) : ""}" ${paint}/>`;
    return row(y) + (y + long > HIGH ? row(y - HIGH) : "");
  }),
).join("");
const fade = (id: string, colour: string) =>
  `<linearGradient id="${id}" x2="0" y2="1"><stop offset="0" stop-color="${colour}" stop-opacity="0"/><stop offset=".45" stop-color="${colour}"/><stop offset="1" stop-color="${colour}" stop-opacity="0"/></linearGradient>`;

/** For `<defs>`: `side` and then `light` fill a side, and `rim` is the line around the top. */
export const LIGHT =
  '<linearGradient id="side"><stop offset="0" stop-color="#2f5cf0"/><stop offset=".5" stop-color="#2148d2"/><stop offset="1" stop-color="#0f2580"/></linearGradient>' +
  '<linearGradient id="rim"><stop offset="0" stop-color="#4d79ff"/><stop offset=".18" stop-color="#e6edff"/><stop offset=".42" stop-color="#5a82ff"/><stop offset=".7" stop-color="#2f55d8"/><stop offset=".86" stop-color="#b9ccff"/><stop offset="1" stop-color="#4d79ff"/></linearGradient>' +
  fade("low", "#0a1a66") + fade("mid", "#5f8bff") + fade("high", "#dbe6ff") +
  `<pattern id="light" patternUnits="userSpaceOnUse" width="${WIDE}" height="${HIGH}">${streaks}</pattern>`;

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
