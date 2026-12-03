# FB-1 Repeated prefixes in a web search box (`media` → `mmemedmedimediamedia`)
Mode: bug. Side: be. Round 1 ended BLOCKED needs-user-decision; user chose option 1 "detect and hold"
(D-FB-1, 11:24; D35 stays). Round 2 = implementation (this file is the continuation state).

## Progress (round 2)
- red: fe-ibus protocol with new tests, ime-core changed, fe-ibus src unchanged → 3+ FAILED, e.g.
  `a_field_that_takes_the_preedit_into_its_text_gets_each_letter_once` left [] right [Preedit{"",vis=false,mode 0}];
  `gnome_shell_is_asked_once...` left [] right [Other("RequireSurroundingText")]; backspace test left [Preedit "m"] right []
- green: `cargo test -p fe-ibus --locked` 27/12/1/27/15 passed; `cargo test -p ime-core --locked` all passed (taken 8/8)
- repro after1 (fix binary, before watched-check change), 60 ms/key:
  plain: media / việt / `media được ` / medix<a_ → `media ` / vieet<< → `vi`
  restore-sync: after-injection media / việt / `media được ` / `media ` / `vi` (before: `mmedmediamedia`, `vvieviệviệt`)
  same / sel / late: unchanged from plain
- e2e run-20261203-113913-726277 (fix binary): FB-1 PASS; AC-3 PASS; AC-4 PASS; AC-7 PASS; AC-2:chrome-1 FAIL
  replaced 2 (Doer, under investigation); term targets "window did not appear" (env); SEC-1 hit = my own tool
  output file under /tmp (it captured the FB-1 PASS line with a token word) → PASS line fixed.

## Reproduction (real browser, real compositor path)
Environment of the user's machine: `XDG_SESSION_TYPE=wayland`, GNOME Shell 50.1, mutter 50.1, google-chrome 158.0.8127.88
(user confirmed: Google Chrome on GNOME Wayland). Chrome runs Wayland-native, so the route is
Chrome → text-input-v3 → Mutter → GNOME Shell `InputMethod` → IBus D-Bus → vr-telex **fe-ibus**. The shell context has
`ClientCommitPreedit=true`, so the engine shows the word as a **preedit** sent with focus mode COMMIT
(`UpdatePreeditTextWithMode`, mode=1); surrounding-text editing is never used for the shell (D35).

Page `qa-artifacts/FB-1/repro/page.html`: one `<input>` with variants. `restore-sync` / `restore` model a React
controlled input whose value is written back on every `input` event (React's restoreControlledState with the
stale prop, then the new value from the store, sync or in a timeout). `same` (value = value), `sel`
(setSelectionRange) and `late` (timeout only) model lighter rewrites.

Command: `run-heavy.sh bash repro/run.sh <tree's vr-telex> out1 "plain same sel restore restore-sync late" media` (60 ms/key, field read while the keyboard is still present, then after the injection ends = focus-out):
```
RESULT v=plain        word=media during=[media]     after-injection=[media]
RESULT v=same         word=media during=[media]     after-injection=[media]
RESULT v=sel          word=media during=[media]     after-injection=[media]
RESULT v=restore      word=media during=[mmedmedia] after-injection=[mmedmediamedia]
RESULT v=restore-sync word=media during=[mmedmedia] after-injection=[mmedmediamedia]
RESULT v=late         word=media during=[media]     after-injection=[media]
```
out2 (Telex word too): `v=restore-sync word=vieejt during=[vvieviệ] after-injection=[vvieviệviệt]`; plain field: `việt`.
Same shape as the report (every prefix, then the whole word once more); here every second prefix is missing because Chrome
also drops the preedit right after a bake (its text-input serial is one commit behind) — the user's page and timing give all of them.

## Root cause (evidence: out2/log-restore-sync-media.txt, out2/shell-restore-sync-media.txt)
Page events (Chrome):
```
compositionupdate[m] ... input insertCompositionText[m] c=true v=[m]
compositionstart[] v=[m]                       <- page rewrote the value: Chrome kept "m" as plain text, composition gone
compositionupdate[med] ... input insertCompositionText[med] c=true v=[mmed]
compositionstart[] v=[mmed]
compositionupdate[media] ... input insertCompositionText[media] c=true v=[mmedmedia]
input insertText[media] c=false v=[mmedmediamedia]   <- focus-out: Mutter commits the preedit it still holds (COMMIT mode)
```
Shell trace in the same run:
```
shell->app preedit "m" mode=1
app->shell surrounding "m" cur=1          <- the only sign of the bake: Chrome reports the preedit as field text
shell->app preedit "me" mode=1
shell->app preedit "med" mode=1
app->shell surrounding "mmed" cur=4
shell->app preedit "medi" / "media" mode=1
app->shell surrounding "mmedmedia" cur=9
shell->eng Reset / FocusOut (only at the end of the injection)
```
In the plain field the shell gets no surrounding update while composing (preedit excluded, stays `""` cur=0).

