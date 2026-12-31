// What Recur offers, for editors such as VS Code. `recur check` has the last word.
// Made by `recur new`. It is not part of the program.

declare module "recur" {
  export type ReactNode = JSX.Element | string | number | boolean | null | undefined | ReactNode[];
  export type ReactElement = JSX.Element;

  export function useState<T>(first: T | (() => T)): [T, (next: T | ((old: T) => T)) => void];
  export function useEffect(run: () => void | (() => void), deps?: readonly unknown[]): void;
  export function useMemo<T>(compute: () => T, deps: readonly unknown[]): T;
  export function useCallback<T extends (...args: any[]) => any>(fn: T, deps: readonly unknown[]): T;
  export function useReducer<S, A>(reducer: (state: S, action: A) => S, initialState: S): [S, (action: A) => void];
  export function useReducer<S, A, I>(reducer: (state: S, action: A) => S, initialArg: I, init: (arg: I) => S): [S, (action: A) => void];
  export interface MutableRefObject<T> { current: T }
  export interface RefObject<T> { readonly current: T | null }
  export type Ref<T> = RefObject<T> | null | undefined;
  export function useRef<T>(first: T): MutableRefObject<T>;
  export function useRef<T extends HTMLElement>(first: null): RefObject<T>;
  export function useWindow(): { maximized: boolean; focused: boolean };
  /** Parses JSON text into `T`, or returns `null` if the text is invalid or has the wrong shape. */
  export function parseJson<T>(text: string): T | null;
  export interface Context<T> {
    (props: { value: T; children?: ReactNode }): JSX.Element;
    Provider: (props: { value: T; children?: ReactNode }) => JSX.Element;
  }
  export function createContext<T>(defaultValue: T): Context<T>;
  export function useContext<T>(context: Context<T>): T;

  /** Only makes the rows near the screen. Every row needs a `key`. */
  export function VirtualList<T>(props: JSX.Common<HTMLDivElement> & { items: readonly T[]; children: (item: T, index: number) => ReactNode }): JSX.Element;

  // Events
  interface AnyEvent { preventDefault(): void; stopPropagation(): void }
  export interface MouseEvent<T = HTMLElement> extends AnyEvent {
    clientX: number;
    clientY: number;
    button: number;
    shiftKey: boolean;
    ctrlKey: boolean;
    altKey: boolean;
    metaKey: boolean;
  }
  export interface FormEvent<T = HTMLElement> extends AnyEvent {}
  export interface ChangeEvent<T = HTMLInputElement> extends AnyEvent { target: { value: string; checked: boolean }; currentTarget: { value: string; checked: boolean } }
  export interface FocusEvent<T = HTMLElement> extends AnyEvent { target: { value: string }; currentTarget: { value: string } }
  export interface KeyboardEvent<T = HTMLElement> extends AnyEvent {
    key: string;
    shiftKey: boolean;
    ctrlKey: boolean;
    altKey: boolean;
    metaKey: boolean;
    repeat: boolean;
    target: { value: string };
    currentTarget: { value: string };
  }
  interface ScrollTarget {
    scrollTop: number;
    scrollLeft: number;
    scrollHeight: number;
    scrollWidth: number;
    clientHeight: number;
    clientWidth: number;
  }
  export interface UIEvent<T = HTMLElement> extends AnyEvent {
    target: ScrollTarget;
    currentTarget: ScrollTarget;
  }

  // Everything that takes a while gives a Promise, or a Task if it is given onDone or onError.
  export interface Task { cancel(): void }
  export const noTask: Task;
  export interface CommandError { code: string; message: string; status: number; body: string }
  type Fails = { onError: (e: CommandError) => void };
  type Ends<A extends unknown[]> = { onDone: (...a: A) => void; onError?: (e: CommandError) => void } | (Fails & { onDone?: (...a: A) => void });

