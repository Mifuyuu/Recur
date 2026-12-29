import { deleteFile, keepImage, openImage, useState, type CommandError, type PickedImage } from "recur";
import dot from "./dot.png";
import "./app.css";

export default function App() {
  const [src, setSrc] = useState("");
  const [chosen, setChosen] = useState<PickedImage>({ src: "", name: "", width: 0, height: 0 });
  const [log, setLog] = useState("");
  const [many, setMany] = useState(0);
  const say = (s: string) => setLog((l) => `${l}${s};`);
  const failed = (e: CommandError) => say(`${e.code}: ${e.message}`);

  return (
    <div>
      <label>
        <input placeholder="where" value={src} onChange={(e) => setSrc(e.target.value)} />
      </label>
      <button onClick={() => setLog("")}>clear</button>
      <button
        onClick={() =>
          openImage({
            onDone: (image) => {
              setChosen(image);
              setSrc(image.src);
              say(`${image.name} ${image.width}x${image.height}`);
            },
            onError: failed,
          })
        }
      >
        open
      </button>
      <button onClick={() => keepImage(src, "photos/kept.png", { onDone: (s) => { setSrc(s); say(`kept ${s}`); }, onError: failed })}>keep</button>
      <button onClick={() => deleteFile("photos/kept.png", { onDone: () => say("deleted"), onError: failed })}>delete</button>
      <button onClick={() => setSrc(dot)}>own</button>
      <button onClick={() => setSrc(chosen.src)}>chosen</button>
      <button onClick={() => setMany(many + 1)}>many</button>
      {src !== "" && <img className="shown" src={src} alt="shown" onLoad={() => say("loaded")} onError={failed} />}
      <img className="small" src="https://img.example.com/first.png" alt="first" />
      {Array.from({ length: many > 0 ? 40 : 0 }, (_, i) => <img key={`${many}-${i}`} className="small" src={`https://img.example.com/many/${many}/${i}.png`} alt="" />)}
      <p>log {log}</p>
    </div>
  );
}
