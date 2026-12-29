import { useState } from "recur";
import "./app.css";

export default function App() {
  const [hits, setHits] = useState("none");
  const [clipMode, setClipMode] = useState(false);

  return (
    <div>
      <div className="ratio-wide">ratio-wide</div>
      <div className="ratio-num">ratio-num</div>

      <div className="vis-row">
        <div className="vis-hidden" onClick={() => setHits("hidden-parent")}>
          <button
            className="vis-child"
            onClick={(e) => {
              e.stopPropagation();
              setHits("visible-child");
            }}
          >
            vis-btn
          </button>
        </div>
        <button className="vis-after" onClick={() => setHits("after")}>
          after
        </button>
        <span>hits:{hits}</span>
      </div>

      <div className="up">hello world</div>
      <div>HELLO WORLD</div>
      <div className="low">LOWER CASE</div>
      <div className="cap">cap title</div>

      <button onClick={() => setClipMode(!clipMode)}>toggle-clip</button>
      <div className={clipMode ? "trunc-clip" : "trunc-ellipsis"}>
        This is a very long sentence that overflows
      </div>

      <div className="ws-pre">{"p      q\nr"}</div>
      <div className="ws-pre-wrap">{"first\nword1 word2 word3 word4 word5"}</div>
      <div className="ws-pre-line">{"p      q\ns"}</div>
      <div className="ws-normal">{"p      q\nt"}</div>

      <div className="border-dashed">dashed</div>
      <div className="border-dotted">dotted</div>
      <div className="outline-dashed">outline</div>

      <div className="shadowed">SHADOW1</div>
      <div className="unshadowed">SHADOW2</div>
    </div>
  );
}
