import { useState } from "recur";
import { Sidebar } from "recur/ui";

const box = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M2.5 9.5h3l1 2h3l1-2h3M3.5 3h9l1 6.5V13h-11V9.5z" fill="none" stroke="currentColor" /></svg>;
const star = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M8 2l1.8 3.9 4.2.5-3.1 2.9.8 4.2L8 11.4l-3.7 2.1.8-4.2L2 6.4l4.2-.5z" fill="none" stroke="currentColor" /></svg>;
const gear = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M2 5h7M12 5h2M2 11h2M7 11h7M10.5 3.5v3M5.5 9.5v3" fill="none" stroke="currentColor" /></svg>;

export default function App() {
  const [at, setAt] = useState("inbox");
  const [small, setSmall] = useState(false);
  return (
    <div className="ui-beside" style={{ height: 300 }}>
      <Sidebar
        small={small}
        value={at}
        onChange={setAt}
        items={[
          { value: "inbox", label: "กล่องเข้า", icon: box, group: "จดหมาย", badge: "3" },
          { value: "starred", label: "ติดดาว", icon: star, group: "จดหมาย" },
          { value: "settings", label: "การตั้งค่า", icon: gear, group: "แอป" },
        ]}
      />
      <div className="ui-page">
        <button className="ui-outline ui-small" onClick={() => setSmall(!small)}>พับแถบข้าง</button>
      </div>
    </div>
  );
}
