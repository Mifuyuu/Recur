// นับว่าเปิดมาแล้วกี่ครั้ง ถ้าอัปเดตแล้วข้อมูลหาย เลขจะเริ่มใหม่
import { loadData, saveData, useEffect, useState } from "recur";
import { VERSION } from "./version";
import "./app.css";

type Saved = { opens: number; last: string };

export default function App() {
  const [opens, setOpens] = useState(0);
  const [problem, setProblem] = useState("");

  function count(before: number) {
    const next = { opens: before + 1, last: VERSION };
    saveData("opens.json", next, {
      onDone: () => setOpens(next.opens),
      onError: (e) => setProblem(e.message),
    });
  }

  useEffect(() => {
    loadData<Saved>("opens.json", {
      onDone: (saved) => count(saved.opens),
      onError: (e) => {
        if (e.code === "not_found") count(0);
        else setProblem(e.message);
      },
    });
  }, []);

  return (
    <div className="app">
      <h1>รุ่น {VERSION}</h1>
      <p>เปิดมาแล้ว {opens} ครั้ง</p>
      {problem !== "" && <p className="problem">{problem}</p>}
    </div>
  );
}
