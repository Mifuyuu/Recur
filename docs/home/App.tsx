import { useState } from "react";
import Beams from "./Beams";
import Compare from "./Compare";
import Machine from "./Machine";

declare const VERSION: string; // from vite.config.ts
const BASE = import.meta.env.BASE_URL;
const REPO = "https://github.com/Mifuyuu/Recur";
const START = `git clone ${REPO}.git\ncd Recur\ncargo install --path crates/recur-cli\n\nrecur new my-app\nrecur dev my-app`;

export type Words = (en: string, th: string) => string;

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


const KNOWN = ["useState", "useEffect", "useRef", "props", "children", "async / await", "flex", "grid"];

const MORE: [string, string, string, string, string][] = [
  ["WINDOW", "Your own title bar", "Drawn in TSX, with snapping and resizing kept.", "แถบหัวหน้าต่างของคุณเอง", "วาดด้วย TSX ยังจัดชิดขอบและปรับขนาดได้"],
  ["guide/dark-mode", "Dark mode", "Follow the system, or let people choose.", "โหมดมืด", "ตามระบบ หรือให้ผู้ใช้เลือก"],
  ["guide/files", "Saves that hold", "Files are written whole, then swapped in.", "ข้อมูลไม่หายง่าย", "เขียนไฟล์ให้เสร็จก่อน แล้วจึงสลับแทน"],
  ["guide/native", "Rust commands", "Heavy work, called from TypeScript.", "คำสั่ง Rust", "งานหนักที่เรียกจาก TypeScript"],
  ["INSTALLER", "Installers", "One setup file, no administrator needed.", "ตัวติดตั้ง", "ไฟล์เดียว ไม่ต้องเป็นผู้ดูแลเครื่อง"],
  ["UPDATE", "Signed updates", "Apps update themselves, with your key.", "อัปเดตที่เซ็นแล้ว", "แอปอัปเดตตัวเองด้วยกุญแจของคุณ"],
];

function Commands({ t }: { t: Words }) {
  const [copied, setCopied] = useState(false);
  return (
    <div className="panel commands">
      <pre tabIndex={0}>
        <code>{START}</code>
      </pre>
      <button type="button" onClick={() => navigator.clipboard.writeText(START.replace("\n\n", "\n")).then(() => setCopied(true), () => {})}>
        {copied ? t("Copied", "คัดลอกแล้ว") : t("Copy", "คัดลอก")}
      </button>
    </div>
  );
}

