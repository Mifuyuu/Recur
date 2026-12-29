import { hydrateRoot } from "react-dom/client";
import App from "./App";
import "./home.css";

hydrateRoot(document.getElementById("page")!, <App thai={document.documentElement.lang === "th"} />);
