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

const changed = (user: User, change: Partial<Omit<User, "note">>): User => ({ ...user, ...change });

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
  const statusText: StatusLabels = { [Status.Open]: "Open!", done: "Done!" };

  // A key in a variable may be any text while the app runs, so what it gives may be undefined.
  const currentLabel: string = labels[tab] ?? "?";
  const stored = parseJson<{ tab: Tab }>('{"tab":"nowhere"}');
  const nowhere = stored ? (labels[stored.tab] ?? "none") : "no JSON";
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

  // Whole numbers come first, as in JavaScript, however the Record was made. A Map keeps its own order.
  const byId: ScoreBoard = { b: 1, "10": 2, "2": 3, "01": 4 };
  const later: ScoreBoard = { ...byId, "3": 5 };
  const seats: Record<"10" | "b" | "2" | "บ้าน", number> = { "10": 1, b: 2, "2": 3, บ้าน: 4 };
  const read = parseJson<ScoreBoard>('{"b":1,"10":2,"2":3,"b":4}');
  let laterPairs = "";
  for (const id in later) {
    laterPairs += id + "=" + String(later[id] ?? -1) + ",";
  }

  // Counting, and taking a key out
  const counted = ["to", "be", "or", "not", "to", "be"].reduce<ScoreBoard>((all, w) => ({ ...all, [w]: (all[w] ?? 0) + 1 }), {});
  const fewer = Object.keys(counted).filter((w) => w !== "or").reduce<ScoreBoard>((all, w) => ({ ...all, [w]: counted[w]! }), {});

  // Only the fields that a patch has are changed.
  const before: User = { id: 7, name: "Old", bio: "kept" };
  const renamed = changed(before, { name: "New" });
  const added: User = { ...stripped, bio: "added" };
  const place = { ...{ x: 1, y: 2 }, ...{ y: 3, z: 4 } };

  // Map.entries() in for...of
  const m = new Map<string, number>();
  m.set("x", 7);
  m.set("2", 8);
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
      <p>nowhere={nowhere}|{statusText[Status.Open]}</p>
      <p>order={Object.keys(byId).join(",")}|{laterPairs}|{JSON.stringify(byId)}|{JSON.stringify(read)}</p>
      <p>seats={JSON.stringify(seats)}|{seats["บ้าน"]}</p>
      <p>counted={JSON.stringify(counted)}|{JSON.stringify(fewer)}</p>
      <p>patched={JSON.stringify(renamed)}|{JSON.stringify(added)}|{JSON.stringify(place)}</p>
      <p>async={asyncText}</p>
      <button onClick={() => setTab("settings")}>GoSettings</button>
      <button onClick={addCarol}>AddCarol</button>
      <button onClick={runAsync}>RunAsync</button>
    </div>
  );
}