  // Files of the app
  export interface FileInfo { recovered: boolean; readOnly: boolean }
  export function loadData<T>(name: string): Promise<T>;
  export function loadData<T>(name: string, then: Ends<[data: T, file: FileInfo]>): Task;
  export function saveData<T>(name: string, data: T): Promise<void>;
  export function saveData<T>(name: string, data: T, then: Ends<[]>): Task;
  export function readText(name: string): Promise<string>;
  export function readText(name: string, then: Ends<[text: string, file: FileInfo]>): Task;
  export function writeText(name: string, text: string): Promise<void>;
  export function writeText(name: string, text: string, then: Ends<[]>): Task;
  export function deleteFile(name: string): Promise<void>;
  export function deleteFile(name: string, then: Ends<[]>): Task;
  export function listFiles(): Promise<string[]>;
  export function listFiles(then: Ends<[names: string[]]>): Task;

  // Files that somebody chooses
  export interface PickedFile { readonly name: string }
  export const noFile: PickedFile;
  export interface OpenedFile { file: PickedFile; text: string }
  export function openFile(options: { types?: string[] } & Ends<[file: PickedFile, text: string]>): Task;
  export function openFile(options?: { types?: string[] }): Promise<OpenedFile>;
  export function openFiles(options: { types?: string[] } & Ends<[files: OpenedFile[]]>): Task;
  export function openFiles(options?: { types?: string[] }): Promise<OpenedFile[]>;
  export interface PickedFolder { readonly name: string }
  export const noFolder: PickedFolder;
  export function openFolder(then: Ends<[folder: PickedFolder]>): Task;
  export function openFolder(): Promise<PickedFolder>;
  export function listFolder(folder: PickedFolder, then: Ends<[names: string[]]>): Task;
  export function listFolder(folder: PickedFolder): Promise<string[]>;
  export function readFolderFile(folder: PickedFolder, name: string, then: Ends<[file: PickedFile, text: string]>): Task;
  export function readFolderFile(folder: PickedFolder, name: string): Promise<OpenedFile>;
  export function saveFile(file: PickedFile, text: string, options: { overwrite?: boolean } & Ends<[]>): Task;
  export function saveFile(file: PickedFile, text: string, options?: { overwrite?: boolean }): Promise<void>;
  export function saveFileAs(name: string, text: string, options: { types?: string[] } & Ends<[file: PickedFile]>): Task;
  export function saveFileAs(name: string, text: string, options?: { types?: string[] }): Promise<PickedFile>;

  // Pictures
  export interface PickedImage { src: string; name: string; width: number; height: number }
  export function openImage(): Promise<PickedImage>;
  export function openImage(then: Ends<[image: PickedImage]>): Task;
  export function keepImage(src: string, name: string): Promise<string>;
  export function keepImage(src: string, name: string, then: Ends<[src: string]>): Task;

  // Clipboard and links
  export function readClipboard(): Promise<string>;
  export function readClipboard(then: Ends<[text: string]>): Task;
  export function writeClipboard(text: string): Promise<void>;
  export function writeClipboard(text: string, then: Ends<[]>): Task;
  export function openUrl(url: string): Promise<void>;
  export function openUrl(url: string, then: Ends<[]>): Task;

