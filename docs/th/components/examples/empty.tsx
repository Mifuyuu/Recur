import { Empty } from "recur/ui";

const folder = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M1.8 4.2a1.2 1.2 0 0 1 1.2-1.2h3l1.6 1.8h5.4a1.2 1.2 0 0 1 1.2 1.2v5.8a1.2 1.2 0 0 1-1.2 1.2H3a1.2 1.2 0 0 1-1.2-1.2z" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;

export default function App() {
  return (
    <Empty icon={folder} title="ยังไม่มีโปรเจกต์">
      <p className="ui-soft">โปรเจกต์เก็บไฟล์ที่เกี่ยวข้องไว้ด้วยกัน</p>
      <button>สร้างโปรเจกต์</button>
    </Empty>
  );
}
