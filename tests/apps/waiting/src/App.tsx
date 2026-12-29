import { useEffect, useRef, useState, deleteFile, listFiles, loadData, readText, saveData, writeText } from "recur";
import type { CommandError } from "recur";
import { branches, careful, count, lost, order, own, sleep, together, values } from "./cases";
import "./app.css";

type Item = { id: number; text: string };

async function stored(): Promise<Item[]> {
  await saveData("items.json", [{ id: 1, text: "หนึ่ง" }]);
  return loadData<Item[]>("items.json");
}

export default function App() {
  const [log, setLog] = useState("");
  const [busy, setBusy] = useState(false);
  const [items, setItems] = useState<Item[]>([]);
  const say = (text: string) => setLog((l) => l + text + "|");
  const clicks = useRef(0);
  const latest = useRef("");
  const seen = useRef<string[]>([]);
  latest.current;

  async function load() {
    setBusy(true);
    try {
      setItems(await stored());
      say("loaded");
    } catch (e) {
      say(e.code);
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => { load(); }, []);

  const files = async () => {
    try {
      await writeText("a.txt", "คำ");
      say(await readText("a.txt"));
      const names = await listFiles();
      say(names.join(","));
      await deleteFile("a.txt");
      await readText("a.txt");
      say("never");
    } catch (e) {
      const err: CommandError = e;
      say(`${err.code} ${err.message} ${err.status}`);
    }
  };

  return (
    <div>
      <div>log:{log}</div>
      <div>{busy ? "busy" : "still"} {items.map((i) => i.text).join(",")}</div>
      <button onClick={() => setLog("")}>clear</button>
      <button onClick={() => { order(say); say("5"); }}>order</button>
      <button onClick={() => { values(say).catch((e) => say(e.message)); }}>values</button>
      {[0, 1, 3, 6].map((n) => <button key={n} onClick={async () => say(await branches(n, say))}>{`branch ${n}`}</button>)}
      {["ok", "return", "throw", "fail", "inner"].map((w) => <button key={w} onClick={async () => { say(await careful(w, say)); }}>{`careful ${w}`}</button>)}
      <button onClick={() => { lost(say).catch((e) => say("lost " + e.message)); }}>lost</button>
      <button onClick={() => { lost(say); }}>dropped</button>
      <button onClick={async () => together(say)}>together</button>
      <button onClick={() => { count(3, say); }}>count</button>
      <button onClick={() => { own(say); }}>own</button>
      <button onClick={files}>files</button>
      <button onClick={async (e) => {
        e.stopPropagation();
        clicks.current += 1;
        const mine = clicks.current;
        await sleep(20);
        if (mine === clicks.current) say(`last ${mine}`);
      }}>late</button>
      <button onClick={() => {
        clicks.current++;
        latest.current += "a" + clicks.current;
        latest.current = latest.current + "!";
        seen.current = [...seen.current, latest.current];
        say(`${clicks.current} ${latest.current} ${seen.current.length}`);
      }}>keep</button>
    </div>
  );
}
