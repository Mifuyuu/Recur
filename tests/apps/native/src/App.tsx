import { deleteFile, listFiles, loadData, noTask, readText, saveData, startTask, useEffect, useState, writeText, type CommandError, type Task } from "recur";
import { boom, count, deaf, echo, nothing, type Tree } from "./commands";

type Old = { a: number };
type New = { a: number; b: string[] };

const TREE: Tree = { type: "root", size: 1.5, leaves: [{ text: "ใบ \"หนึ่ง\"", ok: false }], children: [{ type: "kid", size: -0.1, leaves: [], children: [], ชื่อ: "ลูก" }], ชื่อ: "ต้นไม้" };

const show = (t: Tree): string => `${t.type}/${t.size}/${t.ชื่อ}/${t.leaves.map((l) => `${l.text}:${l.ok}`).join(",")}[${t.children.map(show).join(" ")}]`;

export default function App() {
  const [log, setLog] = useState("");
  const [events, setEvents] = useState(0);
  const [sum, setSum] = useState(0);
  const [task, setTask] = useState<Task>(noTask);
  const [name, setName] = useState("a.txt");
  const [on, setOn] = useState(true);
  const say = (s: string) => setLog((l) => l + s + " | ");
  const fail = (e: CommandError) => say(`${e.code}: ${e.message}`);

  return (
    <div>
      <p>log: {log}</p>
      <p>events {events} sum {sum}</p>
      <input aria-label="name" value={name} onChange={(e) => setName(e.target.value)} />
      <button onClick={() => setLog("")}>clear</button>

      <button onClick={() => writeText(name, `words for ${name}`, { onDone: () => say("written"), onError: fail })}>write</button>
      <button onClick={() => readText(name, { onDone: (t, f) => say(`read ${t} ${f.recovered}`), onError: fail })}>read</button>
      <button onClick={() => deleteFile(name, { onDone: () => say("deleted"), onError: fail })}>delete</button>
      <button onClick={() => listFiles({ onDone: (n) => say(`files ${n.join(",")}`), onError: fail })}>list</button>

      <button onClick={() => saveData("tree.json", TREE, { onDone: () => say("saved"), onError: fail })}>save tree</button>
      <button onClick={() => loadData<Tree>("tree.json", { onDone: (t) => say(show(t)), onError: fail })}>load tree</button>
      <button onClick={() => saveData("v.json", { a: 1 }, { onError: fail })}>save old</button>
      <button
        onClick={() =>
          loadData<New>("v.json", {
            onDone: (d) => say(`new ${d.b.length}`),
            onError: (e) => {
              if (e.code !== "mismatch") return fail(e);
              loadData<Old>("v.json", { onDone: (d) => say(`old ${d.a}`), onError: fail });
            },
          })
        }
      >
        load new
      </button>
      <button onClick={() => saveData("n.json", [0 / 0, 1 / 0, 0.1], { onDone: () => loadData<number[]>("n.json", { onDone: (n) => say(n.join(",")), onError: fail }), onError: fail })}>odd numbers</button>

      <button onClick={() => startTask(echo, { tree: TREE, times: 2 }, { onDone: (r) => say(r.trees.map(show).join(" and ")), onError: fail })}>echo</button>
      <button
        onClick={() =>
          setTask(
            startTask(count, 1000, {
              onEvent: (n) => {
                setEvents((e) => e + 1);
                setSum((s) => s + n);
              },
              onDone: say,
              onError: fail,
            }),
          )
        }
      >
        count
      </button>
      <button onClick={() => setTask(startTask(deaf, { ms: 150 }, { onDone: (n) => say(`heard ${n}`), onError: fail }))}>deaf</button>
      <button onClick={() => task.cancel()}>cancel</button>
      <button onClick={() => startTask(boom, "panic", { onDone: () => say("no"), onError: fail })}>panic</button>
      <button onClick={() => startTask(boom, "ปกติ", { onDone: () => say("no"), onError: fail })}>error</button>
      <button onClick={() => startTask(nothing, {}, { onDone: () => say("nothing done"), onError: fail })}>nothing</button>
      <button onClick={() => console.log(`ชื่อ ${name}`, 42, 1101700230708, on, "จบ")}>console</button>

      <button onClick={() => setOn(!on)}>toggle</button>
      {on && <Keeper />}
    </div>
  );
}

// บันทึกตอนถูกเอาออก ซึ่งรวมถึงตอนปิดแอป
function Keeper() {
  useEffect(() => {
    return () => {
      writeText("last.txt", "ปิดแล้ว", { onError: (e) => console.error(e.code) });
    };
  }, []);
  return <p>keeper</p>;
}
