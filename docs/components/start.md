# Start

`recur/ui` comes with Recur. It gives plain tags such as `<button>` and `<input>` a finished look, in light and dark, and adds the parts that need code, such as menus, dialogs, tables and [charts](bar-chart.md). There is nothing to install and no files to copy into your app.

Import the look once, at the top of `src/App.tsx` and before your own CSS:

```tsx
import "recur/ui.css";
import "./app.css";
```

That is enough for buttons, fields, headings and the classes on these pages. Everything written with a capital letter is a component, and brings the look with it:

```tsx
import { Dialog, LineChart, Select } from "recur/ui";
```

<Example name="overview" :width="380" :height="470" />

::: details Code of this example
<<< ./examples/overview.tsx
:::

You can try every example here. The code below each one is a whole `src/App.tsx`, so you can paste it into an app and run it. In an app, put `ui-page` on the outermost tag for space around everything.

## Your own colors

Everything comes in black, white and greys, so that it goes with any app. Your CSS always comes after `recur/ui.css`, so you can change anything. To change a color everywhere, set its variable in `src/app.css`:

```css
:root { --ui-main: #1f6feb; --ui-main-hover: #1a5fcc; --ui-on-main: #ffffff; --ui-radius: 6px; }
```

This one brings back red for what is bad, and colors for the charts:

```css
:root { --ui-bad: #c02626; --ui-bad-back: #c02626; --ui-chart-1: #2a78d6; --ui-chart-2: #eb6834; }
```

A variable that you set counts in light and in dark. For two different values, add a [dark mode](../guide/dark-mode.md) block of your own.

| Variable | Used for |
|---|---|
| `--ui-main`, `--ui-main-hover`, `--ui-on-main` | Main buttons, ticks and the line around what is selected, and the text on them |
| `--ui-page`, `--ui-card`, `--ui-raised` | Behind the page, behind cards, fields and dialogs, and behind menus and other things on top |
| `--ui-ink`, `--ui-soft` | Text, and quieter text |
| `--ui-line`, `--ui-edge`, `--ui-box` | Lines, the edges of fields, and the edges of checkboxes |
| `--ui-hover`, `--ui-ring` | Under the mouse, and around a field that is being typed in |
| `--ui-fill`, `--ui-lift` | Stronger than under the mouse, for [pictures of people](avatar.md), [bars](progress.md) and what is [still loading](skeleton.md), and behind the [tab](tabs.md) that is open |
| `--ui-good`, `--ui-warn`, `--ui-bad` | Good, warning and bad. Each has a `-back` for behind badges and alerts, and `--ui-bad-ink` is the text on `--ui-bad-back` |
| `--ui-chart-1` to `--ui-chart-5` | The greys of the [charts](bar-chart.md), in this order |
| `--ui-radius` | How round the corners are |

## Small helpers

| Class | What it does |
|---|---|
| `ui-page` | Space around the whole screen, and between the parts of it |
| `ui-row` | Puts things side by side, and on a new line when there is no room |
| `ui-ends` | Puts one thing at each end of a line |
| `ui-field` | Puts a label, a field and a hint under each other |
| `ui-beside` | Puts a [side bar](sidebar.md) next to the page |
| `ui-frame` | A line around something, without space inside |
| `ui-soft` | Quieter text, one of the classes for [text](typography.md) |

## Good to know

- An app that uses `recur/ui` is about 0.4 MB larger, mostly because of the IBM Plex Sans Thai font that comes with it. Other apps stay as they are.
- Only what an app imports becomes part of it. The other components, and the CSS for them, are left out.
- Everything works with the keyboard, tells screen readers what it is, and moves less if the computer is set that way.
- The examples on these pages run in your browser. In an app, Recur draws them itself, so small details such as the edges of letters can look different.
