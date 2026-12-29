import { useState } from "recur";
import { Cloud, Drop, Moon, Refresh, Sun, Wind } from "./icons";
import { cities } from "./data";
import type { Sky } from "./data";
import "./app.css";

function Small({ sky }: { sky: Sky }) {
  return sky === "sun" ? <Sun size={22} still /> : sky === "rain" ? <Drop size={22} /> : <Moon size={22} />;
}

/** The moving picture beside the temperature. */
function Scene({ sky }: { sky: Sky }) {
  return (
    <div className="scene">
      {sky === "sun" && <Sun size={132} />}
      {sky === "night" && <Moon size={110} />}
      {sky === "rain" && <Cloud size={150} name="heavy" />}
      {sky === "rain" && <div className="drops">{["a", "b", "c", "d"].map((n) => <Drop key={n} size={18} name={"fall " + n} />)}</div>}
      <Cloud size={sky === "rain" ? 84 : 72} name="drift" />
    </div>
  );
}

export default function App() {
  const [at, setAt] = useState(0);
  const [moving, setMoving] = useState(true);
  const [busy, setBusy] = useState(false);
  const [times, setTimes] = useState(0);

  function refresh() {
    if (busy) return;
    setBusy(true);
    setTimeout(() => {
      setBusy(false);
      setTimes((n) => n + 1);
    }, 900);
  }

  const shown = cities.filter((_, i) => i === at);
  return shown.map((city) => (
    <div key="app" className={"app " + city.sky + (moving ? "" : " still")}>
      <nav className="cities" aria-label="เมือง">
        {cities.map((c, i) => (
          <button key={c.name} className={i === at ? "city on" : "city"} onClick={() => setAt(i)}>
            <Small sky={c.sky} />
            <span className="where">{c.name}</span>
            <span className="deg">{c.now}°</span>
          </button>
        ))}
        <button className="motion" onClick={() => setMoving(!moving)}>{moving ? "หยุดภาพเคลื่อนไหว" : "เปิดภาพเคลื่อนไหว"}</button>
      </nav>

      <main className="main">
        <section key={city.name} className="now">
          <div>
            <h1>{city.name}</h1>
            <p className="big">{city.now}°</p>
            <p>{city.says}</p>
            <p className="range">สูงสุด {city.high}° ต่ำสุด {city.low}°</p>
          </div>
          <Scene sky={city.sky} />
        </section>

        <section className="card hours">
          {city.hours.map((h) => (
            <div key={h.time} className="hour">
              <span className="time">{h.time}</span>
              <Small sky={h.sky} />
              <strong>{h.degrees}°</strong>
            </div>
          ))}
        </section>

        <div className="two">
          <section className="card">
            {city.days.map((d) => (
              <div key={d.name} className="day">
                <span className="time">{d.name}</span>
                <Small sky={d.sky} />
                <span className="low">{d.low}°</span>
                <div className="track"><div className={"bar from" + d.from + " long" + d.long} /></div>
                <span>{d.high}°</span>
              </div>
            ))}
          </section>
          <section className="card facts">
            <div className="fact"><Drop size={20} /><span>โอกาสฝน</span><strong>{city.rain}%</strong></div>
            <div className="fact"><Wind size={20} /><span>ลม</span><strong>{city.wind} กม./ชม.</strong></div>
            <button className="refresh" onClick={refresh} disabled={busy}><Refresh busy={busy} />{busy ? "กำลังโหลด" : "โหลดใหม่"}</button>
            <p className="hint">ข้อมูลสมมติ โหลดแล้ว {times} ครั้ง</p>
          </section>
        </div>
      </main>
    </div>
  ));
}
