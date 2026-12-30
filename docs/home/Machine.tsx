import type { CSSProperties, ReactNode } from "react";

// The two parts of docs/brand/icon.svg, on a square of 100.
export const LEG = "M0 0H64A33 33 0 0 1 77.74 63L100 100H64L28 40H0Z";
export const ECHO = "M24.03 47L55.83 100H37.83L6.03 47ZM0 50.56L29.66 100H20.66L0 65.56Z";

/** Something flat, seen from above and from the side. */
const Flat = ({ x, y, children }: { x: number; y: number; children: ReactNode }) => <g transform={`translate(${x} ${y}) matrix(.866 -.5 .866 .5 0 0)`}>{children}</g>;

const Square = ({ size, ...rest }: { size: number; fill: string; stroke?: string; strokeWidth?: number }) => <rect x={-size / 2} y={-size / 2} width={size} height={size} rx={size * 0.14} {...rest} />;

/** A square with a thickness, made of the same square again and again. */
function Slab({ x, y, size, height, top, side }: { x: number; y: number; size: number; height: number; top: string; side: string }) {
  return (
    <>
      {Array.from({ length: height }, (_, i) => (
        <Flat x={x} y={y + height - i} key={i}>
          <Square size={size} fill={side} />
        </Flat>
      ))}
      <Flat x={x} y={y}>
        <Square size={size} fill={top} stroke="#7d9dff" strokeWidth={1.5} />
      </Flat>
    </>
  );
}

/** Source files fall into Recur, and programs come out. */
export default function Machine({ label }: { label: string }) {
  return (
    <svg className="machine" viewBox="0 0 560 590" role="img" aria-label={label}>
      <defs>
        <linearGradient id="side" x1="0" x2="1">
          <stop offset="0" stopColor="#4d79ff" />
          <stop offset="1" stopColor="#16339c" />
        </linearGradient>
        <radialGradient id="glow">
          <stop offset="0" stopColor="#3f6dff" stopOpacity="0.75" />
          <stop offset="1" stopColor="#3f6dff" stopOpacity="0" />
        </radialGradient>
      </defs>
      <ellipse className="glow" cx="280" cy="385" rx="270" ry="165" fill="url(#glow)" />
      <g fill="none" stroke="#5d82f5" strokeWidth="1.5">
        <path d="M198 420 92 481M362 420 468 481" opacity="0.6" />
        <path className="pulse" d="M198 420 92 481" pathLength={100} />
        <path className="pulse later" d="M362 420 468 481" pathLength={100} />
      </g>
      <Slab x={88} y={483} size={62} height={12} top="#0d1530" side="url(#side)" />
      <Slab x={472} y={483} size={62} height={12} top="#0d1530" side="url(#side)" />
      <g fill="#dbe4ff" fontSize="15" textAnchor="middle">
        <text x="88" y="556">Windows</text>
        <text x="472" y="556">Linux</text>
      </g>
      {[88, 472].map((x) => (
        <Flat x={x} y={483} key={x}>
          <path d="M-13-9h26v18h-26zM-13-3.500h26" fill="none" stroke="#9db5ff" strokeWidth="2" />
        </Flat>
      ))}
      <Slab x={280} y={360} size={196} height={30} top="#0d1530" side="url(#side)" />
      {/* Lying down as well, but turned to whoever looks at it. */}
      <g transform="translate(280 360) scale(1.22 .7) translate(-50 -50)">
        <path d={LEG} fill="#fff" />
        <path d={ECHO} fill="#4d79ff" />
      </g>
      {["App.tsx", "app.css", "recur.json"].map((name, i) => (
        <g className="sheet" style={{ animationDelay: `${i * -2}s`, "--still": `${i * 90}px` } as CSSProperties} key={name}>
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
