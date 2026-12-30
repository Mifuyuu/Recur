import { noFolder, openFiles, openFolder, listFolder, readFolderFile, useState, type CommandError, type PickedFolder } from "recur";

export default function App() {
  const [folder, setFolder] = useState<PickedFolder>(noFolder);
  const [log, setLog] = useState("");
  const failed = (e: CommandError) => setLog(`${e.code}`);

  async function runAsync() {
    try {
      const files = await openFiles({ types: [".txt"] });
      const f = await openFolder();
      const names = await listFolder(f);
      const first = await readFolderFile(f, names[0] ?? "");
      setLog(`async ${files.length} ${f.name} ${names.length} ${first.file.name}=${first.text}`);
    } catch (e) {
      failed(e);
    }
  }

  return (
    <div>
      <button
        onClick={() =>
          openFiles({
            types: [".txt"],
            onDone: (files) => setLog(`files ${files.length} ${files.map((f) => `${f.file.name}=${f.text}`).join(",")}`),
            onError: failed,
          })
        }
      >
        many
      </button>
      <button onClick={() => openFolder({ onDone: (f) => { setFolder(f); setLog(`folder ${f.name}`); }, onError: failed })}>folder</button>
      <button onClick={() => listFolder(folder, { onDone: (names) => setLog(`names ${names.join(",")}`), onError: failed })}>list</button>
      <button onClick={() => readFolderFile(folder, "sub/b.txt", { onDone: (f, t) => setLog(`read ${f.name} ${t}`), onError: failed })}>read</button>
      <button onClick={() => readFolderFile(folder, "gone.txt", { onDone: (f, t) => setLog("bad"), onError: failed })}>gone</button>
      <button onClick={() => runAsync()}>async</button>
      <p>log {log}</p>
    </div>
  );
}
