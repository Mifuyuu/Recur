import { fetchJson, fetchText, noTask, useEffect, useState, type CommandError, type Reply, type Task } from "recur";
import { API, ITEMS, type Item } from "./places";

// ทุกแบบที่เรียกเน็ตได้ ใช้ในชุดทดสอบ
export default function App() {
  const [log, setLog] = useState("");
  const [where, setWhere] = useState("free");
  const [task, setTask] = useState<Task>(noTask);
  const [first, setFirst] = useState("waiting");

  const say = (words: string) => setLog((l) => l + words + " | ");
  const wrong = (e: CommandError, status: number) => say(`${e.code} ${status}: ${e.message}`);

  useEffect(() => {
    const t = fetchText(API, { onDone: (text) => setFirst(text), onError: (e) => setFirst(e.code), timeout: 5000 });
    return () => t.cancel();
  }, []);

  const show = (i: Item) => `${i.id}/${i.ชื่อ}/${i.tags.reduce((a, t) => a + t + ",", "")}`;

  return (
    <div>
      <p>first:{first}</p>
      <p>log:{log}</p>
      <button onClick={() => setLog("")}>clear</button>
      <input aria-label="where" value={where} onChange={(e) => setWhere(e.target.value)} />
      <button onClick={() => fetchJson<Item[]>(ITEMS, { onDone: (items, r: Reply) => say(`${items.map(show).reduce((a, b) => a + b + ";", "")} ${r.status} ${r.url}`), onError: wrong })}>items</button>
      <button onClick={() => fetchJson<Item>(`${ITEMS}/${encodeURIComponent(where)}?q=${encodeURIComponent("ก&ข")}`, { onDone: (i) => say(show(i)), onError: wrong })}>one</button>
      <button
        onClick={() =>
          fetchText(ITEMS + "/new", {
            method: "POST",
            json: { id: 7, ชื่อ: where, tags: ["a", "b"] },
            headers: { "X-Api-Key": where, Accept: "text/plain" },
            onDone: (t, r) => say(`${t} ${r.status}`),
            onError: wrong,
          })
        }
      >
        send
      </button>
      <button onClick={() => fetchText(`${API}/note`, { method: "PUT", text: "คำ " + where, onDone: (t) => say(t), onError: wrong })}>put</button>
      <button onClick={() => fetchText(where, { onDone: (t) => say(t), onError: wrong })}>anywhere</button>
      <button onClick={() => setTask(fetchText(`${API}/slow`, { onDone: () => say("done"), onError: wrong }))}>slow</button>
      <button onClick={() => fetchText(`${API}/slow`, { timeout: 300, onDone: () => say("done"), onError: wrong })}>impatient</button>
      <button onClick={() => task.cancel()}>cancel</button>
    </div>
  );
}
