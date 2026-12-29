import { useState } from "recur";

// รูปหนึ่งรูป พร้อมข้อความตอนกำลังโหลดและตอนเปิดไม่ได้
export default function Photo({ src, name }: { src: string; name: string }) {
  const [state, setState] = useState("กำลังโหลด...");

  return (
    <div className="photo">
      <img src={src} alt={name} onLoad={() => setState("")} onError={(e) => setState(e.message)} />
      {state !== "" && <span className="state">{name === "" ? "..." : state}</span>}
    </div>
  );
}
