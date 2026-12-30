import { command, startTask, useState } from "recur";
import "recur/ui.css";
import "./app.css";
import { Badge, CounterCard, mark } from "ui-kit";
import { formatTag } from "ui-kit/format";
import { greetCommand, GreetBanner } from "@demo/greeter";

interface Person { age: number }
interface Line { text: string }

export const older = command<{ who: Person; lines: Line[] }, { reply: string }>("app.older");

export default function App() {
  const [reply, setReply] = useState("none");
  return (
    <div className="app">
      <Badge label="x" />
      <p>fmt={formatTag("y")}</p>
      <CounterCard title="t" />
      <GreetBanner who="me" />
      <button onClick={() => startTask(greetCommand, { who: { name: "Ann" }, words: [{ text: "Hi" }] }, { onDone: (r) => setReply(r.reply) })}>greet</button>
      <button onClick={() => startTask(older, { who: { age: 7 }, lines: [{ text: "Now" }] }, { onDone: (r) => setReply(r.reply) })}>older</button>
      <p>reply={reply}</p>
      <p>mark={mark}</p>
      <p className="ui-badge">over ui.css</p>
      <p className="turn">later package</p>
      <p className="mine">app last</p>
    </div>
  );
}
