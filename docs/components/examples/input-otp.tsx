import { useState } from "recur";
import { InputOTP } from "recur/ui";

export default function App() {
  const [code, setCode] = useState("");
  return (
    <div className="ui-field">
      <InputOTP label="Code" value={code} onChange={setCode} />
      <p className="ui-soft">
        {code.length < 6 ? "Enter the six digits we sent you." : `You typed ${code}`}
      </p>
    </div>
  );
}