So: when a page writes the input's value during a composition, Chrome (Wayland, text-input-v3) commits the
composition text into the field **by itself** and tells nobody — no Reset, no FocusOut, no change-cause reaches
GNOME Shell or the engine (`needs_surrounding_text=false`, so not even the surrounding text reaches vr-telex).
Mutter, the shell and vr-telex all still hold the preedit as "shown, uncommitted". Each next key's preedit
(the whole word so far) is then inserted as a new composition after the baked text, and at focus-out / the
word's end the whole word is committed once more (by Mutter in COMMIT mode, or by vr-telex's boundary commit).
vr-telex's preedit logic is correct for every client that keeps its composition; it cannot tell that Chrome
took the preedit.

## Why there is no fix without a trade-off
After a bake the field holds text that the engine must later change (Telex: `vie` → `viê`, `d` → `đ`, `a` → `á`).
Through GNOME Shell the only ways to remove text already in the field are:
- `DeleteSurroundingText` — forbidden by **D35**: mutter 46 aborts the whole session on a delete that does not fit the
  surrounding text it holds (FR-8: `meta-wayland-text-input.c:258 assertion failed: (before >= start)`), and FR-8 v1 showed
  mutter converting char counts to bytes from a lagging surrounding text (lost/extra chars for Vietnamese).
- forwarded BackSpace keys — out4 shows a shell-forwarded BackSpace did not reach Chrome; ordering against the commit is
  unknown; the page would also see real BackSpace key events.
Preedit cannot survive in such a field (the page bakes it on every input event), so the remaining choices change
how typing looks in that field.

## Options (needs-user-decision)
1. **Detect and hold** (proposed default): fe-ibus asks GNOME Shell for surrounding text (`RequireSurroundingText`;
   only the cursor offset is kept, the text is read and wiped, SEC-4). When the field's cursor moves forward by the
   shown preedit while a word is being composed and the engine committed nothing, the field "takes preedit as text":
   the engine drops the shown preedit without committing it again (no duplicate), and from then on in that field (until
   focus changes) words are kept in the engine and committed at the word's end (no text visible while a word is typed;
   it appears when Space/punctuation/Enter is pressed). Cost: in such fields there is no live feedback; the first
   letter that was baked before detection cannot be changed, so a first word whose first letter Telex changes
   (`dd`→`đ`, `aa`→`â`, `as`→`á`) comes out wrong once per focus (e.g. `dđược`). AC-1 and most of AC-2 met; plain
   fields unchanged (AC-3). Moderate change (fe-ibus + ime-core edit mode per context), testable at protocol level.
2. **Detect and stop composing**: as 1, but after the bake the word restarts at each baked letter (keys pass as typed in
   that field). `media` correct, no duplicates, no Telex in such fields (`vieejt` stays `vieejt`); AC-2 not met there.
   Smallest change.
3. **Revisit D35 for this case**: after a detected bake, rewrite with `DeleteSurroundingText` bounded by the last
   surrounding text. Text looks as in a plain field, but risks a GNOME Shell (session) abort on mutter 46 when the page
   changes the field between the report and the delete, and wrong deletes for multi-byte letters (FR-8). Not recommended.
4. **Hold everywhere in GNOME Shell**: never show a preedit through the shell; every Wayland app shows a word only when it
   ends. Robust, but changes typing in every app. Not recommended.
5. **No engine change**: document as a Chrome-on-Wayland limitation (Chrome commits the composition without telling
   the IME when a page rewrites the value); workaround: switch to EN (Ctrl+Shift) in such search boxes.

- after2 (final binary, 60 ms/key): plain media / việt / `media được ` / `media ` / `vi`; restore-sync after-injection
  media / việt / `media được ` / `media ` / `vi` (during typing a held field shows only the taken first letter, by design)
- full workspace tests + guard: all passed (below)

## Change summary (round 2, D-FB-1)
- Detection: fe-ibus asks GNOME Shell's own context (client name `gnome-shell`) once for surrounding text
  (`RequireSurroundingText`, sent with the ClientCommitPreedit=true reply). For that context only,
  `SetSurroundingText` is read: the cursor offset (no selection) is kept; while a preedit is shown, if the
  cursor moved past where the preedit started and the characters in between are the start of the word in
  progress, the field took the preedit. The text is sliced in place (`char_span`) and compared, never stored.
