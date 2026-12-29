// Nothing here is about Recur, so that a JavaScript engine can run it too: see tests/tests/waiting.rs.
export type Say = (text: string) => void;
type Point = { x: number; y: number };

export const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

export async function double(n: number): Promise<number> {
  await sleep(10);
  return n * 2;
}
async function kind(n: number) {
  const a = await double(n);
  if (a > 10) return `big ${a}`;
  return `small ${a}`;
}
async function fail(text: string): Promise<number> {
  await sleep(5);
  throw new Error(text);
}
function passed(n: number): Promise<number> {
  return double(n + 1);
}
async function handed(n: number): Promise<number> {
  return passed(n);
}
const quick = async (n: number) => n + 0.5;

export async function order(say: Say): Promise<void> {
  say("1");
  const p = quick(1);
  say("2");
  const v = await p;
  say(`3 ${v}`);
  await sleep(0);
  say("4");
}

export async function values(say: Say): Promise<void> {
  say(await kind(2));
  say(await kind(20));
  say(String((await double(1)) + (await double(2)) * (await quick(3))));
  say(String(await handed(4)));
  const { x, y }: Point = { x: await double(3), y: await double(4) };
  say(`${x},${y}`);
  const list = [await double(1), 5, await double(2)];
  say(list.join("+"));
}

export async function branches(n: number, say: Say): Promise<string> {
  const text = "n" + n;
  if ((await double(n)) > 4) {
    say("over");
    if (n > 5) {
      await sleep(1);
      return text + " far";
    }
    const more = await double(n);
    say(String(more));
  } else if (n === 0) {
    return text + " none";
  } else {
    say("under");
  }
  {
    const text = await kind(n);
    say(text);
  }
  say(text);
  return text + " end";
}

export async function careful(what: string, say: Say): Promise<string> {
  try {
    say("try");
    if (what === "return") return "early";
    if (what === "throw") throw new Error("thrown");
    const n = await (what === "fail" ? fail("failed") : double(1));
    say(`got ${n}`);
    try {
      if (what === "inner") await fail("inside");
      say("no harm");
    } catch (e) {
      say("inner " + (e as Error).message);
      throw new Error("again");
    } finally {
      say("inner end");
    }
  } catch (e) {
    say("caught " + (e as Error).message);
    if (what === "throw") {
      await sleep(1);
      return "from catch";
    }
  } finally {
    say("finally");
  }
  await sleep(1);
  say("after");
  return "late";
}

export async function lost(say: Say): Promise<void> {
  try {
    await fail("lost");
  } finally {
    say("clean");
  }
  say("never");
}

export async function together(say: Say): Promise<void> {
  const [a, b, c] = await Promise.all([double(1), kind(3), quick(2)]);
  say(`${a} ${b} ${c}`);
  const all = await Promise.all([1, 2, 3].map(async (n) => {
    await sleep(10 - n * 3);
    say(`${n}`);
    return n * n;
  }));
  say(all.join(","));
  await Promise.all([sleep(2), sleep(1)]);
  try {
    await Promise.all([double(1), fail("first"), sleep(50)]);
    say("never");
  } catch (e) {
    say("all " + (e as Error).message);
  }
}

export async function count(n: number, say: Say): Promise<void> {
  if (n === 0) {
    say("go");
    return;
  }
  say(String(n));
  await sleep(1);
  await count(n - 1, say);
}

export async function own(say: Say): Promise<void> {
  const p = new Promise<number>((resolve, reject) => {
    resolve(1);
    resolve(2);
    reject(new Error("no"));
  });
  say(String(await p));
  say(String(await p));
  const q = new Promise<number>((_, reject) => setTimeout(() => reject(new Error("late")), 1));
  try {
    say(String(await q));
  } catch (e) {
    say((e as Error).message);
  }
  await q.catch((e) => say("again " + (e as Error).message));
}
