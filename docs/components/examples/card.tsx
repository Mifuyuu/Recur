import "recur/ui.css";

export default function App() {
  return (
    <section className="ui-card">
      <div>
        <h2>Move to the yearly plan?</h2>
        <p className="ui-soft">
          Two months are free, and you can go back at any time.
        </p>
      </div>
      <div className="ui-row">
        <button>Move to yearly</button>
        <button className="ui-plain">Not now</button>
      </div>
    </section>
  );
}
