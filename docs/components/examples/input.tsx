import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [email, setEmail] = useState("");
  return (
    <div className="ui-field">
      <label htmlFor="email">Email</label>
      <input
        id="email"
        type="email"
        placeholder="you@example.com"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      <p className="ui-soft">We only write when a payment is late.</p>
    </div>
  );
}
