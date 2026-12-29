// React in place of Recur, for comparing layouts and memory. Files live only as long as the page, so
// every start is the first one, and native commands do nothing.
import { createElement } from 'react';
export * from 'react';
const files = new Map();
const later = (f, ...a) => { Promise.resolve().then(() => f && f(...a)); return noTask; };
const missing = (o) => later(o?.onError, { code: 'not_found', message: '' });
export const noTask = { cancel() {} };
const fail = async () => { throw { code: 'not_found', message: '' }; };
// Without `onDone` and `onError` these are for `await`.
export const loadData = (n, o) => !o ? files.has(n) ? Promise.resolve(JSON.parse(files.get(n))) : fail() : files.has(n) ? later(o?.onDone, JSON.parse(files.get(n)), { recovered: false, readOnly: false }) : missing(o);
export const saveData = (n, d, o) => { files.set(n, JSON.stringify(d)); return o ? later(o.onDone) : Promise.resolve(); };
export const command = (name) => name;
export const startTask = () => noTask;

export const showMenu = () => {};
export const noFile = { name: '' };
export const openFile = (o) => later(o?.onError, { code: 'cancelled', message: '' });
export const saveFileAs = (n, t, o) => later(o?.onError, { code: 'cancelled', message: '' });
export const saveFile = (f, t, o) => later(o?.onDone);
// The first rows are enough for comparing places.
export const VirtualList = ({ items, children, style, ...rest }) =>
  createElement('div', { ...rest, style: { overflow: 'auto' } }, items.slice(0, 60).map((x, i) => children(x, i)));
export const setTheme = () => {};
export const useWindow = () => ({ maximized: false, focused: false });
