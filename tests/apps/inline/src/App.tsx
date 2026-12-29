// Text mixed with tags and other pieces on one line, compared box by box with WebKit.
import "./app.css";

export default function App() {
  return (
    <div className="page">
      <p>
        Plain and <b>bold</b> and <em>leaning</em> and <span className="mark">marked words that go on</span> until the line is
        full and has to go on <strong>below</strong>.
      </p>
      <p>
        สวัสดี<b>คุณสมชาย</b>วันนี้มีงาน <span className="count">12</span> งานที่ต้องทำให้เสร็จก่อน<em>วันศุกร์</em>เพื่อส่งต่อให้ทีมออกแบบตรวจอีกครั้ง
      </p>
      <p>
        com<b>pu</b>ter and <b>two</b> <i>words</i>
      </p>
      <p className="narrow">
        unbreak<b>ableword</b> then <span className="pad">padded text over lines</span> end
      </p>
      <p>
        Press <button>OK</button> or <button className="tall">Tall one</button> to go on
      </p>
      <div>
        <button>one</button>
        <button>two</button>
        <button>three</button>
      </div>
      <div className="center">
        in the <b>middle</b>
      </div>
      <div className="right">
        at the <b>end</b>
      </div>
      <p>
        first line
        <br />
        second <b>line</b>
        <br />
        third
      </p>
      <div className="mixed">
        loose text <b>first</b>
        <div className="block">a block</div>
        <span>then</span> more text
        <p>and a paragraph</p>
        last <i>words</i>
      </div>
      <div>
        <span className="chip">chip one</span> <span className="chip">chip two</span> after
      </div>
      <p className="big-line">
        big <span className="big">LETTERS</span> and <small>small</small> ones
      </p>
      <div className="flexed">
        <span>in flex</span> <b>no space</b>
      </div>
      <div className="outer">
        <button className="wide">
          label <b>inside</b> button
        </button>
      </div>
      <label>
        Name <span className="mark">required</span>
      </label>
      <p className="nowrap">
        never <b>wrapped however</b> long the line may grow in this narrow box
      </p>
      <p>
        a <span className="deep">nested <b>bold <i>both</i></b> tail</span> b
      </p>
    </div>
  );
}
