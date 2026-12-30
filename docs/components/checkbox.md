# Checkbox and Radio

<Soon />

A checkbox is for yes or no. Put it in a `<label className="ui-check">` together with its text, so that a click on the text counts too.

<Example name="checkbox">

<<< ./examples/checkbox.tsx

</Example>

## One of several

Radio buttons with the same `name` belong together, and only one of them can be chosen.

<Example name="radio" :height="170">

<<< ./examples/radio.tsx

</Example>

## Disabled

<Example name="checkbox-disabled">

<<< ./examples/checkbox-disabled.tsx

</Example>

- Space changes the one that Tab has reached.
- The tick takes its color from `--ui-main` and `--ui-on-main`. See [your own colors](index.md#your-own-colors).
