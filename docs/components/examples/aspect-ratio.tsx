import { AspectRatio } from "recur/ui";

export default function App() {
  return (
    <AspectRatio ratio={16 / 9}>
      <svg viewBox="0 0 160 90" style={{ width: "100%", height: "100%" }}>
        <circle cx="116" cy="28" r="10" fill="currentColor" fillOpacity="0.2" />
        <path d="M0 90V66l38-30 40 34 24-18 58 38z" fill="currentColor" fillOpacity="0.2" />
        <path d="M0 90V78l30-16 44 28z" fill="currentColor" fillOpacity="0.35" />
      </svg>
    </AspectRatio>
  );
}
