# Decisions — FB run

## D-FB-1 (user, 11:24) — detect-and-hold for value-rewriting fields
- Chrome on Wayland bakes the preedit into a field that rewrites its value; D35 (no DeleteSurroundingText) stays.
- fe-ibus requests surrounding text from the shell, keeps only the cursor offset (SEC-4); a cursor jump equal to the shown preedit with nothing committed = bake detected → drop that preedit without re-committing; until focus changes, words in that field are committed only at word end (no preedit).
- Accepted cost: once per focus, the first word whose first letter Telex changes may come out wrong (e.g. dđược). Plain fields unchanged.

## D-FB-2 (11:57, leader, user away; confirm-on-return) — held word on focus change
- Review FB-1 finding 1/4: a word held in hold mode is committed in answer to the shell's Reset/FocusOut, and GNOME Shell delivers that commit to whatever has focus next (e.g. the rest of a username into a password field).
- Chosen (Recommended reading: no text may reach another field; keep the common "type, pause, click the button" case correct): (a)+(b) — after a short pause with no key (~400 ms) the held letters are committed into the field that still has focus; on Reset/FocusOut the still-held part is dropped, never committed. Cost: a Telex key typed after such a pause cannot change the already committed letters (like dđ, the accepted D-FB-1 cost); an unfinished word clicked away from within ~400 ms loses its held part.
- Alternatives kept for the user: (b) drop only; (a) timer only; (c) accept the leak.

## D-FB-3 (11:58, user: "chỉ ctrl+shift phải là nguồn toggle duy nhất") — Ctrl+Space must not toggle
- Cause: Ctrl+Space is GNOME's own switch-input-source binding (user's setting, D33), switching xkb:us ↔ ibus:vr-telex.
- Leader reading (user away; confirm-on-return): setup clears org.gnome.desktop.wm.keybindings switch-input-source and switch-input-source-backward (saved with the other gsettings it records; --remove / uninstall restore them); input-sources list unchanged.
- Live machine, 11:58 (leader, at the user's request): both bindings set to []. Undo: gsettings set org.gnome.desktop.wm.keybindings switch-input-source "['<Control>space']"; gsettings set org.gnome.desktop.wm.keybindings switch-input-source-backward "['<Shift><Control>space']".

## D-FB-4 (leader, user away) — release push held
- origin/master was rewritten (same trees, new author mvanvu@gmail.com, no AI trailers, plus .claude/settings.json turning attribution off). Local master diverged (no merge base).
- Rebase / author rewrite is never done without the user: push and tag v0.1.4 held. Proposed on return: replay the run's 15 commits onto origin/master with author mvanvu <mvanvu@gmail.com> and no Co-Authored-By trailer (matching the project's new setting), set the repo's user.name/user.email to that identity, rerun guard + tests on the result, then push master and tag v0.1.4.
