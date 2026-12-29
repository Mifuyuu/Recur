# Measurements

This page sums up the latest results. The [full record in Thai](th/MEMORY.md) has every version since v0.1, how each number changed, and why. The raw results are in [`docs/`](https://github.com/Mifuyuu/Recur/tree/main/docs), in the files whose names end in `raw.txt`.

## Memory of the example apps, v0.9

All numbers are in MB, with the app open and idle. The two columns are different kinds of measurement on different computers, so do not compare them with each other.

| App | Windows | Linux |
|---|---|---|
| Counter | 3.2 | 6.3 |
| Counting primes | 3.3 | 6.9 |
| Notepad | 4.2 | 6.9 |
| Journal (custom title bar, dark mode, async) | 4.3 | 7.0 |
| To-do list | 4.5 | 7.0 |
| Photo album, without photos | 4.7 | 8.2 |
| Weather, with its animation running | 4.8 | 7.9 |
| Task board | 4.9 | 7.2 |
| Currency converter (network) | 5.2 | 7.8, without an answer yet |
| Photo viewer with 6 photos | 6.1 | 10.6 |
| List of 1,000 rows | 7.7 | 10.3 |
| List of 100,000 people | 22.2 | 24.7 |

- **Windows:** Private Working Set, 5 seconds after opening. One real computer (Windows 11 build 26100.4946), one round, received on December 26, 2026.
- **Linux:** PSS, the median of 5 rounds, on Ubuntu 24.04 with a virtual display.
- **Memory does not grow with use:** running every kind of async work, switching colors and using refs 160 times left the number of bytes held exactly the same (`tests/tests/growth.rs`).

## CPU, v0.9

On Windows, every app that does not move used 0 CPU while idle.

The weather app moves all the time. These are milliseconds per second of one core:

| | v0.8 | v0.9 |
|---|---|---|
| Windows, 880x620, median of 3 rounds | 143.0 | **57.3** |
| Linux, 880x620, two rounds | 40.0 and 43.3 | **23.3 and 23.3** |
| Linux, 3840x2160, two rounds | 50.0 and 46.7 | **30.0 and 26.7** |
| Linux, animation stopped | 0 | 0 |

On Windows the app drew 58.4 pictures per second, slightly under 60.

## Speed of `recur dev`, v0.9

On Windows, the time from saving to seeing the change, as the median of 20 edits each: 42 ms for CSS (22 to 78) and 37 ms for code (24 to 60).

## Program size, v0.9

In MB, where 1 MB is 1,048,576 bytes.

| App | Linux | Windows |
|---|---|---|
| Counter | 4.80 | 2.84 |
| To-do list | 4.95 | 2.99 |
| Journal | 4.96 | 3.00 |
| Currency converter | 6.13 | 3.04 |
| Photo album | 6.57 | 3.50 |

## Compared with Tauri, v0.4

The same apps from the same `.tsx` and `.css` files, on one real Windows computer, as the median of 3 rounds. Each cell shows Recur / Tauri.

| | Counter | List of 1,000 rows | Task board |
|---|---|---|---|
| Memory when idle (MB) | **3.1** / 71.2 | **7.6** / 94.4 | **4.9** / 72.6 |
| Memory after use (MB) | **3.2** / 75.7 | **8.6** / 122.5 | **5.3** / 90.1 |
| First picture (ms) | **115** / 666 | **197** / 681 | **134** / 680 |
| Click to screen change (ms) | 28 / 33 | 29 / 34 | Not measured |
| CPU time during use (ms) | **328** / 1,359 | **1,000** / 1,328 | **1,469** / 2,641 |
| Processes | 1 / 7 | 1 / 7 | 1 / 7 |
| Program size (MB) | 2.7 / 3.4 | 2.7 / 3.4 | 2.7 / 3.4 |

- **Click response** is nearly the same, about 5 ms apart.
- **CPU time during use** may include WebView2 starting up on the Tauri side.
- **Idle memory** was read about 5 seconds after the first picture, not after a long time.
- **First picture** leaves out the very first start of each app, so it is not the time right after turning on the computer.
- The Tauri programs were built with mingw rather than MSVC. The method is in [tests/compare/README.md](https://github.com/Mifuyuu/Recur/blob/main/tests/compare/README.md) (in Thai).

## Do not read more into it than this

- The Windows results come from one computer. Another computer, or another version of WebView2, may give different numbers.
- Recur has not been compared with Electron.
- The test images are drawings in flat colors. Real photos use the same memory for the same size on screen, but take longer to open.
- Leaving an app open for many hours has not been measured.
- Narrator on real Windows has never been tried. The screen reader results come from Linux.
