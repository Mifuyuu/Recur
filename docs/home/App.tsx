import { useState } from "react";
import Beams from "./Beams";
import Compare from "./Compare";
import Compiled, { Code } from "./Compiled";
import Machine from "./Machine";

declare const VERSION: string; // from vite.config.ts
const BASE = import.meta.env.BASE_URL;
const REPO = "https://github.com/Mifuyuu/Recur";
const START = "recur new my-app\nrecur dev my-app\nrecur build my-app";

export type Words = (en: string, th: string) => string;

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
      <button type="button" onClick={() => navigator.clipboard.writeText(START).then(() => setCopied(true), () => {})}>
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
              <Compiled t={t} />
            </article>
            <article>
              <h3>{t("Save, and it is there", "บันทึกแล้วเห็นเลย")}</h3>
              <p>{t("An edit shows about 40 ms after you save it, and what was typed stays typed.", "สิ่งที่แก้ขึ้นจอราว 40 ms หลังบันทึก ข้อความที่พิมพ์ค้างไว้ยังอยู่")}</p>
              <div className="show live" aria-hidden="true">
                <pre className="panel">
                  <code>
                    <Code>{".add button {\n  background: "}</Code>
                    <span className="swap">
                      <span>#1f4bd8</span>
                      <span>#12a37a</span>
                    </span>
                    <Code>{";\n}"}</Code>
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
                  <code><Code>{'"permissions": [\n  "network:https://api.example.com"\n]'}</Code></code>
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
              "Download Recur, then run these. Only the last one needs Rust. Recur has not reached 1.0. It is tested on Windows 11 and Ubuntu, and does not run on macOS yet.",
              "ดาวน์โหลด Recur แล้วใช้คำสั่งนี้ เฉพาะบรรทัดสุดท้ายที่ต้องมี Rust Recur ยังไม่ถึงรุ่น 1.0 ลองแล้วบน Windows 11 และ Ubuntu ยังใช้บน macOS ไม่ได้",
            )}
          </p>
          <a className="button" href={doc("start")}>
            {t("Download and install", "ดาวน์โหลดและติดตั้ง")}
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
