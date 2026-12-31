# See edits right away: `recur dev`

```sh
recur dev my-app
```

Leave the app open and edit `.tsx` and `.css` files, images or `recur.json`. When you save, the window updates by itself. This step **does not use Rust** and needs no build.

| What you edit | What happens to the running app |
|---|---|
| CSS or images | Everything is kept |
| Code in `.tsx` | `useState`, unfinished text, the focused field and the scroll position are kept |
| The name or type of one state | Only that state starts again |
| The initial value of a state | The current value stays. Press Ctrl+Shift+R (Cmd+Shift+R on macOS) to see the new one |
| Code in `useEffect` | The effect you edited (or one that uses a function you edited) cleans up and runs again. Others do not |
| `recur.json` | The whole app restarts in the same window |

- **Ctrl+Shift+R** (Cmd+Shift+R on macOS) in the app's window restarts the app.
- **If you make a mistake**, the app stays as it was. A red bar at the bottom shows the line, and goes away when you fix it.
- **A loop that never ends** is stopped after 10 seconds, and the red bar tells you. This does not cover loops with `await`.
- **The app's data** is kept in a separate folder, `<id>.dev`, while you develop, so it does not mix with real data.
- **Not possible yet:** Rust commands in `native/` (you get `not_in_dev`). Try apps that use them with `recur run`.
- **It is slower than the real app**, because the code is interpreted. Do not measure memory or speed here. Memory grows by about 50 KB each time you save, and is returned when you close the app.
- Programs from `recur build` do not contain any of this, and `recur dev` does not open a network port.

## Using an editor

`recur new` puts `tsconfig.json` and `recur.d.ts` next to `src`, so VS Code and other editors can complete names and underline wrong types without any npm package.

- If you have an older app without them, copy both files from a new app.
- They are not included in the program. `recur check` still has the final word, because TypeScript does not know what Recur does not support yet.
