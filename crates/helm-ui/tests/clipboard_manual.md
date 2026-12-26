# T-209 manual checklist (ED-1, ED-3)

GPUI's test window has its own clipboard and no real mouse, so Khakha runs these on a Mac and fills in the result on the PR. Run `cargo run -p helm -- <a text file>` for each.

Leave each box empty until it has been run. Write what happened next to a check that fails.

## Clipboard

- [ ] Copy a few lines with tabs and emoji in Helm and paste them into TextEdit, as plain text. Then copy them in TextEdit and paste them into Helm. The text is the same.
- [ ] Copy a paragraph in Safari and paste it into Helm.
- [ ] Copy 1 MB of text in another app and paste it into Helm. Say how long it takes. `yes "0123456789 abcdef" | head -c 1000000 | pbcopy` makes one.
- [ ] Copy in Safari, click back into Helm and press an arrow key. macOS shows no alert about pasting. If it does, say what it reads. The PR's questions say why.
- [ ] Take a screenshot to the clipboard and press Cmd+V in Helm. Nothing is typed.

## Mouse

- [ ] Click between letters, on a tab, on 中 and on 😀. The cursor goes to the nearer side.
- [ ] Double-click a word and triple-click a line. Then do each again and drag without letting go.
- [ ] Drag below the window and hold still. The text scrolls, faster further out, and stops on release. The speed feels right.
- [ ] Option-click three places and type. Option-click one of the cursors to take it away.
- [ ] Shift-click before and after the cursor.
- [ ] With the save prompt open, a click beside it does nothing.
