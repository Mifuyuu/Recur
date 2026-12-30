import { createContext, useContext } from "recur";

export interface User {
  name: string;
}

export const ThemeContext = createContext("light");
export const UserContext = createContext<User | null>(null);

export const useTheme = () => useContext(ThemeContext);
