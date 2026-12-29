import { useState } from "recur";
import "./app.css";

export default function App() {
  const [open, setOpen] = useState(false);
  const [last, setLast] = useState("nothing");
  const rows = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
  return (
    <main className="page">
      <button onClick={() => setOpen(true)}>Open</button>
      <p className="last">{last}</p>
      <section className="card">
        <h2>Card</h2>
        <span className="badge">3</span>
        <div className="corner"><b className="deep">deep</b></div>
      </section>
      <section className="plain">
        <div className="stretch">stretch</div>
        <div className="percent">half</div>
        <div className="free">where it would be</div>
        <p>After the free one</p>
      </section>
      <p className="line">Words <span className="up">moved up</span> and <span className="tip">a tag<i className="bubble">bubble</i></span> go on in one line, <button className="nudge">nudged</button> too.</p>
      <div className="flex"><div className="item a">one</div><div className="item middle">middle</div><div className="item b">two</div></div>
      <div className="scroller scrolled">
        <div className="group">
          <h3 className="head">Group one</h3>
          {rows.map((r) => <div key={r} className="row">Row {r}</div>)}
        </div>
        <div className="group">
          <h3 className="head">Group two</h3>
          {rows.map((r) => <div key={r} className="row">More {r}</div>)}
        </div>
        <div className="foot">Foot</div>
      </div>
      <div className="stack">
        <button className="layer low" onClick={() => setLast("low")}>low</button>
        <button className="layer high" onClick={() => setLast("high")}>high</button>
        <button className="layer mid" onClick={() => setLast("mid")}>mid</button>
        <div className="layer under" onClick={() => setLast("under")}>under</div>
        <div className="veil">veil</div>
      </div>
      <div className="big" onClick={() => setLast("big")}><span>scaled</span></div>
      <div className="fixed">fixed</div>
      <div className="page-corner">page</div>
      {open && (
        <div className="cover" onClick={() => setOpen(false)}>
          <div className="dialog" onClick={(e) => e.stopPropagation()}>
            <p>Really?</p>
            <button onClick={() => { setLast("yes"); setOpen(false); }}>Yes</button>
          </div>
        </div>
      )}
    </main>
  );
}
