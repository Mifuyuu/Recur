import { useEffect, useMemo, useRef, useState } from "recur";
import { useTheme } from "./theme";

export function useCounter(initial: number = 0) {
  const [count, setCount] = useState(initial);
  const doubled = useMemo(() => count * 2, [count]);
  const inc = () => setCount((c) => c + 1);
  const reset = () => setCount(initial);
  return { count, doubled, inc, reset };
}

export function useNote(name: string, onLog: (msg: string) => void) {
  useEffect(() => { onLog(name); return () => onLog(`-${name}`); }, []);
}

export function useTracked(label: string, onLog: (msg: string) => void) {
  const theme = useTheme();
  const runs = useRef(0);

  useEffect(() => {
    runs.current = runs.current + 1;
    onLog(`mount:${label}:${theme}:${runs.current}`);
    return () => {
      onLog(`cleanup:${label}:${theme}`);
    };
  }, [label, theme]);

  return { theme, runs: runs.current };
}
