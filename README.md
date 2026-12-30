<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo-light.svg" alt="Recur" width="340">
  </picture>
</p>

<p align="center">
  Write desktop apps in TSX and CSS. Ship native programs with no browser inside.
</p>

<p align="center">
  <a href="https://github.com/Mifuyuu/Recur/releases/latest"><img src="https://img.shields.io/github/v/release/Mifuyuu/Recur?label=version&color=1f4bd8" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-1f4bd8" alt="Runs on Windows and Linux">
  <img src="https://img.shields.io/badge/Rust-1.97%2B-1f4bd8" alt="Rust 1.97 or later">
</p>

<p align="center">
  <strong>English</strong> | <a href="README.th.md">ภาษาไทย</a>
</p>

<p align="center">
  <a href="#getting-started">Getting started</a> |
  <a href="#performance">Performance</a> |
  <a href="#platform-support">Platform support</a> |
  <a href="#security">Security</a> |
  <a href="#documentation">Documentation</a>
</p>

Recur is a framework for building desktop apps. You write the interface in React-style `.tsx` files and `.css` files, and Recur compiles them to Rust at build time. The finished program contains no browser and no JavaScript engine.

- **Light on resources:** 11 of the 12 example apps use 3.2 to 7.7 MB of memory when idle on Windows.
- **Familiar to write:** `useState`, `useEffect`, `useRef`, `async`/`await`, grid, transitions and `@media`.
- **Instant feedback:** `recur dev` shows your edits without a rebuild.
- **Declared permissions:** the interface can only use the commands and servers that the app declares.
- **Ready to distribute:** build a Windows installer, and updates signed with your own key.

> [!NOTE]
> Recur has not reached 1.0, and it supports only part of React and CSS. If you use something it does not support, the compiler reports an error with the line and how to fix it. The full list, including the exceptions the compiler cannot detect, is in [docs/LANGUAGE.md](docs/LANGUAGE.md).

## Getting started

