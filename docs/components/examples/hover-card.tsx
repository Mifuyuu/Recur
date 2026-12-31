import { Avatar, HoverCard } from "recur/ui";

export default function App() {
  return (
    <HoverCard trigger={<b>@ann</b>}>
      <div className="ui-row">
        <Avatar name="Ann Lee" />
        <div>
          <b>Ann Lee</b>
          <p className="ui-soft">Draws maps. Here since 2024.</p>
        </div>
      </div>
    </HoverCard>
  );
}
