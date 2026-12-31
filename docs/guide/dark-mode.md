# Dark mode

Put your colors in variables, then give them a second set of values for dark mode.

```css
:root { color-scheme: light dark; --page: #ffffff; --ink: #1d2533; }
@media (prefers-color-scheme: dark) {
  :root { --page: #15181e; --ink: #e9edf4; }
}
body { background: var(--page); color: var(--ink); }
```

- The app follows the setting of Windows and macOS, and changes by itself when the user switches. On Linux it reads `gsettings` when the app opens and when the user comes back to the window.
- `color-scheme: light dark` also changes fields, scrollbars and the right-click menu. Without it, those stay light.
- `setTheme("dark")`, `setTheme("light")` and `setTheme("system")` from `"recur"` let the user choose. Your app has to remember the choice itself, with `saveData`.
- An app without dark mode looks the same as always.
- Pictures and icons do not change color by themselves. Use `currentColor` in your `<svg>`.
