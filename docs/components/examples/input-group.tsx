import "recur/ui.css";
import { useState } from "recur";

export default function App() {
  const [price, setPrice] = useState("250");
  return (
    <div className="ui-field">
      <div className="ui-inputs">
        https://
        <input aria-label="Address" placeholder="example.com" />
      </div>
      <div className="ui-inputs">
        <input
          aria-label="Price"
          value={price}
          onChange={(e) => setPrice(e.target.value)}
        />
        baht
        <button className="ui-small">Save</button>
      </div>
    </div>
  );
}
