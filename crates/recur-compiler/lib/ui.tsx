import { createContext, useContext, useEffect, useRef, useState, useWindow, type ReactNode, type RefObject } from "recur";
import "recur/ui.css";

// ---- Small pieces that the others share

const TICK = "M3.5 8.5l3 3 6-7";
const CROSS = "M4 4l8 8M12 4l-8 8";
const DOWN = "M4 6l4 4 4-4";
const RIGHT = "M6 4l4 4-4 4";
const LEFT = "M10 4l-4 4 4 4";
const UP_DOWN = "M5 6l3-3 3 3M5 10l3 3 3-3";
const SEARCH = "M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zM10.5 10.5l3 3";
const DATE = "M2.5 3.5h11v10h-11zM2.5 6.5h11M5.5 2v3M10.5 2v3";
const DOTS = "M6 4v.01M10 4v.01M6 8v.01M10 8v.01M6 12v.01M10 12v.01";
const DOTS_DOWN = "M4 6h.01M4 10h.01M8 6h.01M8 10h.01M12 6h.01M12 10h.01";
const RING = "M8 14.2a6.2 6.2 0 1 0 0-12.4 6.2 6.2 0 0 0 0 12.4z";

/** A line drawing on a square of 16. */
function Icon({ d }: { d: string }) {
  return (
    <svg className="ui-icon" viewBox="0 0 16 16" width="16" height="16">
      <path d={d} fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

const clean = (text: string) => text.trim().toLowerCase();
const within = (v: number, least: number, most: number) => Math.min(most, Math.max(least, v));

// ---- On top of the page

type Place = "middle" | "ask" | "left" | "right" | "top" | "bottom";

/** Covers the page until it is closed. The two edges keep Tab inside. */
function Layer({ place, title, onClose, children }: { place: Place; title: string; onClose: () => void; children: ReactNode }) {
  const box = useRef<HTMLDivElement>(null);
  // A field in it with autoFocus is first.
  const taken = useRef(false);
  useEffect(() => { if (!taken.current) box.current?.focus(); }, []);
  const asks = place === "ask";
  return (
    <div
      className={place === "middle" || asks ? "ui-dialog-back" : place === "left" ? "ui-dialog-back ui-at-left" : place === "right" ? "ui-dialog-back ui-at-right" : place === "top" ? "ui-dialog-back ui-at-top" : "ui-dialog-back ui-at-bottom"}
      onClick={(e) => { e.stopPropagation(); if (asks) box.current?.focus(); else onClose(); }}
    >
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
      <div
        className={place === "middle" || asks ? "ui-dialog" : place === "left" ? "ui-sheet ui-sheet-left" : place === "right" ? "ui-sheet ui-sheet-right" : place === "top" ? "ui-sheet ui-sheet-top" : "ui-sheet ui-sheet-bottom"}
        ref={box}
        tabIndex={-1}
        role={asks ? "alertdialog" : "dialog"}
        aria-label={title}
        onFocus={() => { taken.current = true; }}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => { if (e.key === "Escape") { e.stopPropagation(); onClose(); } }}
      >
        {children}
      </div>
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
    </div>
  );
}

type DialogProps = { open: boolean; title: string; onClose: () => void; children: ReactNode };

/** A window on top of the page. Esc and a click beside it close it. */
export function Dialog({ open, title, onClose, children }: DialogProps) {
  if (!open) return null;
  return (
    <Layer place="middle" title={title} onClose={onClose}>
      <h2>{title}</h2>
      {children}
    </Layer>
  );
}

type AlertDialogProps = { open: boolean; title: string; text: string; action: string; cancel?: string; bad?: boolean; onAction: () => void; onClose: () => void };

/** Asks before something important. A click beside it does not close it. */
export function AlertDialog({ open, title, text, action, cancel = "Cancel", bad = false, onAction, onClose }: AlertDialogProps) {
  if (!open) return null;
  return (
    <Layer place="ask" title={title} onClose={onClose}>
      <h2 className="ui-ask-title">{bad && <Mark kind="warn" />}{title}</h2>
      <p className="ui-soft">{text}</p>
      <div className="ui-dialog-end">
        <button type="button" className="ui-outline" onClick={onClose}>{cancel}</button>
        <button type="button" className={bad ? "ui-bad" : ""} onClick={() => { onAction(); onClose(); }}>{action}</button>
      </div>
    </Layer>
  );
}

/** A panel that comes in from a side of the window. */
export function Sheet({ open, title, side = "right", onClose, children }: { open: boolean; title: string; side?: "left" | "right" | "top" | "bottom"; onClose: () => void; children: ReactNode }) {
  if (!open) return null;
  return (
    <Layer place={side} title={title} onClose={onClose}>
      <div className="ui-sheet-top-row">
        <h2>{title}</h2>
        <button type="button" className="ui-plain ui-square" aria-label="Close" onClick={onClose}><Icon d={CROSS} /></button>
      </div>
      {children}
    </Layer>
  );
}

/** A panel from below that can be pulled down to close it. */
export function Drawer({ open, title, onClose, children }: DialogProps) {
  const [from, setFrom] = useState(-1);
  const [by, setBy] = useState(0);
  if (!open) return null;
  const drop = () => {
    if (by > 80) onClose();
    setFrom(-1);
    setBy(0);
  };
  return (
    <Layer place="bottom" title={title} onClose={onClose}>
      <div className="ui-drawer" style={{ top: by }}>
        <div className="ui-drawer-grip" onMouseDown={(e) => setFrom(e.clientY)}><div className="ui-drawer-bar" /></div>
        <div className="ui-drawer-page">
          <h2 className="ui-drawer-title">{title}</h2>
          {children}
        </div>
      </div>
      {from >= 0 && <div className="ui-hold ui-hold-down" onMouseMove={(e) => setBy(Math.max(0, e.clientY - from))} onMouseUp={drop} />}
    </Layer>
  );
}

// ---- Beside a button

/** Where something is in the window. */
type Area = { left: number; top: number; right: number; bottom: number; width: number };
function areaOf(box: RefObject<HTMLElement>): Area {
  const r = box.current?.getBoundingClientRect();
  return { left: r?.left ?? 0, top: r?.top ?? 0, right: r?.right ?? 0, bottom: r?.bottom ?? 0, width: r?.width ?? 0 };
}

/** How large the window is, measured with something that covers it. */
function useRoom(cover: RefObject<HTMLElement>): { width: number; height: number } {
  const [room, setRoom] = useState({ width: 0, height: 0 });
  useEffect(() => {
    const r = cover.current?.getBoundingClientRect();
    if (r) setRoom({ width: r.width, height: r.height });
  }, []);
  return room;
}

/** Opens under `from`, or above it where there is more room, and never out of the window. */
function Near({ from, room, label, wide, onClose, children }: { from: Area; room: { width: number; height: number }; label: string; wide: boolean; onClose: () => void; children: ReactNode }) {
  const box = useRef<HTMLDivElement>(null);
  const [own, setOwn] = useState(0);
  useEffect(() => { if (wide) box.current?.focus(); }, []);
  useEffect(() => setOwn(box.current?.getBoundingClientRect().width ?? 0), [room.width]);
  // As far as it can go before it touches the other side of the window. It opens at 0.97 of its size.
  const most = room.width > 0 && own > 0 ? Math.max(0, room.width - own / 0.97 - 8) : Infinity;
  const up = room.height > 0 && from.bottom > room.height * 0.6;
  const end = room.width > 0 && from.left > room.width * 0.6;
  return (
    <>
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
      <div
        className={wide ? "ui-pop ui-pop-wide" : "ui-pop"}
        ref={box}
        tabIndex={-1}
        role="group"
        aria-label={label}
        style={{
          left: end ? "auto" : Math.min(from.left, most),
          right: end ? Math.min(room.width - from.right, most) : "auto",
          top: up ? "auto" : from.bottom + 5,
          bottom: up ? room.height - from.top + 5 : "auto",
          minWidth: wide ? 0 : from.width,
        }}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => { if (e.key === "Escape") { e.stopPropagation(); onClose(); } }}
      >
        {children}
      </div>
      <span className="ui-dialog-edge" tabIndex={0} onFocus={() => box.current?.focus()} />
    </>
  );
}

/** What opens beside a button. The page waits until it is closed. */
function Pop({ from, label, wide = false, onClose, children }: { from: Area; label: string; wide?: boolean; onClose: () => void; children: ReactNode }) {
  const cover = useRef<HTMLDivElement>(null);
  const room = useRoom(cover);
  return (
    <div className="ui-pop-back" ref={cover} onClick={(e) => { e.stopPropagation(); onClose(); }} onContextMenu={(e) => { e.preventDefault(); e.stopPropagation(); onClose(); }}>
      <Near from={from} room={room} label={label} wide={wide} onClose={onClose}>{children}</Near>
    </div>
  );
}

export type Entry = { label: string; onSelect?: () => void; hint?: string; icon?: ReactNode; group?: string; checked?: boolean; bad?: boolean; disabled?: boolean; line?: boolean };

/** The next one that can be chosen, round and round. */
function step(items: Entry[], from: number, by: number): number {
  let at = from;
  for (let n = 0; n < items.length; n++) {
    at = (at + by + items.length) % items.length;
    if (!items[at]?.disabled) return at;
  }
  return from;
}

