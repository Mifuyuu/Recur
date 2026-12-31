import { Resizable } from "recur/ui";

export default function App() {
  return (
    <div style={{ height: 200 }}>
      <Resizable
        start={35}
        first={
          <div className="ui-page">
            <h3>บันทึก</h3>
            <p>ซื้อของ</p>
            <p className="ui-soft">เที่ยวกระบี่</p>
          </div>
        }
        second={
          <div className="ui-page">
            <h3>ซื้อของ</h3>
            <p className="ui-soft">ข้าว ไข่ และกาแฟ</p>
          </div>
        }
      />
    </div>
  );
}
