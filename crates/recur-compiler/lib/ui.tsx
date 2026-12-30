import { useEffect, useRef, useWindow, type ReactNode } from "recur";
import "recur/ui.css";

type DialogProps = { open: boolean; title: string; onClose: () => void; children: ReactNode };

/** A window on top of the page. Esc and a click beside it close it. */
export function Dialog({ open, title, onClose, children }: DialogProps) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (open) box.current?.focus();
  }, [open]);
  if (!open) return null;
  return (
    <div className="ui-dialog-back" onClick={onClose}>
      {/* The two edges keep Tab inside the dialog. */}
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
      <div
        className="ui-dialog"
        ref={box}
        tabIndex={-1}
        aria-label={title}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => { if (e.key === "Escape") onClose(); }}
      >
        <h2>{title}</h2>
        {children}
      </div>
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
    </div>
  );
}

/** The whole app below a title bar of its own. Needs "titleBar": "custom" in recur.json. */
export function Window({ title, children }: { title: string; children: ReactNode }) {
  const { maximized, focused } = useWindow();
  return (
    <div className="ui-window">
      <header className={focused ? "ui-bar" : "ui-bar ui-bar-away"}>
        <span className="ui-bar-title">{title}</span>
        <button className="ui-bar-button" windowButton="minimize">
          <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0 5h10" stroke="currentColor" /></svg>
        </button>
        <button className="ui-bar-button" windowButton="maximize">
          {maximized
            ? <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2" fill="none" stroke="currentColor" /></svg>
            : <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0.5 0.5h9v9h-9z" fill="none" stroke="currentColor" /></svg>}
        </button>
        <button className="ui-bar-button ui-bar-close" windowButton="close">
          <svg viewBox="0 0 10 10" width="10" height="10"><path d="M0 0l10 10M10 0L0 10" stroke="currentColor" /></svg>
        </button>
      </header>
      <main className="ui-window-page">{children}</main>
    </div>
  );
}
