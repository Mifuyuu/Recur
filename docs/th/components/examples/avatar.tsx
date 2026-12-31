import { Avatar } from "recur/ui";

export default function App() {
  return (
    <div className="ui-row">
      <Avatar name="Ann Lee" />
      <span className="ui-upright" />
      <span className="ui-avatars">
        <Avatar name="Bo Chan" />
        <Avatar name="Cy Dunn" />
        <Avatar name="Eve Frost" />
      </span>
    </div>
  );
}
