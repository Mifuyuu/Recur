import { appVersion, checkUpdate, installUpdate, useState, type Update } from "recur";

// ค้นหารุ่นใหม่เมื่อผู้ใช้กด แล้วติดตั้งเมื่อผู้ใช้กดอีกครั้ง แอปไม่อัปเดตเองโดยไม่ถาม
export default function Updates() {
  const [found, setFound] = useState<Update>({ available: false, version: "", notes: "", size: 0 });
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);

  function look() {
    setBusy(true);
    setText("กำลังตรวจ...");
    checkUpdate({
      onDone: (u) => {
        setFound(u);
        setBusy(false);
        setText(u.available ? `มีรุ่น ${u.version} (${(u.size / 1048576).toFixed(1)} MB) ${u.notes}` : "เป็นรุ่นล่าสุดแล้ว");
      },
      onError: (e) => {
        setBusy(false);
        setText(`ตรวจไม่ได้: ${e.message}`);
      },
    });
  }

  function install() {
    setBusy(true);
    installUpdate({
      onProgress: (part) => setText(part < 1 ? `กำลังโหลด ${Math.round(part * 100)}%` : "โหลดเสร็จแล้ว แอปจะปิดแล้วเปิดใหม่เอง"),
      onError: (e) => {
        setBusy(false);
        setText(`อัปเดตไม่ได้: ${e.message}`);
      },
    });
  }

  return (
    <footer>
      <span>รุ่น {appVersion}</span>
      <span className="news" aria-live="polite">
        {text}
      </span>
      {found.available ? (
        <button className="main" disabled={busy} onClick={install}>
          อัปเดตเป็นรุ่น {found.version}
        </button>
      ) : (
        <button disabled={busy} onClick={look}>
          ตรวจหารุ่นใหม่
        </button>
      )}
    </footer>
  );
}
