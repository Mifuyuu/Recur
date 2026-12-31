# Selecting text and right-click menus

- Drag to select text on the page. Double-click selects a word, triple-click a paragraph, and Shift+click extends the selection.
- Ctrl+C copies and Ctrl+A selects the whole page (Cmd on macOS). They also work when the keyboard is set to Thai.
- Right-click opens a menu with Cut, Copy, Paste and Select all. It is in Thai if Windows is in Thai (on Linux and macOS, if `LANG` is Thai), and in English otherwise.
- Use `user-select: none` to prevent selecting. Buttons cannot be selected anyway.

Your app's own menu:

```tsx
import { showMenu } from "recur";

<div onContextMenu={() => showMenu([
  { label: "Edit", onSelect: () => edit(id) },
  "line",
  { label: "Remove", onSelect: () => remove(id), disabled: locked },
])}>
```

- Arrow keys, Enter and Esc work, and screen readers can read the menu.
- The menu is drawn inside the app's window, so it cannot extend past the edge. Menus inside menus are not available yet.
