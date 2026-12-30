import { command } from "recur";

export const greetCommand = command<{ name: string }, { reply: string }>("greeter.hello");

export function GreetBanner({ who }: { who: string }) {
  return <p>hello-from-pkg={who}</p>;
}
