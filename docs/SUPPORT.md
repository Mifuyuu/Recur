# Platform support

As of December 31, 2026, with v0.12.0. This page keeps "tested" apart from "expected to work".

- **Tested:** there are results from that system.
- **Expected to work:** nobody has tried it, but the tools we use say it is supported.
- **Not supported:** it does not work, or has not been built.

For every change, GitHub Actions runs the test suite on the newest Windows, Ubuntu and macOS it has. On December 31, 2026 those were Windows Server 2025, Ubuntu 26.04 and macOS 26 on Apple silicon. These tests click, type and draw without opening a window on a screen. What needs a real window was last tried in full with v0.9, by hand and with the Windows checker.

## Running Recur apps

| System | Status | Evidence |
|---|---|---|
| Windows 11 24H2 (build 26100) x64 | **Tested, almost everything** | All 12 example apps of v0.9 open. The checker passed 85 of 85 checks (one computer, one round). A user ticked off things by hand, such as typing Thai, smooth animation and editing the files in `live/`. **Nobody has confirmed opening and saving text files, scrolling the long list of people, emoji or Narrator.** v0.4 was measured against Tauri |
| Other Windows 11 versions, x64 | Expected to work | Not tried |
| Windows 10 and Server 2016 or later, x64 | Expected to work | Rust supports these. The test suite passes on Server 2025, without a real window. The others were not tried |
| Windows 11 on ARM | Expected to work | Relies on Windows running x64 programs. Not tried, and there is no ARM64 program yet |
| 32-bit Windows, 8.1 and older | Not supported | Rust no longer supports them |
| Ubuntu 24.04 x64 (X11) | **Tested** | The whole test suite passes, including real windows on a virtual display (v0.9) |
| Ubuntu 26.04 x64 | **Tested, without a real window** | The test suite, for every change |
| Other Linux distributions, x64 (X11) | Expected to work | Not tried. The download is made on Ubuntu 22.04, so it needs a system at least that new |
| Linux with Wayland | Expected to work through XWayland | No native support, and not tried |
| macOS 26 on Apple silicon | **Tested, without a real window** | The test suite, for every change. **Nobody has opened an app by hand yet**, so the window, typing Thai, file dialogs and Retina screens are not confirmed |
| macOS on Intel | Expected to work | Not tried |

## Custom title bars, dark mode and async

| System | Custom title bar | Dark mode from the system | async and useRef |
|---|---|---|---|
| Ubuntu 24.04 x64 (X11 with Openbox) | **Tested** with a real mouse pointer on a virtual display | **Tested** only in the test suite. Reading the setting of a real desktop (`gsettings`) has not been tried | **Tested**, with the same results as Node.js |
| Wine 9.0 | **Tested**, 18 of 18 checks, at 100% and 150%, and changing the scale while open | **Tested** reading the setting on opening, and following a change after coming back to the window. An immediate change while the window is in the background has not been tried | **Tested** with a test app |
| Real Windows 11 24H2 | **Tested**. The checker passed 18 of 18 checks at 100% (one computer, one round), and a user ticked off all 8 checks by hand | **Tested**. The checker passed, and a user ticked off switching in Settings | **Tested** with the journal app (one computer) |
| macOS | Expected to work (uses native `fullsize_content_view` + transparent title bar, keeping native resize and shadows). Not tried by hand | Expected to work (`NSAppearance` / live `ThemeChanged`). Not tried by hand | Does not depend on the system |
| Wayland | Not tried | Not tried | Does not depend on the system |

Wine cannot tell us about the Windows 11 layout menu, snapping, shadows and rounded corners, or dragging between screens. A user ticked off all of these on one real Windows computer. The check for dragging between screens said "if you have two screens", and we do not know the scale of either screen.

## Installing with the installer

