import { useState } from "recur";
import photo from "./photo.jpg";
import turned from "./turned.jpg";
import late from "./late.jpg";
import ring from "./ring.png";
import "./app.css";

export default function App() {
  const [wide, setWide] = useState(false);
  const all = [photo, late, turned];
  return (
    <div className="page">
      <img src={photo} alt="hills" width={200} />
      <img src={photo} alt="" className="fit" />
      <p>
        text <img src={ring} alt="ring" width="24" height="24" /> goes on
      </p>
      <div className="row">
        <img src={photo} alt="cover" className="cover" />
        <img src={photo} alt="contain" className="contain" />
        <img src={ring} alt="round" className="round" />
      </div>
      <img src={turned} alt="turned" className="block" />
      <div className="row">
        {all.map((src) => (
          <img key={src} src={src} alt="small" className={wide ? "wide" : "thumb"} />
        ))}
      </div>
      <button onClick={() => setWide(!wide)}>size</button>
    </div>
  );
}
