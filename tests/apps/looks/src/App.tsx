import { useState } from "recur";
import "./app.css";

export default function App() {
  const [on, setOn] = useState(false);
  return (
    <main className={on ? "page on" : "page"}>
      <div className="r">
        <div className="b s1">soft</div>
        <div className="b s2">round</div>
        <div className="b s3">two</div>
        <div className="b s4">inset</div>
      </div>
      <div className="r">
        <div className="b s5">sharp</div>
        <div className="b s6">ring</div>
        <div className="b s7">tight</div>
        <div className="b s8">pill</div>
      </div>
      <div className="r">
        <div className="b o1"><div className="in">half</div></div>
        <div className="b o2">text <span className="faint">faint</span></div>
        <div className="b t1">bigger</div>
        <div className="b o3"><div className="b o1">nested</div></div>
      </div>
      <button className="go" onClick={() => setOn(!on)}>Go</button>
      <div className="mover">mover</div>
      <div className="grow">grow</div>
      <button className="hover">hover me</button>
      <p className="child">inherits</p>
    </main>
  );
}
