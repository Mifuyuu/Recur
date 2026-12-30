import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [email, setEmail] = useState("");
  return (
    <div className="ui-field">
      <label htmlFor="email">อีเมล</label>
      <input
        id="email"
        type="email"
        placeholder="you@example.com"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      <p className="ui-soft">เราจะเขียนหาเฉพาะตอนที่จ่ายช้า</p>
    </div>
  );
}
