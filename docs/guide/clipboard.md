# Clipboard and web links

Your own buttons can copy, paste, and open a page in the user's browser. The app has to ask for each of these in `recur.json` first.

```json
{ "permissions": ["clipboard:read", "clipboard:write", "open:https://example.com"] }
```

```tsx
import { openUrl, readClipboard, useState, writeClipboard } from "recur";

export default function App() {
  const [text, setText] = useState("Hello");
  const [problem, setProblem] = useState("");

  const copy = async () => {
    try { await writeClipboard(text); } catch (e) { setProblem(e.message); }
  };
  const paste = async () => {
    try { setText(await readClipboard()); } catch (e) { setProblem(e.message); }
  };
  const help = async () => {
    try { await openUrl("https://example.com/help"); } catch (e) { setProblem(e.message); }
  };

  return (
    <div>
      <p>{text}</p>
      <button onClick={copy}>Copy</button>
      <button onClick={paste}>Paste</button>
      <button onClick={help}>Help</button>
      <p>{problem}</p>
    </div>
  );
}
```

| Function | Permission | What it does |
|---|---|---|
| `writeClipboard(text)` | `clipboard:write` | Puts the text on the clipboard |
| `readClipboard()` | `clipboard:read` | Gives the text on the clipboard, or `""` if there is no text, such as when a picture was copied |
| `openUrl(address)` | `open:https://server-name` | Opens the address in the user's browser |

- All three also take `{ onDone, onError }` in place of `await`, and then return a `Task` that you can cancel.
- Ctrl+C, Ctrl+V (Cmd on macOS) and the right-click menu work without any permission. See [selecting text](menus.md).
- What is on the clipboard may be private, such as a password. Read it only when the user asks for it.

## Which links can be opened

- **Declare each server**, with no `*` and no `/` at the end. `open:` does not let the app fetch data from that server, and `network:` does not let it open links there.
- **Only `https`**, except `http://localhost` and `http://127.0.0.1`. Addresses such as `file:` and `mailto:` are refused.
- Wrap anything that comes from the user before you put it in an address: `` `https://example.com/find?q=${encodeURIComponent(word)}` ``