  // The internet
  export interface Header { name: string; value: string }
  export interface Reply { status: number; url: string; headers: Header[]; header(name: string): string | undefined }
  type Asks = { method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE"; json?: unknown; text?: string; headers?: Record<string, string>; timeout?: number };
  type Answers<T> = { onDone: (data: T, reply: Reply) => void; onError?: (e: CommandError, status: number) => void } | { onDone?: (data: T, reply: Reply) => void; onError: (e: CommandError, status: number) => void };
  export function fetchJson<T>(url: string, options: Asks & Answers<T>): Task;
  export function fetchJson<T>(url: string, options?: Asks): Promise<T>;
  export function fetchText(url: string, options: Asks & Answers<string>): Task;
  export function fetchText(url: string, options?: Asks): Promise<string>;

  // Rust code of the app
  export interface Command<I, O, E> { readonly "~types": [I, O, E] }
  export function command<I, O, E = never>(name: string): Command<I, O, E>;
  export function startTask<I, O, E>(command: Command<I, O, E>, input: I, then: Ends<[result: O]> & { onEvent?: (e: E) => void }): Task;
  export function startTask<I, O, E>(command: Command<I, O, E>, input: I, then?: { onEvent?: (e: E) => void }): Promise<O>;

  // The window and the app
  export function showMenu(items: ("line" | { label: string; onSelect: () => void; disabled?: boolean })[]): void;
  export function minimizeWindow(): void;
  export function maximizeWindow(): void;
  export function closeWindow(): void;
  export function setTheme(theme: "light" | "dark" | "system" | (string & {})): void;
  export interface Update { available: boolean; version: string; notes: string; size: number }
  export const appVersion: string;
  export function checkUpdate(): Promise<Update>;
  export function checkUpdate(then: Ends<[update: Update]>): Task;
  export function installUpdate(options?: Partial<Fails> & { onProgress?: (part: number) => void }): Task;
}

declare namespace JSX {
  interface Element { readonly "~element": true }
  type ElementType = string | ((props: any) => import("recur").ReactNode);
  interface ElementChildrenAttribute { children: {} }
  interface IntrinsicAttributes { key?: string | number }

  type Handler<E> = (e: E) => void;
  interface Common<T> {
    key?: string | number;
    id?: string;
    ref?: import("recur").Ref<T>;
    className?: string;
    onClick?: Handler<import("recur").MouseEvent>;
    onDoubleClick?: Handler<import("recur").MouseEvent>;
    onContextMenu?: Handler<import("recur").MouseEvent>;
    onMouseDown?: Handler<import("recur").MouseEvent>;
    onMouseUp?: Handler<import("recur").MouseEvent>;
    onMouseMove?: Handler<import("recur").MouseEvent>;
    onMouseEnter?: Handler<import("recur").MouseEvent>;
    onMouseLeave?: Handler<import("recur").MouseEvent>;
    onKeyDown?: Handler<import("recur").KeyboardEvent>;
    onKeyUp?: Handler<import("recur").KeyboardEvent>;
    onFocus?: Handler<import("recur").FocusEvent>;
    onBlur?: Handler<import("recur").FocusEvent>;
    onScroll?: Handler<import("recur").UIEvent>;
    tabIndex?: number;
    "aria-label"?: string;
    "aria-live"?: "polite" | "assertive" | "off";
    "aria-checked"?: boolean;
    "aria-pressed"?: boolean;
    "aria-selected"?: boolean;
    "aria-expanded"?: boolean;
    "aria-valuenow"?: number;
    "aria-valuemin"?: number;
    "aria-valuemax"?: number;
    role?: Role;
    style?: Style;
  }
  type Role = "alert" | "alertdialog" | "button" | "cell" | "checkbox" | "columnheader" | "combobox" | "dialog" | "group" | "img" | "link" | "list" | "listbox" | "listitem" | "menu" | "menubar" | "menuitem" | "navigation" | "option" | "progressbar" | "radio" | "radiogroup" | "region" | "row" | "separator" | "slider" | "status" | "switch" | "tab" | "table" | "tablist" | "tabpanel" | "tooltip";
  /** What can be set from values. Everything else goes into a class in a .css file. */
  interface Style {
    width?: number | string; height?: number | string;
    minWidth?: number | string; minHeight?: number | string;
    maxWidth?: number | string; maxHeight?: number | string;
    top?: number | string; right?: number | string; bottom?: number | string; left?: number | string;
    opacity?: number; flexGrow?: number; aspectRatio?: number;
    color?: string; backgroundColor?: string;
  }
  interface Box<T = HTMLElement> extends Common<T> { children?: import("recur").ReactNode }
  interface Field<T> extends Common<T> {
    value?: string;
    defaultValue?: string;
    placeholder?: string;
    maxLength?: number;
    readOnly?: boolean;
    disabled?: boolean;
    autoFocus?: boolean;
    onChange?: Handler<import("recur").ChangeEvent>;
  }
  interface Picture { width?: number | string; height?: number | string }
  type Paint = { [name: string]: unknown };

