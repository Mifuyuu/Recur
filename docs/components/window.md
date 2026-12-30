# Window

<Soon />

The system's title bar has its own color, and does not follow the theme of your app. `Window` draws one that does, and puts your app below it.

<Example name="window" :height="320" :width="0">

<<< ./examples/window.tsx

</Example>

It also needs this line in `recur.json`:

```json
{ "titleBar": "custom" }
```

| Prop | What it is |
|---|---|
| `title` | The text in the title bar |
| `children` | The whole app. It scrolls below the bar |

- Dragging the bar moves the window, a double-click makes it as large as the screen, and a right-click opens the window's menu.
- The bar is as high in a maximized window as in a normal one, and the text turns quieter when another window is in front.
- The buttons in this example do nothing, because a web page has no window.
- **Not tried on Linux yet.** To draw a bar of your own, see [custom title bars](../WINDOW.md).
