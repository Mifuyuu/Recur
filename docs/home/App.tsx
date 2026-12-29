import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";

const BASE = import.meta.env.BASE_URL;
const REPO = "https://github.com/Mifuyuu/Recur";

/** A full screen. With `stops` it stays in place while `--p` goes from 0 to 1, and the keys halt at each stop. */
function Scene({ name, stops, children }: { name: string; stops?: number[]; children: ReactNode }) {
  return (
    <section className={`scene ${name}`} data-stops={(stops ?? [0]).join(" ")} style={{ "--screens": stops ? stops.length * 1.2 : undefined } as CSSProperties}>
      <div className={stops ? "view pinned" : "view"}>{children}</div>
    </section>
  );
}

/** Where the page halts, in pixels from the top. */
const halts = () => {
  const all = [...document.querySelectorAll<HTMLElement>(".scene")].flatMap((scene) => {
    const room = scene.offsetHeight - (scene.firstElementChild as HTMLElement).offsetHeight;
    return scene.dataset.stops!.split(" ").map((stop) => Math.round(scene.offsetTop + room * +stop));
  });
  return [...new Set(all)];
};

function Deck({ t }: { t: Words }) {
  const [at, setAt] = useState(0);
  const [count, setCount] = useState(0);

  const going = useRef<{ to: number; frame: number }>(null);

  function stop() {
    if (going.current) cancelAnimationFrame(going.current.frame);
    going.current = null;
  }
  /** Slower than the browser's own smooth scrolling, which is over before the eye can follow a scene. */
  function go(by: 1 | -1) {
    const from = scrollY;
    const at = going.current?.to ?? from;
    const to = by > 0 ? halts().find((y) => y > at + 4) : halts().findLast((y) => y < at - 4);
    stop();
    if (to === undefined) return;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return scrollTo(0, to);
    const start = performance.now();
    const step = (now: number) => {
      const part = Math.min(1, Math.max(0, (now - start) / 1300));
      scrollTo(0, from + (to - from) * (part < 0.5 ? 4 * part ** 3 : 1 - (2 - 2 * part) ** 3 / 2));
      going.current = part < 1 ? { to, frame: requestAnimationFrame(step) } : null;
    };
    going.current = { to, frame: requestAnimationFrame(step) };
  }

  useEffect(() => {
    let frame = 0;
    function update() {
      frame = 0;
      for (const scene of document.querySelectorAll<HTMLElement>(".scene")) {
        const room = scene.offsetHeight - (scene.firstElementChild as HTMLElement).offsetHeight;
        // A scene without room to scroll shows how it ends. That is also how it looks without JavaScript.
        if (room > 1) scene.style.setProperty("--p", String(Math.min(1, Math.max(0, -scene.getBoundingClientRect().top / room))));
        else scene.style.removeProperty("--p");
      }
      const all = halts();
      setCount(all.length);
      setAt(Math.max(0, all.findLastIndex((y) => y <= scrollY + innerHeight / 3)));
    }
    const later = () => void (frame ||= requestAnimationFrame(update));
    const key = (e: KeyboardEvent) => {
      if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
      if (e.key === "ArrowRight") go(1);
      if (e.key === "ArrowLeft") go(-1);
    };
    update();
    addEventListener("scroll", later, { passive: true });
    addEventListener("resize", later);
    addEventListener("keydown", key);
    // Whoever scrolls takes over.
    addEventListener("wheel", stop, { passive: true });
    addEventListener("touchstart", stop, { passive: true });
    return () => {
      stop();
      cancelAnimationFrame(frame);
      removeEventListener("scroll", later);
      removeEventListener("resize", later);
      removeEventListener("keydown", key);
      removeEventListener("wheel", stop);
      removeEventListener("touchstart", stop);
    };
  }, []);

  // Without JavaScript the buttons would do nothing.
  if (!count) return null;
  return (
    <nav className="deck" aria-label={t("Presentation", "งานนำเสนอ")}>
      <button type="button" onClick={() => go(-1)} disabled={at === 0} aria-label={t("Back (left arrow key)", "ย้อนกลับ (ปุ่มลูกศรซ้าย)")} title={t("Back (left arrow key)", "ย้อนกลับ (ปุ่มลูกศรซ้าย)")}>
        <Arrow back />
      </button>
      <span>
        {at + 1} / {count}
      </span>
      <button type="button" onClick={() => go(1)} disabled={at === count - 1} aria-label={t("Next (right arrow key)", "ถัดไป (ปุ่มลูกศรขวา)")} title={t("Next (right arrow key)", "ถัดไป (ปุ่มลูกศรขวา)")}>
        <Arrow />
      </button>
    </nav>
  );
}

