import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [theme, setTheme] = useState("system");
  return (
    <div className="ui-field">
      <label className="ui-check">
        <input
          type="radio"
          name="theme"
          value="system"
          checked={theme === "system"}
          onChange={(e) => setTheme(e.target.value)}
        />
        ตามเครื่อง
      </label>
      <label className="ui-check">
        <input
          type="radio"
          name="theme"
          value="light"
          checked={theme === "light"}
          onChange={(e) => setTheme(e.target.value)}
        />
        สว่าง
      </label>
      <label className="ui-check">
        <input
          type="radio"
          name="theme"
          value="dark"
          checked={theme === "dark"}
          onChange={(e) => setTheme(e.target.value)}
        />
        มืด
      </label>
    </div>
  );
}
