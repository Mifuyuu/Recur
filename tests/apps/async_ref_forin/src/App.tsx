import { useRef, useState, Ref } from "recur";

type Entry = {
  id: number;
  title: string;
  note?: string;
  tag?: string;
};

const waitText = (ms: number, value: string): Promise<string> =>
  new Promise<string>((resolve) => {
    setTimeout(() => resolve(value), ms);
  });

const waitNum = (ms: number, value: number): Promise<number> =>
  new Promise<number>((resolve) => {
    setTimeout(() => resolve(value), ms);
  });

const failAfter = (ms: number, msg: string): Promise<string> =>
  new Promise<string>((_, reject) => {
    setTimeout(() => reject(new Error(msg)), ms);
  });

function TextBox({ ref, value, onChange, label }: { ref?: Ref<HTMLInputElement>; value: string; onChange: (v: string) => void; label: string }) {
  return <input ref={ref} aria-label={label} value={value} onChange={(e) => onChange(e.target.value)} />;
}

export default function App() {
  const [out, setOut] = useState("idle");
  const [first, setFirst] = useState("");
  const [second, setSecond] = useState("");
  const [third, setThird] = useState("");
  const box = useRef<HTMLInputElement>(null);

  const runRace = async () => {
    const winner = await Promise.race([waitText(40, "slow"), waitText(10, "fast")]);
    let failed = "none";
    try {
      await Promise.race([failAfter(10, "first-fail"), waitText(40, "late-ok")]);
    } catch (e) {
      failed = e.message;
    }
    setOut(`race:${winner}|${failed}`);
  };

  const runResolveReject = async () => {
    const n = await Promise.resolve(42);
    const wrapped = await Promise.resolve(waitText(10, "unwrapped"));
    await Promise.resolve();
    let rej = "ok";
    try {
      await Promise.reject(new Error("denied"));
    } catch (e) {
      rej = e.message;
    }
    setOut(`res:${n}|${wrapped}|${rej}`);
  };

  const runChains = async () => {
    const chained = await waitNum(10, 5)
      .then((n) => n * 2)
      .then((n) => waitNum(10, n + 3));

    const twoArgOk = await Promise.resolve("hi").then(
      (s) => s.toUpperCase(),
      (e) => e.message,
    );
    const twoArgErr = await Promise.reject(new Error("oops")).then(
      () => "ok",
      (e) => `handled:${e.message}`,
    );

    const recovered = await failAfter(10, "net").catch((e) => `fallback:${e.message}`);
    const asyncRecovered = await failAfter(10, "db").catch((e) => waitText(10, `async:${e.message}`));

    let voidCaught = "";
    await failAfter(10, "quiet").catch((e) => {
      voidCaught = e.message;
    });

    let marks = "";
    const finOk = await waitText(10, "kept").finally(() => {
      marks += "f1";
    });
    let finErr = "";
    try {
      await failAfter(10, "kept-err").finally(() => {
        marks += ",f2";
      });
    } catch (e) {
      finErr = e.message;
    }

    setOut(`chain:${chained}|${twoArgOk}|${twoArgErr}|${recovered}|${asyncRecovered}|${voidCaught}|${finOk}|${finErr}|${marks}`);
  };

  const runWaits = async () => {
    let l = "";
    failAfter(1, "nobody needs it").catch(() => null);
    await failAfter(10, "caught").catch(async (e) => {
      await waitNum(10, 1);
      l += e.message;
    });
    const n = await waitNum(10, 2).finally(async () => {
      await waitNum(10, 1);
      l += ",last";
    });
    await waitNum(1, 1).finally(async () => { await failAfter(1, "in finally"); }).catch((e) => { l += "," + e.message; });
    setOut(`waits:${l},${n}`);
  };

  const runForIn = async () => {
    const a: Entry = { id: 1, title: "one", tag: "v1" };
    let syncKeys = "";
    for (const k in a) {
      syncKeys += syncKeys === "" ? k : "," + k;
    }

    const b: Entry = { id: 2, title: "two", note: "hi", tag: "v2" };
    let asyncKeys = "";
    for (const k in b) {
      if (k === "title") continue;
      const got = await waitText(5, k);
      asyncKeys += asyncKeys === "" ? got : "," + got;
      if (k === "note") break;
    }
    setOut(`forin:${syncKeys}|${asyncKeys}`);
  };

  return (
    <div>
      <p>{`out:${out}`}</p>
      <p>{`first:${first}`}</p>
      <TextBox ref={box} value={first} onChange={setFirst} label="first-box" />
      <TextBox value={second} onChange={setSecond} label="second-box" />
      <TextBox ref={null} value={third} onChange={setThird} label="third-box" />
      <button onClick={() => box.current?.focus()}>focus-first</button>
      <button onClick={runRace}>race</button>
      <button onClick={runResolveReject}>resolve-reject</button>
      <button onClick={runChains}>chains</button>
      <button onClick={runWaits}>waits</button>
      <button onClick={runForIn}>for-in</button>
    </div>
  );
}