const Arrow = ({ back }: { back?: boolean }) => (
  <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
    <path d={back ? "M12 4 6 10l6 6" : "m8 4 6 6-6 6"} fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
  </svg>
);

type Words = (en: string, th: string) => string;

// Lines of examples/counter/src/App.tsx, and what `recur build` makes of each.
const CODE = [
  ["const [count, setCount] = useState(0);", "let (v1_count, v2_setCount) = cx.use_state::<f64>(0, |st| 0.0f64);"],
  ["const [step, setStep] = useState(1);", "let (v3_step, v4_setStep) = cx.use_state::<f64>(1, |st| 1.0f64);"],
  ['<div className={count < 0 ? "number negative" : "number"}>', '{ let c = (if (v1_count < 0.0f64) { Str::Static("number negative") } else { Str::Static("number") }); cx.open_dynamic(Tag::Div, 9, &c); }'],
  ["  {count}", "{ let t = Str::from(num(v1_count)); cx.text(10, t); }"],
  ["</div>", "cx.close();"],
];
// From the code section of the counter.exe that came out.
const BYTES =
  "89 c0 e8 6e 14 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 05 66 01 1c 00 eb 0d 49 39 c8 76 1e 48 8d 04 89 48 8d 04 c2 80 38 0a 48 8b 50 18 75 06 48 8b 40 10 eb 02 31 c0 48 83 c4 28 c3 48 8d 05 ca 01 1c 00 4c 89 c2 49 89 c0 e8 1c 14 1b 00 0f 0b 48 83 ec 28 80 f9 57 75 09 48 8d 05 1d 01 1c 00 eb 10 0f b6 c9 49 39 c8 76 1a 48 8d 04 89 48 8d 04 c2 80 38 1a 75 06 48 8b 40 08 eb 02 31 c0 48 83 c4 28 c3 48 8d 05 82 01 1c 00 4c 89 c2 49 89 c0 e8 d4 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d cc 00 1c 00 eb 0d 49 39 c8 76 21 48 8d 04 89 48 8d 0c c2 31 d2 80 39 09 48 0f 44 51 18 b8 01 00 00 00 48 0f 44 41 10 48 83 c4 28 c3 48 8d 05 2d 01 1c 00 4c 89 c2 49 89 c0 e8 7f 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d 77 00 1c 00 eb 0d 49 39 c8 76 1a 48 8d 04 89 48 8d 0c c2 31 c0 80 39 05 0f 94 c0 f3 0f 10 41 04 48 83 c4 28 c3 48 8d 05 df 00 1c 00 4c 89 c2 49 89 c0 e8 31 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d 29 00 1c 00 eb 0d 49 39 c8 76 1a 48 8d 04 89 48 8d 0c c2 31 c0 80 39 04 0f 94 c0 f2 0f 10 41 08 48 83 c4 28 c3 48 8d 05 91 00 1c 00 4c 89 c2 49 89 c0 e8 e3 12";

function Compile({ t }: { t: Words }) {
  return (
    <Scene name="compile" stops={[0, 0.5, 1]}>
      <h2>{t("Every line is compiled before it runs.", "ทุกบรรทัดถูกแปลงก่อนเริ่มทำงาน")}</h2>
      <div className="code">
        {CODE.map(([tsx, rust]) => (
          <div className="line" key={tsx}>
            <code className="tsx">{tsx}</code>
            <code className="rust">{rust}</code>
          </div>
        ))}
        <code className="bytes" aria-hidden="true">{BYTES}</code>
        <i className="head one" />
        <i className="head two" />
      </div>
      <ol className="files">
        <li>
          <b>App.tsx</b> {t("What you write", "สิ่งที่คุณเขียน")}
        </li>
        <li>
          <b>app.rs</b> {t("Rust, with every type checked", "ภาษา Rust ที่ตรวจชนิดครบ")}
        </li>
        <li>
          <b>counter.exe</b> {t("One file of 2.8 MB", "ไฟล์เดียว 2.8 MB")}
        </li>
      </ol>
    </Scene>
  );
}

