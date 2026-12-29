import { command } from "recur";

export type Leaf = { text: string; ok: boolean };
export type Tree = { type: string; size: number; leaves: Leaf[]; children: Tree[]; ชื่อ: string };

export const echo = command<{ tree: Tree; times: number }, { trees: Tree[] }>("shape.echo");
export const count = command<number, string, number>("events.count");
export const deaf = command<{ ms: number }, number>("deaf");
export const boom = command<string, void>("boom");
export const nothing = command<{}, void>("nothing");
