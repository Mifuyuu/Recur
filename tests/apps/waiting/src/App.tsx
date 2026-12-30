import { useEffect, useRef, useState, deleteFile, listFiles, loadData, readText, saveData, writeText } from "recur";
import type { CommandError } from "recur";
import { branches, careful, count, lost, order, own, sleep, together, values } from "./cases";
import { changed, chosen, guarded, many, rounds, search } from "./rounds";
import "./app.css";

type Entry = { id: number; note?: string; parent: Entry | null; due: number | null; both?: number | null; tags?: (string | null)[] };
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

  const gaps = async () => {
    try {
      const a: Entry = { id: 1, parent: null, due: null, tags: ["x", null] };
      await saveData("gaps.json", [a, { id: 2, due: 0, both: 3, parent: { ...a, note: "in" } }] as Entry[]);
      say(await readText("gaps.json"));
      const back = await loadData<Entry[]>("gaps.json");
      say(back.map((e) => `${e.id} ${e.note ?? "-"} ${e.parent?.note ?? "-"} ${e.due ?? "-"} ${e.both ?? "-"} ${e.tags?.length ?? "-"}`).join());
      await writeText("gaps.json", '[{"id":3,"note":null}]');
      say((await loadData<Entry[]>("gaps.json")).map((e) => `${e.id} ${e.note === undefined} ${e.parent === null}`).join());
      await writeText("gaps.json", '[{"note":"x"}]');
      await loadData<Entry[]>("gaps.json");
    } catch (e) {
      say(e.code);
    }
  };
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
      <button onClick={() => { rounds(say); }}>rounds</button>
      <button onClick={() => { guarded(say); }}>guarded</button>
      <button onClick={() => { many(say); }}>many</button>
      {[1, 9].map((n) => <button key={n} onClick={async () => say(await search(say, n))}>{`search ${n}`}</button>)}
      {["a", "b", "c", "d", "e"].map((w) => <button key={w} onClick={async () => say(await chosen(say, w))}>{`chosen ${w}`}</button>)}
      {["if", "loop", "try", "none"].map((w) => <button key={w} onClick={async () => say(await changed(w))}>{`changed ${w}`}</button>)}
      <button onClick={files}>files</button>
      <button onClick={gaps}>gaps</button>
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
