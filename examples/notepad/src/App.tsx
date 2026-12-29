import { noFile, openFile, saveFile, saveFileAs, useState, type CommandError, type PickedFile } from "recur";
import "./app.css";

const TYPES_HINT = "เปิดไฟล์ข้อความ .txt หรือ .md หรือพิมพ์ได้เลย";

export default function App() {
  const [file, setFile] = useState<PickedFile>(noFile);
  const [text, setText] = useState("");
  const [saved, setSaved] = useState("");
  const [note, setNote] = useState(TYPES_HINT);
  const [clash, setClash] = useState(false);
  const [asking, setAsking] = useState(false);

  const changed = text !== saved;

  function failed(e: CommandError) {
    if (e.code === "cancelled") return;
    setClash(e.code === "changed");
    setNote(e.message);
  }

  function open() {
    setAsking(false);
    openFile({
      types: [".txt", ".md"],
      onDone: (f, t) => {
        setFile(f);
        setText(t);
        setSaved(t);
        setClash(false);
        setNote(`เปิด ${f.name} แล้ว`);
      },
      onError: failed,
    });
  }

  function saveAs() {
    saveFileAs(file.name === "" ? "บันทึกใหม่.txt" : file.name, text, {
      types: [".txt", ".md"],
      onDone: (f) => {
        setFile(f);
        setSaved(text);
        setClash(false);
        setNote(`บันทึกเป็น ${f.name} แล้ว`);
      },
      onError: failed,
    });
  }

  function save(overwrite: boolean) {
    if (file.name === "") {
      saveAs();
      return;
    }
    saveFile(file, text, {
      overwrite: overwrite,
      onDone: () => {
        setSaved(text);
        setClash(false);
        setNote(`บันทึก ${file.name} แล้ว`);
      },
      onError: failed,
    });
  }

  return (
    <div
      className="app"
      onKeyDown={(e) => {
        // ปุ่ม S เป็น ห เมื่อแป้นพิมพ์อยู่ที่ภาษาไทย
        if (e.ctrlKey && (e.key === "s" || e.key === "ห")) save(false);
      }}
    >
      <header className="bar">
        <button onClick={() => (changed ? setAsking(true) : open())}>เปิด</button>
        <button className="main" disabled={!changed} onClick={() => save(false)}>
          บันทึก
        </button>
        <button onClick={saveAs}>บันทึกเป็น</button>
        <span className="name">
          {file.name === "" ? "ยังไม่มีชื่อ" : file.name}
          {changed && " (ยังไม่ได้บันทึก)"}
        </span>
      </header>

      <textarea aria-label="ข้อความ" value={text} onChange={(e) => setText(e.target.value)} placeholder="พิมพ์ที่นี่" autoFocus />

      <footer className={clash ? "status bad" : "status"} aria-live="polite">
        <span className="note">{note}</span>
        {clash && <button onClick={() => save(true)}>เขียนทับ</button>}
        <span>{text.length} ตัวอักษร</span>
      </footer>

      {asking && (
        <div className="cover" onClick={() => setAsking(false)}>
          <div className="ask" onClick={(e) => e.stopPropagation()}>
            <h2>ยังไม่ได้บันทึก</h2>
            <p>ถ้าเปิดไฟล์อื่น ข้อความที่แก้ไว้จะหาย</p>
            <div className="choices">
              <button autoFocus onClick={() => setAsking(false)}>
                กลับไปบันทึก
              </button>
              <button className="danger" onClick={open}>
                ทิ้งแล้วเปิดไฟล์อื่น
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
