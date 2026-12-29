import { useEffect, useRef, useState } from "react";
import type { Words } from "./App";

type Pair = [recur: number, tauri: number];
// Recur v0.4 and Tauri on one Windows 11 computer, the median of 3 rounds: docs/MEMORY.md
const APPS = [
  ["Counter", "ตัวนับเลข"],
  ["1,000 rows", "1,000 แถว"],
  ["Task board", "กระดานงาน"],
];
const METRICS: { en: string; th: string; unit: string; of: (Pair | null)[] }[] = [
  { en: "Memory when idle", th: "แรมตอนเปิดทิ้งไว้", unit: "MB", of: [[3.1, 71.2], [7.6, 94.4], [4.9, 72.6]] },
  { en: "Memory after use", th: "แรมหลังใช้งาน", unit: "MB", of: [[3.2, 75.7], [8.6, 122.5], [5.3, 90.1]] },
  { en: "Time to first picture", th: "เวลาจนเห็นภาพแรก", unit: "ms", of: [[115, 666], [197, 681], [134, 680]] },
  { en: "CPU time during use", th: "เวลา CPU ตอนใช้งาน", unit: "ms", of: [[328, 1359], [1000, 1328], [1469, 2641]] },
  { en: "Click to screen", th: "กดแล้วจอเปลี่ยน", unit: "ms", of: [[28, 33], [29, 34], null] },
];

/** The number on its way to `to`. Starts there, so the page is complete before anything moves. */
function useCount(to: number) {
  const [now, setNow] = useState(to);
  const last = useRef(to);
  useEffect(() => {
    const from = last.current;
    if (from === to) return;
    let frame = 0;
    const start = performance.now();
    const quick = to === 0 || matchMedia("(prefers-reduced-motion: reduce)").matches;
    const step = (time: number) => {
      const part = quick ? 1 : Math.min(1, Math.max(0, (time - start) / 1100));
      last.current = from + (to - from) * (1 - (1 - part) ** 3);
      setNow(last.current);
      if (part < 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [to]);
  return now;
}

function Bar({ name, value, largest, unit, shown }: { name: string; value: number; largest: number; unit: string; shown: boolean }) {
  const now = useCount(shown ? value : 0);
  return (
    <div className={`bar ${name.toLowerCase()}`}>
      <span>{name}</span>
      <div>
        <i style={{ width: `${(now / largest) * 100}%` }} />
      </div>
      <b>
        {now.toLocaleString("en", { minimumFractionDigits: value % 1 ? 1 : 0, maximumFractionDigits: value % 1 ? 1 : 0 })} <small>{unit}</small>
      </b>
    </div>
  );
}

export default function Compare({ t }: { t: Words }) {
  const [app, setApp] = useState(0);
  const [shown, setShown] = useState(true);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (box.current!.getBoundingClientRect().top < innerHeight) return;
    setShown(false);
    const seen = new IntersectionObserver(([entry]) => entry.isIntersecting && (setShown(true), seen.disconnect()), { rootMargin: "0px 0px -25% 0px" });
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, []);

  return (
    <div ref={box}>
      <div className="tabs" role="group" aria-label={t("App", "แอป")}>
        {APPS.map(([en, th], i) => (
          <button type="button" key={en} aria-pressed={i === app} onClick={() => setApp(i)}>
            {t(en, th)}
          </button>
        ))}
      </div>
      <div className="metrics">
        {METRICS.map(({ en, th, unit, of }) => {
          const pair = of[app];
          const times = pair ? pair[1] / pair[0] : 0;
          return (
            <div className="metric" key={en}>
              <h3>{t(en, th)}</h3>
              {pair ? (
                <>
                  <p className="times">
                    {times < 1.25 ? t("About even", "พอ ๆ กัน") : <>{times < 10 ? times.toFixed(1) : Math.round(times)}× <small>{t("less", "น้อยกว่า")}</small></>}
                  </p>
                  <div className="bars">
                    <Bar name="Recur" value={pair[0]} largest={Math.max(...pair)} unit={unit} shown={shown} />
                    <Bar name="Tauri" value={pair[1]} largest={Math.max(...pair)} unit={unit} shown={shown} />
                  </div>
                </>
              ) : (
                <p className="times none">{t("Not measured", "ไม่ได้วัด")}</p>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
