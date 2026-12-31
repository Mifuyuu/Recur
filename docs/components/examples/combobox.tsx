import { useState } from "recur";
import { Combobox } from "recur/ui";

const towns = ["Bangkok", "Chiang Mai", "Hat Yai", "Khon Kaen", "Krabi", "Phuket"];

export default function App() {
  const [town, setTown] = useState("");
  return (
    <Combobox
      label="Town"
      placeholder="Choose a town"
      search="Search towns"
      empty="No town like that"
      value={town}
      options={towns.map((t) => ({ value: t, label: t }))}
      onChange={setTown}
    />
  );
}
