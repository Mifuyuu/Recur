import { deleteFile, keepImage, loadData, openImage, saveData, useEffect, useState } from "recur";
import Photo from "./Photo";
import Updates from "./Updates";
import "./app.css";

// รูปที่เก็บไว้: src เป็นได้ทั้งไฟล์ของแอป (app:...) และที่อยู่เว็บ (https://...)
type Saved = { photos: { id: number; src: string; name: string }[]; nextId: number };

const FILE = "album.json";
// รูปตัวอย่างจากเว็บ Lorem Picsum (https://picsum.photos)
const WEB = [1015, 1016, 1018, 1025, 1036, 1039, 1043, 1050, 1069, 1074];

export default function App() {
  const [data, setData] = useState<Saved>({ photos: [], nextId: 1 });
  const [ready, setReady] = useState(false);
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState(0);
  const [note, setNote] = useState("");

  const shown = data.photos.filter((p) => p.id === open);

  useEffect(() => {
    loadData<Saved>(FILE, {
      onDone: (saved) => {
        setData(saved);
        setOpen(saved.photos.length > 0 ? saved.nextId - 1 : 0);
        setReady(true);
      },
      onError: (e) => {
        // ยังไม่มีไฟล์ แปลว่าเพิ่งเปิดแอปครั้งแรก ถ้าอ่านไม่ได้เพราะเรื่องอื่น ไม่ให้แก้ จะได้ไม่เขียนทับ
        if (e.code === "not_found") setReady(true);
        else setNote(`เปิดอัลบั้มไม่ได้: ${e.message}`);
      },
    });
  }, []);

  function change(next: Saved) {
    setData(next);
    saveData(FILE, next, { onError: (e) => setNote(`ยังไม่ได้บันทึก: ${e.message}`) });
  }

  function add(src: string, name: string) {
    change({ photos: [...data.photos, { id: data.nextId, src, name }], nextId: data.nextId + 1 });
    setOpen(data.nextId);
    setNote("");
  }

  // เลือกรูป แล้วเก็บสำเนาไว้ในโฟลเดอร์ของแอป เปิดแอปครั้งหน้าจึงยังเห็น
  function addFile() {
    // ระหว่างเลือกรูป ปุ่มอื่นกดไม่ได้ รายการจึงไม่เปลี่ยนก่อนเลือกเสร็จ
    setBusy(true);
    const failed = (words: string) => {
      setBusy(false);
      setNote(words);
    };
    openImage({
      onDone: (image) =>
        keepImage(image.src, `photos/${data.nextId}`, {
          onDone: (src) => {
            setBusy(false);
            add(src, image.name);
          },
          onError: (e) => failed(`เก็บรูปไม่ได้: ${e.message}`),
        }),
      onError: (e) => failed(e.code === "cancelled" ? "" : `เปิดรูปไม่ได้: ${e.message}`),
    });
  }

  function addWeb() {
    const n = data.nextId % 10;
    const id = WEB.reduce((found, w, i) => (i === n ? w : found), 0);
    add(`https://picsum.photos/id/${id}/1200/800.jpg`, `รูปจากเว็บ ${id}`);
  }

  function remove(id: number, src: string) {
    const photos = data.photos.filter((p) => p.id !== id);
    change({ photos, nextId: data.nextId });
    setOpen(photos.map((p) => p.id).reduce((a, b) => Math.max(a, b), 0));
    if (src.startsWith("app:")) deleteFile(`photos/${id}`, { onError: (e) => setNote(`ลบไฟล์ไม่ได้: ${e.message}`) });
  }

  return (
    <div className="app">
      <header>
        <h1>อัลบั้มรูป</h1>
        <button className="main" disabled={!ready || busy} onClick={addFile}>
          เพิ่มรูปจากเครื่อง
        </button>
        <button disabled={!ready || busy} onClick={addWeb}>
          เพิ่มรูปจากเว็บ
        </button>
      </header>

      {note !== "" && (
        <p className="note" aria-live="polite">
          {note}
        </p>
      )}

      <main>
        {data.photos.length === 0 && <p className="empty">ยังไม่มีรูป กดเพิ่มรูปได้เลย</p>}
        {shown.map((p) => (
          <div key={p.id} className="big">
            <Photo src={p.src} name={p.name} />
            <div className="line">
              <span className="name">{p.name}</span>
              <button disabled={busy} onClick={() => remove(p.id, p.src)}>ลบรูปนี้</button>
            </div>
          </div>
        ))}
      </main>

      <div className="strip">
        {data.photos.map((p) => (
          <button key={p.id} className={p.id === open ? "small selected" : "small"} aria-label={p.name} onClick={() => setOpen(p.id)}>
            <Photo src={p.src} name="" />
          </button>
        ))}
      </div>

      <Updates />
    </div>
  );
}
