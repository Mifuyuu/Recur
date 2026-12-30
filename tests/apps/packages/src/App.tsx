import { startTask, useState } from "recur";
import { Badge, CounterCard } from "ui-kit";
import { formatTag } from "ui-kit/format";
import { greetCommand, GreetBanner } from "@demo/greeter";
import "./app.css";

export default function App() {
  const [reply, setReply] = useState("none");
  return (
    <div className="app">
      <Badge label="x" />
      <p>fmt={formatTag("y")}</p>
      <CounterCard title="t" />
      <GreetBanner who="me" />
      <button onClick={() => startTask(greetCommand, { name: "Ann" }, { onDone: (r) => setReply(r.reply) })}>greet</button>
      <p>reply={reply}</p>
    </div>
  );
}
