import { useState } from "recur";
import { Avatar, Item } from "recur/ui";

export default function App() {
  const [asked, setAsked] = useState(false);
  return (
    <div className="ui-field">
      <Item
        icon={<Avatar name="Ann Lee" />}
        title="Ann Lee"
        text="ann@example.com"
        end={
          <button className="ui-outline ui-small" onClick={() => setAsked(!asked)}>
            {asked ? "Invited" : "Invite"}
          </button>
        }
      />
      <Item title="Storage" text="12 of 50 GB used" onClick={() => {}} />
    </div>
  );
}
