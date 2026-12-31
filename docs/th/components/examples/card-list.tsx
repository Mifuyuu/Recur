import "recur/ui.css";

export default function App() {
  return (
    <section className="ui-card">
      <h2>เดือนนี้</h2>
      <div className="ui-ends">
        <span>ค่าเช่าห้อง</span>
        <span className="ui-badge ui-badge-good">จ่ายแล้ว</span>
      </div>
      <hr />
      <div className="ui-ends">
        <span>ค่าเน็ต</span>
        <span className="ui-badge ui-badge-warn">ครบกำหนดพรุ่งนี้</span>
      </div>
      <hr />
      <div className="ui-ends">
        <span>บัตรเครดิต</span>
        <span className="ui-badge ui-badge-bad">เกินกำหนด</span>
      </div>
    </section>
  );
}
