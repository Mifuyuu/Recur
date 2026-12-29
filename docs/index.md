---
layout: page
sidebar: false
title: Recur
titleTemplate: Write it like React, ship a single desktop program
---

<div class="home vp-doc">
<div class="top blue"><div class="wide">
<div class="words">

# Write it like React, <br>ship a single desktop program {#top}

<div>
<div class="lead">

Recur compiles `.tsx` and `.css` into a program that runs on its own. There is no browser inside, so it opens fast and stays small.

</div>
<div class="go">

[Make your first app](start.md) [Coming from React](from-react.md)

</div>
</div>
</div>
<div class="stage">

![A task board made with Recur, in a window on Windows 11](./home/en/board.webp)

![A weather app made with Recur](./home/en/weather.webp)

![A journal made with Recur, in dark mode with its own title bar](./home/en/journal.webp)

</div>
</div></div>

<div class="part wide">

## From a file to a program

<div class="steps">
<div class="step">
<div>

### Write the screen

Components, props and JSX, the way you already write them. This is the whole form.

```tsx
<h1>Spent today</h1>
<form className="add">
  <input placeholder="What did you buy?" />
  <input placeholder="How much?" />
  <button>Add</button>
</form>
```

</div>

![A window with a heading, two fields and an Add button](./home/en/s1.webp)

</div>
<div class="step">
<div>

### Give it a memory

`useState`, `useEffect` and `useRef` work as they do in React. The compiler checks every type before the app runs.

```tsx
const [items, setItems] = useState<Item[]>([]);
const [name, setName] = useState("");

<input value={name}
  onChange={(e) => setName(e.target.value)} />

{items.map((item) => (
  <Row key={item.id} item={item}
    onRemove={() => remove(item.id)} />
))}
```

</div>

![The same window with two expenses, a total of $12, and Coffee typed in](./home/en/s2.webp)

</div>
<div class="step">
<div>

### Save, and look up

`recur dev` shows an edit about 40 ms after you save it. What was typed stays typed.

```css
body {
  background: #f3f6fd; /* [!code --] */
  color: #101a33; /* [!code --] */
  background: #10312b; /* [!code ++] */
  color: #eafaf3; /* [!code ++] */
}
.add button {
  background: #1f4bd8; /* [!code --] */
  background: #12a37a; /* [!code ++] */
}
```

</div>

![The same window in dark green, with the list and the typed text unchanged](./home/en/s3.webp)

</div>
<div class="step">
<div>

### Build one file

Send it to someone and it opens. They do not need a browser, a runtime or an installer, though Recur can [make an installer](INSTALLER.md) too.

```sh
recur build expenses
```

</div>
<div class="file">
<p class="size">2.8 MB</p>
<p class="name">expenses.exe</p>
</div>
</div>
</div>
</div>

<div class="part wide">

## The same app, at the same scale

<div class="lead">

Each square is the memory one app uses while idle. Both programs were built from the same `.tsx` and `.css` files. Open them together to see the measured opening times.

</div>

<Compare />

<div class="fine">

Measured with Recur v0.4 on one Windows 11 computer, as the median of 3 rounds. Clicks are nearly even: 28&nbsp;ms against 33&nbsp;ms. See [all the numbers](MEMORY.md#compared-with-tauri-v0-4), or [how it was measured and what Tauri does better](https://github.com/Mifuyuu/Recur/blob/main/compare/README.md) (in Thai).

</div>
</div>

<div class="part wide">

## Made for real desktop apps

<div class="list">
<div>

### Your own title bar

[Draw it in TSX](WINDOW.md) and keep what Windows does: snapping, resizing and the layout menu.

</div>
<div>

### 100,000 rows

[`VirtualList`](guide/long-lists.md) creates only the rows near the screen. That list uses 22.2 MB on Windows.

</div>
<div>

### Permissions in one file

An app reaches only the [files](guide/files.md) and [servers](guide/network.md) listed in its `recur.json`. Everything else is refused.

</div>
<div>

### Saves that hold

Every file is [written whole, then swapped in](guide/files.md#data-is-hard-to-lose), with the version before it kept.

</div>
<div>

### Dark mode

[Follow the system](guide/dark-mode.md), or let people choose. Fields, scrollbars and menus change too.

</div>
<div>

### Rust where it counts

Move heavy work to a [Rust command](guide/native.md) and call it from TypeScript, with progress and cancelling.

</div>
<div>

### Installers

[One setup file](INSTALLER.md) that installs without administrator rights and uninstalls cleanly.

</div>
<div>

### Signed updates

Apps can [update themselves](UPDATE.md), and refuse anything not signed with your key.

</div>
</div>
</div>

<div class="end blue"><div class="wide">
<div>

## Open your first window

<div class="lead">

You need Rust 1.97 or later. Recur has not reached 1.0: it is tested on [Windows 11 and Ubuntu](SUPPORT.md), does not run on macOS yet, and supports [part of React and CSS](LANGUAGE.md).

</div>
<div class="go">

[Read the installation guide](start.md) [Follow the tutorial](tutorial/1-screen.md)

</div>
</div>

```sh
git clone https://github.com/Mifuyuu/Recur.git
cd Recur
cargo install --path crates/recur-cli

recur new my-app
recur dev my-app
```

</div></div>
</div>
