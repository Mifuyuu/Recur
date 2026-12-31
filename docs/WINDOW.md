# Custom title bars

Windows normally have the system's title bar. [`Window`](components/window.md) from `recur/ui` is a finished one that follows your theme. To design your own, do three things:

1. In `recur.json`, set `"titleBar": "custom"`.
2. In CSS, set `app-region: drag` on the part that moves the window.
3. Add `windowButton` to the minimize, maximize and close buttons.

```tsx
import { useWindow } from "recur";

function TitleBar() {
  const { maximized, focused } = useWindow();
  return (
    <header className={focused ? "bar" : "bar away"}>
      <span className="name">My app</span>
      <button windowButton="minimize" aria-label="Minimize">_</button>
      <button windowButton="maximize" aria-label={maximized ? "Restore" : "Maximize"}>{maximized ? "Restore" : "Maximize"}</button>
      <button windowButton="close" aria-label="Close">Close</button>
    </header>
  );
}
```

```css
.bar  { display: flex; height: 36px; app-region: drag; }
.name { flex: 1; }
.away { opacity: 0.7; }
```

A complete app that does this is `examples/journal`.

## What you can use

| Name | What it does |
|---|---|
| `app-region: drag` | Dragging moves the window, double-clicking maximizes it, and right-clicking opens the window's menu. `-webkit-app-region`, as in Electron, also works |
| `app-region: no-drag` | Leaves part of the bar out of the dragging area |
| `windowButton="minimize"`, `"maximize"`, `"close"` | Goes on a `<button>`. Pressing maximize again restores the size |
| `useWindow()` | Gives you `maximized` and `focused`, and redraws when they change |
| `minimizeWindow()`, `maximizeWindow()`, `closeWindow()` | Do the same from code, for example from your app's menu. They also work with the system's title bar |

- **Buttons and fields in the bar** can be clicked and typed in without `no-drag`.
- **Boxes floating over the bar**, such as menus, are not part of the dragging area.
- **Asking before closing:** add `onClick` to the close button and call `e.preventDefault()`, and the window stays open. This covers only that button, not Alt+F4.
- If you choose `custom` but there is no dragging area or no close button, the compiler warns you.

## What the system still does

| Feature | Windows | Linux (X11) | macOS |
|---|---|---|---|
| Resizing from all 8 edges and corners | Yes | Yes, within 5 pixels inside the edge | Yes, from the system itself |
| Double-clicking the bar to maximize | Yes | Yes | Yes |
| Snapping to the screen edge, Win+arrow keys | Yes | Depends on the window manager | Not known |
| The Windows 11 layout menu when pointing at the maximize button | Yes | No | No |
| Alt+F4, Alt+Space | Yes | Depends on the window manager | No. Cmd+Q and Cmd+W are not known |
| Right-click menu on the bar | Yes | Yes, if the window manager has one | No |
| Finishing unsaved work before closing | Yes, the same way as the system's close button | Yes | Yes, with the close button |
| No overflow when maximized, and the top right corner closes the window | Yes | Yes | Not known |
| Screens at 150%, and moving between screens with different scales | The checker passed in Wine, and a user ticked off dragging between screens. The checker on real Windows ran at 100% | Yes | Not known |
| Window shadow and rounded corners | Yes, from the system itself | No. Draw your own border if you want one | Yes, from the system itself |
| Button names for screen readers | Built in: Minimize, Maximize, Restore, Close. Set your own with `aria-label` | The same | The same |

"Yes" for Windows comes from one real Windows 11 24H2 computer, with 18 automated checks and 8 checks by hand. Nobody has confirmed reading the button names with Narrator, or Alt+F4. The macOS column comes from the code: nobody has tried a title bar there by hand yet.

## Good to know

- **On Windows**, the system's frame is all still there. Recur only lets the app cover the part that is the title bar, so it does not have to redo maximizing or snapping.
- **The top edge** is also used for resizing. Make the bar at least 30 pixels tall so that there is room to drag.
- **Wayland** has not been tried.
- **Not available yet:** transparent windows, frameless windows in other shapes, and several windows.
