import { useState } from "recur";
import photo1 from "./photo1.jpg";
import photo2 from "./photo2.jpg";
import photo3 from "./photo3.jpg";
import photo4 from "./photo4.jpg";
import photo5 from "./photo5.jpg";
import photo6 from "./photo6.jpg";
import "./app.css";

// แต่ละรูปขนาด 3200 x 2400 ถ้าคลี่ออกเต็มขนาดจะใช้แรมรูปละ 29 MB
const PHOTOS = [
  { id: 1, src: photo1, name: "เช้าบนเขา" },
  { id: 2, src: photo2, name: "ฟ้าใส" },
  { id: 3, src: photo3, name: "กลางคืน" },
  { id: 4, src: photo4, name: "หมอกลง" },
  { id: 5, src: photo5, name: "เย็นย่ำ" },
  { id: 6, src: photo6, name: "ปลายฝน" },
];

export default function App() {
  const [open, setOpen] = useState(1);

  return (
    <div className="app">
      {PHOTOS.filter((p) => p.id === open).map((p) => (
        <img key={p.id} className="big" src={p.src} alt={p.name} />
      ))}
      <div className="row">
        {PHOTOS.map((p) => (
          <button key={p.id} className={p.id === open ? "small selected" : "small"} onClick={() => setOpen(p.id)}>
            <img src={p.src} alt="" />
            {p.name}
          </button>
        ))}
      </div>
    </div>
  );
}
