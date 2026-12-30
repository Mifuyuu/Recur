import { useState } from "recur";
import { formatTag } from "./format";
import picture from "./mark.svg";

export const mark = picture;

export function Badge({ label }: { label: string }) {
  return <span className="kit-badge">{formatTag(label)}</span>;
}

export function CounterCard({ title }: { title: string }) {
  const [n, setN] = useState(0);
  return (
    <div className="kit-card">
      <p>card={title}:{n}</p>
      <button onClick={() => setN(n + 1)}>KitInc</button>
    </div>
  );
}
