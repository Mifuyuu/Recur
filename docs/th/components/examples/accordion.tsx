import { Accordion } from "recur/ui";

export default function App() {
  return (
    <Accordion
      start={0}
      items={[
        { title: "ไฟล์อยู่ที่ไหน", body: "อยู่ในเครื่องนี้ ในโฟลเดอร์ของแอป" },
        { title: "ใช้โดยไม่ต่อเน็ตได้ไหม", body: "ได้ ไม่มีอะไรถูกส่งออกไป" },
        { title: "เอาบันทึกเดิมมาได้ไหม", body: "ได้ เปิดโฟลเดอร์ที่เก็บไว้ได้เลย" },
      ]}
    />
  );
}