  interface IntrinsicElements {
    div: Box<HTMLDivElement>; p: Box; section: Box; header: Box; footer: Box; main: Box; nav: Box; article: Box; aside: Box;
    ul: Box; ol: Box; li: Box; pre: Box; hr: Common<HTMLElement>;
    h1: Box; h2: Box; h3: Box; h4: Box; h5: Box; h6: Box;
    span: Box; strong: Box; b: Box; em: Box; i: Box; small: Box; code: Box; br: {};
    label: Box & { htmlFor?: string };
    form: Box<HTMLFormElement> & { onSubmit?: Handler<import("recur").FormEvent> };
    button: Box<HTMLButtonElement> & { type?: "submit" | "button"; disabled?: boolean; autoFocus?: boolean; windowButton?: "minimize" | "maximize" | "close" };
    input: Omit<Field<HTMLInputElement>, "value" | "defaultValue"> & {
      type?: "text" | "search" | "email" | "url" | "tel" | "password" | "checkbox" | "radio" | "range";
      name?: string;
      value?: string | number;
      defaultValue?: string | number;
      checked?: boolean;
      defaultChecked?: boolean;
      min?: number | string;
      max?: number | string;
      step?: number | string;
    };
    textarea: Field<HTMLTextAreaElement> & { rows?: number };
    img: Common<HTMLImageElement> & Picture & { src: string; alt?: string; onLoad?: () => void; onError?: (e: import("recur").CommandError) => void };
    svg: Box & Picture & Paint;
    g: Paint; path: Paint; circle: Paint; ellipse: Paint; rect: Paint; line: Paint; polyline: Paint; polygon: Paint; title: Paint; desc: Paint;
  }
}

interface DOMRect { left: number; top: number; width: number; height: number; right: number; bottom: number }
interface HTMLElement { focus(): void; blur(): void; select(): void; scrollIntoView(): void; getBoundingClientRect(): DOMRect }
interface HTMLSpanElement extends HTMLElement {}
interface HTMLDivElement extends HTMLElement {}
interface HTMLFormElement extends HTMLElement {}
interface HTMLButtonElement extends HTMLElement {}
interface HTMLInputElement extends HTMLElement {}
interface HTMLTextAreaElement extends HTMLElement {}
interface HTMLImageElement extends HTMLElement {}

/** Whether the person asked the computer for less movement. */
declare function matchMedia(query: "(prefers-reduced-motion: reduce)"): { matches: boolean };
declare function setTimeout(run: () => void, ms?: number): number;
declare function setInterval(run: () => void, ms?: number): number;
declare function clearTimeout(timer: number): void;
declare function clearInterval(timer: number): void;
declare const console: Record<"log" | "info" | "warn" | "error", (...parts: (string | number | boolean)[]) => void>;

declare module "recur/ui" {
  type Node = import("recur").ReactNode;
  type Element = import("recur").ReactElement;
  type Look = "outline" | "plain" | "main";
  type Kind = "good" | "warn" | "bad";

  /** The whole app below a title bar of its own. Needs `"titleBar": "custom"` in recur.json. */
  export function Window(props: { title: string; children: Node }): Element;

  // On top of the page
  type OnTop = { open: boolean; title: string; onClose: () => void; children: Node };
  /** A window on top of the page. Esc and a click beside it close it. */
  export function Dialog(props: OnTop): Element;
  /** Asks before something important. A click beside it does not close it. */
  export function AlertDialog(props: { open: boolean; title: string; text: string; action: string; cancel?: string; bad?: boolean; onAction: () => void; onClose: () => void }): Element;
  /** A panel that comes in from a side of the window. */
  export function Sheet(props: OnTop & { side?: "left" | "right" | "top" | "bottom" }): Element;
  /** A panel from below that can be pulled down to close it. */
  export function Drawer(props: OnTop): Element;
  /** A few words about something, while the mouse or the keyboard is on it. */
  export function Tooltip(props: { text: string; children: Node }): Element;
  /** A small card about something, while the mouse is on it. */
  export function HoverCard(props: { trigger: Node; children: Node }): Element;
  /** A button that opens a small panel for anything. */
  export function Popover(props: { trigger: Node; label: string; look?: Look; children: Node }): Element;

