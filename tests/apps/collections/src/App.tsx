import { useState, parseJson } from "recur";
import "./app.css";

type User = { name: string; age: number; nick?: string };

export default function App() {
  const [tags, setTags] = useState<Set<string>>(() => new Set(["b", "a", "b"]));
  const [scores, setScores] = useState<Map<string, number>>(() => {
    const m = new Map<string, number>();
    m.set("alice", 10).set("bob", 20);
    return m;
  });

  function toggleC() {
    setTags((old) => {
      const next = new Set(old);
      if (next.has("c")) next.delete("c");
      else next.add("c");
      return next;
    });
  }

  function bumpBob() {
    setScores((old) => {
      const next = new Map(old);
      next.set("bob", (next.get("bob") ?? 0) + 5);
      next.set("cara", 30);
      return next;
    });
  }

  function clearScores() {
    setScores((old) => {
      const next = new Map(old);
      next.clear();
      return next;
    });
  }

  // Test Set iteration, spread, Array.from, forEach, SameValueZero (-0 === 0, NaN === NaN)
  const tagArr = [...tags];
  const tagFrom = Array.from(tags).join(",");
  let setLoop = "";
  for (const t of tags) setLoop += t;
  let setEach = "";
  tags.forEach((v) => {
    setEach += v.toUpperCase();
  });

  const numSet = new Set<number>([-0, 0, 0 / 0, 0 / 0, 5]);
  const numCheck = `${numSet.size}:${numSet.has(0)}:${numSet.has(0 / 0)}`;

  // Test Map keys/values iteration, spread, Array.from, forEach, missing get
  const mapKeys = [...scores.keys()].join(",");
  const mapVals = Array.from(scores.values()).join(",");
  let mapEach = "";
  scores.forEach((v, k) => {
    mapEach += `${k}=${v};`;
  });
  const missing = scores.get("nobody") ?? -1;

  // Test JSON.stringify, JSON.parse as T, JSON.parse as T | null, and parseJson<T>
  const user: User = { name: "Ada", age: 36 };
  const raw = JSON.stringify(user);
  const parsed = JSON.parse(raw) as User;
  const parsedOpt = JSON.parse("{\"name\":\"Grace\",\"age\":40,\"nick\":\"G\"}") as User | null;
  const safeBad = parseJson<User>("not json");
  const safeWrongShape = parseJson<User>("{\"name\":123}");
  const safeGood = parseJson<number[]>("[1, 2, 3]");

  return (
    <div>
      <button onClick={toggleC}>ToggleC</button>
      <button onClick={bumpBob}>BumpBob</button>
      <button onClick={clearScores}>ClearScores</button>
      <p>set={tags.size}:{tagArr.join("-")}:{tagFrom}:{setLoop}:{setEach}</p>
      <p>numset={numCheck}</p>
      <p>map={scores.size}:{mapKeys}:{mapVals}:{mapEach}:{missing}</p>
      <p>json={raw}|{parsed.name}:{parsed.age}|{parsedOpt?.nick ?? "none"}|{String(safeBad === null)}:{String(safeWrongShape === null)}:{safeGood ? safeGood.join("+") : "bad"}</p>
    </div>
  );
}