| System | Status | Evidence |
|---|---|---|
| Windows 11 24H2 (build 26100.4946) x64 | **Tested (installers of v0.5 to v0.9)** | 22 of 22 checks passed for all five versions, on one computer, one round each, with Smart App Control turned off. The raw results are in [`docs/`](https://github.com/Mifuyuu/Recur/tree/main/docs), in the files named `check-windows-*raw.txt` |
| Other Windows 11 versions, and Windows 10, x64 | Expected to work | Not tried |
| Wine 9.0 (runs Windows programs on Linux) | **Tested** | All 22 main checks passed, and so did the failure cases |
| Windows on ARM | Expected to work | Not tried |
| macOS, Linux | No installer | |

A user installed by hand and ticked off the installer window, the Start menu and uninstalling in Settings. Not covered:

- Updating by hand while the app is open. The user put a dash there, and we do not know what it means (the checker passed this without questions)
- The SmartScreen warning when opening the installer yourself
- Computers with Smart App Control turned on
- Damaged files, a full disk and being closed halfway, which were tried only in Wine

Wine is not Windows. It cannot tell us about SmartScreen, Smart App Control, antivirus programs, the Settings page, the real Start menu or Private Working Set memory.

## Images from outside, and self-updating

| System | Images from the internet and the user | Self-updating |
|---|---|---|
| Windows 11 24H2 (build 26100.4946) x64 | **Tested** with a simulated server, 12 of 12 checks (one computer, one round). A user ticked off images from a real website and from a phone | **Tested** with a simulated server, 20 of 20 checks (one computer, one round, Smart App Control off). A user updated by hand and ticked it off. The app has to be installed with Recur's installer |
| Other Windows 11 versions, and Windows 10, x64 | Expected to work, not tried | Expected to work, not tried |
| Wine 9.0 | **Tested** with a simulated server, 11 of 11 checks, and picking an image in the file dialog works | **Tested**, 20 of 20 checks, including 11 kinds of forged and damaged files and being closed halfway 18 times |
| Ubuntu 24.04 x64 | **Tested** with a simulated server | Not supported, you get `not_installed` (looking for a new version works) |
| macOS 26 on Apple silicon | **Tested** with a simulated server. Picking a file in the file dialog (`osascript`) has not been tried | Not supported, you get `not_installed` (looking for a new version works) |

Wine cannot tell us whether the image helper's rights are really restricted. That check passed on real Windows. Computers with Smart App Control turned on have not been tried.

## Where you can build apps

| Computer you build on | Status |
|---|---|
| Linux x64, for Linux and Windows apps (`x86_64-pc-windows-gnu`) | **Tested** with Rust 1.100.1. Linux apps also with 1.101.0 |
| macOS on Apple silicon, for macOS apps | **Tested** with Rust 1.101.0: the test suite builds two apps, but does not open them. Needs the Xcode Command Line Tools (`xcode-select --install`) |
| macOS on Intel, for macOS apps | Expected to work |
| Windows x64 with GNU Rust | Expected to work |
| Windows x64 with MSVC Rust | **Tested** with Rust 1.101.0 on one Windows 11 24H2 computer: the app opens, its buttons work, it closes, and the installer can be created (but was not installed from) |

## Network

| System | What it uses | Status |
|---|---|---|
| Windows | WinHTTP, which comes with Windows, with the computer's certificates and proxy settings | **Tested** on real Windows 11 24H2, 9 of 9 checks with a simulated server, and it got data from the real Frankfurter website (v0.7 and v0.8, one computer, one round each) |
| Linux | The `ureq` and `rustls` libraries inside the app, with the computer's certificates | **Tested** with a simulated server on the same computer |
| macOS | `ureq` and `rustls` with Apple `Security.framework` certificates (proxies from environment variables) | **Tested** with a simulated server on the same computer |

On Linux and macOS it has never been tried with a real website.

## Seeing edits right away (`recur dev`)

| System | Status |
|---|---|
| Linux x64 (X11) | **Tested** with a real window on a virtual display |
| macOS 26 on Apple silicon | **Tested** without a real window (`Cmd+Shift+R` restarts the app) |
| Wine 9.0 | **Tested** with only `recur.exe`, without Rust |
| Real Windows 11 24H2 | **Tested** with the checkers of v0.7 to v0.9, 4 of 4 checks (one computer, one round each), and a user edited files by hand and ticked it off |

## Tests for each system

| System | How to run them | What they cover |
|---|---|---|
| Windows, Linux and macOS | `cargo test`. GitHub Actions does it by itself for every change | The compiler, the runtime, files, network, `recur dev` and the `recur` command, without a real window |
| Linux | The scripts in `tests/`, on an X display | Real windows, with a real mouse and keyboard |
| Wine | `tests/installer/wine.py` | The installer and the title bar, about 2 minutes |
| Real Windows | Double-click `tests/windows/recur-check.exe` | Title bar and dark mode (18 checks), images (12), self-updating (20), network (9), live editing (4), installer (22), the memory and CPU of every app, and the CPU of the weather app in v0.8 and v0.9 in turns. About 5 minutes |

Our rule is to call a system supported only when there is a test suite for it that runs by itself. Someone has to start the Windows checker, but then it runs to the end by itself. The one for v0.9 passed on Windows 11 24H2, with results received on December 26, 2026. For other versions of Windows it has to be run on a computer with that version.

## Windows versions Microsoft still supports

- Windows 11 24H2, until October 12, 2027 (Home and Pro)
- Windows 10 is past its normal support. What remains is the extended security update program, reported to be extended to October 2027

Sources: [Rust's minimum versions](https://doc.rust-lang.org/rustc/platform-support.html), [Windows 11 versions](https://www.versio.io/en/product-release-end-of-life-eol-microsoft-windows-11.html), [Windows 10](https://www.bleepingcomputer.com/news/microsoft/microsoft-quietly-extends-free-windows-10-esu-support-to-october-2027/amp/)
