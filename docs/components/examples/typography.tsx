import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-field">
      <h1>Notes that stay with you</h1>
      <p className="ui-lead">Write now, find it years later.</p>
      <h2>How it works</h2>
      <p>Every note is a file. Open one with <code className="ui-code">note.txt</code></p>
      <ul className="ui-list">
        <li>Nothing to set up</li>
        <li>Works without the internet</li>
      </ul>
      <p className="ui-quote">The best tool is the one you forget about.</p>
    </div>
  );
}
