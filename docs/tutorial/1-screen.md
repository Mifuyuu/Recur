# 1. The first screen

In this tutorial you build an app that tracks your spending, from an empty window to an installer you can send to other people. There are five parts, and each one has the complete code to copy.

[Install Recur](../start.md#install) first.

![The app window at the end of this part, with a heading, two fields and an Add button](./1.png)

## Create the app

```sh
recur new expenses
recur dev expenses
```

Keep the window open for the whole tutorial. It updates every time you save a file.

Set the title and size of the window in `expenses/recur.json`:

```json
{
  "title": "Expenses",
  "width": 420,
  "height": 400
}
```

## Write the screen

Replace all of `expenses/src/App.tsx`:

```tsx
import "./app.css";

export default function App() {
  return (
    <div className="app">
      <h1>Spent today</h1>
      <form className="add">
        <input placeholder="What did you buy?" />
        <input placeholder="How much?" />
        <button>Add</button>
      </form>
    </div>
  );
}
```

A screen in Recur is a function that returns HTML-like tags. It is called a component. Its name must start with a capital letter, and you write `className` instead of `class`.

## Style it

Replace all of `expenses/src/app.css`:

```css
body {
  margin: 0;
  background: #f3f6fd;
  color: #101a33;
}

.app {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100vh;
  box-sizing: border-box;
  padding: 20px;
}

h1 {
  margin: 0;
  font-size: 24px;
}

.add {
  display: flex;
  gap: 8px;
}

.add input {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border: 1px solid #c3cde6;
  border-radius: 6px;
  background: white;
  font-size: 16px;
}

.add button {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  background: #1f4bd8;
  color: white;
  font-size: 16px;
}

.add button:hover {
  background: #183cb0;
}
```

`height: 100vh` means the full height of the window. Drag the edge of the window: the fields stretch with it, because of `flex: 1`.

## Make a mistake

Change `<h1>` to `<h9>` and save. The app stays as it was, and a red bar shows which line is wrong. Change it back and the bar goes away.

The bar's text is in Thai for now, but the file name and line number tell you where to look.

Nothing happens yet when you click Add. In the next part, the app will remember what you type.
