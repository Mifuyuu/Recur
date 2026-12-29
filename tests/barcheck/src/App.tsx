// recur-check.exe เปิดแอปนี้ แล้วถามหน้าต่างว่าแต่ละจุดคืออะไร กดปุ่ม และดูว่าแอปรู้อะไรบ้าง
import { saveData, setTheme, useEffect, useState, useWindow } from "recur";
import "./app.css";

export default function App() {
  const { maximized, focused } = useWindow();
  const [clicks, setClicks] = useState(0);
  useEffect(() => { saveData("window.json", { maximized, focused, clicks }); }, [maximized, focused, clicks]);
  return (
    <div className="page">
      <div className="bar">
        <button className="inside" onClick={() => setClicks(clicks + 1)}>กด</button>
        <span className="rest">ลากตรงนี้</span>
        <button className="b" windowButton="minimize">_</button>
        <button className="b" windowButton="maximize">{maximized ? "=" : "+"}</button>
        <button className="b" windowButton="close" onClick={() => saveData("closed.json", { clicks })}>x</button>
      </div>
      <button className="dark" onClick={() => setTheme("dark")}>มืด</button>
      <button className="light" onClick={() => setTheme("light")}>สว่าง</button>
    </div>
  );
}
