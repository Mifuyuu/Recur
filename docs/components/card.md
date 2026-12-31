# Card

`ui-card` groups what belongs together. It puts its content in a column with even spaces, so you rarely need CSS of your own.

<Example name="card" :width="400" :height="220">

<<< ./examples/card.tsx

</Example>

## With lines between

`<hr />` draws a thin line. `ui-ends` puts the text at one end and the [badge](badge.md) at the other.

<Example name="card-list" :width="340" :height="300">

<<< ./examples/card-list.tsx

</Example>

- Put the heading and the text below it in one `<div>`, so that they stay close together.
- A card is as wide as the place it is in. Set `width` or `max-width` in your own class to change that.
