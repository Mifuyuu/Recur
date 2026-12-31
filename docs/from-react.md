# Coming from React

If you already write React, you can use nearly everything you know. This page covers only what is different.

## What stays the same

- Components, props, `children`, `key`, `<>...</>` and conditional rendering
- `useState`, `useEffect`, `useRef`, `useMemo`, `useCallback`, `useReducer`, `createContext` / `useContext` and custom hooks (`useXxx`), which run in the same order as in React
- Fields with `value` + `onChange`, and fields with `defaultValue`
- `async` / `await`, `try` / `catch` and the commonly used parts of TypeScript
- Flexbox, Grid, `@media`, `transition` and `@keyframes`, and most classes of [Tailwind CSS 4](guide/tailwind.md)

## What changes

| In React | In Recur |
|---|---|
| `from "react"` | `from "recur"` |
| `fetch(url)` | [`fetchJson<T>(url)`](guide/network.md), with the server declared in `recur.json` |
| `localStorage` | [`saveData` and `loadData`](guide/files.md) |
| `style={{ padding: 8 }}` | A class in a `.css` file. [Sizes, places and colors from values](reference/css.md#values-from-your-code) work in `style` |
| `<a>` | `<button>` with [`openUrl`](guide/clipboard.md) |
| `<select>` | [`Select`](components/select.md) from `recur/ui`, or [`showMenu`](guide/menus.md) |
| shadcn/ui and other component libraries | The built-in [`recur/ui`](components/index.md), with the same components and names close to them |
| Recharts and other chart libraries | The [charts](components/bar-chart.md) of `recur/ui` |
| react-window | The built-in [`<VirtualList>`](guide/long-lists.md) |
| Web Worker | A [Rust command](guide/native.md) |

## The compiler is stricter

The compiler checks the type of every line, because your code becomes a real program.

- **Props and parameters need types.**
- **Check values that may be missing before you use them.** For example, `items.find(...)` may return `undefined`. See [values that may be missing](LANGUAGE.md#values-that-may-be-missing-null-and-undefined).
- **You cannot change an array or object in place.** `items.push(x)` is an error. Write `[...items, x]`.
- **`{count && <A />}`** is an error when `count` is a number, because React would show a 0. Write `{count > 0 && <A />}`.

## Not available yet

- npm packages, because there is no JavaScript engine. Your apps can share code with [packages](guide/packages.md) of their own
- Class components, `{...props}` on a tag, and `...rest` in props
- Functions, components and hooks with type parameters (`useBox<T>`)
- In custom hooks: `throw`, and returning a list of different types such as `[on, toggle] as const`. Return `{ on, toggle }` instead
- Regular expressions, and `toLocaleDateString`. See [dates and times](guide/dates.md)

The full lists are in [supported language](LANGUAGE.md) and [supported CSS](reference/css.md).
