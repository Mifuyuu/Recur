# Tailwind CSS

Tailwind 4 writes a plain CSS file, and your app imports it like any other. Node.js is only needed on your computer. Nothing of it is in the finished program.

## Setup

1. Install Tailwind in the folder of your app:

```sh
npm install -D tailwindcss @tailwindcss/cli
```

2. Create `src/input.css`:

```css
@layer theme, base, utilities;
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities);

@layer base {
  * { box-sizing: border-box; }
  body, h1, h2, h3, h4, h5, h6, p, ul, ol { margin: 0; }
  h1, h2, h3, h4, h5, h6 { font-size: 1rem; font-weight: 400; }
  ul, ol { padding: 0; list-style: none; }
  button { padding: 0; border-width: 0; background-color: transparent; }
}
```

Do not write `@import "tailwindcss"`. That also brings in Preflight, which styles many things that only browsers have. The `@layer base` above does the part of it that apps need. Leave it out if you use `recur/ui`, which has its own.

3. Let Tailwind write `src/tailwind.css`. With `--watch` it does so again after every change, next to `recur dev`:

```sh
npx @tailwindcss/cli -i src/input.css -o src/tailwind.css
```

4. Import that file in `src/App.tsx`:

```tsx
import "./tailwind.css";

export default function App() {
  return (
    <div className="flex flex-col gap-3 p-6 bg-sky-500/10 rounded-xl">
      <h1 className="text-xl font-bold text-sky-700">Hello Tailwind</h1>
      <button className="px-4 py-2 rounded-full bg-sky-500 hover:bg-sky-600 text-white">
        Click me
      </button>
    </div>
  );
}
```

## What does not work

These classes need CSS that Recur does not have yet. The compiler reports an error with the line in `tailwind.css`.

| Kind | Classes |
|---|---|
| Moving | `translate-*`, `scale-*`, `rotate-*`, `skew-*`, `origin-*`, `perspective-*`, `transform-gpu`, and `animate-spin`. Use `transform` in your own CSS. `rotate()` turns only `<svg>` |
| Effects | `blur-*`, `drop-shadow-*`, `brightness-*`, `contrast-*`, `grayscale`, `invert`, `sepia`, `saturate-*`, `hue-rotate-*`, `backdrop-*`, `mix-blend-*`, `mask-*` |
| Parts of an element | `before:`, `after:`, `placeholder:`, `marker:`, `selection:`, `file:`, `first-letter:`, `first-line:`, `content-none` and `content-[...]` |
| Conditions | `data-*:`, `aria-*:`, `has-*:`, `open:`, `inert:`, `visited:`, `enabled:`, `required:`, `invalid:`, `read-only:`, `indeterminate:`, `target:`, `first-of-type:`, `not-hover:`, `rtl:`, `ltr:`, `print:`, `contrast-more:`, `starting:`, `@container` and `@md:` |
| Text | `tabular-nums` and the like, `line-clamp-*`, `text-nowrap` (use `whitespace-nowrap`), `text-balance`, `text-pretty`, `text-justify`, `break-all`, `hyphens-*`, `indent-*`, `align-*`, `overline`, `decoration-*`, `underline-offset-*`, `caret-*` |
| Fonts | `font-mono` and `font-serif`, until you add a font with `@font-face` and set `--font-mono` or `--font-serif` to it in `@theme` |
| Colors | `text-current`, `bg-current`, `fill-*`, `stroke-*`, `scheme-*`. An `<svg>` with `fill="currentColor"` follows `text-*` |
| Backgrounds and images | `bg-cover`, `bg-center`, `bg-no-repeat`, `bg-fixed`, `bg-clip-*`, `bg-origin-*`, `bg-blend-*`, `object-top` and other positions |
| Layout | `contents`, `flow-root`, `table` and its parts, `float-*`, `clear-*`, `columns-*`, `grid-cols-subgrid`, `isolate`, `collapse`, `w-min`, `w-max`, `max-w-prose`, `h-dvh` (use `h-screen`), `border-double`, `rounded-[50%]` (use `rounded-full`), `list-inside` |
| Other | `sr-only`, `appearance-*`, `resize`, `field-sizing-*`, `scroll-smooth`, `scroll-m*`, `snap-*`, `touch-*`, and `!` at the end of a class, such as `p-4!` |

`bg-linear-to-r`, `bg-radial` and `bg-conic` need a color next to them, such as `from-sky-500` or `to-pink-500`.

## CSS that is not used

Recur leaves out the rules for classes that no element has. It does so only when the source says what every `className` can be: a text, `a ? "x" : "y"`, a template, texts joined with `+`, and a `const` at the top of a file.

As soon as one `className` can be anything else, such as a prop, a variable in a component or `[a, b].join(" ")`, all of your CSS stays, and nothing can go missing. Tailwind only writes the classes that it finds in your files, so there is little to leave out then.

Tailwind also takes ordinary words for classes. If you write "blur" in a text, it adds `.blur`. When Recur leaves that rule out, you see a warning. When all of the CSS stays, you see an error. Then tell Tailwind in `input.css` to skip the word:

```css
@source not inline("blur");
```

## Together with `recur/ui` and packages

Import what you need from `recur/ui` as usual. If your CSS has an `@layer`, all of `recur/ui` counts as a layer before yours, and so does the CSS of [packages](packages.md). So every Tailwind class can change how a button or a `Dialog` looks.

What you do not import from `recur/ui` or a package, such as `Window`, is left out too, if the source says what every `className` can be.
