import "./app.css";

export default function App() {
  const name = "Ada";
  return (
    <div>
      <div className="pre">{"first line\nsecond line"}</div>
      <div className="pre">
        {"one\n\ntwo "}
        <b>bold</b>
        {"\nthree"}
      </div>
      <div className="pre flex">{"in a\nflex box"}</div>
      <div className="wrap">
        {"aa bb cc dd ee ff\n"}
        <b>gg</b>
      </div>
      <div className="pre">{"\ttab"}</div>
      <div className="pre">{"        tab"}</div>

      <div className="cap">don't stop {name}'s well-known (café) e.g. here</div>
      <div className="as-is">Don't Stop Ada's Well-Known (Café) E.g. Here</div>

      <div className="cut">
        <b>Report</b> for the last quarter
      </div>
      <div className="cut clip">
        <b>Report</b> for the last quarter
      </div>
      <div className="cut">
        <b>Short</b> one
      </div>
      <div className="cut clip">
        <b>Short</b> one
      </div>
    </div>
  );
}
