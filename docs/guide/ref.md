# useRef

`useRef` keeps a value that does not need to be on the screen, or points at a tag so that you can control it.

```tsx
const field = useRef<HTMLInputElement>(null);
const round = useRef(0);

<input ref={field} />
<button onClick={() => { round.current += 1; field.current?.focus(); }}>Start over</button>
```

- **Keeping a value:** with `useRef(0)`, changing `.current` does not redraw the screen. You can change it in buttons, in `useEffect` and in async functions, but not while the screen is being drawn.
- **Pointing at a tag:** `useRef<HTMLElement>(null)` offers `focus()`, `blur()`, `select()`, `scrollIntoView()` and `getBoundingClientRect()`. Write `?.` as in React. If the tag is not on the page at that moment, nothing happens.
- **Passing `ref` to a component:** accept `ref?: Ref<HTMLInputElement>` (or `RefObject<HTMLInputElement>`) as a regular prop — no `forwardRef` needed — and forward it to a tag with `ref={ref}`.
- In a `VirtualList`, the ref of a row is empty while the row is scrolled out of view.
- **Where it is:** `getBoundingClientRect()` gives `left`, `top`, `width`, `height`, `right` and `bottom` in pixels, as it was last drawn. Use it in buttons and in `useEffect`, not while the screen is being drawn.
- **Not yet:** reading the `value` of a field from its ref.
