import { useState } from "recur";
import { NavigationMenu } from "recur/ui";

export default function App() {
  const [place, setPlace] = useState("หน้าแรก");
  return (
    <div className="ui-field">
      <NavigationMenu
        items={[
          { label: "หน้าแรก", onSelect: () => setPlace("หน้าแรก") },
          {
            label: "เครื่องมือ",
            links: [
              { label: "บันทึก", text: "จดไว้ แล้วหาเจออีกครั้ง", onSelect: () => setPlace("บันทึก") },
              { label: "งบประมาณ", text: "ดูว่าเงินไปไหน", onSelect: () => setPlace("งบประมาณ") },
            ],
          },
        ]}
      />
      <p className="ui-soft">คุณอยู่ที่ {place}</p>
    </div>
  );
}
