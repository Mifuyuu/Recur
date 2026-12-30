import { command } from "recur";
import { formatTag } from "ui-kit/format";
import "./greeter.css";

// The app has another Person, and calls a Word a Line.
interface Person { name: string }
interface Word { text: string }

export const greetCommand = command<{ who: Person; words: Word[] }, { reply: string }>("greeter.hello");

export function GreetBanner({ who }: { who: string }) {
  return <p>hello-from-pkg={formatTag(who)}</p>;
}
