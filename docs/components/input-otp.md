# Input OTP

For a code that came in a message. Typing and pasting both work, and everything that is not a digit is left out.

<Example name="input-otp">

<<< ./examples/input-otp.tsx

</Example>

| Prop | What it is |
|---|---|
| `value`, `onChange` | The code so far, and what to do when it changes |
| `length` | How many boxes. 6 if left out |
| `label` | What it is, for screen readers |
| `letters` | Also takes A to Z |
