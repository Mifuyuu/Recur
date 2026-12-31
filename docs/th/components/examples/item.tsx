import { useState } from "recur";
import { Avatar, Item } from "recur/ui";

const disk = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M2 9.5h12M3.6 3h8.8L14 9.5V13H2V9.5zM11.2 11.3h.1" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const right = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M6 4l4 4-4 4" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;

export default function App() {
  const [asked, setAsked] = useState(false);
  return (
    <div className="ui-field">
      <Item
        icon={<Avatar name="Ann Lee" />}
        title="Ann Lee"
        text="ann@example.com"
        end={
          <button className="ui-outline ui-small" onClick={() => setAsked(!asked)}>
            {asked ? "เชิญแล้ว" : "เชิญ"}
          </button>
        }
      />
      <Item
        icon={<Avatar name="พื้นที่เก็บข้อมูล">{disk}</Avatar>}
        title="พื้นที่เก็บข้อมูล"
        text="ใช้ไป 12 จาก 50 GB"
        end={right}
        onClick={() => {}}
      />
    </div>
  );
}
