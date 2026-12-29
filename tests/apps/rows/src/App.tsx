import { useEffect, useState, VirtualList } from "recur";
import "./app.css";

type Item = { id: number; name: string; tall: boolean };

function make(n: number): Item[] {
  return Array.from({ length: n }, (_, i) => ({ id: i, name: `Row ${i}`, tall: i % 7 === 3 }));
}

function Row({ item, place, onHere }: { item: Item; place: number; onHere: (n: number) => void }) {
  const [count, setCount] = useState(0);
  useEffect(() => {
    onHere(1);
    return () => onHere(-1);
  }, []);
  return (
    <div className="row">
      <span>{item.name}</span>
      <button onClick={() => setCount(count + 1)}>
        {item.name} pressed {count}
      </button>
      <input aria-label={`note ${item.id}`} defaultValue="" />
      {item.tall && <p>More about it, which takes a line of its own at place {place}.</p>}
    </div>
  );
}

export default function App() {
  const [items, setItems] = useState<Item[]>(() => make(100000));
  const [next, setNext] = useState(100000);
  const [here, setHere] = useState(0);
  const [plain, setPlain] = useState(false);

  function top() {
    setItems((old) => [{ id: next, name: `New ${next}`, tall: false }, ...old]);
    setNext(next + 1);
  }

  return (
    <main className="app">
      <div className="bar">
        <button onClick={top}>insert</button>
        <button onClick={() => setItems((old) => old.filter((t, i) => i !== 0))}>drop first</button>
        <button onClick={() => setItems((old) => old.filter((t) => t.id % 2 === 0))}>even</button>
        <button onClick={() => setItems([])}>none</button>
        <button onClick={() => setItems(make(5))}>five</button>
        <button onClick={() => setPlain(!plain)}>plain</button>
        <span>alive {here}</span>
      </div>
      {plain ? (
        <VirtualList className="open" items={items}>
          {(item, i) => <p key={item.id}>Line {i} is {item.name}</p>}
        </VirtualList>
      ) : (
        <VirtualList className="list" items={items} aria-label="rows">
          {(item, i) => <Row key={item.id} item={item} place={i} onHere={(n) => setHere((h) => h + n)} />}
        </VirtualList>
      )}
      <button>after</button>
    </main>
  );
}
