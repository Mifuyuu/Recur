import type { CSSProperties, ReactNode } from "react";
import { BEAT, LIGHT, MARKS, SIDES, beat, side } from "./light";

// The two parts of docs/brand/icon.svg, on a square of 100.
export const LEG = "M0 0H64A33 33 0 0 1 77.74 63L100 100H64L28 40H0Z";
export const ECHO = "M24.03 47L55.83 100H37.83L6.03 47ZM0 50.56L29.66 100H20.66L0 65.56Z";

/** Something flat, seen from above and from the side. */
const Flat = ({ x, y, children }: { x: number; y: number; children: ReactNode }) => <g transform={`translate(${x} ${y}) matrix(.866 -.5 .866 .5 0 0)`}>{children}</g>;

const Square = ({ size, ...rest }: { size: number; fill: string; stroke?: string; strokeWidth?: number }) => <rect x={-size / 2} y={-size / 2} width={size} height={size} rx={size * 0.14} {...rest} />;

/** A square with a thickness. */
function Slab({ x, y, size, height }: { x: number; y: number; size: number; height: number }) {
  return (
    <>
      {SIDES.map((fill) => (
        <path d={side(x, y, size, height)} fill={`url(#${fill})`} key={fill} />
      ))}
      <Flat x={x} y={y}>
        <Square size={size} fill="#0d1530" stroke="url(#rim)" strokeWidth={1.3} />
      </Flat>
    </>
  );
}

// Each stands off the middle of a side, never off a corner.
const PROGRAMS = [
  { name: "Windows", mark: MARKS.win, x: 74, y: 491, way: "M198 420 78 489" },
  { name: "Linux", mark: MARKS.linux, x: 486, y: 491, way: "M362 420 482 489" },
  { name: "macOS", mark: MARKS.mac, x: 74, y: 241, way: "M213 321 78 243" },
];

/** Source files fall into Recur, one set at a time, and programs come out. The times fit those of `.sheet` in home.css. */
export default function Machine({ label }: { label: string }) {
  return (
    <svg className="machine" viewBox="0 0 560 590" role="img" aria-label={label}>
      <defs dangerouslySetInnerHTML={{ __html: LIGHT }} />
      <defs>
        <radialGradient id="glow">
          <stop offset="0" stopColor="#3f6dff" stopOpacity="0.75" />
          <stop offset="1" stopColor="#3f6dff" stopOpacity="0" />
        </radialGradient>
      </defs>
      <ellipse className="glow" cx="280" cy="385" rx="270" ry="165" fill="url(#glow)" />
      <style>{BEAT}</style>
      <path d={PROGRAMS.map((p) => p.way).join("")} fill="none" stroke="#5d82f5" strokeWidth="1.5" opacity="0.6" />
      <g dangerouslySetInnerHTML={{ __html: PROGRAMS.map((p) => beat(p.way, 7, 4)).join("") }} />
      {PROGRAMS.map(({ name, mark, x, y }) => (
        <g key={name}>
          <Slab x={x} y={y} size={62} height={12} />
          <g transform={`translate(${x} ${y}) scale(.8 .52)`} dangerouslySetInnerHTML={{ __html: mark }} />
          <text x={x} y={y + 75} fill="#dbe4ff" fontSize="18" textAnchor="middle">
            {name}
          </text>
        </g>
      ))}
      <Slab x={280} y={360} size={196} height={30} />
      {/* Lying down as well, but turned to whoever looks at it. */}
      <g transform="translate(280 360) scale(1.22 .7) translate(-50 -50)">
        <path d={LEG} fill="#fff" />
        <path d={ECHO} fill="#4d79ff" />
      </g>
      {["App.tsx", "app.css", "recur.json"].map((name, i) => (
        <g className="sheet" style={{ animationDelay: `${i * 0.6}s`, "--still": `${i * 90}px` } as CSSProperties} key={name}>
          <Flat x={280} y={100}>
            <Square size={196} fill="#4d79ff14" stroke="#9db5ff" strokeWidth={1.5} />
            <text y="82" fill="#dbe4ff" fontSize="19" textAnchor="middle" className="code">
              {name}
            </text>
          </Flat>
        </g>
      ))}
    </svg>
  );
}