function Opening({ t }: { t: Words }) {
  const [shown, setShown] = useState(true);
  const bars = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  function play() {
    clearTimeout(timer.current);
    setShown(false);
    // A moment of nothing first, so that the eye is ready.
    timer.current = setTimeout(() => setShown(true), 600);
  }
  useEffect(() => {
    const seen = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return;
        seen.disconnect();
        play();
      },
      { threshold: 1 },
    );
    seen.observe(bars.current!);
    return () => {
      seen.disconnect();
      clearTimeout(timer.current);
    };
  }, []);

  return (
    <Scene name="opening">
      <h2>{t("Opening it, in real time.", "เปิดแอป ด้วยเวลาจริง")}</h2>
      <div className={shown ? "bars shown" : "bars"} ref={bars}>
        {([["Recur", 115], ["Tauri", 666]] as const).map(([name, ms]) => (
          <div className={`bar ${name.toLowerCase()}`} key={name}>
            <i style={{ width: `${(ms / 666) * 100}%`, transitionDuration: `${ms}ms` }} />
            <p>
              {name} <b>{ms} ms</b>
            </p>
          </div>
        ))}
      </div>
      <div className="after">
        <p>
          {t(
            "From starting the program to its first picture. After that the two feel alike: a click shows after 28\u00a0ms in Recur and 33\u00a0ms in Tauri.",
            "นับจากเริ่มโปรแกรมจนเห็นภาพแรก หลังจากนั้นทั้งคู่ตอบสนองใกล้กัน กดแล้วเห็นผลใน 28\u00a0ms กับ 33\u00a0ms",
          )}
        </p>
        <button type="button" onClick={play}>
          {t("Play again", "เล่นอีกครั้ง")}
        </button>
      </div>
    </Scene>
  );
}

const PARTS: [string, string, string, string, string][] = [
  ["WINDOW", "Your own title bar", "Drawn in TSX, with snapping and resizing kept.", "แถบหัวหน้าต่างของคุณเอง", "วาดด้วย TSX ยังจัดชิดขอบและปรับขนาดได้"],
  ["guide/long-lists", "100,000 rows", "Only the rows near the screen exist.", "รายการ 100,000 แถว", "สร้างเฉพาะแถวที่อยู่ใกล้จอ"],
  ["guide/network", "Permissions in one file", "An app reaches only what it lists.", "สิทธิ์อยู่ในไฟล์เดียว", "แอปเข้าถึงได้เฉพาะที่เขียนไว้"],
  ["guide/files", "Saves that hold", "Written whole, then swapped in.", "ข้อมูลไม่หายง่าย", "เขียนให้เสร็จก่อน แล้วจึงสลับแทน"],
  ["guide/dark-mode", "Dark mode", "Follow the system, or let people choose.", "โหมดมืด", "ตามระบบ หรือให้ผู้ใช้เลือก"],
  ["guide/native", "Rust commands", "Heavy work, called from TypeScript.", "คำสั่ง Rust", "งานหนักที่เรียกจาก TypeScript"],
  ["INSTALLER", "Installers", "One setup file, no administrator needed.", "ตัวติดตั้ง", "ไฟล์เดียว ไม่ต้องเป็นผู้ดูแลเครื่อง"],
  ["UPDATE", "Signed updates", "Apps update themselves, with your key.", "อัปเดตที่เซ็นแล้ว", "แอปอัปเดตตัวเองด้วยกุญแจของคุณ"],
];

