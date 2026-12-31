import { Carousel } from "recur/ui";

const tips = ["Drag a file onto the window to open it.", "Press Ctrl+K to find anything.", "Right-click a note for more."];

export default function App() {
  return (
    <Carousel
      label="Tips"
      slides={tips.map((t, i) => (
        <div key={i} className="ui-card">
          <div>
            <h3>Tip {i + 1}</h3>
            <p className="ui-soft">{t}</p>
          </div>
        </div>
      ))}
    />
  );
}
