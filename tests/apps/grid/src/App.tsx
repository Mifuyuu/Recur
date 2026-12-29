import "./app.css";

const list = ["A", "B", "C", "D", "E", "F", "G"];

export default function App() {
  return (
    <main>
      <div className="g three">{list.map((x) => <div key={x} className="c">{x}</div>)}</div>
      <div className="g fill">{list.map((x) => <div key={x} className="c">{x} with some words</div>)}</div>
      <div className="g fit"><div className="c">one</div><div className="c">two</div></div>
      <div className="g areas">
        <header className="c head">head</header>
        <nav className="c side">side<br />bar</nav>
        <main className="c main">main part of the page</main>
        <footer className="c foot">foot</footer>
      </div>
      <div className="g lines">
        <div className="c wide">1 / 3</div>
        <div className="c tall">span 2 rows</div>
        <div className="c">auto</div>
        <div className="c last">-2 / -1</div>
        <div className="c far">row 4</div>
      </div>
      <div className="g dense">
        <div className="c w2">2</div><div className="c w2">2</div><div className="c">1</div><div className="c w2">2</div><div className="c">1</div><div className="c">1</div>
      </div>
      <div className="g align"><div className="c">start</div><div className="c me">me</div><div className="c">x</div><div className="c low">low</div></div>
      <div className="g flow">{list.map((x) => <div key={x} className="c">{x}</div>)}</div>
      <div className="g sizes"><div className="c">min content here</div><div className="c">max content here</div><div className="c">fit content of a rather long text that has to wrap</div><div className="c">auto</div></div>
      <div className="g mid"><div className="c">packed</div><div className="c">middle</div></div>
      <p>In a line <span className="inline"><i className="c">a</i><i className="c">b</i></span> goes on.</p>
      <div className="g three">some loose text<div className="c">box</div><button>button</button></div>
      <div className="g over"><div className="c one">below</div><div className="c two">above</div></div>
    </main>
  );
}
