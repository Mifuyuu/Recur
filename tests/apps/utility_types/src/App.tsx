import { parseJson, useState } from "recur";
import "./app.css";

interface User {
  id: number;
  name: string;
  bio?: string;
  note?: string | null;
}

type UserPatch = Partial<User>;
type FullUser = Required<User>;
type FrozenUser = Readonly<User>;
type UserHeader = Pick<User, "id" | "name">;
type UserWithoutBio = Omit<User, "bio" | "note">;
type StrictName = NonNullable<string | null | undefined>;
type UserKey = keyof User;

type Tab = "home" | "search" | "settings";
enum Status {
  Open = "open",
  Done = "done",
}

type TabLabels = Record<Tab, string>;
type TabCounts = Partial<Record<Tab, number>>;
type StatusLabels = Record<Status, string>;
type ScoreBoard = Record<string, number>;

async function tagEntry(k: string, v: number): Promise<string> {
  return k + "=" + String(v);
}

export default function App() {
  const [tab, setTab] = useState<Tab>("home");
  const [scores, setScores] = useState<ScoreBoard>({ alice: 10, "team-b": 20 });
  const [asyncText, setAsyncText] = useState("idle");

  const patch: UserPatch = { name: "Ada" };
  const full: FullUser = { id: 1, name: "Ada", bio: "dev", note: null };
  const frozen: FrozenUser = full;
  const header: UserHeader = { id: frozen.id, name: frozen.name };
  const stripped: UserWithoutBio = { id: 2, name: "Grace" };
  const strictName: StrictName = patch.name ?? "anon";
  const sampleKey: UserKey = "name";

  const labels: TabLabels = { home: "Home", search: "Find", settings: "Prefs" };
  const counts: TabCounts = { home: 3 };
  const statusText: StatusLabels = { open: "Open!", done: "Done!" };

  // Dynamic indexing on Record<Tab, string> (returns string) and Partial<Record<Tab, number>> (returns number | undefined)
  const currentLabel: string = labels[tab];
  const currentCount: number = counts[tab] ?? 0;

  // Object.entries over homogeneous object & Record<string, number>
  let labelPairs = "";
  for (const [k, v] of Object.entries(labels)) {
    labelPairs += k + ":" + v + ";";
  }

  let scorePairs = "";
  for (const [k, v] of Object.entries(scores)) {
    scorePairs += k + "=" + String(v) + ";";
  }

  // Record<string, number> JSON round-trip
  const serialized = JSON.stringify(scores);
  const parsed = parseJson<ScoreBoard>(serialized);
  const parsedAlice = parsed?.alice ?? -1;
  const parsedTeamB = parsed ? (parsed["team-b"] ?? -1) : -1;

  // Map.entries() in for...of
  const m = new Map<string, number>();
  m.set("x", 7);
  m.set("y", 8);
  let mapPairs = "";
  for (const [k, v] of m.entries()) {
    mapPairs += k + ":" + String(v) + ",";
  }

  const addCarol = () => {
    const key = "carol";
    setScores({ ...scores, [key]: 35 });
  };

  const runAsync = async () => {
    let out = "";
    for (const [k, v] of Object.entries(scores)) {
      const part = await tagEntry(k, v);
      out += part + "|";
    }
    setAsyncText(out);
  };

  return (
    <div>
      <p>util={header.id}:{header.name}|{stripped.id}:{stripped.name}|{full.bio}|{strictName}|{sampleKey}</p>
      <p>tab={currentLabel}:{currentCount}|{statusText.open}/{statusText.done}</p>
      <p>labels={labelPairs}</p>
      <p>scores={scorePairs}keys={Object.keys(scores).join(",")}|vals={Object.values(scores).map((n) => String(n)).join(",")}</p>
      <p>json={parsedAlice},{parsedTeamB}</p>
      <p>map={mapPairs}</p>
      <p>async={asyncText}</p>
      <button onClick={() => setTab("settings")}>GoSettings</button>
      <button onClick={addCarol}>AddCarol</button>
      <button onClick={runAsync}>RunAsync</button>
    </div>
  );
}
