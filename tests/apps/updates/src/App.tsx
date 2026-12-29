import { appVersion, checkUpdate, installUpdate, noTask, useState, type CommandError, type Task } from "recur";

export default function App() {
  const [log, setLog] = useState("");
  const [task, setTask] = useState<Task>(noTask);
  const failed = (e: CommandError) => setLog(`${e.code}: ${e.message}`);

  return (
    <div>
      <p>this is {appVersion}</p>
      <button onClick={() => setTask(checkUpdate({ onDone: (u) => setLog(`${u.available} ${u.version} ${u.size} ${u.notes}`), onError: failed }))}>check</button>
      <button onClick={() => installUpdate({ onProgress: (p) => setLog(`${p}`), onError: failed })}>install</button>
      <button onClick={() => task.cancel()}>cancel</button>
      <p>log {log}</p>
    </div>
  );
}
