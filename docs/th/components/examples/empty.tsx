import { Empty } from "recur/ui";

export default function App() {
  return (
    <Empty title="ยังไม่มีโปรเจกต์">
      <p className="ui-soft">โปรเจกต์เก็บไฟล์ที่เกี่ยวข้องไว้ด้วยกัน</p>
      <button>สร้างโปรเจกต์</button>
    </Empty>
  );
}
