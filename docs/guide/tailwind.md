# Tailwind CSS v4

Tailwind v4 writes plain CSS, so you can compile it with the Tailwind CLI and import the output file in your app. Recur supports `@layer`, `@property`, `oklch()`, `oklab()`, `color-mix()`, logical properties (`padding-inline`, `margin-block`, `inset-inline`, `inline-size`, etc.), `@supports`, `&` nesting, and desktop `@media (hover: hover)` / `(pointer: fine)` queries, and automatically leaves out unused CSS rules at build time.

## Setup

1. Install Tailwind CSS v4 CLI in your app folder (dev-time only; nothing from Node is bundled in the built app):

```sh
npm install -D tailwindcss @tailwindcss/cli
```

2. Create `src/input.css`. Import Tailwind's theme and utilities, and **skip Preflight** (`preflight.css` uses browser-only CSS reset rules that Recur already provides natively):

```css
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities);
```

3. Generate `src/tailwind.css` with the Tailwind CLI (or run with `--watch` alongside `recur dev`):

```sh
npx @tailwindcss/cli -i src/input.css -o src/tailwind.css
```

4. Import the generated file in `src/App.tsx`:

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

## Using Tailwind together with `recur/ui`

`recur/ui` (`Dialog`, `Window`, and the built-in styles) loads its stylesheet before your app's CSS, and Recur automatically drops rules for unused classes:

- Import `recur/ui` components as usual alongside `import "./tailwind.css";`.
- If you only import `Dialog`, styles for `Window` and any unused Tailwind utilities are pruned automatically during `recur build` and `recur dev`.
- Your unlayered CSS rules (or utilities in `@layer utilities`) override `recur/ui` defaults predictably via CSS cascade layers.

## Notes

- Recur reports an error for any CSS property it does not support yet (such as `filter`, `backdrop-filter`, or `::before`/`::after` pseudo-elements), so avoid utilities that emit those (`blur-*`, `backdrop-*`, `before:*`, `ring-*` with `filter`).
- Static `className` strings, ternaries, template literals (`\`btn \${active ? "bg-sky-500" : ""}\``), and `[a, b].join(" ")` are tree-shaken automatically. If an element constructs class names dynamically by string concatenation (such as `` `col-${n}` ``), Recur falls back to keeping all classes in the stylesheet so nothing breaks.
