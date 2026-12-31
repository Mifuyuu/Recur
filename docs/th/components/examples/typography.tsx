import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-field">
      <h1>บันทึกที่อยู่กับคุณ</h1>
      <p className="ui-lead">เขียนวันนี้ อีกหลายปีก็ยังหาเจอ</p>
      <h2>ทำงานอย่างไร</h2>
      <p>บันทึกแต่ละอันคือไฟล์หนึ่งไฟล์ เปิดด้วย <code className="ui-code">note.txt</code></p>
      <ul className="ui-list">
        <li>ไม่ต้องตั้งค่าอะไร</li>
        <li>ใช้ได้โดยไม่ต้องต่อเน็ต</li>
      </ul>
      <p className="ui-quote">เครื่องมือที่ดีที่สุดคืออันที่คุณลืมไปว่าใช้อยู่</p>
    </div>
  );
}