- Engine: `preedit_taken` hides the preedit without a second commit, remembers the taken start of the word
  (wiped), and holds this field's words until the focus changes (Preedit → Hold in `Context::edit`). At the
  word end the part after the taken start is committed; if Telex changed the taken letters, the whole word
  follows them (`dđược`, accepted once per focus). BackSpace passes to the field once only the taken letters are left.
- Plain fields: unchanged (no report shows the word start → only the anchor moves); other clients' (GTK/Qt
  modules) `SetSurroundingText` still dropped unread; fcitx/xim untouched.
- Residual risk (inherent to Hold through the shell, reported): a held word not ended when the focus moves is
  committed in answer to the shell's Reset/FocusOut and can arrive after the focus change (lands in the next
  field or is dropped). In the e2e the injection-end focus-out still delivered it to the same field.

## Files changed
- crates/ime-core/src/ime.rs, crates/ime-core/src/shared.rs
- crates/fe-ibus/src/session.rs, crates/fe-ibus/src/ibus.rs
- tests: crates/ime-core/tests/taken.rs (new), crates/fe-ibus/tests/protocol.rs, crates/fe-ibus/tests/common/mod.rs
- e2e: tests/e2e/run.sh (controlled input `c`, scenario `controlled` in the default list), tests/e2e/README.md
- team: .ai-dev-team/capabilities.md (3 lines)

## Tests added (red before, green after)
- fe-ibus protocol (regression, AC-4): `a_field_that_takes_the_preedit_into_its_text_gets_each_letter_once`,
  `telex_goes_on_over_letters_the_field_took`, `backspace_in_a_field_that_took_the_preedit_deletes_as_without_an_ime`,
  `gnome_shell_is_asked_once_for_the_surrounding_text_of_its_fields`, `a_field_that_keeps_its_preedit_is_not_changed_by_its_surrounding_text`.
  Red (fe-ibus src unchanged): `left: [] right: [Preedit { text: "", cursor: 0, visible: false, mode: Some(0) }]`,
  `left: [] right: [Other("RequireSurroundingText")]`, `left: [Preedit { text: "m", .. }] right: []`. Green: protocol 27 passed.
- ime-core taken.rs (8): taken preedit not re-committed, Telex over taken letters, `dđược`, held until focus
  change, focus-out commit, BackSpace (2 cases), non-prefix/idle/other caps refused. Red: does not compile
  without `preedit_taken`; green 8/8.
- unit: `char_span_counts_characters`, `the_string_of_a_text_is_read_back_and_other_shapes_are_refused`.
- e2e `controlled`: base binary FAIL `[mmedmedia dđuđươđược vvieviệviệt mmedmedixmedia ]`, fix PASS.

## Commands run + result (round 2)
- `cargo test -p ime-core --locked` → all ok (taken 8/8); `cargo test -p fe-ibus --locked` → 27/12/1/27/15 ok
- `CARGO_TARGET_DIR=$TEAM_WS/qa-artifacts/FB-1/target run-heavy.sh cargo build --release --locked -p vr-telex` → ok
- base: `git archive HEAD` → qa-artifacts/FB-1/base, built to base-target (31 s)
- `VR_TELEX_BIN=<bin> run-heavy.sh bash tests/e2e/run.sh --ime daemon --apps chrome --runs 1 --words 300 --scenarios controlled --skip-install --allow-incomplete --out qa-artifacts/FB-1/e2e-{base,fix}`:
  base `FB-1 FAIL`, fix `FB-1 PASS controlled input holds the 22 characters typed, each once`;
  `AC-2:chrome-1 FAIL replaced 2` (`Doer` vs golden `Doẻ`, corpus line 9) identical in base and fix → not FB-1.
- earlier e2e (fix, chrome+term, scenarios controlled focus focus-kept password toggle): FB-1/AC-3/AC-4/AC-7 PASS;
  term targets "terminal window did not appear" (sandbox env, same command, not code)
- full: `run-heavy.sh cargo test --workspace --locked` → every `test result: ok`, 266 passed, 1 ignored, 0 failed
- guard: `run-heavy.sh sh -c 'cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings'` → exit 0 (clean)
- `rustfmt --edition 2024` on the changed .rs files only
- every sandbox run ended `cleanup: stopped 24 tagged processes`; no vrt-e2e process or /tmp/vrt-e2e.* left

## Out-of-scope issues noticed
- `Doer` → `Doer` instead of golden `Doẻ` in Chrome e2e (seed 20261124, line 9), present on HEAD too.
- not mine: tests/apt/run.sh, tests/deb/run.sh (FB-2).
- repro page variant `restore` (async revert) loses text without an IME (`mio ` at 2 ms/key): page model artefact.

