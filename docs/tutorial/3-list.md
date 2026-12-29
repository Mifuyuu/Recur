# 3. Show a list

In this part the app keeps each expense, shows it as a row, and lets you remove it.

![The app with three expenses and a total of $16](./3.png)

Replace all of `src/App.tsx`:

```tsx
import { useState } from "recur";
import "./app.css";

type Item = { id: number; name: string; price: number };

function Row({ item, onRemove }: { item: Item; onRemove: () => void }) {
  return (
    <div className="row">
      <span className="name">{item.name}</span>
      <span>${item.price}</span>
      <button aria-label={`Remove ${item.name}`} onClick={onRemove}>Remove</button>
    </div>
  );
}

export default function App() {
  const [items, setItems] = useState<Item[]>([]);
  const [name, setName] = useState("");
  const [price, setPrice] = useState("");

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  let total = 0;
  for (const item of items) {
    total += item.price;
  }

  function add() {
    if (!ready) return;
    setItems([...items, { id: Date.now(), name: name.trim(), price: amount }]);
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
      <div className="list">
        {items.length === 0 && <p className="empty">Nothing yet. Type above and press Enter</p>}
        {items.map((item) => (
          <Row key={item.id} item={item} onRemove={() => setItems(items.filter((x) => x.id !== item.id))} />
        ))}
      </div>
    </div>
  );
}
```

Add this to the end of `src/app.css`:

```css
.list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}

.row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid #d9e0f2;
}

.name {
  flex: 1;
}

.row button {
  padding: 4px 10px;
  border: 1px solid #c3cde6;
  border-radius: 6px;
  background: white;
  color: #101a33;
}

.empty {
  color: #5b678a;
}
```

## Describe your data

```tsx
type Item = { id: number; name: string; price: number };
```

If you mistype `item.prise`, the compiler tells you at once. You do not have to run into it while using the app.

## Make the row a component

`Row` receives its data through props. It does not remove anything itself. It calls `onRemove`, and `App`, which owns the list, does the work.

`key={item.id}` tells Recur which row is which, so the other rows do not get mixed up when you remove one from the middle.

## Create a new list instead of changing the old one

```tsx
setItems([...items, newItem]);                   // add
setItems(items.filter((x) => x.id !== item.id)); // remove
```

`items.push(newItem)` does not work. The compiler reports an error.

Close the app and open it again: the list is gone. In the next part you will save it to a file.
