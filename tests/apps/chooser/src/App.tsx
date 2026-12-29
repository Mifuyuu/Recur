import { noFile, noTask, openFile, saveFile, saveFileAs, useEffect, useState, type CommandError, type PickedFile, type Task } from "recur";
import "./app.css";

export default function App() {
  const [file, setFile] = useState<PickedFile>(noFile);
  const [text, setText] = useState("");
  const [log, setLog] = useState("");
  const [task, setTask] = useState<Task>(noTask);
  const [changes, setChanges] = useState(0);
  const failed = (e: CommandError) => setLog(`${e.code}: ${e.message}`);

  useEffect(() => setChanges((n) => n + 1), [file]);

  function open() {
    setTask(
      openFile({
        types: [".txt", ".md"],
        onDone: (f, t) => {
          setFile(f);
          setText(t);
          setLog(`opened ${f.name}`);
        },
        onError: failed,
      }),
    );
  }

  return (
    <div>
      <button onClick={open}>open</button>
      <button onClick={() => saveFile(file, text, { onDone: () => setLog(`saved ${file.name}`), onError: failed })}>save</button>
      <button onClick={() => saveFile(file, text, { overwrite: true, onDone: () => setLog("replaced"), onError: failed })}>replace</button>
      <button
        onClick={() =>
          saveFileAs("new note.txt", text, {
            onDone: (f) => {
              setFile(f);
              setLog(`saved as ${f.name}`);
            },
            onError: failed,
          })
        }
      >
        save as
      </button>
      <button onClick={() => saveFileAs(text, "x", { onDone: () => setLog("bad"), onError: failed })}>save under text</button>
      <button onClick={() => task.cancel()}>cancel</button>
      <button onClick={() => setFile(noFile)}>forget</button>
      <textarea aria-label="text" value={text} onChange={(e) => setText(e.target.value)} />
      <p>log {log}</p>
      <p>
        file &quot;{file.name}&quot; {changes}
      </p>
    </div>
  );
}