export default function App({ thai }: { thai: boolean }) {
  const t: Words = (en, th) => (thai ? th : en);
  const doc = (page: string) => `${BASE}${thai ? "th/" : ""}${page}.html`;

  return (
    <div className="frame">
      <header>
        <div className="brand">
          <img src={`${BASE}logo-dark.svg`} alt="Recur" width="109" height="28" />
          <span>{VERSION}</span>
        </div>
        <nav aria-label={t("Site", "เว็บไซต์")}>
          <a href={doc("start")}>{t("Docs", "คู่มือ")}</a>
          <a href={doc("tutorial/1-screen")}>{t("Tutorial", "บทเรียน")}</a>
          <a href={REPO}>GitHub</a>
          <a href={thai ? BASE : `${BASE}th/`} lang={thai ? "en" : "th"} aria-label={thai ? "EN, English" : "TH, ภาษาไทย"}>
            {thai ? "EN" : "TH"}
          </a>
        </nav>
      </header>
      <main>
        <section className="hero">
          <Beams />
          <div className="says">
            <h1>
              {t("Write it like ", "เขียนแบบ ")}
              <span className="react">React</span>
              {t(".", "")}
              <br />
              {t("Ship it ", "ส่งมอบแบบ")}
              <span className="native">{t("without a browser.", "ไม่มีเบราว์เซอร์")}</span>
            </h1>
            <p>{t("Recur compiles .tsx and .css into one native desktop program. It opens fast and stays small.", "Recur แปลง .tsx และ .css เป็นโปรแกรมที่เครื่องรันได้เองไฟล์เดียว เปิดเร็วและกินแรมน้อย")}</p>
            <div className="go">
              <a className="button" href={doc("start")}>
                {t("Get started", "เริ่มใช้งาน")}
              </a>
              <a className="button quiet" href={doc("from-react")}>
                {t("Coming from React", "มาจาก React")}
              </a>
            </div>
          </div>
          <Machine label={t("Your .tsx, .css and recur.json go into Recur, and programs for Windows and Linux come out", "ไฟล์ .tsx, .css และ recur.json เข้าไปใน Recur แล้วออกมาเป็นโปรแกรมสำหรับ Windows และ Linux")} />
        </section>

        <section className="known">
          <h2>{t("You already know these", "ของพวกนี้คุณรู้อยู่แล้ว")}</h2>
          <ul translate="no">
            {KNOWN.map((word) => (
              <li key={word}>{word}</li>
            ))}
          </ul>
        </section>

        <section>
          <div className="heading">
            <h2>{t("The same app, a fraction of the memory", "แอปเดียวกัน ใช้แรมน้อยกว่ามาก")}</h2>
            <p>{t("Built twice from the same .tsx and .css files, once with Recur and once with Tauri.", "สร้างสองแบบจากไฟล์ .tsx และ .css ชุดเดียวกัน ด้วย Recur และ Tauri")}</p>
          </div>
          <Compare t={t} />
          <p className="fine">
            {t(
              "Recur v0.4 on one Windows 11 computer, the median of 3 rounds. Tauri's CPU time may include its browser starting up. ",
              "วัดด้วย Recur v0.4 บน Windows 11 เครื่องเดียว ใช้ค่ากลางจาก 3 รอบ เวลา CPU ของ Tauri อาจรวมช่วงที่เบราว์เซอร์เริ่มทำงาน ",
            )}
            <a href={doc("MEMORY")}>{t("All the numbers", "ดูตัวเลขทั้งหมด")}</a>
          </p>
        </section>

        <section>
          <div className="heading">
            <h2>{t("Made to be a program", "สร้างมาให้เป็นโปรแกรมจริง")}</h2>
            <p>{t("Not a web page in a window.", "ไม่ใช่หน้าเว็บในหน้าต่าง")}</p>
          </div>
          <div className="cells">
            <article className="wide">
              <div>
                <h3>{t("Every line is compiled", "ทุกบรรทัดถูกแปลง")}</h3>
                <p>{t("Your TSX becomes Rust with every type checked, then one file. This counter app is 2.8 MB.", "TSX กลายเป็น Rust ที่ตรวจชนิดครบ แล้วเป็นไฟล์เดียว แอปตัวนับเลขนี้มีขนาด 2.8 MB")}</p>
              </div>
              <div className="show lit">
                <Beams />
                <div className="panel code">
                  {CODE.map(([tsx, rust]) => (
                    <div className="line" key={tsx}>
                      <code className="tsx">{tsx}</code>
                      <code className="rust">{rust}</code>
                    </div>
                  ))}
                  <code className="bytes" aria-hidden="true">{BYTES}</code>
                  <i className="head" />
                </div>
              </div>
            </article>
            <article>
              <h3>{t("Save, and it is there", "บันทึกแล้วเห็นเลย")}</h3>
              <p>{t("An edit shows about 40 ms after you save it, and what was typed stays typed.", "สิ่งที่แก้ขึ้นจอราว 40 ms หลังบันทึก ข้อความที่พิมพ์ค้างไว้ยังอยู่")}</p>
              <div className="show live" aria-hidden="true">
                <pre className="panel">
                  <code>
                    {".add button {\n  background: "}
                    <span className="swap">
                      <span>#1f4bd8</span>
                      <span>#12a37a</span>
                    </span>
                    {";\n}"}
                  </code>
                </pre>
                <span className="sample">{t("Add", "เพิ่ม")}</span>
              </div>
            </article>
            <article>
              <h3>{t("100,000 rows", "รายการ 100,000 แถว")}</h3>
              <p>
                {t("Only the rows near the screen exist. ", "สร้างเฉพาะแถวที่อยู่ใกล้จอ ")}
                <a href={doc("guide/long-lists")}>VirtualList</a>
              </p>
              <div className="show rows" aria-hidden="true">
                <ol>
                  {Array.from({ length: 24 }, (_, i) => (
                    <li key={i}>
                      {(48_200 + (i % 12)).toLocaleString("en")} <i style={{ width: `${35 + ((i % 12) * 37) % 50}%` }} />
                    </li>
                  ))}
                </ol>
              </div>
            </article>
            <article>
              <h3>{t("Nothing it did not ask for", "ทำได้เท่าที่ขอไว้")}</h3>
              <p>
                {t("An app reaches only the servers and files it lists. ", "แอปเข้าถึงได้เฉพาะเซิร์ฟเวอร์และไฟล์ที่เขียนไว้ ")}
                <a href={doc("guide/network")}>{t("Permissions", "สิทธิ์ของแอป")}</a>
              </p>
              <div className="show asks">
                <pre className="panel" tabIndex={0}>
                  <code>{'"permissions": [\n  "network:https://api.example.com"\n]'}</code>
                </pre>
                <ul>
                  <li>
                    api.example.com <b>{t("Allowed", "อนุญาต")}</b>
                  </li>
                  <li>
                    tracker.example.net <b className="no">{t("Refused", "ปฏิเสธ")}</b>
                  </li>
                </ul>
              </div>
            </article>
            <article className="more">
              <h3>{t("And the rest of a desktop app", "และส่วนที่เหลือของแอปเดสก์ท็อป")}</h3>
              <ul>
                {MORE.map(([page, en, enText, th, thText]) => (
                  <li key={page}>
                    <a href={doc(page)}>{t(en, th)}</a> {t(enText, thText)}
                  </li>
                ))}
              </ul>
            </article>
          </div>
        </section>

        <section className="end">
          <Beams />
          <h2>{t("Open your first window", "เปิดหน้าต่างแรกของคุณ")}</h2>
          <Commands t={t} />
          <p>
            {t(
              "You need Rust 1.97 or later. Recur has not reached 1.0. It is tested on Windows 11 and Ubuntu, and does not run on macOS yet.",
              "ต้องมี Rust 1.97 ขึ้นไป Recur ยังไม่ถึงรุ่น 1.0 ลองแล้วบน Windows 11 และ Ubuntu ยังใช้บน macOS ไม่ได้",
            )}
          </p>
          <a className="button" href={doc("start")}>
            {t("Read the installation guide", "อ่านวิธีติดตั้ง")}
          </a>
        </section>
      </main>
      <footer>
        {t("Built with ", "สร้างด้วย ")}
        <span role="img" aria-label={t("love", "ความรัก")}>
          ❤️
        </span>
        {t(" for people who want small, fast desktop apps", " เพื่อคนที่อยากได้แอปเล็กและเร็ว")}
      </footer>
    </div>
  );
}
