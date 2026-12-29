import { useState } from "recur";
import badge from "./badge.svg";
import sun from "./icons/sun.svg";
import "./app.css";

function Heart({ size }: { size: number }) {
  return (
    <svg className="heart" width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-label="หัวใจ">
      <path d="M12 21l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21z" />
    </svg>
  );
}

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <main className="page">
      <div className="row">
        <Heart size={24} />
        <Heart size={48} />
        <Heart size={96} />
        <svg className="line" width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-2.82 1.17V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 7.2 19.7l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 3.2 14H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.3 7.2l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 10 3.09V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 2.82 1.17l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 20.8 10H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
        </svg>
        <svg className="line" width="96" height="96" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1">
          <path d="M3 6h18M3 12h18M3 18h18" />
        </svg>
      </div>
      <div className="row">
        <svg width="120" height="100" viewBox="0 0 120 100" fill="none" stroke="#0f172a" strokeWidth="12">
          <polyline points="15,40 40,15 65,40" strokeLinejoin="miter" />
          <polyline points="15,70 40,45 65,70" strokeLinejoin="round" strokeLinecap="round" />
          <polyline points="75,40 90,15 105,40" strokeLinejoin="bevel" strokeLinecap="square" />
          <path d="M75 60 L110 66 L75 72" strokeWidth="4" strokeMiterlimit="20" />
          <path d="M75 82 L110 88 L75 94" strokeWidth="4" />
        </svg>
        <svg width="120" height="100" viewBox="0 0 120 100">
          <rect x="5" y="5" width="50" height="40" rx="10" fill="#22c55e" stroke="#14532d" strokeWidth="3" />
          <ellipse cx="88" cy="25" rx="26" ry="16" fill="#f97316" fillOpacity={0.5} />
          <line x1="5" y1="60" x2="115" y2="60" stroke="#dc2626" strokeWidth="4" strokeDasharray="14 6" />
          <line x1="5" y1="72" x2="115" y2="72" stroke="#2563eb" strokeWidth="4" strokeDasharray="0 10" strokeLinecap="round" />
          <circle cx="60" cy="85" r="9" fill="none" stroke="#7c3aed" strokeWidth="4" strokeDasharray="28 100" strokeDashoffset="-8" />
        </svg>
        <svg width="100" height="100" viewBox="0 0 100 100">
          <path fillRule="evenodd" fill="#0891b2" d="M50 5L79 95 5 38H95L21 95Z" />
          <path fill="#be185d" d="M50 40a10 10 0 1 0 .01 0zM50 45a5 5 0 1 1-.01 0z" />
        </svg>
        <svg width="100" height="100" viewBox="0 0 100 100" fill="#334155">
          <g transform="translate(50 50)">
            <rect x="-5" y="-45" width="10" height="20" />
            <rect x="-5" y="-45" width="10" height="20" transform="rotate(60)" />
            <rect x="-5" y="-45" width="10" height="20" transform="rotate(120)" fill="#ef4444" />
            <g transform="rotate(180) scale(1.1)"><rect x="-5" y="-45" width="10" height="20" /></g>
            <rect x="-5" y="-45" width="10" height="20" transform="rotate(-60) skewX(10)" fill="#eab308" />
          </g>
          <path d="M50 38Q60 50 50 62T50 38" fill="none" stroke="#000" strokeWidth="2" />
        </svg>
        <svg className="turned" width="80" height="80" viewBox="0 0 80 80">
          <rect x="10" y="10" width="60" height="60" fill="#0ea5e9" />
          <path d="M20 40h40M40 20v40" stroke="white" strokeWidth="6" />
        </svg>
      </div>
      <div className="row">
        <img src={badge} alt="เหรียญ" />
        <img src={badge} alt="เหรียญ" width={60} />
        <img className="cover" src={badge} alt="เหรียญ" />
        <img src={sun} alt="ดวงอาทิตย์" width="64" height="64" />
        <div className="half"><svg viewBox="0 0 40 20" className="wide"><rect width="40" height="20" fill="#cbd5e1" /><circle cx="20" cy="10" r="8" fill="#475569" /></svg></div>
        <svg className="tall" viewBox="0 0 20 40"><rect width="20" height="40" fill="#fca5a5" /><path d="M0 0L20 40" stroke="#7f1d1d" /></svg>
      </div>
      <button className="more" onClick={() => setOpen(!open)}>
        <svg className={open ? "arrow open" : "arrow"} width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2"><path d="M3 6l5 5 5-5" /></svg>
        More
      </button>
      {open && <p>opened</p>}
    </main>
  );
}
