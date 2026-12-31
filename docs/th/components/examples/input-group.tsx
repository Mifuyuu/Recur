import "recur/ui.css";
import { useState } from "recur";

export default function App() {
  const [price, setPrice] = useState("250");
  return (
    <div className="ui-field">
      <div className="ui-inputs">
        https://
        <input aria-label="ที่อยู่เว็บ" placeholder="example.com" />
      </div>
      <div className="ui-inputs">
        <input
          aria-label="ราคา"
          value={price}
          onChange={(e) => setPrice(e.target.value)}
        />
        บาท
        <button className="ui-small">บันทึก</button>
      </div>
    </div>
  );
}
