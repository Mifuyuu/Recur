import { Window } from "recur/ui";

export default function App() {
  return (
    <Window title="รายจ่าย">
      <div className="ui-page">
        <section className="ui-card">
          <div>
            <p className="ui-soft">ใช้ไปในเดือนนี้</p>
            <h1>฿8,420.50</h1>
          </div>
          <div className="ui-row">
            <button>เพิ่มรายจ่าย</button>
            <button className="ui-outline">ดูทั้งหมด</button>
          </div>
        </section>
      </div>
    </Window>
  );
}
