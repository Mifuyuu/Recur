# Coming from React

If you already write React, you can use nearly everything you know. This page covers only what is different.

## What stays the same

- Components, props, `children`, `key`, `<>...</>` and conditional rendering
- `useState`, `useEffect` and `useRef`, which run in the same order as in React
- Fields with `value` + `onChange`, and fields with `defaultValue`
- `async` / `await`, `try` / `catch` and the commonly used parts of TypeScript
- Flexbox, Grid, `@media`, `transition` and `@keyframes`

## What changes

| In React | In Recur |
|---|---|
| `from "react"` | `from "recur"` |
| `fetch(url)` | [`fetchJson<T>(url)`](guide/network.md), with the server declared in `recur.json` |
| `localStorage` | [`saveData` and `loadData`](guide/files.md) |
| `style={{ color: "red" }}` | A class in a `.css` file |
| `<ul>`, `<li>`, `<a>` | `<div>` and `<button>` |
| `<select>` | Several buttons, or [`showMenu`](guide/menus.md) |
| `<label htmlFor>` | Put the field inside the `<label>` |
| react-window | The built-in [`<VirtualList>`](guide/long-lists.md) |
| Web Worker | A [Rust command](guide/native.md) |

## The compiler is stricter

The compiler checks the type of every line, because your code becomes a real program.

- **Props and parameters need types.**
- **Check values that may be missing before you use them.** For example, `items.find(...)` may return `undefined`. See [values that may be missing](LANGUAGE.md#values-that-may-be-missing-null-and-undefined).
- **You cannot change an array or object in place.** `items.push(x)` is an error. Write `[...items, x]`.
- **`{count && <A />}`** is an error when `count` is a number, because React would show a 0. Write `{count > 0 && <A />}`.

## Not available yet

- npm packages, because there is no JavaScript engine
- `useMemo`, `useContext`, `useReducer`, custom hooks and class components
- `new Date()`, `JSON`, `Map`, `Set` and regular expressions

You rarely need `useMemo`, because your code is a compiled program. If a calculation takes long enough to freeze the screen, move it to a [Rust command](guide/native.md).

The full lists are in [supported language](LANGUAGE.md) and [supported CSS](reference/css.md).
