# Components

<Soon />

`recur/ui` comes with Recur. It gives plain tags such as `<button>` and `<input>` a finished look, in light and dark, and adds the parts that need code, such as a dialog. There is nothing to install and no files to copy into your app.

<Example name="overview" :width="380" :height="470" />

::: details Code of this example
<<< ./examples/overview.tsx
:::

You can try every example here. The code below each one is a whole `src/App.tsx`, so you can paste it into an app and run it. In an app, put `ui-page` on the outermost tag for space around everything.

## Start

Import the look once, at the top of `src/App.tsx` and before your own CSS:

```tsx
import "recur/ui.css";
import "./app.css";
```

That is enough for buttons, fields, headings and the classes on these pages. `Dialog` and `Window` are components, and they bring the look with them:

```tsx
import { Dialog, Window } from "recur/ui";
```

## What there is

| | |
|---|---|
| [Button](button.md) | Main, outline, plain and delete, in two sizes |
| [Input](input.md) | One line, several lines, and forms |
| [Checkbox and Radio](checkbox.md) | Yes or no, and one of several |
| [Card](card.md) | Groups what belongs together |
| [Badge](badge.md) | A small label for a state |
| [Dialog](dialog.md) | A question on top of the page |
| [Window](window.md) | A title bar in the colors of your app |

## Your own colors

Your CSS always comes after `recur/ui.css`, so you can change anything. To change a color everywhere, set its variable in `src/app.css`:

```css
:root { --ui-main: #1f6feb; --ui-main-hover: #1a5fcc; --ui-on-main: #ffffff; --ui-radius: 6px; }
```

A variable that you set counts in light and in dark. For two different values, add a [dark mode](../guide/dark-mode.md) block of your own.

| Variable | Used for |
|---|---|
| `--ui-main`, `--ui-main-hover`, `--ui-on-main` | Main buttons, ticks and the line around what is selected, and the text on them |
| `--ui-page`, `--ui-card` | Behind the page, and behind cards, fields and dialogs |
| `--ui-ink`, `--ui-soft` | Text, and quieter text |
| `--ui-line`, `--ui-edge`, `--ui-box` | Lines, the edges of fields, and the edges of checkboxes |
| `--ui-hover`, `--ui-ring` | Under the mouse, and around a field that is being typed in |
| `--ui-good`, `--ui-warn`, `--ui-bad` | Good, warning and bad. Each has a `-back` for behind badges |
| `--ui-radius` | How round the corners are |

## Small helpers

| Class | What it does |
|---|---|
| `ui-page` | Space around the whole screen, and between the parts of it |
| `ui-row` | Puts things side by side, and on a new line when there is no room |
| `ui-field` | Puts a label, a field and a hint under each other |
| `ui-soft` | Quieter text |

## Good to know

- An app that uses `recur/ui` is about 0.4 MB larger, mostly because of the IBM Plex Sans Thai font that comes with it. Other apps stay as they are.
- The examples on these pages run in your browser. In an app, Recur draws them itself, so small details such as the edges of letters can look different.