Download the file for Windows or Linux from the [latest release](https://github.com/Mifuyuu/Recur/releases/latest), unpack it, and add the folder to your `PATH`.

```sh
recur new my-app
recur dev my-app
```

Open `my-app/src/app.css`, change a color and save. The app window updates right away. When you are ready, run `recur build my-app` to create the program in `my-app/dist/`. Only this step needs [Rust](https://rustup.rs) 1.97 or later (tested up to 1.101.0).

`recur new` also writes `tsconfig.json` and `recur.d.ts`, so VS Code and other editors complete names and underline wrong types without any npm package.

- **Linux:** you need `libxkbcommon-x11`, plus `zenity` or `kdialog` if your app opens the user's files.
- **Building Windows installers on Linux:** you need `gcc-mingw-w64-x86-64` and `rustup target add x86_64-pc-windows-gnu`.
- **Windows may warn you** when you open `recur.exe`, because it is not signed yet.
- **From the source code:** clone this repository and run `cargo install --path crates/recur-cli` in it. Set `RECUR_HOME` if you move the folder later.

## Example

```tsx
import { useState } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");

  return (
    <label>
      Name <input value={name} onChange={(e) => setName(e.target.value)} autoFocus />
      {name !== "" && <strong>Hello {name}</strong>}
    </label>
  );
}
```

Run any of the apps in `examples/` with `recur run`, for example `recur run examples/journal`.

| App | What it shows |
|---|---|
| `journal` | Custom title bar, dark mode, async and `useRef` |
| `album` | Images from the web and from disk, and self-updating |
| `money` | Fetching data from the network |
| `weather` | Animation, gradients, svg and `@media` |
| `notepad` | Opening and saving files |
| `biglist` | A list of 100,000 people |
| `board` | Shadows, grid and transitions |
| `primes` | Long-running work that can be cancelled |
| `todo`, `photos`, `counter`, `list` | A to-do list, a photo viewer, a counter and a list of 1,000 rows |

## Commands

| Command | What it does |
|---|---|
| `recur new my-app` | Creates a new app |
| `recur dev my-app` | Opens the app and shows edits right away. This step does not use Rust |
| `recur check my-app` | Checks the code without building |
| `recur run my-app` | Builds the app and opens it |
| `recur build my-app` | Creates the program in `my-app/dist/` |
| `recur installer my-app` | Creates a Windows installer in `my-app/dist/` |
| `recur key C:\keys\my-app.key` | Creates a key for signing updates |
| `recur update my-app --key ...` | Creates an installer and a signed update file |
| `recur version` | Shows which version of Recur you have |

## Performance

### Compared with Tauri

The same apps, built from the same `.tsx` and `.css` files. Measured with Recur v0.4 on one Windows 11 computer, as the median of 3 rounds.

<img src="docs/brand/performance.svg" alt="Memory, start time, CPU time and click response of Recur and Tauri in three apps. The numbers are in the table below." width="100%">

<details>
<summary>The numbers as a table, with processes and program size</summary>

Each cell shows **Recur** / Tauri.

| | Counter | List of 1,000 rows | Task board |
|---|---|---|---|
| Memory when idle (MB) | **3.1** / 71.2 | **7.6** / 94.4 | **4.9** / 72.6 |
| Memory after use (MB) | **3.2** / 75.7 | **8.6** / 122.5 | **5.3** / 90.1 |
| Time to first picture (ms) | **115** / 666 | **197** / 681 | **134** / 680 |
| Click to screen change (ms) | **28** / 33 | **29** / 34 | Not measured |
| CPU time during use (ms) | **328** / 1,359 | **1,000** / 1,328 | **1,469** / 2,641 |
| Processes | **1** / 7 | **1** / 7 | **1** / 7 |
| Program size (MB) | **2.7** / 3.4 | **2.7** / 3.4 | **2.7** / 3.4 |

</details>

Click response is nearly the same, about 5 ms apart. The Tauri programs were built with mingw rather than MSVC, and Tauri's CPU time may include WebView2 starting up. The method, the limits and what Tauri does better are in [tests/compare/README.md](tests/compare/README.md).

### Results for v0.9

| | Windows 11 24H2 (one computer, one round) | Linux |
|---|---|---|
| Automated checker | 85 of 85 checks passed | Uses the test suite in `tests/` |
| Memory for the list of 100,000 people | 22.2 MB | See [docs/MEMORY.md](docs/MEMORY.md) |
| CPU for the constantly animated weather app, compared with v0.8 | 143.0 down to 57.3 ms per second of one core | 40 to 43 down to 23 ms per second of one core |
| CPU when nothing moves | 0 | 0 |

The full tables, the raw results and what is still inferred rather than measured are in [docs/MEMORY.md](docs/MEMORY.md).

## Platform support

<img src="docs/brand/platforms.svg" alt="Recur on Windows 11 24H2 and Ubuntu 24.04 (tested), other Windows and Linux versions and macOS (expected to work, not tested by hand)" width="100%">

<details>
<summary>The same as a table</summary>

| Platform | Status |
|---|---|
| Windows 11 24H2 x64 | Tested on one real computer |
| Ubuntu 24.04 x64 (X11) | Tested on a virtual display |
| Windows 10 and other Windows 11 versions, x64 | Expected to work, not tested |
| Other Linux distributions, x64 (X11 or XWayland) | Expected to work, not tested |
| macOS | Expected to work. Automated tests pass on a Mac, but nobody has tried an app by hand yet |

</details>

On Windows, nobody has yet confirmed these by hand: opening and saving text files, scrolling the list of 100,000 people, emoji and Narrator. They are listed in section ค of [tests/windows/README.txt](tests/windows/README.txt). The evidence for each platform is in [docs/SUPPORT.md](docs/SUPPORT.md).

## Security

**Recur protects against these, and has tests for them**

- Interface code calling commands that were not declared
- File names that try to leave the app's folder: `..`, absolute paths, drives, Windows device names and links
- Files or data that are unusually large or deeply nested
- Connections to servers that were not declared, including through redirects, and servers with invalid certificates
- Images made to attack the image decoder. They are decoded in a separate process with memory and time limits, so a crash there does not take down the app
- Update files that are damaged, outdated or not from the app's maker
- Access to user files that the user did not pick, including picked files that are later swapped for a link to somewhere else

**Recur does not protect against these**

- The app's own Rust code in `native/` and the crates it uses, which can do anything a normal program can
- Other programs running under the same account that change the app's folder at the same moment
- A leaked private key, or a server that hides a new version (see [docs/UPDATE.md](docs/UPDATE.md))
- On Windows, a real vulnerability in the image decoder: the separate process could still read files or use the network, but it cannot write to your files
- Hard links that someone places in the app's folder (they can be read, but saving does not change the original file)

### App data

| Platform | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\<app id>`, for example `C:\Users\you\AppData\Local\recur-todo` |
| Linux | `~/.local/share/<app id>`, or inside `$XDG_DATA_HOME` if it is set |

The folder contains `files` (data), `logs` (problem reports) and `lock`.

**Deleting the data:** close the app and delete the whole folder, or tick the option to delete data when you uninstall. If you do not tick it, the data stays.

Data is stored as plain text and is not encrypted. Other programs running under your account can read it, so do not store passwords in it.

## Documentation

**Website: <https://mifuyuu.github.io/Recur/>** has a five-part tutorial that builds an app from an empty window to an installer.

The same pages are in `docs/`, with the Thai version in `docs/th/`. To see them on your computer, run `npm install` and `npm run dev` in that folder.

| Document | Contents |
|---|---|
| [LANGUAGE.md](docs/LANGUAGE.md) | Which TSX features work and which do not yet, with links to every topic |
| [WINDOW.md](docs/WINDOW.md) | Custom title bars |
| [INSTALLER.md](docs/INSTALLER.md) | Installers and code signing |
| [UPDATE.md](docs/UPDATE.md) | Self-updating and keys |
| [SUPPORT.md](docs/SUPPORT.md) | Supported platforms, with evidence |
| [MEMORY.md](docs/MEMORY.md) | Memory and CPU measurements. The full record is in Thai |
| [PLAN.md](docs/PLAN.md) | Plan and progress, in Thai |

## Repository layout

| Path | Contents |
|---|---|
| `crates/recur-compiler` | Compiles `.tsx` and `.css` to Rust |
| `crates/recur-runtime` | The part that ships in every app: state, layout, text, input fields, images, painting and windows |
| `crates/recur-native` | Files, network, permissions, queues and logs, kept separate from the interface |
| `crates/recur-live` | Powers `recur dev`: runs the compiled code directly without a build. Not included in finished apps |
| `crates/recur-cli` | The `recur` command, including icons, version numbers and signing |
| `crates/recur-installer` | The installer and uninstaller that users open |
| `crates/recur-measure` | The memory meter, the Windows checker and the Tauri comparison |
| `examples/` | The 12 example apps |
| `tests/` | The test suite |
| `tests/compare/` | The same apps in Tauri, and how they are compared |
| `tests/windows/` | The Windows test checklist, and the place for programs you build yourself (not kept in git) |

## Testing

```sh
cargo test                      # everything that does not need a display
cargo test -p recur-tests --features live   # the same test apps, run the way recur dev runs them
tests/types.sh                  # checks the editor types against every app (needs Node.js)
tests/dev.sh RECUR              # recur dev with a real window (Linux)
tests/webkit/run.sh             # compares box positions and pictures with WebKit (Linux)
tests/memory.sh                 # measures memory again (Linux)
tests/growth.sh                 # checks whether memory grows with repeated use (Linux)
tests/cpu.py APP_FOLDER         # CPU and paint time per frame, still and moving (Linux)
tests/latency/run.sh            # how fast the screen responds to a click under heavy work (Linux)
tests/screen-reader/run.sh      # reads an app the way a screen reader does (Linux)
tests/installer/build.sh OUT    # builds test installers, then tries them in Wine:
tests/installer/wine.py OUT
tests/installer/album.sh OUT    # builds a set for trying updates by hand, with a new throwaway key each time
tests/screen-reader/memory.sh   # measures memory while a program requests screen reader data (Linux)
```

GitHub Actions is set up to run both `cargo test` lines and the type check on Windows and Ubuntu (`.github/workflows/test.yml`).

<details>
<summary>How each part is tested</summary>

- Results of computed code are compared with Node.js.
- Box positions and sizes are compared with React in WebKit, using the same files. Animations are compared by stopping both sides at the same time.
- Gradients and svg are compared pixel by pixel.
- Painting only the parts that move must give exactly the same picture as painting the whole page (`tests/tests/moves.rs`).
- Networking is tested against a local mock server, with no internet needed. It covers fake certificates, redirects, oversized replies and dropped connections (`crates/recur-native/tests/net.rs`).
- External images are tested against a mock server: colors in every file type, redirects, storing and deleting, and 240 randomly corrupted files (`tests/tests/outside.rs`).
- Update files must be rejected after flipping any single bit of any byte (`crates/recur-native/src/update.rs`). Real installs, and being closed halfway, are tried in Wine.
- `recur dev` is tested with 4,000 deliberately broken variants of code and must not crash (`crates/recur-live/tests`).
- Files, permissions, picked files and queues are tested from an attacker's point of view, including killing the program 60 times while it saves (`crates/recur-native/tests`).
- Testing a full disk needs a small disk to try it on: `RECUR_SMALL_DISK=<folder> cargo test -p recur-native -- --ignored full`
- The same async code runs in Node.js and must give the same results (`tests/tests/waiting.rs`).
- Custom title bars are dragged, resized from every side and closed with a real mouse on Linux (`tests/tests/window.rs`), and queried point by point in Wine at 100% and 150% scaling.
- Clicking, typing Thai, copying, pasting and scrolling in a real window are compared pixel by pixel (`tests/tests/window.rs`).

</details>

### Checking and measuring memory on Windows

This repository contains no `.exe` files, so you build them yourself. Create the checker and the memory meter with `tests/installer/build.sh tests/windows` on Linux with mingw-w64.

1. Open the `tests/windows/` folder on Windows.
2. Double-click `recur-check.exe` and press Enter.
3. Wait about 5 minutes. The results are in `results-check.txt`.

To measure memory after using the apps as well, open `recur-measure.exe` instead.

To run every check, you also need the built example apps in `tests/windows/`, and `recur.exe` with a `my-app` folder in `tests/windows/live/`.

## License

Recur is available under the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), whichever you prefer. You can use it in commercial and closed-source apps.

Every app you build has parts of Recur in it, so include the text of the license you chose when you distribute the app.

### Third-party components

- The installer uses `lzma-rust2` (Apache 2.0) to unpack files.
- The Sarabun and IBM Plex Sans Thai fonts and the symbols from Noto are under the SIL OFL 1.1.
- The Thai word list from ICU is under the Unicode license.
- On Linux, apps that use the network include `ureq` (MIT or Apache 2.0), `rustls` (Apache 2.0, ISC or MIT) and `ring` (Apache 2.0 and ISC). On Windows they use the system's WinHTTP instead.
- Apps that open external images include `image-webp` (MIT or Apache 2.0). Apps that update themselves include `ed25519-dalek` and `curve25519-dalek` (BSD 3-Clause) and `sha2` (MIT or Apache 2.0). If you distribute an app that updates itself, include [docs/LICENSES-update.txt](docs/LICENSES-update.txt).
- The sample web images in the album app come from Lorem Picsum (picsum.photos) and are downloaded only when you click. None of them are included here.
- Exchange rates in the example app come from Frankfurter, which needs no account and no key.
- Rust libraries from crates.io use open source licenses (such as MIT, Apache 2.0, MPL 2.0 and Zlib). They are listed in `Cargo.lock`.
- The Tauri side in `windows/compare` of v0.4 contains React and Tauri (MIT or Apache 2.0) and Microsoft's `WebView2Loader.dll` (full text in `tests/compare/LICENSE-WebView2Loader.txt`).

The full license texts for the fonts and the Thai word list are in `crates/recur-runtime/assets/`.

---

<p align="center">
  Built with ❤️ for people who want small, fast desktop apps
</p>