## Reuse
| Needed | Looked in | Result |
|---|---|---|
| headless GNOME + Chrome sandbox, injection, CDP | capabilities.md (T9) | reused tests/e2e/lib.sh, e2e.py; scenario added to tests/e2e/run.sh |
| libibus-like test client | capabilities.md (T5) | extended crates/fe-ibus/tests/common/mod.rs (gnome_shell_context, surrounding, ibus_text) |
| Hold edit mode | ime-core `Edit::Hold` | reused; field-level switch added |

## Rule compliance
| Rule | Status | Evidence |
|---|---|---|
| AC-1 | pass | e2e fix `FB-1 PASS` (base FAIL `mmedmedia…`); repro after2 restore-sync `media` |
| AC-2 | pass | after2 restore-sync `việt`, `media được `, BackSpace `medix<a_`→`media `, `vieet<<`→`vi`; protocol `telex_goes_on_over_letters_the_field_took`, backspace test |
| AC-3 | pass | full workspace tests 266 passed; plain/same/sel/late variants unchanged; e2e AC-3/AC-4/AC-7 PASS; fcitx/xim untouched |
| AC-4 | pass | fe-ibus protocol regression tests red (left [] right [hidden]) → green; e2e `controlled` scenario |
| SEC-1 | pass | no new log or Debug of text; e2e PASS line prints only a length |
| SEC-2 | pass | `taken` wiped (zeroize) in `forget_word`; surrounding text never stored (`char_span` borrows) |
| BASE-10 | pass | related crates per change; full workspace once at the end |
| BASE-11 | pass | nothing staged/committed |
| BASE-14 | pass | builds/e2e/full tests as background tasks |
| BASE-15 | pass | only tagged sandbox processes stopped; live vr-telex.service and user Chrome untouched |
| BASE-16 | pass | Reuse table |
| BASE-17 | pass | nothing installed, no new dependency |
| BASE-18 | pass | no sub-agents |
| BASE-19 | pass | notes kept per step |
| BASE-24 | pass | no staging |
| BASE-25 | pass | guard run as written → exit 0 |
| BASE-34 | pass | the denied `rm -rf` was not worked around (used a new out dir) |
| BASE-37 | pass | replayed in real Chrome before (out1/out2, e2e-base) and after (after2, e2e-fix) |
| BASE-38 | pass | rustfmt only on changed files |
| BASE-51 | pass | originals copied to qa-artifacts/FB-1/*.orig before editing; no temporary mutation used |
| BASE-54 | pass | builds/logs only under qa-artifacts/FB-1 |
| COST-8 | pass | Edit tool / perl -pi; a broken perl edit of session.rs was undone by `cp` from the .orig copy (cmp ok) and redone with Edit |
| COST-9 | pass | nothing left running |
| COST-13 | pass | throwaway scripts in qa-artifacts/FB-1/repro |
n-a: BASE-1, BASE-2, BASE-3, BASE-4, BASE-5, BASE-6, BASE-7, BASE-8, BASE-9, BASE-12, BASE-13, BASE-20, BASE-21, BASE-22, BASE-23, BASE-26, BASE-27, BASE-28, BASE-29, BASE-30, BASE-31, BASE-32, BASE-33, BASE-35, BASE-36, BASE-39, BASE-40, BASE-41, BASE-42, BASE-43, BASE-44, BASE-45, BASE-46, BASE-47, BASE-48, BASE-49, BASE-50, BASE-52, BASE-53, BASE-55 (not exercised: no commit, no dependency, no UI, no data access) · COST-1, COST-2, COST-3, COST-4, COST-5, COST-6, COST-7, COST-10, COST-11, COST-12, COST-14, COST-15, COST-16, COST-17, COST-18, COST-19, COST-20, COST-21, COST-22, COST-23, COST-24, COST-25, COST-26, COST-27, COST-28, COST-29, COST-30, COST-31, COST-32, COST-33, COST-34, COST-35, COST-36, COST-37, COST-38, COST-39 (not exercised by this task)

Decision D-FB-1 (the rule checker takes no decision IDs as rows): pass — detect (cursor offset only) + hide without re-commit + hold until focus change: ime.rs `preedit_taken`, session.rs `field_report`; D35 kept (no DeleteSurroundingText)

## Self-review
- Plain fields: a report only moves the anchor unless the characters between anchor and cursor are the word's start; stale reports after a commit find no anchor (cursor cleared on commit).
- Shell-only scope: watched by client name `gnome-shell`; the name only enables this watch over the client's own fields.
- New state `takes_preedit`/`taken`: cleared on focus change and word end; recover() forgets them via `forget_word`.

Guard output: `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0.
Skills loaded: ai-dev-team:implementation (bug mode).

DONE FB-1
