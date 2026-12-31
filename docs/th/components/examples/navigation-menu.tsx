import { NavigationMenu } from "recur/ui";

export default function App() {
  return (
    <NavigationMenu
      items={[
        { label: "หน้าแรก", onSelect: () => {} },
        {
          label: "เครื่องมือ",
          links: [
            { label: "บันทึก", text: "จดไว้ แล้วหาเจออีกครั้ง", onSelect: () => {} },
            { label: "งบประมาณ", text: "ดูว่าเงินไปไหน", onSelect: () => {} },
            { label: "รูปภาพ", text: "ทุกทริปในที่เดียว", onSelect: () => {} },
            { label: "ปฏิทิน", text: "มีอะไรต่อไป", onSelect: () => {} },
          ],
        },
        { label: "ช่วยเหลือ", onSelect: () => {} },
      ]}
    />
  );
}
