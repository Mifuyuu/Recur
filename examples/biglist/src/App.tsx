import { showMenu, useState, VirtualList } from "recur";
import { makePeople, type Person } from "./people";
import "./app.css";

type RowProps = {
  person: Person;
  onStar: (id: number) => void;
  onRemove: (id: number) => void;
};

function Row({ person, onStar, onRemove }: RowProps) {
  const [open, setOpen] = useState(false);

  return (
    <div
      className={person.star ? "row star" : "row"}
      onContextMenu={() =>
        showMenu([
          { label: person.star ? "เลิกติดดาว" : "ติดดาว", onSelect: () => onStar(person.id) },
          { label: open ? "ซ่อนรายละเอียด" : "ดูรายละเอียด", onSelect: () => setOpen(!open) },
          "line",
          { label: "ลบแถวนี้", onSelect: () => onRemove(person.id) },
        ])
      }
    >
      <span className="number">{person.id}</span>
      <span>{person.name}</span>
      <span className="city">{person.city}</span>
      <button aria-label={`ติดดาว ${person.name}`} onClick={() => onStar(person.id)}>
        {person.star ? "★" : "☆"}
      </button>
      {open && <p className="more">แถวนี้สูงกว่าแถวอื่น รายการยังเลื่อนได้ตรง และแถวนี้ยังเปิดอยู่เมื่อเลื่อนกลับมา</p>}
    </div>
  );
}

export default function App() {
  const [people, setPeople] = useState<Person[]>(() => makePeople(100000));
  const [find, setFind] = useState("");

  const seen = find === "" ? people : people.filter((p) => p.name.includes(find) || p.city.includes(find) || String(p.id) === find);
  const star = (id: number) => setPeople((old) => old.map((p) => (p.id === id ? { ...p, star: !p.star } : p)));
  const remove = (id: number) => setPeople((old) => old.filter((p) => p.id !== id));

  return (
    <main className="app">
      <header>
        <h1>รายชื่อ</h1>
        <input aria-label="ค้นหา" placeholder="ค้นชื่อ จังหวัด หรือเลขแถว" value={find} onChange={(e) => setFind(e.target.value)} />
        <span className="count">{seen.length} แถว</span>
      </header>
      <VirtualList className="list" items={seen} aria-label="รายชื่อ">
        {(p) => <Row key={p.id} person={p} onStar={star} onRemove={remove} />}
      </VirtualList>
      <p className="hint">คลิกขวาที่แถวเพื่อเปิดเมนู ลากเพื่อเลือกข้อความ แล้วกด Ctrl+C</p>
    </main>
  );
}
