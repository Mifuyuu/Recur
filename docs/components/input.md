# Input

<Soon />

`<input>` and `<textarea>` get their look by themselves. Put them in a `ui-field` with a `<label>`, so that people always know what to type.

<Example name="input" :width="340" :height="170">

<<< ./examples/input.tsx

</Example>

`htmlFor` on the label and `id` on the field belong together. A click on the label then goes to the field.

## Several lines

<Example name="input-lines" :width="340" :height="220">

<<< ./examples/input-lines.tsx

</Example>

## In a form

Enter in a field sends the form, the same as the button does.

<Example name="input-form" :width="340" :height="160">

<<< ./examples/input-form.tsx

</Example>

## Disabled

<Example name="input-disabled" :width="340">

<<< ./examples/input-disabled.tsx

</Example>

What people can do in a field, such as undo and the clipboard, is in [text fields](../guide/fields.md).
