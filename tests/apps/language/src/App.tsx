// Every line shows the result of one expression. `expected.txt` holds what Node.js prints for the
// same code, so the compiler is checked against real JavaScript.
import { dates } from "./dates";
import { lines } from "./lines";
import { more } from "./more";
import { odd } from "./odd";

export default function App() {
  return (
    <div>
      {[...lines(), ...more(), ...odd(), ...dates()].map((l, i) => (
        <p key={i}>{l}</p>
      ))}
    </div>
  );
}
