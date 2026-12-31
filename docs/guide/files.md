# Storing data in files

An app can read and write only the files in its own folder, and has to ask for permission in `recur.json` first.

```json
{
  "id": "my-notes",
  "permissions": ["files:read", "files:write"]
}
```

```tsx
import { loadData, saveData } from "recur";

type Saved = { notes: string[] };

loadData<Saved>("notes.json", {
  onDone: (data, file) => setNotes(data.notes),
  onError: (e) => (e.code === "not_found" ? setNotes([]) : setProblem(e.message)),
});

saveData("notes.json", { notes }, { onError: (e) => setProblem(e.message) });
```

| Function | Permission | What `onDone` gets |
|---|---|---|
| `loadData<Type>(name, { })` | `files:read` | The data in that type, and a `FileInfo` |
| `saveData(name, data, { })` | `files:write` | Nothing |
| `readText(name, { })` | `files:read` | The text, and a `FileInfo` |
| `writeText(name, text, { })` | `files:write` | Nothing |
| `deleteFile(name, { })` | `files:write` | Nothing |
| `listFiles({ })` | `files:read` | The file names, as `string[]` |

- You can call these in buttons and in `useEffect`. The answer always comes later, so the screen never waits for the disk.
- You can store `number`, `string`, `boolean`, `null`, lists, and `{ ... }` made of these. They are stored as ordinary JSON.
- Fields that are `undefined` are not written, and a field declared with `?` may be missing from the file. This means you can add a new field with `?` and old files still work.
- `FileInfo` has `recovered` (the latest file was damaged and this is the one before it) and `readOnly` (the same app is open in another window, so this one cannot save).
- If you save the same file many times in quick succession, Recur may write only the latest version. Every call still gets its answer.
- The compiler warns you if you forget `onError`.

## Data is hard to lose

- Recur first writes the whole new file next to the old one, then swaps them in one step. If the app is closed halfway or the disk is full, the old file is still there.
- One earlier version is kept (`.recur-old`) and used automatically if the latest file is damaged.
- A damaged file is kept as `.recur-damaged` and not deleted.
- Recur knows a file is damaged because it cannot be read as JSON. If letters inside a text change while the JSON is still valid, Recur does not notice.

## Encrypting the files

Files are ordinary text unless you ask for something else. With `encryptFiles` in `recur.json`, what `saveData` and `writeText` save is encrypted with a key that Windows keeps for each user. Your code stays the same.

```json
{ "id": "my-notes", "permissions": ["files:read", "files:write"], "encryptFiles": true }
```

- **It protects** a copy of the folder: a backup, a synced folder, or a disk taken out of the computer.
- **It does not protect** from other programs that the same user runs. They can ask Windows to open the files too, so still do not store passwords.
- **Windows only.** On Linux and macOS, `recur build` stops with an error, and in `recur dev` saving fails with `cannot_encrypt`. Nothing is ever saved unencrypted by mistake.
- Files saved before you turned it on still open. Each one is encrypted the next time it is saved. If you turn it off again, encrypted files still open too.
- The files open only for the same user on the same Windows. Copied to another computer, after Windows is installed again, or after an administrator resets a forgotten password, they give `damaged`. If people need to move their data, let them [save a copy](picked-files.md) from inside the app.
- Not encrypted: file names, pictures kept with [`keepImage`](images.md), and files that the user picks.

## When the data changes in a new version of your app

A file from the old version gives you `mismatch`, and the file is left alone. Try loading it with the old type, then convert it.

```tsx
onError: (e) => {
  if (e.code === "mismatch") loadData<OldSaved>("notes.json", { onDone: (old) => ..., onError: ... });
}
```

## File names

Use `/` for folders, as in `"2026/january.txt"`. The rules are the same on every system.

These are not allowed: `..`, a leading `/`, the characters `\ : * ? " < > |`, names that end with a dot or a space, Windows device names such as `CON` and `NUL.txt`, and files that are links.

Windows treats `A.txt` and `a.txt` as the same file, but Linux does not. It is best to use only lowercase.
