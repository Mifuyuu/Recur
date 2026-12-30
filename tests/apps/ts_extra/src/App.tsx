import { useState } from "recur";
import { Status, Priority, Offset } from "./enums";
import "./app.css";

function label(s: Status): string {
  switch (s) {
    case Status.Todo:
      return "to-do";
    case Status.Doing:
      return "in-progress";
    case Status.Done:
      return "finished";
    default:
      return "other";
  }
}

export default function App() {
  const [status, setStatus] = useState<Status>(Status.Todo);
  const [asyncOut, setAsyncOut] = useState("idle");

  function nextStatus() {
    if (status === Status.Todo) setStatus(Status.Doing);
    else if (status === Status.Doing) setStatus(Status.Done);
    else setStatus(Status.Todo);
  }

  async function runAsync() {
    const [head = "none", ...tail] = ["alpha", "beta", "gamma"];
    const [, second = 0] = [5, 12];
    setAsyncOut(`${head}|${tail.join(",")}|${second}`);
  }

  const nums = [Priority.Low, Priority.Medium, Priority.High, Priority.Urgent];
  const [p0 = -1, p1 = -1, ...pRest] = nums;
  const offs = [Offset.Back, Offset.Stay, Offset.Next].join(",");
  const nested: { name: string; tags: string[] }[] = [{ name: "n1", tags: ["x", "y"] }];
  const [{ name, tags: [t0 = "?"] } = { name: "empty", tags: [] }] = nested;
  const record = { a: 2, b: 5, c: 8 };
  const keys = Object.keys(record).join("+");
  const total = Object.values(record).reduce((s, n) => s + n, 0);

  return (
    <div>
      <button onClick={nextStatus}>NextStatus</button>
      <button onClick={() => { runAsync(); }}>RunAsync</button>
      <p>status={status}:{label(status)}</p>
      <p>prio={p0},{p1}/{pRest.join(",")}</p>
      <p>offs={offs}</p>
      <p>nested={name}:{t0}</p>
      <p>obj={keys}={total}</p>
      <p>async={asyncOut}</p>
    </div>
  );
}
