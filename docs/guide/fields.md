# Text fields

`<input>` and `<textarea>` work like the system's own fields, and they understand Thai.

| Key | What it does |
|---|---|
| Arrows, Home, End | Move by one visible character. The Thai `กี่` counts as one |
| Ctrl with arrows | Move by word. Thai words are found even though Thai has no spaces between them |
| Shift with a movement key, or dragging | Select text |
| Double-click / triple-click | Select a word / select the whole line |
| Backspace | Deletes one layer at a time: in Thai, the tone mark, then the vowel, then the consonant |
| Delete | Deletes the whole character with its vowel and tone mark |
| Ctrl with A C X V Z Y | Select all, copy, cut, paste, undo and redo. Also works when the keyboard is set to Thai |
| Enter | Submits the form, or starts a new line in a `textarea` |

- On macOS, use Cmd in place of Ctrl for these letters, and Option with arrows to move by word. Cmd with arrows goes to the start or end of the line, or of all the text.
- Input methods (IME) that compose characters before confirming them are supported.
- Text cannot be copied out of a password field.
- Undo goes back 100 steps, up to 256 KB in total for each field.
- The cursor stops blinking after about 10 seconds without typing, so the app does not work for nothing.
