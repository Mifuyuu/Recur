import "recur/ui.css";

export default function App() {
  return (
    <section className="ui-card">
      <div>
        <h2>เปลี่ยนเป็นรายปีไหม?</h2>
        <p className="ui-soft">
          ใช้ฟรีสองเดือน และเปลี่ยนกลับเมื่อไรก็ได้
        </p>
      </div>
      <div className="ui-row">
        <button>เปลี่ยนเป็นรายปี</button>
        <button className="ui-plain">ไว้ก่อน</button>
      </div>
    </section>
  );
}
