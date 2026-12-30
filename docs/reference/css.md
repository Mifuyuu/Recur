# Supported CSS

If you write something that is not supported, the compiler reports an error with the line. Nothing is skipped silently.

- Selectors: tags, `.class`, `*`, space (descendant), `>` (child), `+` (next sibling), `~` (following sibling), comma
- `input[type="checkbox"]`, `input[type="radio"]` and `input[type="range"]`. Other `[attribute]` selectors are not supported yet
- States and structural pseudo-classes: `:hover`, `:active`, `:disabled`, `:focus`, `:focus-visible`, `:focus-within`, `:checked`, `:first-child`, `:last-child`, `:only-child`, `:empty`, `:nth-child()`, `:nth-last-child()`, `:not()`
- Variables in `:root` and scoped to any selector, with `var(--x)` and fallbacks
- `@font-face` with `.ttf` or `.otf` files
- Colors: hex, named colors, `rgb()`/`rgba()`, `hsl()`/`hsla()`, `oklch()`, `oklab()`, `lab()`, and `color-mix()`
- Units and math: `px`, `%`, `rem`, `vw`, `vh`, and `calc()` with `+`, `-`, `*`, `/`, parentheses, `infinity`, `pi`, and `e`
- `@media` and `@keyframes`, described below

| Group | Properties |
|---|---|
| Layout | `display` (block, flex, grid, inline, inline-block, inline-flex, inline-grid, none), `flex*`, `order`, `justify-*`, `align-*`, `place-*`, `gap` |
| Grid | `grid-template-columns`, `grid-template-rows`, `grid-template-areas`, `grid-auto-*`, `grid-column`, `grid-row`, `grid-area`, with `fr`, `minmax()`, `repeat()`, `auto-fill`, `auto-fit`, `fit-content()` |
| Position | `position` (static, relative, absolute, fixed, sticky), `top`, `right`, `bottom`, `left`, `inset*`, `z-index` |
| Shadow and opacity | `box-shadow` (several layers and `inset` work), `text-shadow`, `opacity` |
| Moving | `transform`, only `translate`, `translateX`, `translateY`, `scale`, and `rotate` on `<svg>` |
| Smooth changes | `transition*` for colors, sizes, distances, corners, shadows, `opacity` and `transform`, with `linear`, `ease*`, `cubic-bezier()`, `steps()` |
| Animation | `animation` and its parts: `-name`, `-duration`, `-delay`, `-timing-function`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state` |
| Size | `width`, `height`, `inline-size`, `block-size`, `min-*`, `max-*`, `aspect-ratio`, `box-sizing` |
| Spacing | `margin*` (including `-inline*` and `-block*`), `padding*` (including `-inline*` and `-block*`) |
| Border | `border*` (solid, dashed, dotted, none, including `-inline*` and `-block*`), `border-radius`, `outline*` |
| Color | `color`, `background`, `background-color`, `background-image` (one color or a gradient), `accent-color` |
| Text | `font-size`, `font-weight`, `font-family`, `font-style`, `line-height`, `letter-spacing`, `text-align`, `text-transform`, `text-decoration`, `text-overflow`, `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`), `overflow-wrap` |
| Images | `object-fit` |
| Other | `overflow*`, `visibility`, `list-style` (`none`, `disc`, `decimal`), `cursor`, `pointer-events`, `user-select`, `overscroll-behavior`, `app-region` |

Not available yet: `rotate()` on boxes other than `<svg>`, `transform-origin`, `background-size`, images in `background`, `filter`, `subgrid`, named grid lines, `vertical-align`, `::before`

- `transition` works when both values have the same unit, such as `0%` to `50%`. A change from `auto` happens at once.
- If the user has turned off animations in Windows, `transition` changes happen at once.
- Three finer rules of `position` differ from browsers. See [differences from browsers](../LANGUAGE.md#differences-from-browsers).

## Animation

```css
@keyframes appear { from { opacity: 0; transform: translateY(12px); } }
@keyframes spin   { to { transform: rotate(360deg); } }

.card    { animation: appear 300ms ease-out; }
svg.busy { animation: spin 800ms linear infinite; }
```

- You can animate everything that `transition` can: colors, sizes, distances, corners, shadows, `opacity` and `transform`.
- Several animations can run at once. Steps are `from`, `to` or `%`, and the delay can be negative.
- Each step can have its own `animation-timing-function`.
- An animation starts when the box appears. It starts again when the box is hidden and comes back, or when its `key` changes.
- **No CPU is used when nobody can see it:** a box scrolled out of view, or a minimized window, stops drawing and comes back in step.
- If the user has turned off animations in Windows, the app skips to the last picture, or stays still if the animation never ends.

**What is cheap to animate:** for `transform`, `opacity` and colors, only the moving part is redrawn. For `width`, `height`, `margin` and `top`, the page is laid out again and the whole window is redrawn for every picture. The numbers are in [measurements](../MEMORY.md).

**Not yet:** animating the colors of a gradient, `rotate()` on boxes other than `<svg>`, `animation-timeline`, `animation-composition`, `linear(...)` timing, `display` in `@keyframes`, and the `onAnimationEnd` event.

Within one `@keyframes`, every step has to set the same sides. For example, if one step has `inset` and another has only `top`, the compiler reports an error.

A variable in `@keyframes` always has its value from `:root`. The compiler warns when another rule or `@media` changes it.

## Gradients

```css
.hero  { background: linear-gradient(135deg, #0369a1, #0ea5e9 45%, #fbbf24); }
.glow  { background: radial-gradient(circle at 30% 30%, #ffffff, transparent 60%), #1e293b; }
.wheel { background: conic-gradient(from 90deg at 50% 50%, #ef4444, #3b82f6, #ef4444); }
```

- `linear-gradient`, `radial-gradient`, `conic-gradient` and their `repeating-` forms work, in several layers.
- The direction is an angle, or `to right`, `to bottom right` and so on. Color positions are in `%` or `px` (angles or `%` for `conic-gradient`).
- `radial-gradient` accepts `circle`, `ellipse`, `closest-side` and so on, your own size, and `at x y`.
- `conic-gradient` accepts `from <angle>` and `at x y`.
- **Not yet:** `in oklch`, midpoints without a color, gradients in text and gradients in borders.

## Adapting to the window size

```css
@media (max-width: 700px) { .cards { grid-template-columns: 1fr; } }
@media (min-width: 1200px) and (orientation: landscape) { .side { width: 320px; } }
@media (400px <= width < 900px) { ... }
```

- Conditions: `width`, `height` (with `min-` and `max-`, and with `<` `<=` `>` `>=`), `orientation`, `prefers-reduced-motion`, `prefers-color-scheme`
- You can change variables in `:root` or on any selector (such as `.dark { --bg: #111; }`), including inside `@media`.
- A variable can be made of others, as in browsers. A declaration whose variable has no value here and no fallback is skipped, so write a fallback: `var(--x, red)`. One declaration can combine at most 64 different sets of values.
- Combine conditions with `and` and commas. `@media` can be nested, and the units are `px`, `rem` and `em`.
- **Not yet:** `not`, `or`, `print`, `hover`, `prefers-contrast`, and `@container`.

The default styles of each tag (such as the margin of `h1`) follow browsers.
