// What the examples and recur/ui import from "recur", for the browser. A page has no window of its own.
export { createContext, useContext, useEffect, useRef, useState } from "react";
export const useWindow = () => ({ maximized: false, focused: true });
