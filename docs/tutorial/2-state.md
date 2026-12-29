# 2. Read what is typed

In this part the app reads the fields and adds to the total when you click Add.

![The app with Coffee and 4 typed in, and a heading that shows a total of $9](./2.png)

Replace all of `src/App.tsx`:

```tsx
import { useState } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");
  const [price, setPrice] = useState("");
  const [total, setTotal] = useState(0);

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  function add() {
    if (!ready) return;
    setTotal(total + amount);
    setName("");
    setPrice("");
  }

  return (
    <div className="app">
      <h1>Spent today: ${total}</h1>
      <form className="add" onSubmit={(e) => { e.preventDefault(); add(); }}>
        <input placeholder="What did you buy?" value={name} onChange={(e) => setName(e.target.value)} autoFocus />
        <input placeholder="How much?" value={price} onChange={(e) => setPrice(e.target.value)} />
        <button disabled={!ready}>Add</button>
      </form>
    </div>
  );
}
```

Add this to the end of `src/app.css`:

```css
.add button:disabled {
  background: #a9b6d8;
}
```

## useState is the screen's memory

```tsx
const [name, setName] = useState("");
```

`name` is the current value, and `setName` changes it. When the value changes, Recur redraws the screen for you.

The field is tied to this value in both directions: `value={name}` shows it, and `onChange` stores what is typed. That is why `setName("")` clears the field.

## Forms and the Enter key

`onSubmit` runs both when you click the button and when you press Enter in a field, so you write the code once.

`Number(price)` turns text into a number. If the text is not a number, you get `NaN`, which is not greater than 0, so the button stays disabled.

The app only knows the total so far. In the next part it will keep each expense.
