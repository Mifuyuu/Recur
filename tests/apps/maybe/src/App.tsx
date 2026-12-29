import { useEffect, useRef, useState, type ReactNode } from "recur";
import "./app.css";

type User = { id: number; name: string; age?: number; best: User | null };
const USERS: User[] = [
  { id: 1, name: "Ann", age: 30, best: null },
  { id: 2, name: "Bo", best: { id: 1, name: "Ann", best: null } },
  { id: 3, name: "Cy", age: 0, best: null },
];

type CardProps = {
  user: User | null;
  title?: string;
  note?: ReactNode;
  children?: ReactNode;
  onPick?: (id: number) => void;
};

function Card({ user, title, note, children, onPick }: CardProps) {
  const [open, setOpen] = useState<boolean | null>(null);
  if (user === null) return <p>card empty</p>;
  let kind = "young";
  if (user.age !== undefined && user.age > 20) kind = "old";
  return (
    <div className={"card " + kind}>
      <p>card {user.name} {kind} {user.age} {title}</p>
      {title && <p>titled {title}</p>}
      {note}
      {children}
      {user.best && <p>best {user.best.name}</p>}
      <p>open {open === null ? "unset" : String(open)}</p>
      <button onClick={() => { onPick?.(user.id); setOpen((o) => !o); }}>pick {user.name}</button>
    </div>
  );
}

function Whole(props: { size?: number; label?: string }) {
  return <p>whole {props.size ?? 1} {props.label}</p>;
}

function List({ users }: { users: User[] }) {
  let total = 0;
  for (const u of users) total += u.age ?? 0;
  return (
    <div>
      <p>total {total}</p>
      {users.map((u, i) => {
        let mark = "";
        if (i === 0) mark = "first ";
        for (let n = 0; n < i; n++) mark += "*";
        const before = users[i - 1];
        return <p key={u.id}>{mark}{u.name} after {before?.name ?? "nobody"}</p>;
      })}
    </div>
  );
}

export default function App() {
  const [picked, setPicked] = useState<User | null>(null);
  const [word, setWord] = useState<string | undefined>(undefined);
  const last = useRef<number | null>(null);
  const [log, setLog] = useState("");

  useEffect(() => {
    if (!picked) return;
    setLog((l) => l + "+" + picked.name);
    return () => setLog((l) => l + "-" + picked.name);
  }, [picked]);
  useEffect(() => {
    setLog((l) => l + "w" + (word ?? "?"));
  }, [word]);

  const go = (id: number) => {
    const u = USERS.find((x) => x.id === id);
    if (u) setPicked(u);
    if (last.current !== null) setWord("last " + last.current);
    last.current = id;
  };
  let status: ReactNode = <p>none picked</p>;
  if (picked) {
    status = <p>picked {picked.name}</p>;
  }

  return (
    <div>
      <p>log {log}</p>
      {status}
      {word && word !== "" ? <p>word {word}</p> : null}
      <Card user={picked} />
      <Card user={USERS[1] ?? null} title="T" note={<p>a note</p>} onPick={go}>
        <p>inside</p>
      </Card>
      <Whole />
      <Whole size={3} label="L" />
      <List users={USERS} />
      {USERS.map((u) => <button key={u.id} onClick={() => go(u.id)}>{`go ${u.name}`}</button>)}
      <button onClick={() => { setPicked(null); setWord(undefined); last.current = null; }}>reset</button>
    </div>
  );
}
