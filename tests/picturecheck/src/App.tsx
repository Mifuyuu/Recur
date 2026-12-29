import { deleteFile, keepImage, saveData, useEffect, useState, type CommandError } from "recur";
import "./app.css";

// recur-check เปิดแอปนี้พร้อมเซิร์ฟเวอร์จำลองในเครื่อง แล้วอ่านผลจากไฟล์ result.json กับสีบนหน้าต่าง
const HERE = "http://127.0.0.1:47834";
const NAMES = ["jpg", "png", "webp", "gif", "text", "bomb", "cut", "missing", "moved", "elsewhere", "keep", "kept", "delete", "gone", "last"];

type Line = { name: string; code: string; ms: number };

export default function App() {
  const [step, setStep] = useState(0);
  const [lines, setLines] = useState<Line[]>([]);
  const [start, setStart] = useState(Date.now());

  const name = NAMES.reduce((found, n, i) => (i === step ? n : found), "");
  const address = `${HERE}/${name}`;
  const src =
    name === "elsewhere" ? "http://127.0.0.1:47835/jpg" : name === "kept" || name === "gone" ? "app:photos/kept" : name === "keep" || name === "delete" || name === "" ? "" : address;

  function end(code: string) {
    setLines((l) => [...l, { name, code, ms: Date.now() - start }]);
    setStart(Date.now());
    setStep((s) => s + 1);
  }
  const failed = (e: CommandError) => end(e.code);

  useEffect(() => {
    if (name === "keep") keepImage(`${HERE}/webp`, "photos/kept", { onDone: () => end("ok"), onError: failed });
    if (name === "delete") deleteFile("photos/kept", { onDone: () => end("ok"), onError: failed });
    if (name === "") saveData("result.json", { lines }, { onError: () => {} });
  }, [step]);

  return (
    <div>
      {src !== "" && name !== "last" && <img key={step} className="one" src={src} alt="" onLoad={() => end("ok")} onError={failed} />}
      {step >= NAMES.length - 1 && <img className="last" src={`${HERE}/last`} alt="" onLoad={() => { if (name === "last") end("ok"); }} onError={failed} />}
      <p>{lines.map((l) => `${l.name} ${l.code} ${l.ms}`).join(", ")}</p>
    </div>
  );
}
