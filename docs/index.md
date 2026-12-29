---
layout: page
sidebar: false
title: Recur
titleTemplate: Write it like React, ship a single desktop program
---

<div class="home vp-doc">
<div class="top"><div class="wide">
<div>

# Write it like React, ship a single desktop program {#top}

Recur compiles `.tsx` and `.css` to a program that runs on its own. There is no browser inside, so apps open fast and use only a few MB of memory.

<div class="go">

[Make your first app](start.md) [Coming from React](from-react.md)

</div>
</div>
<div class="shot">

![A weather app written with Recur, open on Windows 11](./weather.png)

</div>
</div></div>

<div class="part wide">

## Familiar code, a real window

This is a Windows window, made by the code in part 3 of the tutorial. Edit and save, and the window updates while keeping what you typed.

<div class="pair">

```tsx
<h1>Spent today: ${total}</h1>
<form className="add" onSubmit={(e) => { e.preventDefault(); add(); }}>
  <input placeholder="What did you buy?" value={name}
    onChange={(e) => setName(e.target.value)} autoFocus />
  <input placeholder="How much?" value={price}
    onChange={(e) => setPrice(e.target.value)} />
  <button disabled={!ready}>Add</button>
</form>
{items.map((item) => (
  <Row key={item.id} item={item}
    onRemove={() => setItems(items.filter((x) => x.id !== item.id))} />
))}
```

![The expense tracker with three expenses and a total of $16](./tutorial/3.png)

</div>
</div>

<div class="part wide">

## How small it is

The same apps, built from the same `.tsx` and `.css` files, compared with Tauri

| | Recur | Tauri |
|---|---|---|
| Memory, counter | **3.1 MB** | 71.2 MB |
| Memory, list of 1,000 rows | **7.6 MB** | 94.4 MB |
| First picture, counter | **115 ms** | 666 ms |
| Click to screen change | **28 ms** | 33 ms |

Measured with Recur v0.4 on one Windows 11 computer, as the median of 3 rounds. [The method, the limits and what Tauri does better](https://github.com/Mifuyuu/Recur/blob/main/compare/README.md) (in Thai)

</div>

<div class="part wide">

## Where to start

<div class="ways">
<div>

### You want to try it

The [five-part tutorial](tutorial/1-screen.md) builds an expense tracker, from the first screen to an installer you can send to a friend.

</div>
<div>

### You know React

See [what is the same and what is different](from-react.md) and the [supported language](LANGUAGE.md) before you move code over.

</div>
<div>

### You plan to rely on it

Recur has not reached 1.0. Read about [platform support](SUPPORT.md) and [signing the installer](INSTALLER.md#signing-your-program) before you decide.

</div>
</div>
</div>
</div>
