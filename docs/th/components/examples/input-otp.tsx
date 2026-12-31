import { useState } from "recur";
import { InputOTP } from "recur/ui";

export default function App() {
  const [code, setCode] = useState("");
  return (
    <div className="ui-field">
      <InputOTP label="รหัส" value={code} onChange={setCode} />
      <p className="ui-soft">
        {code.length < 6 ? "กรอกตัวเลขหกหลักที่ส่งไปให้" : `คุณพิมพ์ ${code}`}
      </p>
    </div>
  );
}
