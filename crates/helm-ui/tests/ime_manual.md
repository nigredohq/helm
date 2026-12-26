# T-208 manual checklist (ED-8)

GPUI's test window has no real input method, so Khakha runs these on a Mac and fills in the result on the PR. Add the input sources in System Settings, Keyboard, Text Input, Edit. Run `cargo run -p helm -- <a text file>` for each.

Leave each box empty until it has been run. Write what happened next to a check that fails.

## Input methods

- [ ] Japanese, Romaji: type `nihon`. It shows underlined, and the title has no `•`. Space shows the candidates under the text. Pick one, and Return commits it.
- [ ] Japanese, Romaji: type `a i`, then Left, Down, Up, Return, Return. The text is what TextEdit gives for the same keys.
- [ ] Japanese, Romaji: Backspace while composing takes from the marked text, not from the file. Escape drops it.
- [ ] Chinese, Pinyin: type `nihao`, and pick a candidate with a number key.
- [ ] Korean, 2-Set: type `gksrmf` for 한글, then Space.
- [ ] Any of these with three cursors: the marked text shows at each, and one Cmd+Z takes all of it back.
- [ ] While composing, click another app and come back. The marked text is gone or committed, never both, and the next word composes as usual.

## Accents

For each of the US and ABC Extended layouts:

- [ ] Option+E then `e` gives é.
- [ ] Option+`` ` `` then `e` gives è.
- [ ] Option+U then `u` gives ü.
- [ ] Option+I (US) or Option+6 (ABC Extended) then `o` gives ô.
- [ ] Option+N then `n` gives ñ.
- [ ] Option+E then Escape leaves ´, and so does Option+E then Left. macOS commits it before Helm gets the key, as in TextEdit.
- [ ] Hold `e`: the accent menu opens under the letter, and `2` replaces the letter with é.

## Emoji and position

- [ ] Ctrl+Cmd+Space opens the picker, and a click on an emoji types it at every cursor.
- [ ] Scroll to the middle of a long file, click nothing, and compose. The view scrolls to the cursor, and the candidates show under the text.
- [ ] Select the whole of a long file and compose. The view goes to the top, where the text will be.
- [ ] Ctrl+Option+A, and Ctrl+Q then `b`, type no control character. The second types one `b`.
- [ ] The marked text and its underline read well in light and in dark.