  // Menus
  export interface Entry { label: string; onSelect?: () => void; hint?: string; icon?: Node; group?: string; checked?: boolean; bad?: boolean; disabled?: boolean; line?: boolean }
  /** A button with a menu. `label` says what it is where `trigger` is only an icon. */
  export function DropdownMenu(props: { trigger: Node; label: string; look?: Look; items: Entry[] }): Element;
  /** A menu for the right mouse button on what is in it. */
  export function ContextMenu(props: { label?: string; items: Entry[]; children: Node }): Element;
  /** A row of menus, as at the top of a window. */
  export function Menubar(props: { menus: { label: string; items: Entry[] }[] }): Element;
  export interface NavEntry { label: string; onSelect?: () => void; links?: { label: string; text?: string; onSelect: () => void }[] }
  /** The main places of an app in a row. An entry with `links` opens a panel. */
  export function NavigationMenu(props: { items: NavEntry[] }): Element;
  /** A list of things to do, found by typing. */
  export function Command(props: { items: Entry[]; placeholder?: string; empty?: string }): Element;
  /** `Command` on top of the page. */
  export function CommandDialog(props: { open: boolean; onClose: () => void; items: Entry[]; placeholder?: string; empty?: string }): Element;

  // Choosing
  export interface Option { value: string; label: string; group?: string; disabled?: boolean }
  type Choice = { value: string; options: Option[]; onChange: (value: string) => void; label: string; placeholder?: string; disabled?: boolean };
  /** One of a few. */
  export function Select(props: Choice): Element;
  /** One of many, found by typing. */
  export function Combobox(props: Choice & { search?: string; empty?: string }): Element;
  /** On or off, at once. */
  export function Switch(props: { checked: boolean; onChange: (on: boolean) => void; disabled?: boolean; children: Node }): Element;
  /** A button that stays down. */
  export function Toggle(props: { on: boolean; onChange: (on: boolean) => void; label: string; disabled?: boolean; children: Node }): Element;
  /** Buttons of which one is down. */
  export function ToggleGroup(props: { value: string; options: { value: string; label: string; icon?: Node }[]; onChange: (value: string) => void; label: string }): Element;
  /** A code from a message, one box for every character. */
  export function InputOTP(props: { value: string; onChange: (value: string) => void; length?: number; label: string; letters?: boolean }): Element;
  export interface Names { months: string[]; days: string[] }
  type Days = { value: Date | null; onChange: (day: Date) => void; least?: Date; most?: Date; names?: Names };
  /** The days of a month. */
  export function Calendar(props: Days): Element;
  /** A field that opens a calendar. */
  export function DatePicker(props: Days & { label: string; placeholder?: string; format?: (day: Date) => string }): Element;

  // Showing and hiding
  /** Titles that open what is under them, one at a time unless `several`. */
  export function Accordion(props: { items: { title: string; body: Node }[]; start?: number; several?: boolean }): Element;
  /** One title that shows and hides what is under it. */
  export function Collapsible(props: { title: string; start?: boolean; children: Node }): Element;
  /** Pages in the same place, one at a time. */
  export function Tabs(props: { tabs: { title: string; body: Node }[]; start?: number }): Element;
  /** Slides next to each other, one at a time. */
  export function Carousel(props: { slides: Node[]; label: string }): Element;
  /** Two parts with a line between them that can be moved. */
  export function Resizable(props: { first: Node; second: Node; start?: number; least?: number; down?: boolean }): Element;
  export interface SidebarEntry { value: string; label: string; icon?: Node; group?: string; badge?: string }
  /** The places of an app, down the side. `small` leaves only the icons. */
  export function Sidebar(props: { items: SidebarEntry[]; value: string; onChange: (value: string) => void; head?: Node; foot?: Node; small?: boolean }): Element;

