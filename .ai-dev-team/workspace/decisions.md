# Decisions — FB run

## D-FB-1 (user, 11:24) — detect-and-hold for value-rewriting fields
- Chrome on Wayland bakes the preedit into a field that rewrites its value; D35 (no DeleteSurroundingText) stays.
- fe-ibus requests surrounding text from the shell, keeps only the cursor offset (SEC-4); a cursor jump equal to the shown preedit with nothing committed = bake detected → drop that preedit without re-committing; until focus changes, words in that field are committed only at word end (no preedit).
- Accepted cost: once per focus, the first word whose first letter Telex changes may come out wrong (e.g. dđược). Plain fields unchanged.