/** Rows to choose from, with the arrow keys or the mouse. */
function Rows({ items, label, list = false, onPick, onSide }: { items: Entry[]; label: string; list?: boolean; onPick: (i: number) => void; onSide?: (by: number) => void }) {
  const [at, setAt] = useState(items.findIndex((x) => list && x.checked === true));
  const row = useRef<HTMLButtonElement>(null);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => { if (at < 0) box.current?.focus(); else row.current?.focus(); }, [at]);
  return (
    <div
      className="ui-rows"
      ref={box}
      tabIndex={-1}
      role={list ? "listbox" : "menu"}
      aria-label={label}
      onKeyDown={(e) => {
        const to = e.key === "ArrowDown" ? step(items, at, 1) : e.key === "ArrowUp" ? step(items, Math.max(at, 0), -1) : e.key === "Home" ? step(items, -1, 1) : e.key === "End" ? step(items, 0, -1) : -1;
        if (e.key === "ArrowLeft") onSide?.(-1);
        if (e.key === "ArrowRight") onSide?.(1);
        if (to < 0) return;
        e.preventDefault();
        setAt(to);
      }}
    >
      {items.map((x, i) => (
        <div key={i}>
          {x.line && <hr className="ui-rows-line" />}
          {x.group !== undefined && x.group !== items[i - 1]?.group && <p className="ui-rows-title">{x.group}</p>}
          <button
            type="button"
            className={x.bad ? "ui-entry ui-entry-bad" : "ui-entry"}
            ref={i === at ? row : null}
            tabIndex={-1}
            disabled={x.disabled ?? false}
            role={list ? "option" : "menuitem"}
            aria-selected={x.checked ?? false}
            onMouseEnter={() => { if (!x.disabled) setAt(i); }}
            onClick={() => onPick(i)}
          >
            {x.icon}
            <span className="ui-entry-text">{x.label}</span>
            {x.hint !== undefined && <span className="ui-entry-hint">{x.hint}</span>}
            {x.checked && <span className="ui-entry-tick"><Icon d={TICK} /></span>}
          </button>
        </div>
      ))}
    </div>
  );
}

type Look = "outline" | "plain" | "main";

/** A button that opens something beside it. */
function Opener({ at, look, label, open, onOpen, children }: { at: RefObject<HTMLButtonElement>; look: Look; label: string; open: boolean; onOpen: () => void; children: ReactNode }) {
  return (
    <button
      type="button"
      ref={at}
      className={look === "plain" ? "ui-plain" : look === "main" ? "" : "ui-outline"}
      aria-label={label}
      aria-expanded={open}
      onClick={onOpen}
      onKeyDown={(e) => { if (e.key === "ArrowDown") { e.preventDefault(); onOpen(); } }}
    >
      {children}
    </button>
  );
}

/** A button with a menu. `label` says what it is where `trigger` is only an icon. */
export function DropdownMenu({ trigger, label, look = "outline", items }: { trigger: ReactNode; label: string; look?: Look; items: Entry[] }) {
  const at = useRef<HTMLButtonElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const close = () => { setFrom(null); at.current?.focus(); };
  return (
    <>
      <Opener at={at} look={look} label={label} open={from !== null} onOpen={() => setFrom(areaOf(at))}>{trigger}</Opener>
      {from && <Pop from={from} label={label} onClose={close}><Rows items={items} label={label} onPick={(i) => { close(); items[i]?.onSelect?.(); }} /></Pop>}
    </>
  );
}

/** A menu for the right mouse button on what is in it. */
export function ContextMenu({ label = "Menu", items, children }: { label?: string; items: Entry[]; children: ReactNode }) {
  const [from, setFrom] = useState<Area | null>(null);
  const close = () => setFrom(null);
  return (
    <div
      className="ui-context"
      onContextMenu={(e) => {
        e.preventDefault();
        setFrom({ left: e.clientX, right: e.clientX, top: e.clientY, bottom: e.clientY - 5, width: 0 });
      }}
    >
      {children}
      {from && <Pop from={from} label={label} onClose={close}><Rows items={items} label={label} onPick={(i) => { close(); items[i]?.onSelect?.(); }} /></Pop>}
    </div>
  );
}

/** A row of menus, as at the top of a window. */
export function Menubar({ menus }: { menus: { label: string; items: Entry[] }[] }) {
  const [at, setAt] = useState(-1);
  const [from, setFrom] = useState<Area | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => { if (at >= 0) setFrom(areaOf(button)); }, [at]);
  const close = () => { button.current?.focus(); setAt(-1); setFrom(null); };
  const items = menus[at]?.items ?? [];
  return (
    <div className="ui-menubar" role="menubar">
      {menus.map((m, i) => (
        <button
          type="button"
          key={m.label}
          ref={i === at ? button : null}
          className={i === at ? "ui-menubar-button ui-menubar-open" : "ui-menubar-button"}
          role="menuitem"
          aria-expanded={i === at}
          onClick={() => setAt(i)}
          onKeyDown={(e) => { if (e.key === "ArrowDown") { e.preventDefault(); setAt(i); } }}
        >
          {m.label}
        </button>
      ))}
      {at >= 0 && from && (
        <Pop from={{ ...from, bottom: from.bottom + 4 }} label={menus[at]?.label ?? ""} onClose={close}>
          <Rows key={at} items={items} label={menus[at]?.label ?? ""} onPick={(i) => { close(); items[i]?.onSelect?.(); }} onSide={(by) => setAt((at + by + menus.length) % menus.length)} />
        </Pop>
      )}
    </div>
  );
}

export type NavEntry = { label: string; onSelect?: () => void; links?: { label: string; text?: string; onSelect: () => void }[] };

/** The main places of an app in a row. An entry with `links` opens a panel. */
export function NavigationMenu({ items }: { items: NavEntry[] }) {
  const [at, setAt] = useState(-1);
  const [from, setFrom] = useState<Area | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => { if (at >= 0) setFrom(areaOf(button)); }, [at]);
  const close = () => { button.current?.focus(); setAt(-1); setFrom(null); };
  const links = items[at]?.links ?? [];
  return (
    <nav className="ui-nav">
      {items.map((x, i) => (
        <button type="button" key={x.label} ref={i === at ? button : null} className="ui-plain" aria-expanded={i === at} onClick={() => { if (x.links) setAt(i); else x.onSelect?.(); }}>
          {x.label}
          {x.links && <Icon d={DOWN} />}
        </button>
      ))}
      {at >= 0 && from && (
        <Pop from={from} label={items[at]?.label ?? ""} wide onClose={close}>
          <div className="ui-nav-links">
            {links.map((l) => (
              <button type="button" key={l.label} className="ui-nav-link" onClick={() => { close(); l.onSelect(); }}>
                <span>{l.label}</span>
                {l.text !== undefined && <span className="ui-nav-text">{l.text}</span>}
              </button>
            ))}
          </div>
        </Pop>
      )}
    </nav>
  );
}

/** A button that opens a small panel for anything. */
export function Popover({ trigger, label, look = "outline", children }: { trigger: ReactNode; label: string; look?: Look; children: ReactNode }) {
  const at = useRef<HTMLButtonElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  return (
    <>
      <Opener at={at} look={look} label={label} open={from !== null} onOpen={() => setFrom(areaOf(at))}>{trigger}</Opener>
      {from && <Pop from={from} label={label} wide onClose={() => { setFrom(null); at.current?.focus(); }}><div className="ui-pop-page">{children}</div></Pop>}
    </>
  );
}

/** Opens after a moment under the mouse, and stays while the mouse is on it. */
function useHover(open: () => void, close: () => void, wait: number, stay: number) {
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  const later = (run: () => void, ms: number) => { clearTimeout(timer.current); timer.current = setTimeout(run, ms); };
  return { enter: () => later(open, wait), leave: () => later(close, stay) };
}

function TooltipText({ from, text }: { from: Area; text: string }) {
  const cover = useRef<HTMLDivElement>(null);
  const room = useRoom(cover);
  const under = from.top < 48;
  const left = (from.left + from.right) / 2 - 150;
  const most = room.width === 0 ? left : room.width - 306;
  return (
    <div className="ui-tooltip-back" ref={cover}>
      <div
        className={left < 6 ? "ui-tooltip ui-tooltip-left" : left > most ? "ui-tooltip ui-tooltip-right" : "ui-tooltip"}
        style={{ left: Math.max(6, Math.min(left, most)), top: under ? from.bottom + 6 : 0, height: under ? "auto" : from.top - 6 }}
      >
        <span className="ui-tooltip-text" role="tooltip">{text}</span>
      </div>
    </div>
  );
}

/** A few words about something, while the mouse or the keyboard is on it. */
export function Tooltip({ text, children }: { text: string; children: ReactNode }) {
  const at = useRef<HTMLSpanElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const hover = useHover(() => setFrom(areaOf(at)), () => setFrom(null), 350, 0);
  return (
    <span className="ui-hover" ref={at} onMouseEnter={hover.enter} onMouseLeave={hover.leave} onMouseDown={hover.leave} onFocus={hover.enter} onBlur={hover.leave}>
      {children}
      {from && <TooltipText from={from} text={text} />}
    </span>
  );
}

