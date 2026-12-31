import { useState } from "recur";
import { Select } from "recur/ui";

const fruit = [
  { value: "apple", label: "Apple" },
  { value: "banana", label: "Banana" },
  { value: "mango", label: "Mango" },
  { value: "durian", label: "Durian (sold out)", disabled: true },
];

export default function App() {
  const [value, setValue] = useState("");
  return (
    <div className="ui-field">
      <label>Fruit</label>
      <Select
        label="Fruit"
        placeholder="Choose one"
        value={value}
        options={fruit}
        onChange={setValue}
      />
    </div>
  );
}
