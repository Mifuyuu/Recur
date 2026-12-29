import { showMenu, useEffect, useState } from "recur";
import "./app.css";

type Card = { id: number; title: string; note: string; step: number; color: string };

const STEPS = [
  { id: 0, name: "รอทำ" },
  { id: 1, name: "กำลังทำ" },
  { id: 2, name: "เสร็จแล้ว" },
];

const START: Card[] = [
  { id: 1, title: "วางแผนทริปเชียงใหม่", note: "จองที่พัก 2 คืน แล้วดูเที่ยวรถไฟ", step: 0, color: "sky" },
  { id: 2, title: "ซ่อมก๊อกน้ำ", note: "น้ำหยดที่ห้องครัว", step: 0, color: "rose" },
  { id: 3, title: "ทำสไลด์ประชุม", note: "ใช้ตัวเลขของเดือนนี้ ไม่เกิน 8 หน้า", step: 1, color: "violet" },
  { id: 4, title: "อ่านหนังสือบทที่ 5", note: "จดคำถามไว้ 3 ข้อ", step: 1, color: "amber" },
  { id: 5, title: "ส่งพัสดุให้แม่", note: "ส่งไปแล้วเมื่อวานนี้", step: 2, color: "sky" },
];

export default function App() {
  const [cards, setCards] = useState<Card[]>(START);
  const [open, setOpen] = useState(0);
  const [toast, setToast] = useState("");
  const [shown, setShown] = useState(false);

  useEffect(() => {
    if (!shown) return;
    const t = setTimeout(() => setShown(false), 2500);
    return () => clearTimeout(t);
  }, [shown, toast]);

  const done = cards.filter((c) => c.step === 2).length;
  const width = Math.round((done / Math.max(cards.length, 1)) * 10);

  function say(text: string) {
    setToast(text);
    setShown(true);
  }

  function move(c: Card, step: number) {
    setCards((old) => old.map((x) => (x.id === c.id ? { ...x, step: step } : x)));
    say(`ย้าย "${c.title}" แล้ว`);
  }

  function remove(c: Card) {
    setCards((old) => old.filter((x) => x.id !== c.id));
    say(`ลบ "${c.title}" แล้ว`);
  }

  return (
    <div className="page">
      <header>
        <h1>กระดานงาน</h1>
        <div className="track">
          <div className={`fill w${width}`} />
        </div>
        <span>
          เสร็จ {done} จาก {cards.length}
        </span>
      </header>

      <main>
        {STEPS.map((s) => (
          <section key={s.id}>
            <h2>
              {s.name} <span className="badge">{cards.filter((c) => c.step === s.id).length}</span>
            </h2>
            {cards
              .filter((c) => c.step === s.id)
              .map((c) => (
                <article
                  key={c.id}
                  className={`card ${c.color}`}
                  onClick={() => setOpen(open === c.id ? 0 : c.id)}
                  onContextMenu={() =>
                    showMenu([
                      { label: "ย้อนกลับ", disabled: c.step === 0, onSelect: () => move(c, c.step - 1) },
                      { label: "ขั้นต่อไป", disabled: c.step === 2, onSelect: () => move(c, c.step + 1) },
                      "line",
                      { label: "ลบ", onSelect: () => remove(c) },
                    ])
                  }
                >
                  <strong>{c.title}</strong>
                  {open === c.id && <p>{c.note}</p>}
                  {c.step < 2 && (
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        move(c, c.step + 1);
                      }}
                    >
                      ขั้นต่อไป
                    </button>
                  )}
                </article>
              ))}
          </section>
        ))}
      </main>

      <div className={shown ? "toast shown" : "toast"} aria-live="polite">
        {toast}
      </div>
    </div>
  );
}