  // Saying something
  export interface Toast { title: string; text?: string; kind?: Kind; action?: string; onAction?: () => void }
  /** Goes around the app, and shows the messages of `useToast` in the corner. */
  export function Toaster(props: { children: Node }): Element;
  /** Gives the function that shows a short message. Needs `<Toaster>` around the app. */
  export function useToast(): (toast: Toast) => void;
  /** Something people should know, in the page. */
  export function Alert(props: { title: string; kind?: Kind; icon?: Node; children?: Node }): Element;
  /** How far something is, from 0 to 100. Without `value` it only says that something goes on. */
  export function Progress(props: { value?: number; label: string }): Element;
  /** Turns while something goes on. */
  export function Spinner(props: { label?: string }): Element;
  /** Says that there is nothing here yet, and what to do about it. */
  export function Empty(props: { title: string; icon?: Node; children?: Node }): Element;
  /** A person as a round picture, or as the first letters of the name. */
  export function Avatar(props: { name: string; children?: Node }): Element;
  /** One line of a list: a picture, a name, a few words, and what can be done with it. */
  export function Item(props: { title: string; text?: string; icon?: Node; end?: Node; onClick?: () => void }): Element;
  /** Keeps the same shape at every width, such as 16 / 9. */
  export function AspectRatio(props: { ratio: number; children: Node }): Element;

  // Finding the way
  /** Where people are, and the way back. */
  export function Breadcrumb(props: { items: { label: string; onSelect?: () => void }[] }): Element;
  /** Page numbers. The first page is 1. */
  export function Pagination(props: { page: number; pages: number; onChange: (page: number) => void; previous?: string; next?: string }): Element;
  export interface Column { title: string; grow?: number; end?: boolean; number?: boolean }
  /** Rows and columns. `grow` makes a column wider than the others. */
  export function Table(props: { columns: Column[]; rows: Node[][]; foot?: Node[] }): Element;
  /** A table that sorts, searches and has pages. `number` sorts a column by size. */
  export function DataTable(props: { columns: Column[]; rows: string[][]; size?: number; search?: string; empty?: string; previous?: string; next?: string; onSelect?: (row: number) => void }): Element;

  // Charts
  export interface Series { name: string; values: number[] }
  export interface Part { name: string; value: number }
  type Chart = { label: string; labels: string[]; series: Series[]; height?: number; format?: (value: number) => string };
  /** Bars that stand, next to or on top of each other, or lie down with `across`. */
  export function BarChart(props: Chart & { stacked?: boolean; across?: boolean; numbers?: boolean }): Element;
  /** Lines, for how something changes over time. */
  export function LineChart(props: Chart & { straight?: boolean }): Element;
  /** Lines with the space under them filled, also on top of each other. */
  export function AreaChart(props: Chart & { stacked?: boolean; straight?: boolean }): Element;
  /** The parts of a whole. `hole` is how much of the middle is empty, from 0 to 1. */
  export function PieChart(props: { label: string; parts: Part[]; size?: number; hole?: number; title?: string; text?: string; format?: (value: number) => string }): Element;
  /** Several things compared on the same sides, around a middle. */
  export function RadarChart(props: { label: string; labels: string[]; series: Series[]; size?: number; format?: (value: number) => string }): Element;
  /** Rings that fill up, each on its own. */
  export function RadialChart(props: { label: string; parts: Part[]; most: number; size?: number; title?: string; text?: string; format?: (value: number) => string }): Element;
}

declare module "*.png" { const src: string; export default src }
declare module "*.jpg" { const src: string; export default src }
declare module "*.jpeg" { const src: string; export default src }
declare module "*.svg" { const src: string; export default src }
declare module "*.css" {}
