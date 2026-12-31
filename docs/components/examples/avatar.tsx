import { Avatar } from "recur/ui";

export default function App() {
  return (
    <div className="ui-ends">
      <Avatar name="Ann Lee" />
      <span className="ui-avatars">
        <Avatar name="Bo Chan" />
        <Avatar name="Cy Dunn" />
        <Avatar name="Eve Frost" />
        <Avatar name="Four more">+4</Avatar>
      </span>
    </div>
  );
}
