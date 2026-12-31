import { useState } from "recur";
import { Avatar, Item } from "recur/ui";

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
      <Item title="พื้นที่เก็บข้อมูล" text="ใช้ไป 12 จาก 50 GB" onClick={() => {}} />
    </div>
  );
}
