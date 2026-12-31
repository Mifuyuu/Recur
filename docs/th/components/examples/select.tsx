import { useState } from "recur";
import { Select } from "recur/ui";

const fruit = [
  { value: "apple", label: "แอปเปิล" },
  { value: "banana", label: "กล้วย" },
  { value: "mango", label: "มะม่วง" },
  { value: "durian", label: "ทุเรียน (หมด)", disabled: true },
];

export default function App() {
  const [value, setValue] = useState("");
  return (
    <div className="ui-field">
      <label>ผลไม้</label>
      <Select
        label="ผลไม้"
        placeholder="เลือกหนึ่งอย่าง"
        value={value}
        options={fruit}
        onChange={setValue}
      />
    </div>
  );
}
