import { useState } from "recur";
import { Combobox } from "recur/ui";

const towns = ["กรุงเทพฯ", "เชียงใหม่", "หาดใหญ่", "ขอนแก่น", "กระบี่", "ภูเก็ต"];

export default function App() {
  const [town, setTown] = useState("");
  return (
    <Combobox
      label="เมือง"
      placeholder="เลือกเมือง"
      search="ค้นหาเมือง"
      empty="ไม่มีเมืองนี้"
      value={town}
      options={towns.map((t) => ({ value: t, label: t }))}
      onChange={setTown}
    />
  );
}