function Card({ from, children }: { from: Area; children: ReactNode }) {
  const cover = useRef<HTMLDivElement>(null);
  const room = useRoom(cover);
  const up = room.height > 0 && from.bottom > room.height * 0.6;
  const end = room.width > 0 && from.left > room.width * 0.6;
  // The card is 300 wide.
  const most = room.width > 0 ? Math.max(0, room.width - 308) : Infinity;
  return (
    <div className="ui-tooltip-back" ref={cover}>
      <div className="ui-pop ui-pop-page ui-hover-card" style={{ left: end ? "auto" : Math.min(from.left, most), right: end ? Math.min(room.width - from.right, most) : "auto", top: up ? "auto" : from.bottom + 5, bottom: up ? room.height - from.top + 5 : "auto" }}>{children}</div>
    </div>
  );
}

/** A small card about something, while the mouse is on it. */
export function HoverCard({ trigger, children }: { trigger: ReactNode; children: ReactNode }) {
  const at = useRef<HTMLSpanElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const hover = useHover(() => setFrom(areaOf(at)), () => setFrom(null), 400, 200);
  return (
    <span className="ui-hover" ref={at} onMouseEnter={hover.enter} onMouseLeave={hover.leave}>
      {trigger}
      {from && <Card from={from}>{children}</Card>}
    </span>
  );
}

// ---- Choosing

export type Option = { value: string; label: string; group?: string; disabled?: boolean };
type ChoiceProps = { value: string; options: Option[]; onChange: (value: string) => void; label: string; placeholder?: string; disabled?: boolean };

const entries = (options: Option[], value: string): Entry[] => options.map((o) => ({ label: o.label, group: o.group, disabled: o.disabled, checked: o.value === value }));

/** The field that shows what is chosen, and opens the list. */
function Chosen({ at, text, label, placeholder, open, disabled, onOpen }: { at: RefObject<HTMLButtonElement>; text: string; label: string; placeholder: string; open: boolean; disabled: boolean; onOpen: () => void }) {
  return (
    <button
      type="button"
      ref={at}
      className="ui-select"
      role="combobox"
      aria-label={text === "" ? label : `${label}: ${text}`}
      aria-expanded={open}
      disabled={disabled}
      onClick={onOpen}
      onKeyDown={(e) => { if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); onOpen(); } }}
    >
      <span className={text === "" ? "ui-select-text ui-soft" : "ui-select-text"}>{text === "" ? placeholder : text}</span>
      <span className="ui-select-end"><Icon d={UP_DOWN} /></span>
    </button>
  );
}

/** One of a few. */
export function Select({ value, options, onChange, label, placeholder = "Select", disabled = false }: ChoiceProps) {
  const at = useRef<HTMLButtonElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const close = () => { setFrom(null); at.current?.focus(); };
  return (
    <>
      <Chosen at={at} text={options.find((o) => o.value === value)?.label ?? ""} label={label} placeholder={placeholder} open={from !== null} disabled={disabled} onOpen={() => setFrom(areaOf(at))} />
      {from && <Pop from={from} label={label} onClose={close}><Rows list items={entries(options, value)} label={label} onPick={(i) => { close(); onChange(options[i]?.value ?? value); }} /></Pop>}
    </>
  );
}

