# Toast

A short message in the corner that goes away after five seconds. Put `Toaster` around your app, and call `useToast()` wherever you need it.

<Example name="toast" :height="260">

<<< ./examples/toast.tsx

</Example>

| Prop | What it is |
|---|---|
| `title`, `text` | What happened |
| `kind` | `good`, `warn` or `bad`, for a sign before the text |
| `action`, `onAction` | A button in it, and what it does |

- It waits while the mouse is on it. At most three are shown at once.
- Use it for what people can miss. For anything they must know, use an [Alert](alert.md) or a [Dialog](dialog.md).
