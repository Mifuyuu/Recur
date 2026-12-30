import { fetchText, openUrl, readClipboard, useState, writeClipboard, type CommandError, type Header, type Reply } from "recur";

const API = "https://api.example.com";

export default function App() {
  const [out, setOut] = useState("idle");
  const [target, setTarget] = useState("https://docs.example.com/guide?v=1#intro");

  const doCopyAndRead = async () => {
    try {
      await writeClipboard("copied-async");
      const got = await readClipboard();
      setOut(`clip:${got}`);
    } catch (e) {
      setOut(`err:${e.code}`);
    }
  };

  const doReadCallback = () => {
    readClipboard({
      onDone: (t) => setOut(`cb:${t}`),
      onError: (e: CommandError) => setOut(`err:${e.code}`),
    });
  };

  const doWriteCallback = () => {
    writeClipboard("from-cb", {
      onDone: () => setOut("wrote-cb"),
      onError: (e: CommandError) => setOut(`err:${e.code}`),
    });
  };

  const doCancel = () => {
    const read = readClipboard({
      onDone: () => setOut("not cancelled"),
      onError: (e: CommandError) => setOut(`err:${e.code}`),
    });
    writeClipboard("never", { onDone: () => setOut("not cancelled") }).cancel();
    read.cancel();
  };

  const doOpen = async () => {
    try {
      await openUrl(target);
      setOut("opened");
    } catch (e) {
      setOut(`open-err:${e.code}`);
    }
  };

  const doHeaders = () => {
    fetchText(`${API}/headers`, {
      onDone: (text: string, reply: Reply) => {
        const custom = reply.header("X-Custom-Tag") ?? "missing";
        const etag = reply.headers.find((h: Header) => h.name === "etag")?.value ?? "missing";
        setOut(`hdr:${text}|${custom}|${etag}|${reply.status}`);
      },
      onError: (e: CommandError) => setOut(`err:${e.code}:${e.status}:${e.body}`),
    });
  };

  const doErrorBodyCb = () => {
    fetchText(`${API}/fail`, {
      onDone: (text: string) => setOut(`ok:${text}`),
      onError: (e: CommandError, status: number) => setOut(`err-cb:${e.code}:${status}:${e.body}`),
    });
  };

  const doErrorBodyAsync = async () => {
    try {
      const t = await fetchText(`${API}/fail`);
      setOut(`ok:${t}`);
    } catch (e) {
      setOut(`err-async:${e.code}:${e.status}:${e.body}`);
    }
  };

  return (
    <div>
      <p>out:{out}</p>
      <input aria-label="url" value={target} onChange={(e) => setTarget(e.target.value)} />
      <button onClick={doCopyAndRead}>ClipAsync</button>
      <button onClick={doReadCallback}>ClipReadCb</button>
      <button onClick={doWriteCallback}>ClipWriteCb</button>
      <button onClick={doCancel}>ClipCancel</button>
      <button onClick={doOpen}>OpenLink</button>
      <button onClick={doHeaders}>FetchHeaders</button>
      <button onClick={doErrorBodyCb}>FetchErrCb</button>
      <button onClick={doErrorBodyAsync}>FetchErrAsync</button>
    </div>
  );
}
