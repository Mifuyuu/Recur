# คลิปบอร์ดและลิงก์เว็บ

ปุ่มของแอปเองคัดลอก วาง และเปิดหน้าเว็บในเบราว์เซอร์ของผู้ใช้ได้ โดยต้องขอสิทธิ์แต่ละอย่างใน `recur.json` ก่อน

```json
{ "permissions": ["clipboard:read", "clipboard:write", "open:https://example.com"] }
```

```tsx
import { openUrl, readClipboard, useState, writeClipboard } from "recur";

export default function App() {
  const [text, setText] = useState("สวัสดี");
  const [problem, setProblem] = useState("");

  const copy = async () => {
    try { await writeClipboard(text); } catch (e) { setProblem(e.message); }
  };
  const paste = async () => {
    try { setText(await readClipboard()); } catch (e) { setProblem(e.message); }
  };
  const help = async () => {
    try { await openUrl("https://example.com/help"); } catch (e) { setProblem(e.message); }
  };

  return (
    <div>
      <p>{text}</p>
      <button onClick={copy}>คัดลอก</button>
      <button onClick={paste}>วาง</button>
      <button onClick={help}>วิธีใช้</button>
      <p>{problem}</p>
    </div>
  );
}
```

| ฟังก์ชัน | สิทธิ์ | ทำอะไร |
|---|---|---|
| `writeClipboard(ข้อความ)` | `clipboard:write` | ใส่ข้อความลงคลิปบอร์ด |
| `readClipboard()` | `clipboard:read` | ได้ข้อความในคลิปบอร์ด หรือ `""` ถ้าไม่มีข้อความ เช่น ตอนที่คัดลอกรูปไว้ |
| `openUrl(ที่อยู่)` | `open:https://ชื่อเซิร์ฟเวอร์` | เปิดที่อยู่นั้นในเบราว์เซอร์ของผู้ใช้ |

- ทั้งสามตัวใช้ `{ onDone, onError }` แทน `await` ได้ แล้วจะคืน `Task` ที่ยกเลิกได้
- Ctrl+C, Ctrl+V (บน macOS ใช้ Cmd) และเมนูคลิกขวาใช้ได้โดยไม่ต้องขอสิทธิ์ ดู [เลือกข้อความ](menus.md)
- สิ่งที่อยู่ในคลิปบอร์ดอาจเป็นเรื่องส่วนตัว เช่น รหัสผ่าน ให้อ่านเฉพาะตอนที่ผู้ใช้สั่ง

## เปิดลิงก์ไหนได้บ้าง

- **ประกาศทีละเซิร์ฟเวอร์** ไม่มี `*` และไม่ต้องใส่ `/` ข้างท้าย สิทธิ์ `open:` ไม่ได้ให้แอปดึงข้อมูลจากเซิร์ฟเวอร์นั้น และ `network:` ก็ไม่ได้ให้เปิดลิงก์
- **`https` เท่านั้น** ยกเว้น `http://localhost` และ `http://127.0.0.1` ที่อยู่แบบ `file:` และ `mailto:` ถูกปฏิเสธ
- ส่วนที่มาจากผู้ใช้ให้ห่อก่อนใส่ในที่อยู่: `` `https://example.com/find?q=${encodeURIComponent(word)}` ``
