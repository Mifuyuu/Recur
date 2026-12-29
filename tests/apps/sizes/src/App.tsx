import { useState } from "recur";
import "./app.css";

export default function App() {
  const [n, setN] = useState(0);
  return (
    <div className="app">
      <nav className="side"><p>Home</p><p>Mail</p><p>Work</p></nav>
      <main className="main">
        <h1>Sizes</h1>
        <div className="cards">
          {[1, 2, 3, 4, 5, 6].map((c) => <section key={c} className="card"><p>Card {c}</p></section>)}
        </div>
        <button className="go" onClick={() => setN(n + 1)}>Clicked {n}</button>
        <p className="short">short</p>
        <p className="tall">tall</p>
        <p className="wide">wide or tall</p>
      </main>
    </div>
  );
}
