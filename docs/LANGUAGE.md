# Supported language

The main rule: if something is not supported, the compiler reports an error with the line and how to fix it. Nothing is skipped silently.
The exceptions that the compiler cannot see are [at the end of this page](#differences-from-browsers).

Topics with their own page:

- **Screen:** [CSS](reference/css.md), [Tailwind CSS](guide/tailwind.md), [dark mode](guide/dark-mode.md), [images](guide/images.md), [svg icons](guide/icons.md), [very long lists](guide/long-lists.md), [text fields](guide/fields.md), [right-click menus](guide/menus.md), [custom title bars](WINDOW.md), [ready-made components](components/start.md)
- **Code:** [useRef](guide/ref.md), [async and await](guide/async.md), [heavy work in Rust](guide/native.md), [packages](guide/packages.md)
- **Data:** [the app's files](guide/files.md), [files the user picks](guide/picked-files.md), [the internet](guide/network.md), [dates and times](guide/dates.md), [clipboard and web links](guide/clipboard.md)
- **Reference:** [recur.json](reference/recur-json.md), [error codes and limits](reference/errors.md), [recur dev](guide/dev.md), [platform support](SUPPORT.md)
- **Sharing:** [Windows installer](INSTALLER.md), [self-updating](UPDATE.md)

## Components

- Functions whose name starts with a capital letter and that return JSX
- Props need types. They can have `?` and default values, and can include `children: ReactNode`.
- A prop with `?` and no default value is `undefined` when it is not passed. See [values that may be missing](#values-that-may-be-missing-null-and-undefined).
- `useState` and `useReducer` work as in React, including `setX(old => new)`, lazy initializers, and state that belongs to a `key`.
- `useEffect`, with its cleanup function and `[ ]` list, runs in the same order as in React.
- `useMemo` and `useCallback` cache computed values and functions until their `[ ]` list changes.
- `useRef`, both for keeping values and for pointing at tags, and `useWindow`, which tells you whether the window is maximized or in use
- `createContext` / `useContext`, with `<MyContext.Provider value={...}>` (or `<MyContext value={...}>`) and default values
- Custom hooks: top-level functions named `useXxx` that call any of the hooks above, or other custom hooks
- `{ok && <A />}`, `{ok ? <A /> : <B />}`, `return null`, `<>...</>`, `.map()` with `key`
- Several files, with `import` / `export`

## Tags

- Boxes: `div p h1 h2 h3 h4 h5 h6 ul ol li hr pre section header footer main nav article aside form`
- Within a line of text: `span strong b em i small code label br`
- Controls: `button input textarea`
- Images: `img` and `svg`

Text and tags can share a line, as in `<p>Hello <strong>you</strong> there</p>`.

## Attributes

| Used on | What there is |
|---|---|
| All tags | `id`, `className`, `key`, `ref`, `onClick`, `onDoubleClick`, `onContextMenu`, `onMouseDown`, `onMouseUp`, `onMouseMove`, `onMouseEnter`, `onMouseLeave`, `onKeyDown`, `onKeyUp`, `onFocus`, `onBlur`, `onScroll`, `tabIndex`, `style`, `role`, `aria-label`, `aria-live`, `aria-checked`, `aria-pressed`, `aria-selected`, `aria-expanded`, `aria-valuenow`, `aria-valuemin`, `aria-valuemax` |
| `label` | `htmlFor` (links to a control's `id`) |
| `input` | `type` (text, search, email, url, tel, password, checkbox, radio, range), `value`, `defaultValue`, `onChange`, `placeholder`, `maxLength`, `readOnly`, `disabled`, `autoFocus` |
| Checkboxes | `checked`, `defaultChecked`, `onChange`, `disabled`, `autoFocus` |
| Radio buttons | `name`, `value`, `checked`, `defaultChecked`, `onChange`, `disabled`, `autoFocus` |
| Range sliders | `min`, `max`, `step`, `value`, `defaultValue`, `onChange`, `disabled`, `autoFocus` |
| `textarea` | The same as `input`, and `rows` |
| `button` | `type` (submit, button), `disabled`, `autoFocus`, `windowButton` (see [custom title bars](WINDOW.md)) |
| `form` | `onSubmit` |
| `img` | `src`, `alt`, `width`, `height`, `onLoad`, `onError` |
| `svg` | `viewBox`, `width`, `height`, `fill`, `stroke`, `strokeWidth` and the like, `preserveAspectRatio`, `aria-hidden` |

- `style={{ ... }}` sets [sizes, places and colors from values](reference/css.md#values-from-your-code). Everything else goes into a class.
- `email`, `url` and `tel` accept text just like `text`, but do not check that it is well formed.
- Events have `preventDefault()` and `stopPropagation()`.
- Mouse events (`MouseEvent`) have `clientX`, `clientY`, `button` (0 left, 1 middle, 2 right), `shiftKey`, `ctrlKey`, `altKey`, `metaKey`.
- `onChange` has `e.target.value` and `e.target.checked`.
- `onKeyDown` and `onKeyUp` have `key`, `shiftKey`, `ctrlKey`, `altKey`, `metaKey`, `repeat`.
- `onScroll` (`UIEvent`) has `e.currentTarget` / `e.target` `scrollTop`, `scrollLeft`, `scrollHeight`, `scrollWidth`, `clientHeight`, `clientWidth`.

## Code in buttons and functions

- Types: `number`, `string`, `boolean`, `T[]`, `{ ... }`, functions, `"a" | "b"`, `enum`, and `type` / `interface`
- `const`, `let`, `if` / `else`, `switch`, `return`, `? :`, `&&`, `||`, `??`, `?.`, `!`, arithmetic, comparing with `===`
- Destructuring: `{ a, b } = obj` and `[a, b, ...rest] = xs` (including holes and default values)
- Loops: `for (const x of xs)`, `for (const k in obj)`, `for (let i = 0; ...)`, `while`, `do ... while`, `break`, `continue`
- Changing variables declared with `let`: `=`, `+=`, `++` and the like
- Text such as `` `Hello ${name}` ``, and joining with `+`
- `[...items, x]`, `{ ...item, done: true }` and `{ ...item, ...changes }`
- Lists: `xs[i]`, `map filter reduce some every find findIndex flatMap forEach includes indexOf at concat slice join toSorted toReversed length`
- Objects: `Object.keys`, `Object.values`, and `Object.entries` in `for...of`. They go by the order of the fields in the type, and `recur check` reports an object that is written in another order. Data from files and the internet, and `props`, are listed in the order of the type too. A field that holds `undefined` is left out.
- Collections: `Set<T>` (`has`, `add`, `delete`, `clear`, `size`, `values`, `forEach`, `for...of`, `[...s]`, `Array.from(s)`), `Map<K, V>` (`get`, `set`, `has`, `delete`, `clear`, `size`, `keys`, `values`, `forEach`)
- JSON: `JSON.stringify(value)`, which writes fields in the order of the type, and `parseJson<T>(text)` from `"recur"`, which is `null` when the text is not valid or does not fit `T`. `JSON.parse` is refused, because nothing could catch the error it throws
- Text: `length includes startsWith endsWith indexOf lastIndexOf split replace replaceAll slice substring charAt repeat padStart padEnd trim trimStart trimEnd toUpperCase toLowerCase`
- Numbers: `toFixed`, `String(n)`, `Number(s)`, `parseInt`, `parseFloat`, `isNaN`, `Number.isInteger` and the like, `Math.floor ceil round trunc abs sign sqrt cbrt hypot min max pow exp log log2 log10 sin cos tan asin acos atan atan2 random PI E`
- Time: `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval`, `Date.now()`, and `new Date()` with its `get...` and `set...` methods. See [dates and times](guide/dates.md)
- `Array.from({ length: n }, (_, i) => ...)`, `console.log`, `console.warn` and `console.error`

Not available yet: regular expressions, `class`, mixed types such as `number | string`, functions with type parameters (`<T>`), fixed lists of different types such as `[number, string]`, `typeof`, `{...props}` on a tag, and npm packages

**Lists and `{ ... }` cannot be changed in place**, as with `xs.push(3)` or `item.done = true`. Create a new one with `[...xs, 3]` or `{ ...item, done: true }`, which is what React wants too.

Conditions in `if`, `while`, `? :` and `!` can be text, numbers or values that may be missing, as in JavaScript. The exception is a number before `&&` in JSX, where React would show a 0. Write `n > 0 && ...`.

Values in `"a" | "b"` are used as ordinary strings. Recur does not check that the spelling matches one of the choices, but your editor does. See [using an editor](guide/dev.md#using-an-editor).

### Values that may be missing: null and undefined

```tsx
type Person = { id: number; name: string; nick?: string; boss: string | null };

const [chosen, setChosen] = useState<number | null>(null);
const person = people.find((p) => p.id === chosen);   // Person | undefined

if (!person) return <p>Nobody selected</p>;
return <p>{person.nick ?? person.name} {person.boss && <b>{person.boss}</b>}</p>;
```

- They work in state, props, fields of a `type`, parameters, `useRef`, files, the network and Rust commands (Rust gets an `Option`).
- **Check them before use** with `if`, `? :`, `&&`, `?.` or `??`. If you forget, the compiler reports an error instead of letting the app fail while someone uses it.
- `find`, `at` and `xs[i]` may always give `undefined`. If you are sure the value is there, you can write `xs[0]!`.
- `null` and `undefined` are different, as in JavaScript, and `== null` checks for both.

### Types put together with `&`

```tsx
type Common = { label: string; disabled?: boolean };
type SliderProps = Common & { value: number };
```

- Both sides have to be object types whose fields are known, and the same field cannot be in both.

### Utility types and `Record`

```tsx
type Draft = Partial<Person>;
type RequiredPerson = Required<Person>;
type Summary = Pick<Person, "id" | "name">;
type PublicPerson = Omit<Person, "boss">;
type Labels = Record<"home" | "settings", string>;
type Scores = Record<string, number>;
```

- Supported utility types: `Partial<T>`, `Required<T>`, `Readonly<T>`, `Pick<T, K>`, `Omit<T, K>`, `NonNullable<T>`, `Record<K, V>`, and `keyof T`.
- They need an object type whose fields are known, so `Partial<Person>` cannot be used inside of `Person` itself.

**`Record` with known keys**, such as `Labels` above, a string `enum` or `keyof T`, is an object with exactly those fields:

- `labels.home` and `labels["home"]` give the text, and a key that is not there is an error.
- `labels[tab]`, with a variable, gives `string | undefined`, because `tab` can hold any text while the app runs. Write `labels[tab] ?? "..."`, or `labels[tab]!` if you are sure. This works on every object whose fields all have the same type.

**`Record<string, V>`** can have any keys:

```tsx
const [scores, setScores] = useState<Scores>({});

setScores({ ...scores, [name]: (scores[name] ?? 0) + 1 });
for (const [name, score] of Object.entries(scores)) { ... }
return <ul>{Object.keys(scores).map((name) => <li key={name}>{name}: {scores[name]}</li>)}</ul>;
```

- `scores[name]` gives `number | undefined`. To see whether a key is there, compare it with `undefined`.
- `Object.keys`, `Object.values`, `for (const name in scores)`, `JSON.stringify` and `parseJson` work too. `Object.entries` only works in `for...of`, for objects and Records.
- Like lists, a Record cannot be changed in place. To take a key out, make one without it:

```tsx
const rest = Object.keys(scores)
  .filter((k) => k !== name)
  .reduce<Scores>((all, k) => ({ ...all, [k]: scores[k]! }), {});
```

- As in JavaScript, keys that are whole numbers come first, from small to large: `{ b: 1, "10": 2, "2": 3 }` is listed as `2, 10, b`. If the order matters, use a list or a `Map`.

**Changing some fields** with `{ ...person, ...changes }` works when `changes` is a `Partial<Person>`: only the fields that it has are changed. Recur cannot tell a field that was left out from one that holds `undefined`, so the compiler reports the places that write `undefined` into such an object, and fields such as `boss?: string | null`. Write those out: `{ ...person, boss: newBoss }`.

### Discriminated unions

```tsx
type LoadState =
  | { status: "idle" }
  | { status: "loading"; progress: number }
  | { status: "ready"; items: string[] };

function describe(s: LoadState): string {
  switch (s.status) {
    case "idle": return "Idle";
    case "loading": return `${s.progress}%`;
    case "ready": return s.items.join(", ");
  }
}
```

- Object unions that share a tag field, with one literal in each of them (strings like `"idle"`, booleans like `true` / `false`, or numbers), work in state, props, `useReducer`, functions, recursive types, and alongside `| null` / `| undefined`.
- Narrowing works with `switch (x.tag)`, `if (x.tag === ...)`, `if (x.ok)`, `? :`, `&&`, `||`, early `return`, and `x?.tag === ...`. After it, the value can also be given to a function or component that wants that one variant.
- A `switch` that covers every variant does not need a `default:` branch.
- Fields that share the same name across variants must have the same type.
- To make one, write the tag out, or use a `const` that holds it or a `? :` between two: a tag that is only known while the app runs is refused.
- Text from outside, such as for `parseJson<LoadState>(text)`, fits only if its tag is one of the variants and the fields of that variant are there.
- A native command can take a union, but not give one back.

## The Tab key and screen readers

- Tab and Shift+Tab move in the order of the code, skip disabled buttons, and show a line around where you are.
- Enter and Space press buttons and checkboxes.
- Screen readers see headings, buttons, fields, checkboxes, images with `alt`, and text in `aria-live`.
- For what you build yourself, `role` and `aria-*` say what it is, such as `role="switch"` with `aria-checked`. When a `role="dialog"` closes, the keyboard goes back to where it was.
- Lists that scroll and are made with `.map()` are announced as lists, with the number of rows and the position of each row.
- To save memory, screen readers see only what is near the screen. Rows further away appear when you scroll to them, but whatever Tab has selected is always visible.
- Use `tabIndex` to add something to the order or take it out. Numbers above 0 do not change the order.

## Differences from browsers

- **Boxes moved with `transform`** stop on whole pixels, so very slow movement shows as steps of 1 pixel. Shapes in `<svg>` move more finely than that.
- **`rotate()`** turns only the shapes in an `<svg>`. If the `<svg>` has a background, border or shadow, those do not turn.
- **Rotation and scaling** always use the center of the box.
- **A gradient on `body`** covers the whole window once. Browsers repeat it when the content is shorter than the window.
- **`transition` while resizing the window:** values that change because of `@media` change at once.
- **`position: fixed` inside a box with `transform`** is fixed to the window. Browsers fix it to that box.
- **`position: absolute` for a child of a grid** is placed in the whole box, not in the cell given by `grid-column` or `grid-row`.
- **`position: absolute` without `top` or `left`, in the middle of a sentence,** starts at the beginning of the line, not after the word.
- **Selecting text on the page with the keyboard** does not work yet, except Ctrl+A (Cmd+A on macOS). Use the mouse.
- **Buttons and fields use the app's font**, not the system font.
- **Fonts:** Sarabun regular and bold are included. Italics are made by slanting the regular font. Characters that Sarabun does not have, such as Chinese, Japanese and emoji, use the fonts on the user's computer, so they can look different on each one.
- **Languages written from right to left** are not supported yet.
- **Images:** not available yet are gif, animated WebP, HEIC, AVIF, `srcSet`, `loading="lazy"`, `data:` and uploading images to a server. Images you `import` have to be PNG or JPEG.
- **The GPU painter** cannot draw images, svg, gradients, shadows or `opacity` yet. If your app uses them, the compiler refuses to build with `--painter gpu`.
- **`localStorage` and `fetch`** do not exist. Use `saveData` and `fetchJson`. WebSocket, streaming and cookies are not available yet.
- **The user's files:** text files can be opened one at a time, several at once, or from a folder ([how](guide/picked-files.md)). [Images](guide/images.md) are picked one at a time. Other kinds of files do not work yet.
- **Single-line fields** get slow when the text is longer than about 10 KB. For long text use `textarea`, which was still fast with 1 MB in a test.
