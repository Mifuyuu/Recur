# Files the user picks

The app cannot see the files on the computer. The user picks one in the system's own dialog, and the app gets **only that file**.

```json
{ "permissions": ["dialog:open", "dialog:save"] }
```

```tsx
import { noFile, openFile, saveFile, saveFileAs, type PickedFile } from "recur";

const [file, setFile] = useState<PickedFile>(noFile);

openFile({
  types: [".txt", ".md"],
  onDone: (file, text) => { setFile(file); setText(text); },
  onError: (e) => setProblem(e.message),
});

saveFile(file, text, { onDone: () => setSaved(true), onError: (e) => setProblem(e.message) });

saveFileAs("notes.txt", text, { onDone: (file) => setFile(file), onError: (e) => setProblem(e.message) });
```

| Function | Permission | What it does |
|---|---|---|
| `openFile({ types })` | `dialog:open` | Lets the user pick a file, then reads its text |
| `openFiles({ types })` | `dialog:open` | Lets the user pick several files at once (up to 100, more gives `too_many`), and gives a list of `{ file, text }`. All or nothing |
| `openFolder()` | `dialog:open` | Lets the user pick a folder. Gives a `PickedFolder` (only a `name`; `noFolder` before one is picked) |
| `listFolder(folder)` | `dialog:open` | Lists the files inside the picked folder and its subfolders, as names like `sub/b.txt` (8 levels deep). With more than 10,000 files it gives the error `too_many`, never a part of the list |
| `readFolderFile(folder, name)` | `dialog:open` | Reads one file from the picked folder by the name `listFolder` gave, as `{ file, text }` |
| `saveFileAs(suggestedName, text, { types })` | `dialog:save` | Lets the user pick where to save, then writes |
| `saveFile(file, text, { overwrite })` | `dialog:save` | Writes to a file that was already picked, without asking again |

- `listFolder` leaves out names that start with a space, contain `.recur-` or could not be used on Windows.
- Links (symlinks) inside a picked folder are skipped, so a folder cannot be used to reach files outside it. Using `noFolder` gives `no_folder`; a name that is not a file gives `not_file`.
- A `PickedFile` has only a `name`. The app does not know which folder the file is in, and cannot keep it for after the app closes.
- An app with both permissions can write over a file the user opened without asking again.
- If the user cancels, `onError` gets `cancelled`.
- If another program changed the file after it was opened, `saveFile` gets `changed` and does not write. To write over it anyway, add `overwrite: true`.
- Only UTF-8 and UTF-16 text files can be opened. Older Thai files in TIS-620 or Windows-874 give `not_text`.
- Saving keeps the file's format, both its Windows line endings and its encoding.
- The new file is written completely before it takes the old one's place, so you never end up with half a file. However, there is **no backup**, unlike for files in the app's folder.
- The file dialog runs as a separate program, so the memory it uses is returned as soon as it closes.
- On Linux you need `zenity` or `kdialog`. Windows and macOS need nothing more.
