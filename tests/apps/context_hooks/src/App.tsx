import { useContext, useEffect, useState } from "recur";
import { ThemeContext, UserContext, useTheme } from "./theme";
import { useCounter, useNote, useTracked } from "./hooks";

function ThemeBadge({ tag }: { tag: string }) {
  const theme = useTheme();
  return <p>{tag}:{theme}</p>;
}

function UserBadge({ tag }: { tag: string }) {
  const user = useContext(UserContext);
  return <p>{tag}:{user ? user.name : "guest"}</p>;
}

function TrackedPanel({ onLog }: { onLog: (msg: string) => void }) {
  const info = useTracked("panel", onLog);
  return <p>tracked:{info.theme}:{info.runs}</p>;
}

function Inside({ onLog }: { onLog: (msg: string) => void }) {
  useNote("child", onLog);
  return null;
}

function Ordered({ onLog }: { onLog: (msg: string) => void }) {
  useEffect(() => { onLog("1"); return () => onLog("-1"); }, []);
  useNote("hook", onLog);
  useEffect(() => { onLog("3"); return () => onLog("-3"); }, []);
  return <Inside onLog={onLog} />;
}

// What a component reads is what is around it, not what it provides itself.
function Own() {
  return <ThemeContext.Provider value="own"><p>{`own:${useContext(ThemeContext)}`}</p></ThemeContext.Provider>;
}

export default function App() {
  const [ordered, setOrdered] = useState(false);
  const [order, setOrder] = useState("");
  const [theme, setTheme] = useState("dark");
  const [showPanel, setShowPanel] = useState(true);
  const [logs, setLogs] = useState<string[]>([]);
  const a = useCounter(1);
  const b = useCounter(10);

  const pushLog = (msg: string) => {
    setLogs((prev) => [...prev, msg]);
  };

  return (
    <div>
      <ThemeBadge tag="default" />

      <ThemeContext.Provider value={theme}>
        <ThemeBadge tag="outer" />
        <ThemeContext.Provider value="sepia">
          <ThemeBadge tag="inner" />
        </ThemeContext.Provider>
        <ThemeBadge tag="after" />
        {showPanel && <TrackedPanel onLog={pushLog} />}
      </ThemeContext.Provider>

      <ThemeContext value="contrast">
        <ThemeBadge tag="direct" />
      </ThemeContext>

      <UserContext.Provider value={{ name: "Ada" }}>
        <UserBadge tag="user-outer" />
        <UserContext.Provider value={null}>
          <UserBadge tag="user-null" />
        </UserContext.Provider>
      </UserContext.Provider>

      <Own />
      {ordered && <Ordered onLog={(m) => setOrder((o) => o + " " + m)} />}
      <p>order:{order}</p>
      <button onClick={() => setOrdered(!ordered)}>toggle-order</button>

      <p>counters:{a.count}:{b.count}:{a.doubled}</p>
      <p>logs:{logs.join(",")}</p>

      <button onClick={() => setTheme((t) => (t === "dark" ? "nord" : "dark"))}>switch-theme</button>
      <button onClick={a.inc}>inc-a</button>
      <button onClick={b.inc}>inc-b</button>
      <button onClick={a.reset}>reset-a</button>
      <button onClick={() => setShowPanel((s) => !s)}>toggle-panel</button>
    </div>
  );
}
