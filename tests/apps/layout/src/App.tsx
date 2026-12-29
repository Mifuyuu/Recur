// Boxes of many kinds, compared one by one with what WebKit makes of the same files.
import "./app.css";

export default function App() {
  return (
    <div className="page">
      <h1>Heading one</h1>
      <h2>หัวข้อสอง</h2>
      <p>Plain paragraph with default margins.</p>
      <p className="narrow">A longer paragraph that has to wrap over a few lines because its box is narrow.</p>
      <p className="narrow">ข้อความภาษาไทยที่ยาวพอจะต้องตัดบรรทัดหลายครั้งในกล่องแคบเพื่อเทียบกับเบราว์เซอร์จริง</p>
      <div className="bar">
        <div className="fix">fix</div>
        <div className="grow">grow one</div>
        <div className="grow two">grow two</div>
        <div className="fix no-shrink">end</div>
      </div>
      <div className="wrap">
        <div className="chip">alpha</div>
        <div className="chip">beta and more</div>
        <div className="chip">gamma</div>
        <div className="chip">delta delta delta</div>
        <div className="chip">epsilon</div>
      </div>
      <div className="column">
        <div>stretch</div>
        <div className="self-end">end</div>
        <div className="self-center">center</div>
        <button>button in column</button>
      </div>
      <div className="content-box">content box</div>
      <div className="border-box">border box</div>
      <div className="percent">
        <div className="half">half</div>
      </div>
      <div className="center-margin">auto margins</div>
      <div className="reverse">
        <div>1</div>
        <div>2</div>
        <div>3</div>
      </div>
      <div className="around">
        <div>a</div>
        <div>b</div>
        <div>c</div>
      </div>
      <div className="minmax">
        <div className="min">x</div>
        <div className="max">this one is limited by max width</div>
      </div>
      <div className="collapse">
        <p>margins</p>
        <p>collapse</p>
      </div>
      <div className="sides">sides</div>
      <div className="hidden-one">gone</div>
      <div className="baseline">
        <div className="big">Big</div>
        <div>small</div>
      </div>
    </div>
  );
}