export default function App({ thai }: { thai: boolean }) {
  const t: Words = (en, th) => (thai ? th : en);
  const doc = (page: string) => `${BASE}${thai ? "th/" : ""}${page}.html`;

  return (
    <>
      <header>
        <img src={`${BASE}logo-dark.svg`} alt="Recur" width="109" height="28" />
        <nav aria-label={t("Site", "เว็บไซต์")}>
          <a href={doc("start")}>{t("Docs", "คู่มือ")}</a>
          <a href={doc("tutorial/1-screen")}>{t("Tutorial", "บทเรียน")}</a>
          <a href={REPO}>GitHub</a>
          <a href={thai ? BASE : `${BASE}th/`} lang={thai ? "en" : "th"}>
            {thai ? "English" : "ไทย"}
          </a>
        </nav>
      </header>
      <main>
        <Scene name="title">
          <h1>
            <span>{t("Write it like React.", "เขียนแบบ React")}</span> <span>{t("Ship it without a browser.", "ส่งมอบแบบไม่มีเบราว์เซอร์")}</span>
          </h1>
          <div className="under">
            <p>{t("Recur turns .tsx and .css into one desktop program.", "Recur แปลง .tsx และ .css เป็นโปรแกรมไฟล์เดียว")}</p>
            <a className="button" href={doc("start")}>
              {t("Make your first app", "ทำแอปแรก")}
            </a>
          </div>
        </Scene>

        <Scene name="layers" stops={[0, 1]}>
          <h2>
            <span>{t("A web app on the desktop brings a browser along.", "เว็บแอปบนเดสก์ท็อป\nต้องพกเบราว์เซอร์มาด้วย")}</span> <span className="then">{t("Recur takes it out.", "Recur เอาออก")}</span>
          </h2>
          <div className="stack">
            <p className="app">
              {t("Your app", "แอปของคุณ")} <small>{t("compiled, with a small runtime inside", "แปลงแล้ว มีรันไทม์เล็ก ๆ อยู่ในตัว")}</small>
            </p>
            <p className="out">{t("JavaScript engine", "ตัวรัน JavaScript")}</p>
            <p className="out">{t("HTML and CSS engine", "ตัววาด HTML และ CSS")}</p>
            <p className="out">{t("Browser processes", "โพรเซสของเบราว์เซอร์")}</p>
            <p className="system">{t("Windows or Linux", "Windows หรือ Linux")}</p>
          </div>
        </Scene>

        <Compile t={t} />

        <Scene name="memory" stops={[0, 1]}>
          <div className="says">
            <h2>{t("The same app in Tauri needs 23 times the memory.", "แอปเดียวกันบน Tauri ใช้แรม 23 เท่า")}</h2>
            <p>
              {t("A counter app, built twice from the same files and left idle. The squares are to scale. ", "แอปตัวนับเลขที่สร้างจากไฟล์ชุดเดียวกัน เปิดทิ้งไว้เฉย ๆ พื้นที่สี่เหลี่ยมเป็นไปตามจริง ")}
              <a href={doc("MEMORY")}>{t("How it was measured", "ดูวิธีวัด")}</a>
            </p>
          </div>
          <div className="squares">
            <p className="tauri">
              Tauri <b>71.2 MB</b>
            </p>
            <p className="recur">
              Recur <b>3.1 MB</b>
            </p>
          </div>
          <p className="first" aria-hidden="true">
            <b>3.1 MB</b> {t("This much memory runs a Recur app.", "แรมเท่านี้ก็เปิดแอป Recur ได้")}
          </p>
        </Scene>

        <Opening t={t} />

        <Scene name="known">
          <h2>{t("You already know how to write it.", "คุณเขียนเป็นอยู่แล้ว")}</h2>
          <p className="words" translate="no">
            useState useEffect useRef props children key map async await flex grid @media transition
          </p>
          <p>
            {t("The compiler is stricter than React, and npm packages do not run in it. ", "ตัวแปลเข้มกว่า React และใช้แพ็กเกจจาก npm ไม่ได้ ")}
            <a href={doc("from-react")}>{t("See what is different", "ดูสิ่งที่ต่างออกไป")}</a>
          </p>
        </Scene>

        <Scene name="parts">
          <h2>{t("The rest of a desktop app comes with it.", "ส่วนที่เหลือของแอปเดสก์ท็อป มีให้แล้ว")}</h2>
          <ul>
            {PARTS.map(([page, en, enText, th, thText]) => (
              <li key={page}>
                <a href={doc(page)}>{t(en, th)}</a>
                <p>{t(enText, thText)}</p>
              </li>
            ))}
          </ul>
        </Scene>

        <Scene name="start">
          <h2>{t("Open your first window.", "เปิดหน้าต่างแรกของคุณ")}</h2>
          <pre tabIndex={0}>
            <code>{`git clone ${REPO}.git\ncd Recur\ncargo install --path crates/recur-cli\n\nrecur new my-app\nrecur dev my-app`}</code>
          </pre>
          <div className="under">
            <p>
              {t(
                "You need Rust 1.97 or later. Recur has not reached 1.0. It is tested on Windows 11 and Ubuntu, and does not run on macOS yet.",
                "ต้องมี Rust 1.97 ขึ้นไป Recur ยังไม่ถึงรุ่น 1.0 ลองแล้วบน Windows 11 และ Ubuntu ยังใช้บน macOS ไม่ได้",
              )}
            </p>
            <a className="button" href={doc("start")}>
              {t("Read the installation guide", "อ่านวิธีติดตั้ง")}
            </a>
          </div>
        </Scene>
      </main>
      <Deck t={t} />
    </>
  );
}
