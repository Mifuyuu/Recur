import { useState } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");
  const [agreed, setAgreed] = useState(false);
  const [size, setSize] = useState("m");
  const [radioChanges, setRadioChanges] = useState(0);
  const [volume, setVolume] = useState(30);
  const [freeRadio, setFreeRadio] = useState("none");
  const [freeSlider, setFreeSlider] = useState("25");
  const [uneven, setUneven] = useState("3");

  return (
    <div>
      <ul>
        <li>Bullet one</li>
        <li>Bullet two</li>
      </ul>
      <ol>
        <li>First item</li>
        <li>Second item</li>
      </ol>
      <hr />
      <pre>{"code {\n  block"}</pre>

      <div className="row">
        <label htmlFor="name-box">Your name</label>
        <input id="name-box" value={name} onChange={(e) => setName(e.target.value)} />
        <span>name:{name}</span>
      </div>

      <div className="row">
        <label htmlFor="agree-box">Accept terms</label>
        <input id="agree-box" type="checkbox" checked={agreed} onChange={(e) => setAgreed(e.target.checked)} />
        <span>agreed:{agreed ? "yes" : "no"}</span>
      </div>

      <div className="row">
        <label htmlFor="ro-box">Locked</label>
        <input id="ro-box" value="readonly-text" readOnly />
      </div>

      <div className="row">
        <input
          id="r-s"
          className="accent"
          type="radio"
          name="size"
          value="s"
          checked={size === "s"}
          onChange={(e) => {
            setSize(e.target.value);
            setRadioChanges((n) => n + 1);
          }}
        />
        <label htmlFor="r-s">Small</label>
        <input
          id="r-m"
          className="accent"
          type="radio"
          name="size"
          value="m"
          checked={size === "m"}
          onChange={(e) => {
            setSize(e.target.value);
            setRadioChanges((n) => n + 1);
          }}
        />
        <label htmlFor="r-m">Medium</label>
        <input
          id="r-l"
          className="accent"
          type="radio"
          name="size"
          value="l"
          checked={size === "l"}
          onChange={(e) => {
            setSize(e.target.value);
            setRadioChanges((n) => n + 1);
          }}
        />
        <label htmlFor="r-l">Large</label>
        <span>size:{size}:{radioChanges}</span>
      </div>

      <div className="row">
        <input id="u-a" type="radio" name="free" value="a" defaultChecked onChange={(e) => setFreeRadio(e.target.value)} />
        <label htmlFor="u-a">FreeA</label>
        <input id="u-b" type="radio" name="free" value="b" onChange={(e) => setFreeRadio(e.target.value)} />
        <label htmlFor="u-b">FreeB</label>
        <span>free:{freeRadio}</span>
      </div>

      <div className="row">
        <label htmlFor="vol">Volume</label>
        <input
          id="vol"
          className="slider"
          type="range"
          min={0}
          max={100}
          step={5}
          value={volume}
          onChange={(e) => setVolume(Number(e.target.value))}
        />
        <span>vol:{volume}</span>
      </div>

      <div className="row">
        <input
          id="free-vol"
          className="slider"
          type="range"
          min="0"
          max="50"
          step="5"
          defaultValue="25"
          aria-label="Free slider"
          onChange={(e) => setFreeSlider(e.target.value)}
        />
        <span>fvol:{freeSlider}</span>
      </div>

      <input type="range" max={11} step={3} defaultValue={3} aria-label="Uneven" onChange={(e) => setUneven(e.target.value)} />
      <span>uneven:{uneven}</span>
      <ul className="plain">
        <li>No marker</li>
      </ul>
    </div>
  );
}
