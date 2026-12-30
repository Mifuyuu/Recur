// The packages live outside `src`, so TypeScript is told about them here.
declare module "ui-kit" {
  export const mark: string;
  export function Badge(props: { label: string }): JSX.Element;
  export function CounterCard(props: { title: string }): JSX.Element;
}
declare module "ui-kit/format" {
  export function formatTag(s: string): string;
}
declare module "@demo/greeter" {
  import type { Command } from "recur";
  export const greetCommand: Command<{ who: { name: string }; words: { text: string }[] }, { reply: string }, never>;
  export function GreetBanner(props: { who: string }): JSX.Element;
}
