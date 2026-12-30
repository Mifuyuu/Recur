// Loops and `switch` with an `await` inside. Like cases.ts, a JavaScript engine can run it too.
type Say = (text: string) => void;
type Link = { name: string; next: Link | null };

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
async function fails(text: string) {
  await sleep(1);
  throw new Error(text);
}
async function load(n: number): Promise<number | null> {
  await sleep(1);
  return n > 2 ? null : n * 10;
}

export async function rounds(say: Say) {
  let total = 0;
  for (const n of [1, 2, 3, 4]) {
    if (n === 2) continue;
    if (n === 4) break;
    await sleep(1);
    total += n;
    say(`of ${n} ${total}`);
  }
  let left = 3;
  while (left > 0) {
    left--;
    if (left === 1) continue;
    await sleep(1);
    say("while " + left);
  }
  do {
    left++;
    if (left < 2) continue;
    await sleep(1);
    say("do " + left);
  } while (left < 3);
  let got: string[] = [];
  let fs: (() => string)[] = [];
  for (let i = 0, j = 5; i < j; i++, j--) {
    fs = [...fs, () => `${i}${j}`];
    if (i === 1) continue;
    await sleep(1);
    got = [...got, `${i}-${j}`];
  }
  say(got.join() + " " + fs.map((f) => f()).join());
  for (const [i, c] of ["x", "y"].entries()) {
    for (const k of [1, 2]) {
      if (k === 2 && i === 0) break;
      await sleep(1);
      say(`${c}${k}`);
    }
  }
  say("end " + total);
}

export async function search(say: Say, want: number): Promise<string> {
  let n = 0;
  while (true) {
    const v = await load(n);
    if (v === null) return "none after " + n;
    say(String(v + 1));
    if (v === want) {
      return "found " + n;
    }
    n += 1;
  }
}

export async function chosen(say: Say, w: string): Promise<string> {
  let label: string | undefined;
  switch (w) {
    case "a":
    case "b":
      await sleep(1);
      say("ab " + w);
      break;
    case "c": {
      if (w.length === 1) {
        label = "early";
        break;
      }
      await sleep(1);
      say("never");
      break;
    }
    case "d":
      return "returned";
    default:
      label = "other";
  }
  return `${w} ${label ?? "no label"}`;
}

export async function guarded(say: Say) {
  for (let i = 0; i < 4; i++) {
    try {
      if (i === 1) continue;
      if (i === 3) break;
      await sleep(1);
      if (i === 2) await fails("two");
      say("fine " + i);
    } catch (e) {
      say("caught " + e.message);
    } finally {
      say("finally " + i);
    }
  }
  try {
    for (const n of [1, 2]) {
      say("in " + n);
      if (n === 2) throw new Error("out");
      await sleep(1);
    }
  } catch (e) {
    say(e.message);
  }
  say("after");
}

export async function many(say: Say) {
  let n = 0;
  for (let i = 0; i < 100000; i++) {
    if (i % 50000 !== 0) continue;
    await sleep(0);
    n += 1;
  }
  let at: Link | null = { name: "p", next: { name: "q", next: null } };
  while (at !== null) {
    await sleep(0);
    say(at.name);
    at = at.next;
  }
  while (await more(n)) n++;
  say("many " + n);
}
async function more(n: number) {
  await sleep(0);
  return n < 5;
}

const word = (there: boolean) => new Promise<string | null>((resolve) => setTimeout(() => resolve(there ? "word" : null), 10));

// What was checked before is not true any more after some of these, and still is after the others.
export async function changed(how: string): Promise<string> {
  let w = await word(true);
  if (w === null) {
    w = await word(true);
    return "never";
  }
  if (how === "if") {
    w = await word(false);
  }
  if (w === null) return "null after if";
  for (const there of [how !== "loop"]) {
    w = await word(there);
  }
  if (w === null) return "null after loop";
  try {
    w = await word(how !== "try");
  } catch (e) {
    return "never";
  }
  if (w === null) return "null after try";
  if (how === "none") {
    await word(false);
  }
  return w.toUpperCase();
}
