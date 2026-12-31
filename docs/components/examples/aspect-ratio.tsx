import { AspectRatio } from "recur/ui";

export default function App() {
  return (
    <AspectRatio ratio={16 / 9}>
      <p className="ui-page ui-soft">16 : 9</p>
    </AspectRatio>
  );
}
