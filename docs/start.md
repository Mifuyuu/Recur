# Getting started

Recur compiles React-style `.tsx` and `.css` files into a single desktop program. There is no browser and no JavaScript engine inside.

::: warning Recur has not reached 1.0
It runs on Windows, Linux (X11) and macOS, and supports only part of React and CSS. If you use something it does not support, the compiler reports an error with the line and how to fix it. See [platform support](SUPPORT.md).
:::

## Install

1. Download the file for Windows or Linux (x64) from the [latest release](https://github.com/Mifuyuu/Recur/releases/latest), and unpack it.
2. Add the folder that has `recur.exe` (`recur` on Linux) to your `PATH`. Or open a terminal in that folder, and type `.\recur` (`./recur` on Linux) where this guide says `recur`.

This is enough to create apps and to see them with `recur dev`. **To build a finished program you also need [Rust](https://rustup.rs) 1.97 or later.** On Windows, the Rust installer tells you if you also need the Visual Studio Build Tools.

- **Windows may warn you** when you open the program, because it is not signed yet. Computers with Smart App Control turned on may refuse to open it.
- **On Linux** you also need `libxkbcommon-x11`, plus `zenity` or `kdialog` if your app opens the user's files.
- **On macOS** there is no download yet. Install from the source code, as below.
- **Keep the other files in the folder.** `recur build` uses the code next to the program.

::: details Install from the source code instead
You need Rust and [Git](https://git-scm.com).

```sh
git clone https://github.com/Mifuyuu/Recur.git
cd Recur
cargo install --path crates/recur-cli
```

The `recur` command uses the code in this folder when it builds. If you move the folder, set the `RECUR_HOME` variable to its new location.
:::

## Create your first app

```sh
recur new my-app
recur dev my-app
```

The app window opens. Leave it open, then open `my-app/src/App.tsx` in your code editor. Change the text inside `<h1>` and save. The window updates right away.

## What is in the folder

| File | What it is |
|---|---|
| `src/App.tsx` | The main screen |
| `src/app.css` | How it looks |
| `recur.json` | The app's name, window size and permissions |
| `tsconfig.json`, `recur.d.ts` | Let VS Code complete names and underline wrong types. Not included in the app |

## Everyday commands

If you are already inside the app folder, you can leave out `my-app` (it defaults to `.`).

| Command | What it does |
|---|---|
| `recur dev [my-app]` | Opens the app and shows your edits right away |
| `recur check [my-app]` | Only checks the code |
| `recur run [my-app]` | Builds the app and opens it |
| `recur build [my-app]` | Creates the program in `my-app/dist/` |
| `recur clean [my-app]` | Removes `.recur/` and the program in `dist/`. Installers and your own files stay |
| `recur doctor [my-app]` | Checks Rust, Recur runtime files, and the app |
| `recur installer [my-app]` | Creates a Windows installer in `my-app/dist/` |
| `recur version` | Shows which version of Recur you have |

## Next steps

- New to Recur: [build an expense tracker](tutorial/1-screen.md)
- Already know React: [coming from React](from-react.md)
