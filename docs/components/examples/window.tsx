import { Window } from "recur/ui";

export default function App() {
  return (
    <Window title="Expenses">
      <div className="ui-page">
        <section className="ui-card">
          <div>
            <p className="ui-soft">Spent this month</p>
            <h1>฿8,420.50</h1>
          </div>
          <div className="ui-row">
            <button>Add an expense</button>
            <button className="ui-outline">Show all</button>
          </div>
        </section>
      </div>
    </Window>
  );
}
