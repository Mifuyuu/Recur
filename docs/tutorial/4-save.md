# 4. Save to a file

In this part the list survives closing the app.

## Ask for permission

A Recur app cannot touch the computer until it asks. Open `recur.json` and add `id` and `permissions`:

```json
{
  "title": "Expenses",
  "width": 420,
  "height": 400,
  "id": "expenses",
  "permissions": ["files:read", "files:write"]
}
```

`id` is the name of the folder for the app's data. The app can read and write only inside that folder, and cannot see other files on the computer.

## Read and write

Replace all of `src/App.tsx`:

```tsx
import { loadData, saveData, useEffect, useState } from "recur";
import "./app.css";

type Item = { id: number; name: string; price: number };

const FILE = "expenses.json";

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
  const [problem, setProblem] = useState("");

  useEffect(() => {
    async function load() {
      try {
        setItems(await loadData<Item[]>(FILE));
      } catch (e) {
        if (e.code !== "not_found") setProblem(`Could not read your expenses (${e.code})`);
      }
    }
    load();
  }, []);

  async function change(next: Item[]) {
    setItems(next);
    try {
      await saveData(FILE, next);
      setProblem("");
    } catch (e) {
      setProblem(`Could not save your expenses (${e.code})`);
    }
  }

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  let total = 0;
  for (const item of items) {
    total += item.price;
  }

  function add() {
    if (!ready) return;
    change([...items, { id: Date.now(), name: name.trim(), price: amount }]);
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
      {problem && <p className="problem">{problem}</p>}
      <div className="list">
        {items.length === 0 && <p className="empty">Nothing yet. Type above and press Enter</p>}
        {items.map((item) => (
          <Row key={item.id} item={item} onRemove={() => change(items.filter((x) => x.id !== item.id))} />
        ))}
      </div>
    </div>
  );
}
```

Add this to the end of `src/app.css`:

```css
.problem {
  margin: 0;
  color: #b3261e;
}
```

Add a few expenses, close the window, and open the app again with `recur dev expenses`. The list is still there.

## What the code does

- **`useEffect(..., [])`** runs once when the app opens. We use it to read the file.
- **`await`** waits for the disk without freezing the screen.
- **`e.code !== "not_found"`**: the first time there is no file yet. That is not a problem, so there is nothing to show.
- **`change`** updates the list and saves it in one place, so both adding and removing always save.
- **`problem`** shows a message when saving fails, for example because the disk is full. Otherwise people would think their data was saved.

[`e.code`](../reference/errors.md#error-codes) says what went wrong. There is also an `e.message` that is ready to show, but it is in Thai.

`recur dev` keeps its data apart from the built app, so you can experiment without touching real data.

Read more: [storing data in files](../guide/files.md) and [async and await](../guide/async.md)