/** Finds rows by typing. The keyboard stays in the field. */
function Finder({ items, label, placeholder, empty, focus, onPick }: { items: Entry[]; label: string; placeholder: string; empty: string; focus: boolean; onPick: (i: number) => void }) {
  const [text, setText] = useState("");
  const [at, setAt] = useState(0);
  const row = useRef<HTMLDivElement>(null);
  const byKeys = useRef(false);
  useEffect(() => { if (byKeys.current) row.current?.scrollIntoView(); byKeys.current = false; }, [at]);
  const found = items.map((_, i) => i).filter((i) => clean(`${items[i]?.label ?? ""} ${items[i]?.group ?? ""}`).includes(clean(text)));
  const pick = (i: number) => { if (items[i] && !items[i]?.disabled) onPick(i); };
  return (
    <div
      className="ui-finder"
      onKeyDown={(e) => {
        const by = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
        if (e.key === "Enter") { e.preventDefault(); pick(found[at] ?? -1); }
        if (by === 0 || found.length === 0) return;
        e.preventDefault();
        byKeys.current = true;
        setAt((at + by + found.length) % found.length);
      }}
    >
      <div className="ui-finder-top">
        <Icon d={SEARCH} />
        <input className="ui-finder-field" autoFocus={focus} value={text} placeholder={placeholder} aria-label={label} onChange={(e) => { setText(e.target.value); setAt(0); }} />
      </div>
      <div className="ui-finder-rows" role="listbox" aria-label={label}>
        {found.length === 0 && <p className="ui-finder-empty">{empty}</p>}
        {found.map((i, n) => (
          <div key={i}>
            {items[i]?.group !== undefined && (n === 0 || items[found[n - 1] ?? 0]?.group !== items[i]?.group) && <p className="ui-rows-title">{items[i]?.group}</p>}
            <div
              className={`ui-entry ${n === at ? "ui-entry-on" : ""} ${items[i]?.bad ? "ui-entry-bad" : ""} ${items[i]?.disabled ? "ui-entry-off" : ""}`}
              ref={n === at ? row : null}
              role="option"
              aria-selected={n === at}
              onMouseMove={() => { if (n !== at) setAt(n); }}
              onClick={() => pick(i)}
            >
              {items[i]?.icon}
              <span className="ui-entry-text">{items[i]?.label}</span>
              {items[i]?.hint !== undefined && <span className="ui-entry-hint">{items[i]?.hint}</span>}
              {items[i]?.checked && <span className="ui-entry-tick"><Icon d={TICK} /></span>}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

/** One of many, found by typing. */
export function Combobox({ value, options, onChange, label, placeholder = "Select", search = "Search", empty = "Nothing found", disabled = false }: ChoiceProps & { search?: string; empty?: string }) {
  const at = useRef<HTMLButtonElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const close = () => { setFrom(null); at.current?.focus(); };
  return (
    <>
      <Chosen at={at} text={options.find((o) => o.value === value)?.label ?? ""} label={label} placeholder={placeholder} open={from !== null} disabled={disabled} onOpen={() => setFrom(areaOf(at))} />
      {from && <Pop from={from} label={label} onClose={close}><Finder items={entries(options, value)} label={label} placeholder={search} empty={empty} focus onPick={(i) => { close(); onChange(options[i]?.value ?? value); }} /></Pop>}
    </>
  );
}

/** A list of things to do, found by typing. */
export function Command({ items, placeholder = "Search", empty = "Nothing found" }: { items: Entry[]; placeholder?: string; empty?: string }) {
  return <div className="ui-command"><Finder items={items} label={placeholder} placeholder={placeholder} empty={empty} focus={false} onPick={(i) => items[i]?.onSelect?.()} /></div>;
}

/** `Command` on top of the page. */
export function CommandDialog({ open, onClose, items, placeholder = "Search", empty = "Nothing found" }: { open: boolean; onClose: () => void; items: Entry[]; placeholder?: string; empty?: string }) {
  if (!open) return null;
  return (
    <Layer place="middle" title={placeholder} onClose={onClose}>
      <div className="ui-command-inside"><Finder items={items} label={placeholder} placeholder={placeholder} empty={empty} focus onPick={(i) => { onClose(); items[i]?.onSelect?.(); }} /></div>
    </Layer>
  );
}

/** On or off, at once. */
export function Switch({ checked, onChange, disabled = false, children }: { checked: boolean; onChange: (on: boolean) => void; disabled?: boolean; children: ReactNode }) {
  return (
    <button type="button" className="ui-switch" role="switch" aria-checked={checked} disabled={disabled} onClick={() => onChange(!checked)}>
      <span className={checked ? "ui-switch-track ui-switch-on" : "ui-switch-track"}><span className="ui-switch-knob" /></span>
      {children}
    </button>
  );
}

/** A button that stays down. */
export function Toggle({ on, onChange, label, disabled = false, children }: { on: boolean; onChange: (on: boolean) => void; label: string; disabled?: boolean; children: ReactNode }) {
  return <button type="button" className={on ? "ui-toggle ui-toggle-on" : "ui-toggle"} aria-label={label} aria-pressed={on} disabled={disabled} onClick={() => onChange(!on)}>{children}</button>;
}

/** Buttons of which one is down. */
export function ToggleGroup({ value, options, onChange, label }: { value: string; options: { value: string; label: string; icon?: ReactNode }[]; onChange: (value: string) => void; label: string }) {
  return (
    <div className="ui-group" role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button type="button" key={o.value} className={o.value === value ? "ui-toggle ui-toggle-on" : "ui-toggle"} role="radio" aria-label={o.label} aria-checked={o.value === value} onClick={() => onChange(o.value)}>
          {o.icon ?? o.label}
        </button>
      ))}
    </div>
  );
}

/** A code from a message, one box for every character. */
export function InputOTP({ value, onChange, length = 6, label, letters = false }: { value: string; onChange: (value: string) => void; length?: number; label: string; letters?: boolean }) {
  const [typing, setTyping] = useState(false);
  const allowed = (c: string) => (c >= "0" && c <= "9") || (letters && ((c >= "a" && c <= "z") || (c >= "A" && c <= "Z")));
  const at = Math.min(value.length, length - 1);
  return (
    <div className="ui-otp">
      {Array.from({ length }, (_, i) => (
        <span key={i} className={`ui-otp-box ${i === 0 ? "ui-otp-first" : i === length - 1 ? "ui-otp-last" : ""} ${typing && i === at ? "ui-otp-at" : ""}`}>
          {value.slice(i, i + 1)}
          {typing && i === value.length && <span className="ui-otp-caret" />}
        </span>
      ))}
      <input className="ui-otp-field" value={value} aria-label={label} onFocus={() => setTyping(true)} onBlur={() => setTyping(false)} onChange={(e) => onChange(e.target.value.split("").filter(allowed).join("").slice(0, length))} />
    </div>
  );
}

export type Names = { months: string[]; days: string[] };
const ENGLISH: Names = { months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"], days: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] };

const sameDay = (a: Date, b: Date) => a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
const daysIn = (year: number, month: number) => new Date(year, month + 1, 0).getDate();

type CalendarProps = { value: Date | null; onChange: (day: Date) => void; least?: Date; most?: Date; names?: Names };

/** The days of a month. */
export function Calendar({ value, onChange, least, most, names = ENGLISH }: CalendarProps) {
  const [at, setAt] = useState(() => value ?? new Date());
  const here = useRef<HTMLButtonElement>(null);
  const byKeys = useRef(false);
  useEffect(() => { if (byKeys.current) here.current?.focus(); byKeys.current = false; }, [at]);
  const year = at.getFullYear();
  const month = at.getMonth();
  const today = new Date();
  const first = new Date(year, month, 1).getDay();
  const days = Array.from({ length: Math.ceil((first + daysIn(year, month)) / 7) * 7 }, (_, i) => new Date(year, month, i - first + 1));
  const turn = (by: number) => setAt(new Date(year, month + by, Math.min(at.getDate(), daysIn(year, month + by))));
  const closed = (d: Date) => (least ? d.getTime() < new Date(least.getFullYear(), least.getMonth(), least.getDate()).getTime() : false) || (most ? d.getTime() > most.getTime() : false);
  return (
    <div className="ui-calendar">
      <div className="ui-calendar-top">
        <button type="button" className="ui-plain ui-square" aria-label="Previous month" onClick={() => turn(-1)}><Icon d={LEFT} /></button>
        <span className="ui-calendar-name" aria-live="polite">{names.months[month]} {year}</span>
        <button type="button" className="ui-plain ui-square" aria-label="Next month" onClick={() => turn(1)}><Icon d={RIGHT} /></button>
      </div>
      <div
        className="ui-calendar-days"
        onKeyDown={(e) => {
          const by = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : e.key === "ArrowUp" ? -7 : e.key === "ArrowDown" ? 7 : 0;
          if (by === 0 && e.key !== "PageUp" && e.key !== "PageDown") return;
          e.preventDefault();
          byKeys.current = true;
          if (by === 0) turn(e.key === "PageUp" ? -1 : 1);
          else setAt(new Date(year, month, at.getDate() + by));
        }}
      >
        {names.days.map((d) => <span key={d} className="ui-calendar-head">{d}</span>)}
        {days.map((d) => {
          const chosen = value ? sameDay(d, value) : false;
          return (
            <button
              type="button"
              key={d.getTime()}
              ref={sameDay(d, at) ? here : null}
              tabIndex={sameDay(d, at) ? 0 : -1}
              className={chosen ? "ui-day ui-day-on" : sameDay(d, today) ? "ui-day ui-day-today" : d.getMonth() !== month ? "ui-day ui-day-out" : "ui-day"}
              aria-label={`${d.getDate()} ${names.months[d.getMonth()] ?? ""} ${d.getFullYear()}`}
              aria-pressed={chosen}
              disabled={closed(d)}
              onClick={() => { setAt(d); onChange(d); }}
            >
              {d.getDate()}
            </button>
          );
        })}
      </div>
    </div>
  );
}

/** A field that opens a calendar. */
export function DatePicker({ value, onChange, label, placeholder = "Pick a date", format, least, most, names = ENGLISH }: CalendarProps & { label: string; placeholder?: string; format?: (day: Date) => string }) {
  const at = useRef<HTMLButtonElement>(null);
  const [from, setFrom] = useState<Area | null>(null);
  const close = () => { setFrom(null); at.current?.focus(); };
  const text = value ? (format ? format(value) : `${value.getDate()} ${(names.months[value.getMonth()] ?? "").slice(0, 3)} ${value.getFullYear()}`) : "";
  return (
    <>
      <button type="button" ref={at} className="ui-select" aria-label={text === "" ? label : `${label}: ${text}`} aria-expanded={from !== null} onClick={() => setFrom(areaOf(at))}>
        <span className="ui-select-end"><Icon d={DATE} /></span>
        <span className={text === "" ? "ui-select-text ui-soft" : "ui-select-text"}>{text === "" ? placeholder : text}</span>
      </button>
      {from && <Pop from={from} label={label} wide onClose={close}><div className="ui-pop-page"><Calendar value={value} onChange={(d) => { close(); onChange(d); }} least={least} most={most} names={names} /></div></Pop>}
    </>
  );
}

// ---- The window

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

// ---- Showing and hiding

/** Grows and shrinks to what is in it. */
function Fold({ open, children }: { open: boolean; children: ReactNode }) {
  const [there, setThere] = useState(open);
  const [moved, setMoved] = useState(false);
  useEffect(() => {
    if (open) { setThere(true); return; }
    setMoved(true);
    const timer = setTimeout(() => setThere(false), 180);
    return () => clearTimeout(timer);
  }, [open]);
  if (!open && !there) return null;
  return <div className={!open ? "ui-fold ui-fold-away" : moved ? "ui-fold" : "ui-fold ui-fold-still"}>{children}</div>;
}

/** Titles that open what is under them, one at a time unless `several`. */
export function Accordion({ items, start = -1, several = false }: { items: { title: string; body: ReactNode }[]; start?: number; several?: boolean }) {
  const [open, setOpen] = useState<number[]>(start < 0 ? [] : [start]);
  return (
    <div>
      {items.map((x, i) => {
        const on = open.includes(i);
        return (
          <div key={x.title} className="ui-accordion-part">
            <button type="button" className="ui-accordion-title" aria-expanded={on} onClick={() => setOpen(on ? open.filter((n) => n !== i) : several ? [...open, i] : [i])}>
              <span className="ui-accordion-text">{x.title}</span>
              <svg className={on ? "ui-turn ui-turned" : "ui-turn"} viewBox="0 0 16 16" width="16" height="16"><path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>
            </button>
            <Fold open={on}><div className="ui-accordion-body">{x.body}</div></Fold>
          </div>
        );
      })}
    </div>
  );
}

/** One title that shows and hides what is under it. */
export function Collapsible({ title, start = false, children }: { title: string; start?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(start);
  return (
    <div className="ui-collapsible">
      <button type="button" className="ui-plain ui-collapsible-title" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span className="ui-accordion-text">{title}</span>
        <Icon d={UP_DOWN} />
      </button>
      <Fold open={open}>{children}</Fold>
    </div>
  );
}

/** Pages in the same place, one at a time. */
export function Tabs({ tabs, start = 0 }: { tabs: { title: string; body: ReactNode }[]; start?: number }) {
  const [at, setAt] = useState(start);
  const button = useRef<HTMLButtonElement>(null);
  const byKeys = useRef(false);
  useEffect(() => { if (byKeys.current) button.current?.focus(); byKeys.current = false; }, [at]);
  return (
    <div className="ui-tabs">
      <div
        className="ui-tabs-top"
        role="tablist"
        onKeyDown={(e) => {
          const by = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0;
          if (by === 0) return;
          byKeys.current = true;
          setAt((at + by + tabs.length) % tabs.length);
        }}
      >
        {tabs.map((t, i) => (
          <button type="button" key={t.title} ref={i === at ? button : null} tabIndex={i === at ? 0 : -1} className={i === at ? "ui-tab ui-tab-on" : "ui-tab"} role="tab" aria-selected={i === at} onClick={() => setAt(i)}>{t.title}</button>
        ))}
      </div>
      <div role="tabpanel" aria-label={tabs[at]?.title ?? ""}>{tabs[at]?.body}</div>
    </div>
  );
}

/** Slides next to each other, one at a time. */
export function Carousel({ slides, label }: { slides: ReactNode[]; label: string }) {
  const [at, setAt] = useState(0);
  const go = (to: number) => setAt(within(to, 0, slides.length - 1));
  return (
    <div className="ui-carousel" role="region" aria-label={label} onKeyDown={(e) => { if (e.key === "ArrowLeft") go(at - 1); if (e.key === "ArrowRight") go(at + 1); }}>
      <button type="button" className="ui-outline ui-round" aria-label="Previous" disabled={at === 0} onClick={() => go(at - 1)}><Icon d={LEFT} /></button>
      <div className="ui-carousel-view">
        <div className="ui-carousel-track" style={{ left: `${-100 * at}%` }}>
          {slides.map((s, i) => <div key={i} className="ui-carousel-slide">{s}</div>)}
        </div>
      </div>
      <button type="button" className="ui-outline ui-round" aria-label="Next" disabled={at === slides.length - 1} onClick={() => go(at + 1)}><Icon d={RIGHT} /></button>
      <div className="ui-carousel-dots" aria-live="polite" aria-label={`${at + 1} / ${slides.length}`}>
        {slides.map((_, i) => <span key={i} className={i === at ? "ui-carousel-dot ui-carousel-here" : "ui-carousel-dot"} />)}
      </div>
    </div>
  );
}

/** Two parts with a line between them that can be moved. */
export function Resizable({ first, second, start = 50, least = 15, down = false }: { first: ReactNode; second: ReactNode; start?: number; least?: number; down?: boolean }) {
  const [part, setPart] = useState(start);
  const [held, setHeld] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const move = (x: number, y: number) => {
    const r = box.current?.getBoundingClientRect();
    if (r) setPart(within((down ? (y - r.top) / r.height : (x - r.left) / r.width) * 100, least, 100 - least));
  };
  return (
    <div className={down ? "ui-parts ui-parts-down" : "ui-parts"} ref={box}>
      <div className="ui-part" style={{ width: down ? "auto" : `${part}%`, height: down ? `${part}%` : "auto" }}>{first}</div>
      <div
        className={down ? "ui-parts-line ui-parts-line-down" : "ui-parts-line"}
        role="separator"
        tabIndex={0}
        aria-label="Resize"
        aria-valuenow={Math.round(part)}
        onMouseDown={(e) => { e.preventDefault(); setHeld(true); }}
        onKeyDown={(e) => {
          const by = e.key === "ArrowLeft" || e.key === "ArrowUp" ? -5 : e.key === "ArrowRight" || e.key === "ArrowDown" ? 5 : 0;
          if (by !== 0) { e.preventDefault(); setPart(within(part + by, least, 100 - least)); }
        }}
      >
        <div className="ui-parts-grip"><Icon d={down ? DOTS_DOWN : DOTS} /></div>
      </div>
      <div className="ui-part ui-part-rest">{second}</div>
      {held && <div className={down ? "ui-hold ui-hold-down" : "ui-hold ui-hold-across"} onMouseMove={(e) => move(e.clientX, e.clientY)} onMouseUp={() => setHeld(false)} />}
    </div>
  );
}

export type SidebarEntry = { value: string; label: string; icon?: ReactNode; group?: string; badge?: string };

/** The places of an app, down the side. `small` leaves only the icons. */
export function Sidebar({ items, value, onChange, head, foot, small = false }: { items: SidebarEntry[]; value: string; onChange: (value: string) => void; head?: ReactNode; foot?: ReactNode; small?: boolean }) {
  return (
    <nav className={small ? "ui-sidebar ui-sidebar-small" : "ui-sidebar"}>
      {head}
      <div className="ui-sidebar-rows">
        {items.map((x, i) => (
          <div key={x.value}>
            {!small && x.group !== undefined && x.group !== items[i - 1]?.group && <p className="ui-rows-title">{x.group}</p>}
            <button type="button" className={x.value === value ? "ui-sidebar-row ui-sidebar-here" : "ui-sidebar-row"} aria-label={x.label} aria-pressed={x.value === value} onClick={() => onChange(x.value)}>
              {x.icon}
              {!small && <span className="ui-entry-text">{x.label}</span>}
              {!small && x.badge !== undefined && <span className="ui-badge">{x.badge}</span>}
            </button>
          </div>
        ))}
      </div>
      {foot}
    </nav>
  );
}

// ---- Saying something

type Kind = "good" | "warn" | "bad";
export type Toast = { title: string; text?: string; kind?: Kind; action?: string; onAction?: () => void };

/** The sign of each kind, since there are no colors to tell them apart. */
function Mark({ kind }: { kind: Kind }) {
  return <span className="ui-mark"><Icon d={kind === "good" ? `${RING}M5.4 8.2l1.8 1.8 3.4-3.8` : kind === "warn" ? "M8 2.3l6.2 11H1.8zM8 6.6v3M8 11.4v.01" : `${RING}M8 4.9v3.6M8 10.9v.01`} /></span>;
}

const ToastContext = createContext<(toast: Toast) => void>(() => {});
/** Gives the function that shows a short message. Needs `<Toaster>` around the app. */
export function useToast(): (toast: Toast) => void {
  return useContext(ToastContext);
}

function ToastCard({ toast, onGone }: { toast: Toast; onGone: () => void }) {
  const [held, setHeld] = useState(false);
  const [away, setAway] = useState(false);
  useEffect(() => {
    if (held && !away) return;
    const timer = setTimeout(() => { if (away) onGone(); else setAway(true); }, away ? 160 : 5000);
    return () => clearTimeout(timer);
  }, [held, away]);
  return (
    <div className={away ? "ui-toast ui-toast-away" : "ui-toast"} role="status" onMouseEnter={() => setHeld(true)} onMouseLeave={() => setHeld(false)}>
      {toast.kind && <Mark kind={toast.kind} />}
      <div className="ui-toast-words">
        <p className="ui-toast-title">{toast.title}</p>
        {toast.text !== undefined && <p className="ui-soft">{toast.text}</p>}
      </div>
      {toast.action !== undefined && <button type="button" className="ui-small" onClick={() => { setAway(true); toast.onAction?.(); }}>{toast.action}</button>}
      <button type="button" className="ui-plain ui-toast-close" aria-label="Close" onClick={() => setAway(true)}><Icon d={CROSS} /></button>
    </div>
  );
}

/** Goes around the app, and shows the messages of `useToast` in the corner. */
export function Toaster({ children }: { children: ReactNode }) {
  const [shown, setShown] = useState<{ id: number; toast: Toast }[]>([]);
  const next = useRef(0);
  const add = (toast: Toast) => {
    next.current += 1;
    const id = next.current;
    setShown((old) => [...old.slice(-2), { id, toast }]);
  };
  return (
    <ToastContext.Provider value={add}>
      {children}
      <div className="ui-toasts" aria-live="polite">
        {shown.map((s) => <ToastCard key={s.id} toast={s.toast} onGone={() => setShown((old) => old.filter((x) => x.id !== s.id))} />)}
      </div>
    </ToastContext.Provider>
  );
}

/** Something people should know, in the page. */
export function Alert({ title, kind, icon, children }: { title: string; kind?: Kind; icon?: ReactNode; children?: ReactNode }) {
  return (
    <div className={kind === "good" ? "ui-alert ui-alert-good" : kind === "warn" ? "ui-alert ui-alert-warn" : kind === "bad" ? "ui-alert ui-alert-bad" : "ui-alert"} role="alert">
      {icon ? <span className="ui-mark">{icon}</span> : kind && <Mark kind={kind} />}
      <div className="ui-alert-words">
        <p className="ui-alert-title">{title}</p>
        {children && <div className="ui-alert-text">{children}</div>}
      </div>
    </div>
  );
}

/** How far something is, from 0 to 100. Without `value` it only says that something goes on. */
export function Progress({ value, label }: { value?: number; label: string }) {
  if (value === undefined) return <div className="ui-progress" role="progressbar" aria-label={label}><div className="ui-progress-part ui-progress-busy" /></div>;
  return <div className="ui-progress" role="progressbar" aria-label={label} aria-valuenow={value} aria-valuemin={0} aria-valuemax={100}><div className="ui-progress-part" style={{ width: `${within(value, 0, 100)}%` }} /></div>;
}

/** Turns while something goes on. */
export function Spinner({ label = "Loading" }: { label?: string }) {
  return <svg className="ui-spinner" viewBox="0 0 16 16" width="16" height="16" aria-label={label}><path d="M8 1.8a6.2 6.2 0 1 1-6.2 6.2" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" /></svg>;
}

/** Says that there is nothing here yet, and what to do about it. */
export function Empty({ title, icon, children }: { title: string; icon?: ReactNode; children?: ReactNode }) {
  return (
    <div className="ui-empty">
      {icon && <div className="ui-empty-icon">{icon}</div>}
      <h3>{title}</h3>
      {children}
    </div>
  );
}

/** A person as a round picture, or as the first letters of the name. */
export function Avatar({ name, children }: { name: string; children?: ReactNode }) {
  const letters = name.split(" ").filter((w) => w !== "").slice(0, 2).map((w) => w.slice(0, 1).toUpperCase()).join("");
  return <span className="ui-avatar" role="img" aria-label={name}>{children ? children : letters}</span>;
}

/** One line of a list: a picture, a name, a few words, and what can be done with it. */
export function Item({ title, text, icon, end, onClick }: { title: string; text?: string; icon?: ReactNode; end?: ReactNode; onClick?: () => void }) {
  const inside = (
    <>
      {icon}
      <span className="ui-item-words">
        <span className="ui-item-title">{title}</span>
        {text !== undefined && <span className="ui-item-text">{text}</span>}
      </span>
      {end}
    </>
  );
  return onClick ? <button type="button" className="ui-item ui-item-button" onClick={() => onClick?.()}>{inside}</button> : <div className="ui-item">{inside}</div>;
}

/** Keeps the same shape at every width, such as 16 / 9. */
export function AspectRatio({ ratio, children }: { ratio: number; children: ReactNode }) {
  return <div className="ui-ratio" style={{ aspectRatio: ratio }}>{children}</div>;
}

// ---- Finding the way

/** Where people are, and the way back. */
export function Breadcrumb({ items }: { items: { label: string; onSelect?: () => void }[] }) {
  return (
    <nav className="ui-breadcrumb" aria-label="Breadcrumb">
      {items.map((x, i) => (
        <span key={i} className="ui-breadcrumb-part">
          {i > 0 && <Icon d={RIGHT} />}
          {x.onSelect ? <button type="button" className="ui-breadcrumb-link" onClick={() => x.onSelect?.()}>{x.label}</button> : <span className={i === items.length - 1 ? "ui-breadcrumb-here" : ""}>{x.label}</span>}
        </span>
      ))}
    </nav>
  );
}

/** Page numbers. The first page is 1. */
export function Pagination({ page, pages, onChange, previous = "Previous", next = "Next" }: { page: number; pages: number; onChange: (page: number) => void; previous?: string; next?: string }) {
  const near = Array.from({ length: pages }, (_, i) => i + 1).filter((n) => n === 1 || n === pages || Math.abs(n - page) <= 1);
  return (
    <nav className="ui-pagination" aria-label="Pages">
      <button type="button" className="ui-plain" disabled={page <= 1} onClick={() => onChange(page - 1)}><Icon d={LEFT} />{previous}</button>
      {near.map((n, i) => (
        <span key={n} className="ui-pagination-part">
          {i > 0 && n - (near[i - 1] ?? 0) > 1 && <span className="ui-pagination-gap">…</span>}
          <button type="button" className={n === page ? "ui-outline ui-square" : "ui-plain ui-square"} aria-label={`Page ${n}`} aria-pressed={n === page} onClick={() => onChange(n)}>{n}</button>
        </span>
      ))}
      <button type="button" className="ui-plain" disabled={page >= pages} onClick={() => onChange(page + 1)}>{next}<Icon d={RIGHT} /></button>
    </nav>
  );
}

export type Column = { title: string; grow?: number; end?: boolean; number?: boolean };

/** Rows and columns. `grow` makes a column wider than the others. */
export function Table({ columns, rows, foot }: { columns: Column[]; rows: ReactNode[][]; foot?: ReactNode[] }) {
  return (
    <div className="ui-table" role="table">
      <div className="ui-tr ui-tr-head" role="row">
        {columns.map((c, i) => <div key={i} className={c.end ? "ui-td ui-td-end" : "ui-td"} role="columnheader" style={{ flexGrow: c.grow ?? 1 }}>{c.title}</div>)}
      </div>
      {rows.map((r, n) => (
        <div key={n} className="ui-tr" role="row">
          {r.map((x, i) => <div key={i} className={columns[i]?.end ? "ui-td ui-td-end" : "ui-td"} role="cell" style={{ flexGrow: columns[i]?.grow ?? 1 }}>{x}</div>)}
        </div>
      ))}
      {foot && (
        <div className="ui-tr ui-tr-foot" role="row">
          {foot.map((x, i) => <div key={i} className={columns[i]?.end ? "ui-td ui-td-end" : "ui-td"} role="cell" style={{ flexGrow: columns[i]?.grow ?? 1 }}>{x}</div>)}
        </div>
      )}
    </div>
  );
}

/** A table that sorts, searches and has pages. `number` sorts a column by size. */
export function DataTable({ columns, rows, size = 8, search, empty = "Nothing found", previous, next, onSelect }: { columns: Column[]; rows: string[][]; size?: number; search?: string; empty?: string; previous?: string; next?: string; onSelect?: (row: number) => void }) {
  const [text, setText] = useState("");
  const [by, setBy] = useState(-1);
  const [down, setDown] = useState(false);
  const [page, setPage] = useState(1);
  const cell = (row: number, i: number) => rows[row]?.[i] ?? "";
  const found = rows.map((_, i) => i).filter((i) => clean((rows[i] ?? []).join(" ")).includes(clean(text)));
  const sorted = by < 0 ? found : [...found].sort((a, b) => {
    const x = cell(a, by);
    const y = cell(b, by);
    const order = columns[by]?.number ? Number(x) - Number(y) : x < y ? -1 : x > y ? 1 : 0;
    return down ? -order : order;
  });
  const pages = Math.max(1, Math.ceil(sorted.length / size));
  const at = Math.min(page, pages);
  return (
    <div className="ui-data">
      {search !== undefined && <input className="ui-data-search" value={text} placeholder={search} aria-label={search} onChange={(e) => { setText(e.target.value); setPage(1); }} />}
      <div className="ui-table" role="table">
        <div className="ui-tr ui-tr-head" role="row">
          {columns.map((c, i) => (
            <div key={i} className={c.end ? "ui-td ui-td-end" : "ui-td"} role="columnheader" style={{ flexGrow: c.grow ?? 1 }}>
              <button type="button" className="ui-sort" onClick={() => { setDown(by === i && !down); setBy(i); }}>{c.title}<span className={by === i ? "ui-sort-on" : "ui-sort-off"}><Icon d={by !== i ? UP_DOWN : down ? DOWN : "M4 10l4-4 4 4"} /></span></button>
            </div>
          ))}
        </div>
        {sorted.length === 0 && <p className="ui-finder-empty">{empty}</p>}
        {sorted.slice((at - 1) * size, at * size).map((n) => (
          <div key={n} className={onSelect ? "ui-tr ui-tr-button" : "ui-tr"} role="row" onClick={() => onSelect?.(n)}>
            {columns.map((c, i) => <div key={i} className={c.end ? "ui-td ui-td-end" : "ui-td"} role="cell" style={{ flexGrow: c.grow ?? 1 }}>{cell(n, i)}</div>)}
          </div>
        ))}
      </div>
      {pages > 1 && <Pagination page={at} pages={pages} previous={previous} next={next} onChange={setPage} />}
    </div>
  );
}

// ---- Charts

export type Series = { name: string; values: number[] };
export type Part = { name: string; value: number };

const COLORS = ["ui-chart-1", "ui-chart-2", "ui-chart-3", "ui-chart-4", "ui-chart-5"];
/** The same from dark to light, for parts that go around in a circle. */
const RAMP = ["ui-chart-1", "ui-chart-5", "ui-chart-2", "ui-chart-3", "ui-chart-4"];

/** 12345.6 as 12,345.6 */
function commas(v: number): string {
  const [whole = "", rest = ""] = `${Math.round(Math.abs(v) * 100) / 100}`.split(".");
  const spaced = whole.split("").map((c, i) => (i > 0 && (whole.length - i) % 3 === 0 ? `,${c}` : c)).join("");
  return `${v < 0 ? "-" : ""}${spaced}${rest === "" ? "" : `.${rest}`}`;
}

/** Moves from the old numbers to the new ones, and from 0 at the start. */
function useGrow(to: number[]): number[] {
  const [now, setNow] = useState<number[]>([]);
  const timer = useRef(0);
  const goal = to.join(" ");
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) { setNow(to); return; }
    const from = to.map((_, i) => now[i] ?? 0);
    const began = Date.now();
    timer.current = setInterval(() => {
      const t = Math.min(1, (Date.now() - began) / 800);
      const eased = 1 - Math.pow(1 - t, 4);
      setNow(to.map((v, i) => (from[i] ?? 0) + (v - (from[i] ?? 0)) * eased));
      if (t === 1) clearInterval(timer.current);
    }, 16);
    return () => clearInterval(timer.current);
  }, [goal]);
  return to.map((_, i) => now[i] ?? 0);
}

type Scale = { low: number; high: number; lines: number[] };

/** Round numbers from the lowest to the highest, with 0 always among them. */
function scaleOf(all: number[]): Scale {
  const least = all.reduce((a, b) => Math.min(a, b), 0);
  const most = all.reduce((a, b) => Math.max(a, b), 0);
  const raw = (most - least || 1) / 4;
  const size = Math.pow(10, Math.floor(Math.log10(raw)));
  const by = ([1, 2, 2.5, 5, 10].find((n) => n * size >= raw * 0.999) ?? 10) * size;
  const low = Math.floor(least / by) * by;
  const count = Math.max(1, Math.ceil((most - low) / by));
  return { low, high: low + count * by, lines: Array.from({ length: count + 1 }, (_, i) => low + (count - i) * by) };
}

const height = (s: Scale, v: number) => ((s.high - v) / (s.high - s.low)) * 100;

/** A smooth line through points that never goes above or below them. */
function curve(x: number[], y: number[], back: boolean): string {
  const last = x.length - 1;
  const px = (i: number) => x[i] ?? 0;
  const py = (i: number) => y[i] ?? 0;
  const rise = (i: number) => (i < 0 || i >= last ? 0 : (py(i + 1) - py(i)) / (px(i + 1) - px(i)));
  const lean = (i: number) => {
    const a = rise(i - 1);
    const b = rise(i);
    return i === 0 || i === last || a * b <= 0 ? 0 : (2 * a * b) / (a + b);
  };
  const first = back ? last : 0;
  let out = `${back ? "L" : "M"}${px(first).toFixed(2)} ${py(first).toFixed(2)}`;
  for (let n = 0; n < last; n++) {
    const a = back ? last - n : n;
    const b = back ? a - 1 : a + 1;
    const third = (px(b) - px(a)) / 3;
    out += `C${(px(a) + third).toFixed(2)} ${(py(a) + lean(a) * third).toFixed(2)} ${(px(b) - third).toFixed(2)} ${(py(b) - lean(b) * third).toFixed(2)} ${px(b).toFixed(2)} ${py(b).toFixed(2)}`;
  }
  return out;
}

function Legend({ names }: { names: string[] }) {
  return (
    <div className="ui-legend">
      {names.map((n, i) => <span key={n} className="ui-legend-part"><span className={`ui-legend-mark ui-chart-fill ${COLORS[i] ?? "ui-chart-more"}`} />{n}</span>)}
    </div>
  );
}

type Write = (value: number) => string;
type FrameProps = { label: string; labels: string[]; series: Series[]; scale: Scale; edge: boolean; tall: number; format: Write; children: ReactNode };

/** The lines, the names and the box with the numbers around a chart with two sides. */
function Frame({ label, labels, series, scale, edge, tall, format, children }: FrameProps) {
  const [at, setAt] = useState(-1);
  const count = labels.length;
  const wide = edge ? 100 / Math.max(1, count - 1) : 100 / Math.max(1, count);
  const left = (i: number) => (edge ? (i - 0.5) * wide : i * wide);
  const every = Math.ceil(count / 12);
  const said = labels.map((l, i) => `${l}: ${series.map((s) => `${s.name} ${format(s.values[i] ?? 0)}`).join(", ")}`).join(". ");
  return (
    <div
      className="ui-chart"
      role="img"
      aria-label={`${label}. ${said}`}
      tabIndex={0}
      onMouseLeave={() => setAt(-1)}
      onBlur={() => setAt(-1)}
      onKeyDown={(e) => {
        const by = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0;
        if (by !== 0) { e.preventDefault(); setAt(within(at + by, 0, count - 1)); }
      }}
    >
      <div className="ui-chart-box" style={{ height: tall }}>
        <div className="ui-chart-side">{scale.lines.map((v) => <span key={v} className="ui-chart-value">{format(v)}</span>)}</div>
        <div className="ui-chart-page">
          <div className="ui-chart-lines">{scale.lines.map((v) => <div key={v} className={v === 0 ? "ui-chart-line ui-chart-zero" : "ui-chart-line"} />)}</div>
          {at >= 0 && !edge && <div className="ui-chart-band" style={{ left: `${left(at)}%`, width: `${wide}%` }} />}
          {at >= 0 && edge && <div className="ui-chart-hair" style={{ left: `${at * wide}%` }} />}
          {children}
          {at >= 0 && edge && series.map((s, i) => <span key={s.name} className={`ui-chart-dot ui-chart-fill ${COLORS[i] ?? "ui-chart-more"}`} style={{ left: `${at * wide}%`, top: `${height(scale, s.values[at] ?? 0)}%` }} />)}
          {labels.map((l, i) => <div key={i} className="ui-chart-touch" style={{ left: `${left(i)}%`, width: `${wide}%` }} onMouseEnter={() => setAt(i)} />)}
          {at >= 0 && (
            <div className="ui-chart-tip" style={{ left: at < count / 2 ? `${left(at) + wide}%` : "auto", right: at < count / 2 ? "auto" : `${100 - left(at)}%` }}>
              <p className="ui-chart-tip-name">{labels[at] ?? ""}</p>
              {series.map((s, i) => <p key={s.name} className="ui-chart-tip-row"><span className={`ui-legend-mark ui-chart-fill ${COLORS[i] ?? "ui-chart-more"}`} /><span className="ui-chart-tip-text">{s.name}</span><b>{format(s.values[at] ?? 0)}</b></p>)}
            </div>
          )}
          <div className="ui-chart-names">{labels.map((l, i) => <span key={i} className="ui-chart-name" style={{ left: `${left(i)}%`, width: `${wide}%` }}><span className="ui-chart-name-text">{i % every === 0 ? l : ""}</span></span>)}</div>
        </div>
      </div>
      {series.length > 1 && <Legend names={series.map((s) => s.name)} />}
    </div>
  );
}

type ChartProps = { label: string; labels: string[]; series: Series[]; height?: number; format?: Write };

/** Every series on top of the ones before it. */
function pile(series: Series[], count: number): Series[] {
  return series.map((s, n) => ({ name: s.name, values: Array.from({ length: count }, (_, i) => series.slice(0, n + 1).reduce((sum, x) => sum + (x.values[i] ?? 0), 0)) }));
}

/** Bars that stand, next to or on top of each other, or lie down with `across`. */
export function BarChart({ label, labels, series, height: tall = 220, format = commas, stacked = false, across = false, numbers = false }: ChartProps & { stacked?: boolean; across?: boolean; numbers?: boolean }) {
  const count = labels.length;
  const now = useGrow(series.flatMap((s) => labels.map((_, i) => s.values[i] ?? 0)));
  const value = (n: number, i: number) => now[n * count + i] ?? 0;
  if (across) {
    const most = Math.max(1e-9, series.reduce((a, s) => s.values.reduce((x, y) => Math.max(x, y), a), 0));
    return (
      <div className="ui-chart" role="img" aria-label={`${label}. ${labels.map((l, i) => `${l}: ${series.map((s) => `${s.name} ${format(s.values[i] ?? 0)}`).join(", ")}`).join(". ")}`}>
        <div className="ui-across">
          {labels.map((l, i) => (
            <div key={i} className="ui-across-row">
              <span className="ui-across-name">{l}</span>
              <div className="ui-across-bars">
                {series.map((s, n) => (
                  <div key={s.name} className="ui-across-line">
                    <div className="ui-across-room"><div className={`ui-across-bar ui-chart-fill ${COLORS[n] ?? "ui-chart-more"}`} style={{ width: `${(Math.max(0, value(n, i)) / most) * 100}%` }} /></div>
                    <span className="ui-across-value">{format(s.values[i] ?? 0)}</span>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
        {series.length > 1 && <Legend names={series.map((s) => s.name)} />}
      </div>
    );
  }
  const scale = scaleOf((stacked ? pile(series, count) : series).flatMap((s) => s.values));
  const zero = height(scale, 0);
  return (
    <Frame label={label} labels={labels} series={series} scale={scale} edge={false} tall={tall} format={format}>
      {labels.map((_, i) => (
        <div key={i} className="ui-bars" style={{ left: `${((i + 0.12) * 100) / count}%`, width: `${76 / count}%` }}>
          {stacked ? (
            <div className="ui-bar-room">
              {series.map((s, n) => {
                const under = series.slice(0, n).reduce((sum, _, k) => sum + value(k, i), 0);
                return <div key={s.name} className={`ui-bar-fill ui-chart-fill ${n === series.length - 1 ? "ui-bar-up" : "ui-bar-between"} ${COLORS[n] ?? "ui-chart-more"}`} style={{ top: `${height(scale, under + value(n, i))}%`, height: `${zero - height(scale, value(n, i))}%` }} />;
              })}
            </div>
          ) : series.map((s, n) => {
            const v = value(n, i);
            const top = height(scale, Math.max(0, v));
            return (
              <div key={s.name} className="ui-bar-room">
                <div className={`ui-bar-fill ui-chart-fill ${v < 0 ? "ui-bar-down" : "ui-bar-up"} ${COLORS[n] ?? "ui-chart-more"}`} style={{ top: `${top}%`, height: `${height(scale, Math.min(0, v)) - top}%` }} />
                {numbers && <span className="ui-bar-number" style={{ bottom: `${100 - top}%` }}>{format(s.values[i] ?? 0)}</span>}
              </div>
            );
          })}
        </div>
      ))}
    </Frame>
  );
}

function Lines({ label, labels, series, tall, format, filled, stacked, straight }: { label: string; labels: string[]; series: Series[]; tall: number; format: Write; filled: boolean; stacked: boolean; straight: boolean }) {
  const count = labels.length;
  const tops = stacked ? pile(series, count) : series;
  const now = useGrow(tops.flatMap((s) => labels.map((_, i) => s.values[i] ?? 0)));
  const scale = scaleOf(tops.flatMap((s) => s.values));
  const x = labels.map((_, i) => (count > 1 ? (i * 100) / (count - 1) : 0));
  const y = (n: number) => labels.map((_, i) => height(scale, n < 0 ? 0 : now[n * count + i] ?? 0));
  const line = (n: number, back: boolean) => {
    const at = y(n);
    if (!straight) return curve(x, at, back);
    const points = x.map((v, i) => `${v.toFixed(2)} ${(at[i] ?? 0).toFixed(2)}`);
    return `${back ? "L" : "M"}${(back ? points.toReversed() : points).join("L")}`;
  };
  return (
    <Frame label={label} labels={labels} series={series} scale={scale} edge tall={tall} format={format}>
      {filled && series.map((s, n) => (
        <svg key={s.name} className={`ui-chart-draw ${COLORS[n] ?? "ui-chart-more"}`} viewBox="0 0 100 100" preserveAspectRatio="none">
          <path d={`${line(n, false)}${line(stacked ? n - 1 : -1, true)}Z`} fill="currentColor" fillOpacity="0.16" />
        </svg>
      ))}
      {series.map((s, n) => (
        <svg key={s.name} className={`ui-chart-draw ${COLORS[n] ?? "ui-chart-more"}`} viewBox="0 0 100 100" preserveAspectRatio="none">
          <path d={line(n, false)} fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round" strokeLinecap="round" vectorEffect="non-scaling-stroke" />
        </svg>
      ))}
    </Frame>
  );
}

/** Lines, for how something changes over time. */
export function LineChart({ label, labels, series, height: tall = 220, format = commas, straight = false }: ChartProps & { straight?: boolean }) {
  return <Lines label={label} labels={labels} series={series} tall={tall} format={format} filled={false} stacked={false} straight={straight} />;
}

/** Lines with the space under them filled, also on top of each other. */
export function AreaChart({ label, labels, series, height: tall = 220, format = commas, stacked = false, straight = false }: ChartProps & { stacked?: boolean; straight?: boolean }) {
  return <Lines label={label} labels={labels} series={series} tall={tall} format={format} filled stacked={stacked} straight={straight} />;
}

/** A point on a circle around 50, 50. `turn` goes from 0 at the top to 1. */
function around(turn: number, far: number): string {
  const a = turn * 2 * Math.PI;
  return `${(50 + far * Math.sin(a)).toFixed(3)} ${(50 - far * Math.cos(a)).toFixed(3)}`;
}

/** Part of a circle, in two halves so that a whole one can be drawn too. */
function bow(from: number, to: number, far: number): string {
  const way = to >= from ? 1 : 0;
  return `A${far} ${far} 0 0 ${way} ${around((from + to) / 2, far)}A${far} ${far} 0 0 ${way} ${around(to, far)}`;
}

/** The parts of a whole. `hole` is how much of the middle is empty, from 0 to 1. */
export function PieChart({ label, parts, size = 200, hole = 0.62, title, text, format = commas }: { label: string; parts: Part[]; size?: number; hole?: number; title?: string; text?: string; format?: Write }) {
  const [at, setAt] = useState(-1);
  const box = useRef<HTMLDivElement>(null);
  const now = useGrow(parts.map((p) => Math.max(0, p.value)));
  const all = parts.reduce((sum, p) => sum + Math.max(0, p.value), 0) || 1;
  const start = (i: number) => now.slice(0, i).reduce((sum, v) => sum + v, 0) / all;
  const gap = parts.length > 1 ? 0.004 : 0;
  const slice = (i: number) => {
    const from = start(i) + gap;
    const far = i === at ? 49 : 46;
    const to = Math.max(from, start(i + 1) - gap);
    if (hole <= 0) return `M50 50L${around(from, far)}${bow(from, to, far)}Z`;
    return `M${around(from, far)}${bow(from, to, far)}L${around(to, 46 * hole)}${bow(to, from, 46 * hole)}Z`;
  };
  const look = (x: number, y: number) => {
    const r = box.current?.getBoundingClientRect();
    if (!r) return;
    const dx = (x - r.left) / r.width - 0.5;
    const dy = (y - r.top) / r.height - 0.5;
    const far = Math.sqrt(dx * dx + dy * dy) * 2;
    const turn = (Math.atan2(dx, -dy) / (2 * Math.PI) + 1) % 1;
    setAt(far > 1 || far < hole * 0.92 ? -1 : parts.findIndex((_, i) => turn >= start(i) && turn < start(i + 1)));
  };
  const chosen = parts[at];
  return (
    <div className="ui-pie" role="img" aria-label={`${label}. ${parts.map((p) => `${p.name} ${format(p.value)}`).join(", ")}`}>
      <div className="ui-pie-box" ref={box} style={{ width: size, height: size }} onMouseMove={(e) => look(e.clientX, e.clientY)} onMouseLeave={() => setAt(-1)}>
        {parts.map((p, i) => <svg key={p.name} className={`ui-chart-draw ${RAMP[i] ?? "ui-chart-more"}`} viewBox="0 0 100 100"><path d={slice(i)} fill="currentColor" /></svg>)}
        {hole > 0 && (chosen !== undefined || title !== undefined) && (
          <div className="ui-pie-middle">
            <span className="ui-pie-title">{chosen ? format(chosen.value) : title}</span>
            <span className="ui-pie-text">{chosen ? chosen.name : text}</span>
          </div>
        )}
      </div>
      <div className="ui-pie-list">
        {parts.map((p, i) => <div key={p.name} className={i === at ? "ui-pie-row ui-pie-row-on" : "ui-pie-row"} onMouseEnter={() => setAt(i)} onMouseLeave={() => setAt(-1)}><span className={`ui-legend-mark ui-chart-fill ${RAMP[i] ?? "ui-chart-more"}`} /><span className="ui-pie-name">{p.name}</span><b>{format(p.value)}</b></div>)}
      </div>
    </div>
  );
}

/** Several things compared on the same sides, around a middle. */
export function RadarChart({ label, labels, series, size = 260, format = commas }: { label: string; labels: string[]; series: Series[]; size?: number; format?: Write }) {
  const [at, setAt] = useState(-1);
  const count = labels.length;
  const now = useGrow(series.flatMap((s) => labels.map((_, i) => s.values[i] ?? 0)));
  const most = scaleOf(series.flatMap((s) => s.values)).high;
  const web = (far: (i: number) => number) => `M${labels.map((_, i) => around(i / count, far(i))).join("L")}Z`;
  // Names go outwards from the corners, so that long ones do not cover the web.
  const spot = (i: number) => around(i / count, 45).split(" ").map((v) => Number(v));
  const side = (i: number) => { const x = spot(i)[0] ?? 0; return x > 55 ? "ui-radar-right" : x < 45 ? "ui-radar-left" : ""; };
  return (
    <div className="ui-chart" role="img" aria-label={`${label}. ${labels.map((l, i) => `${l}: ${series.map((s) => `${s.name} ${format(s.values[i] ?? 0)}`).join(", ")}`).join(". ")}`}>
      <div className="ui-radar" style={{ width: size, height: size }} onMouseLeave={() => setAt(-1)}>
        <svg className="ui-chart-draw ui-radar-web" viewBox="0 0 100 100">
          <path d={[0.25, 0.5, 0.75, 1].map((k) => web(() => 39 * k)).join("")} fill="none" stroke="currentColor" strokeWidth="0.4" />
          <path d={labels.map((_, i) => `M50 50L${around(i / count, 39)}`).join("")} fill="none" stroke="currentColor" strokeWidth="0.4" />
        </svg>
        {series.map((s, n) => (
          <svg key={s.name} className={`ui-chart-draw ${COLORS[n] ?? "ui-chart-more"}`} viewBox="0 0 100 100">
            <path d={web((i) => (Math.max(0, now[n * count + i] ?? 0) / most) * 39)} fill="currentColor" fillOpacity="0.16" stroke="currentColor" strokeWidth="0.8" strokeLinejoin="round" />
          </svg>
        ))}
        {labels.map((l, i) => (
          <span key={l} className={`ui-radar-name ${side(i)} ${i === at ? "ui-radar-here" : ""}`} style={{ left: `${(spot(i)[0] ?? 0) - (side(i) === "" ? 15 : side(i) === "ui-radar-left" ? 27 : 3)}%`, top: `${(spot(i)[1] ?? 0) - 5}%` }} onMouseEnter={() => setAt(i)}>{l}</span>
        ))}
        {at >= 0 && (
          <div className="ui-chart-tip ui-radar-tip">
            <p className="ui-chart-tip-name">{labels[at] ?? ""}</p>
            {series.map((s, i) => <p key={s.name} className="ui-chart-tip-row"><span className={`ui-legend-mark ui-chart-fill ${COLORS[i] ?? "ui-chart-more"}`} /><span className="ui-chart-tip-text">{s.name}</span><b>{format(s.values[at] ?? 0)}</b></p>)}
          </div>
        )}
      </div>
      {series.length > 1 && <Legend names={series.map((s) => s.name)} />}
    </div>
  );
}

/** Rings that fill up, each on its own. */
export function RadialChart({ label, parts, most, size = 200, title, text, format = commas }: { label: string; parts: Part[]; most: number; size?: number; title?: string; text?: string; format?: Write }) {
  const now = useGrow(parts.map((p) => within(p.value, 0, most)));
  const far = (i: number) => 45 - i * 9;
  return (
    <div className="ui-pie" role="img" aria-label={`${label}. ${parts.map((p) => `${p.name} ${format(p.value)}`).join(", ")}`}>
      <div className="ui-pie-box" style={{ width: size, height: size }}>
        {parts.map((p, i) => (
          <svg key={p.name} className={`ui-chart-draw ${COLORS[i] ?? "ui-chart-more"}`} viewBox="0 0 100 100">
            <path d={`M${around(0, far(i))}${bow(0, 1, far(i))}`} fill="none" stroke="currentColor" strokeOpacity="0.14" strokeWidth="6" />
            <path d={`M${around(0, far(i))}${bow(0, Math.max(0.0001, (now[i] ?? 0) / most), far(i))}`} fill="none" stroke="currentColor" strokeWidth="6" strokeLinecap="round" />
          </svg>
        ))}
        {title !== undefined && (
          <div className="ui-pie-middle">
            <span className="ui-pie-title">{title}</span>
            <span className="ui-pie-text">{text}</span>
          </div>
        )}
      </div>
      <div className="ui-pie-list">
        {parts.map((p, i) => <div key={p.name} className="ui-pie-row"><span className={`ui-legend-mark ui-chart-fill ${COLORS[i] ?? "ui-chart-more"}`} /><span className="ui-pie-name">{p.name}</span><b>{format(p.value)}</b></div>)}
      </div>
    </div>
  );
}
