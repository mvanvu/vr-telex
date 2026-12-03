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

## Round 2 rule table (superseded by the Rule compliance table of Fix round 1 below)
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

(round 2 ended DONE FB-1)

## Fix round 1 (fresh developer, from these notes + 05_review_FB-1.md + QC FB-1 + D-FB-2)
### Progress
- read: notes, review (findings 1-4), QC FB-1 (DEF-1), D-FB-1/D-FB-2, cb41300 code; originals copied to qa-artifacts/FB-1/r1/orig
- tests: ime-core taken.rs: focus-out/reset tests now expect the held part dropped; added pause (commit_held/holding), toggle, in-place-report tests; ime.rs/shared.rs: end_word_on_leave, commit_held, holding, preedit_returned, reports_preedit → taken 13/13 green
- session.rs: a perl edit with a pipe delimiter broke the file; restored by cp from r1/orig (cmp ok), redone with the Edit tool
- fe-ibus: Limits.held_commit_pause (HELD_COMMIT_PAUSE 400 ms), session pause timer (next_event Pause), took_from undo in field_report; 5 protocol tests added → protocol 32/32 green
- red: new protocol.rs against cb41300 src (git archive in r1/red, Limits field added there only): 3 FAILED (FocusOut leak `left: [Commit("dmin")]`, pause `left: []` right `[Commit("edia")]`, in-place `left: []` right `[Preedit "m"]`); toggle + "được " tests green on cb41300 too
- red (ime-core, mutation of end_word_on_leave, cp back + cmp ok): focus-out and reset tests FAILED, green after
- related: `cargo test -p ime-core --locked` all ok (taken 13/13); `cargo test -p fe-ibus --locked` all ok (protocol 32/32)
- guard + full workspace: exit 0; 276 passed, 0 failed, 1 ignored
- release build (r1/target, 40 s) + e2e controlled/focus/toggle in Chrome: FB-1 PASS (44 chars), AC-3 PASS, AC-4 PASS, SEC-1 PASS 0 hits; AC-2:chrome-1 FAIL = known `Doer` (line 9 col 29, same as base); cleanup stopped 24 tagged processes, no /tmp/vrt-e2e.* left

### Per finding
**1. [major, review 1 + low 4] held word committed on Reset/FocusOut reaches the next field — fixed (D-FB-2 (a)+(b)).**
- Change: ime-core `Context::end_word_on_leave` (ime.rs): in a field that takes the preedit, `reset` and `focus_out` drop the letters held back (wiped, `forget_word`) instead of committing them; what the field already holds stays. Other Hold clients (no preedit, no surrounding) still commit on both (AC-3, test `only_a_field_that_took_the_preedit_holds_for_a_pause`).
- Pause commit: new `Ime::holding` / `Ime::commit_held` (+ `SharedIme` wrappers). `commit_held` commits the held part (the word minus what the field holds) and makes the whole word so far the field's `taken` text, so the word goes on over it like over taken letters (Telex after a pause → whole word follows, e.g. `vie`‖`ejt` → `vieviệt`, the D-FB-2 accepted cost; BackSpace then deletes in the field).
- Timer path: the daemon had none in fe-ibus; smallest way: `Session.pause: Option<(context, Instant)>` and a third source in `next_event` (`sleep_until`, polled after messages and the mode watch, so a queued `FocusOut` always wins). Armed after every key event of a `gnome-shell` context while `holding`; cleared on FocusIn/FocusOut/Reset/Destroy; on expiry `pause_ended` → `commit_held` → `emit` (field still focused, since no FocusOut came). Delay = `Limits.held_commit_pause`, default `fe_ibus::HELD_COMMIT_PAUSE` = 400 ms (lib.rs). Test sandbox config sets 60 s so held-word tests never flake on a slow machine; the pause test sets 150 ms.
- Tests: protocol `letters_held_in_a_field_that_took_the_preedit_never_reach_another_field` (FocusOut, then a password field, then Reset: no CommitText) — red on cb41300 `left: [Commit("dmin")] right: []`, green after; protocol `held_letters_go_into_the_field_after_a_pause_without_a_key` (Commit("edia") unasked after the pause; FocusOut after it sends nothing; word goes on after a pause; plain preedit field never commits on a pause) — red on cb41300 `left: [] right: [Commit("edia")]`, green after; ime-core `a_word_held_in_the_field_is_dropped_on_focus_out`, `later_words_in_the_field_are_held_until_the_focus_changes` (reset part) — red under mutation (end_word_on_leave forced to commit), green after; `the_held_letters_go_to_the_field_after_a_pause`, `a_word_goes_on_after_a_pause`.
- Evidence real stack: e2e `controlled` second injection `medi`, 0.8 s pause, `a`, Space, `vieejt`, 0.8 s pause, then the injection-end FocusOut (which now drops held letters): field `… media việt` → FB-1 PASS.
- Residual (inherent, noted): a CommitText of the pause that is already on the wire when the user clicks within the same instant can still arrive after the shell moved its focus (sub-millisecond window); an unfinished word clicked away from within 400 ms loses its held part (D-FB-2 cost).

**2. [major, uncertain] apps that report their preedit in place — fixed, with a different detection than "text grew by more than the preedit" (deviation, reason below).**
- Why not the literal rule: in Chrome the first bake report (`m` cur=1 after preedit `m`) is identical to an in-place report; waiting for a report where the text grew by more than the preedit means the next prefix is already baked (`mme` / `mmed`), so every first word of a focus would come out `mmedia` (AC-1 broken again; D35 forbids deleting it).
- Change: the take still acts on the first report, then is confirmed: session `Context.took_from` keeps where the taken word started; a later report with the cursor back there (the app dropped its in-place preedit text when the preedit was hidden) calls new `Ime::preedit_returned`, which leaves Hold, shows the whole word as a preedit again and sets `reports_preedit` so the field is not watched again until the focus changes. Chrome keeps baked text, so its cursor never comes back to the start (cleared on any commit, FocusIn). No letter is lost and the field is not stuck in Hold; cost in such an app: one hide/show flicker of the first preedit per focus.
- Test: protocol `a_field_that_reports_its_preedit_in_place_keeps_its_preedit` — red on cb41300 `left: [] right: [Preedit { text: "m", .. }]`, green after (word ends as `Commit("media")`); ime-core `a_field_that_shows_its_preedit_as_its_text_gets_it_back`.
- Still unverified on a real LibreOffice (not installed); relies on GTK3 im-wayland sending a report after the preedit change, as the review describes.

**3. [minor, qc DEF-1] `dđược` again after Ctrl+Shift EN→VI — not an engine defect; covered by tests, no code change needed for it.**
- Root cause of the QC observation: every `e2e.py inject` call adds and removes the virtual keyboard; the removal makes Mutter/GNOME Shell send FocusOut (round-2 shell trace: `shell->eng Reset / FocusOut (only at the end of the injection)`), so X3a/X3b/X3c in qc fb1x were three focuses, and the third began with detection again (= the accepted once-per-focus cost). The toggle path never clears `takes_preedit` (only FocusIn with empty word / FocusOut do).
- Tests (green on cb41300 and after; red→green not possible because the engine already behaves as expected): protocol `ctrl_shift_keeps_a_field_that_took_the_preedit_holding`, ime-core `ctrl_shift_keeps_the_field_holding`. Real stack: e2e `controlled` now does Ctrl+Shift, `vieejt` in EN, Ctrl+Shift, `dduowcj` inside one injection → `vieejt được` (no `dđược`) → FB-1 PASS.

**4. [minor, review 3] controlled field already holding Vietnamese text — test added.**
- Protocol `a_controlled_field_that_holds_vietnamese_text_gets_each_letter_once`: field `được `, cursor 5 (characters), type `media` → report `được m` cur 6 → hidden, `Commit("edia")`, then `vieejt` → `Commit("việt")`. Green on cb41300 and after (coverage).
- Shell 46 empty-text report (note only): the first word of a focus is detected only if the field's report reaches the engine before the first preedit. Shell 50 forwards `''`; Shell 46 not checked here. Without that report the first word stays as before the fix (`mmedia` shape) and later words are detected as usual.

### New states (round 1)
| State | quit / teardown | Esc / cancel | input changes | second request | never returns |
|---|---|---|---|---|---|
| `Session.pause` (timer) | session dropped with the connection; `Destroy` clears it | Reset/FocusOut clear it, held letters dropped | each key re-arms; Ctrl+Shift/boundary ends the word → `holding` false → cleared | one at a time per session; another context's key only clears its own | `emit` bounded by SEND_TIMEOUT (5 s) → connection closed |
| `Context.took_from` | gone with the context | cleared by FocusIn, any commit | page clearing the field mid-word → cursor at start → word shown as preedit again (no loss) | `preedit_returned` returns None when no taken word | — |
| ime `reports_preedit` | wiped with context | cleared on FocusOut / FocusIn with no word | — | blocks only `preedit_taken` | — |
Data-loss cases have a test each: drop on FocusOut/Reset (`letters_held…`, `…dropped_on_focus_out`), pause commit before focus loss (`held_letters_go_into_the_field…`), in-place undo (`a_field_that_reports…`).

### Files changed (round 1)
- crates/ime-core/src/ime.rs, crates/ime-core/src/shared.rs
- crates/fe-ibus/src/lib.rs (`Limits.held_commit_pause`, `HELD_COMMIT_PAUSE`), crates/fe-ibus/src/session.rs
- tests: crates/ime-core/tests/taken.rs, crates/fe-ibus/tests/protocol.rs, crates/fe-ibus/tests/common/mod.rs
- e2e: tests/e2e/run.sh (`controlled`: toggle inside the focus, pause injection), tests/e2e/README.md
- Not mine (changed by others meanwhile, untouched): README.md, packaging/common.sh, tests/install/run.sh, team files 01_spec.md/02_tasks.md/05_qc_report.md/decisions.md

### Commands (round 1, trimmed)
- `cargo test -p ime-core --locked` → every `test result: ok` (taken 13 passed)
- `cargo test -p fe-ibus --locked` → every `test result: ok` (protocol 32 passed, 2.29 s)
- red tree: `git archive cb41300` → r1/red + new tests; `CARGO_TARGET_DIR=r1/red-target run-heavy.sh cargo test -p fe-ibus --locked --test protocol` → `29 passed; 3 failed` (log r1/red-protocol.log)
- guard: `run-heavy.sh sh -c 'cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings'` → exit 0 (r1/guard.log)
- `run-heavy.sh cargo test --workspace --locked` → exit 0, 276 passed, 0 failed, 1 ignored (r1/workspace-tests.log)
- `CARGO_TARGET_DIR=r1/target run-heavy.sh cargo build --release --locked -p vr-telex` → ok
- `VR_TELEX_BIN=r1/target/release/vr-telex run-heavy.sh bash tests/e2e/run.sh --ime daemon --apps chrome --runs 1 --words 300 --seed 20261124 --scenarios "controlled focus toggle" --skip-install --allow-incomplete --out r1/e2e` →
  `RESULT FB-1 PASS controlled input holds the 44 characters typed, each once` · `RESULT AC-3 PASS …` · `RESULT AC-4 PASS …` · `RESULT SEC-1 PASS … 0 hits` · `RESULT AC-2:chrome-1 FAIL … replaced 2` (known `Doer`, line 9 col 29, also on base) · `cleanup: stopped 24 tagged processes`
- `rustfmt --edition 2024` on the 7 changed .rs files only

### Self-review (round 1)
- AC-3: only `gnome-shell` contexts get the timer; `end_word_on_leave` changes behaviour only when `takes_preedit`; Preedit/Surrounding/Hold clients, fcitx/xim unchanged (full workspace green, e2e AC-3/AC-4 PASS).
- D35: no DeleteSurroundingText added; shell caps unchanged.
- SEC-1/2/4: no log/print/Debug added; dropped letters wiped via `forget_word` (zeroize); `taken` zeroized before every overwrite in `commit_held` / `preedit_returned`; surrounding text still only borrowed; only offsets (`took_from`) kept.
- `next_event` polls messages before the pause, so a queued FocusOut/Reset is handled before an expired pause.

## Reuse (round 1)
| Needed | Looked in | Result |
|---|---|---|
| timer in the session loop | session.rs `next_event`, capabilities.md | extended `next_event` with a `sleep_until` source; no new task/thread |
| continue a word over text the field holds | ime.rs `taken` (round 2) | reused for the pause commit (`commit_held` sets `taken`) |
| red tree of the old code | round-2 notes (`git archive` base) | same method in r1/red |
| e2e of a controlled field | tests/e2e/run.sh `controlled` | extended in place |

## Fix round 1 rule table (superseded by the Rule compliance table of Quick pass 1 below)
| Rule | Status | Evidence |
|---|---|---|
| AC-1 | pass | e2e r1 `FB-1 PASS controlled input holds the 44 characters typed, each once`; protocol `a_controlled_field_that_holds_vietnamese_text_gets_each_letter_once`, `a_field_that_takes_the_preedit_into_its_text_gets_each_letter_once` |
| AC-2 | pass | e2e controlled (Telex `được`/`việt`, BackSpace, after toggle and after a pause); taken.rs `a_word_goes_on_after_a_pause`; AC-2:chrome-1 only the known `Doer` line |
| AC-3 | pass | workspace 276 passed; `only_a_field_that_took_the_preedit_holds_for_a_pause` (Hold client still commits on focus out); protocol plain preedit field gets no pause commit; e2e AC-3/AC-4 PASS |
| AC-4 | pass | red→green: protocol FocusOut leak, pause, in-place (3 FAILED on cb41300, r1/red-protocol.log); ime-core drop tests red under mutation |
| SEC-1 | pass | no logging added; e2e SEC-1 leak scan 0 hits |
| SEC-2 | pass | held letters wiped on drop (`forget_word` → zeroize); `taken` zeroized before overwrite |
| SEC-4 | pass | surrounding text borrowed only; only cursor offsets (`took_from`) stored |
| BASE-10 | pass | related crates, then workspace once |
| BASE-11 | pass | no staging/commit/stash/checkout |
| BASE-14 | pass | guard+workspace, build+e2e run as background tasks, no sleep loops |
| BASE-15 | pass | only the e2e's tagged sandbox processes stopped (by the script); live vr-telex.service and user Chrome untouched |
| BASE-16 | pass | Reuse (round 1) table |
| BASE-17 | pass | nothing installed, no new dependency (tokio `sleep_until` already in use) |
| BASE-18 | pass | no sub-agents |
| BASE-19 | pass | progress lines per step under Fix round 1 |
| BASE-24 | pass | nothing staged |
| BASE-25 | pass | guard exactly as written → exit 0 |
| BASE-34 | pass | a hook refused a notes write with a backtick; rewritten with a quoted heredoc, not worked around |
| BASE-37 | pass | replayed in real Chrome sandbox after the fix (r1/e2e); before = round-2/QC logs |
| BASE-38 | pass | rustfmt on the changed files only |
| BASE-51 | pass | originals in r1/orig; ime.rs mutation from r1/ime.rs.fixed, `cp` back + `cmp` ok; broken session.rs restored by `cp` from r1/orig + `cmp` ok |
| BASE-54 | pass | builds, logs, red tree, e2e output only under qa-artifacts/FB-1/r1 |
| COST-8 | pass | Edit tool for code; perl -pi only for small replacements; one failed perl edit undone by cp |
| COST-9 | pass | nothing left running (background tasks exited; e2e cleanup stopped its 24 processes; 0 /tmp/vrt-e2e.*) |
| COST-13 | pass | throwaway red tree in qa-artifacts/FB-1/r1 |
| COST-26 | pass | per-change related runs only (taken, protocol, the two crates); workspace once |
| COST-31 | pass | Self-review (round 1) section |
n-a: BASE-1, BASE-2, BASE-3, BASE-4, BASE-5, BASE-6, BASE-7, BASE-8, BASE-9, BASE-12, BASE-13, BASE-20, BASE-21, BASE-22, BASE-23, BASE-26, BASE-27, BASE-28, BASE-29, BASE-30, BASE-31, BASE-32, BASE-33, BASE-35, BASE-36, BASE-39, BASE-40, BASE-41, BASE-42, BASE-43, BASE-44, BASE-45, BASE-46, BASE-47, BASE-48, BASE-49, BASE-50, BASE-52, BASE-53, BASE-55 (not exercised: no commit, no dependency, no UI screen, no data access) · COST-1, COST-2, COST-3, COST-4, COST-5, COST-6, COST-7, COST-10, COST-11, COST-12, COST-14, COST-15, COST-16, COST-17, COST-18, COST-19, COST-20, COST-21, COST-22, COST-23, COST-24, COST-25, COST-27, COST-28, COST-29, COST-30, COST-32, COST-33, COST-34, COST-35, COST-36, COST-37, COST-38, COST-39 (not exercised by this round)

Decisions (rows not taken by the checker): D-FB-1 pass (detect + hide + hold, plus the in-place undo); D-FB-2 pass (pause commit `HELD_COMMIT_PAUSE` 400 ms + drop on Reset/FocusOut); D35 pass (no DeleteSurroundingText).

Guard output: `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0.
Skills loaded: ai-dev-team:implementation (fix mode).

(fix round 1 ended DONE FB-1)

## Quick pass 1 (review re-check: FocusIn without FocusOut)
### Progress
- read: coordinator brief + 05_review_FB-1.md re-check; copies of ime.rs, session.rs, protocol.rs, taken.rs in qa-artifacts/FB-1/r1/qp1
- red: protocol `a_focus_in_without_a_focus_out_drops_the_held_letters` (pause 150 ms) → `left: [Commit("edia")] right: []`; ime-core `a_focus_in_without_a_focus_out_drops_the_held_letters` → FAILED (taken.rs:319, still holding)
- code: ime.rs `Ime::focus_in` drops held letters (`forget_word`, zeroize) when `takes_preedit`, then the existing empty-word branch clears `takes_preedit`/`reports_preedit`; session.rs FocusIn calls `stop_waiting(number)` first
- green: `cargo test -p ime-core --locked` all ok (taken 14/14); `cargo test -p fe-ibus --locked` all ok (protocol 33/33)
- guard through run-heavy.sh → exit 0 (qa-artifacts/FB-1/r1/qp1/guard.log)

### Finding (review re-check, minor) — fixed
- Change: FocusIn without a FocusOut first is treated as another field: the pause timer of that context is stopped and the letters held back in a field that took the preedit are dropped, never committed; the new focus starts without hold (preedit again). Behaviour changes only there; FocusIn with no held word is as before.
- Tests: protocol `a_focus_in_without_a_focus_out_drops_the_held_letters` (no CommitText in the FocusIn answer nor after 4× the pause; next word gets a preedit) red → green; ime-core `a_focus_in_without_a_focus_out_drops_the_held_letters` red → green.
- Files: crates/ime-core/src/ime.rs, crates/fe-ibus/src/session.rs, crates/fe-ibus/tests/protocol.rs, crates/ime-core/tests/taken.rs (rustfmt on these 4 only).
- No e2e (per brief). Not mine: commit e285e98 (packaging/**).

### Commands (quick pass 1, trimmed)
- `cargo test -p fe-ibus --locked --test protocol a_focus_in_without` (before fix) → `FAILED. 0 passed; 1 failed` `left: [Commit("edia")]`
- `cargo test -p ime-core --locked --test taken a_focus_in_without` (before fix) → `FAILED. 0 passed; 1 failed`
- `cargo test -p ime-core --locked` → every `test result: ok` (taken 14 passed)
- `cargo test -p fe-ibus --locked` → every `test result: ok` (protocol 33 passed, 2.45 s)
- `run-heavy.sh sh -c 'cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings'` → exit 0

## Rule compliance
| Rule | Status | Evidence |
|---|---|---|
| AC-1 | pass | unchanged since fix round 1 (e2e r1 FB-1 PASS 44 chars); new FocusIn test keeps the field's letters once |
| AC-2 | pass | taken.rs / protocol Telex tests all green (taken 14, protocol 33) |
| AC-3 | pass | change only when `takes_preedit`; all fe-ibus and ime-core tests green (plain, Hold, Surrounding, address, password) |
| AC-4 | pass | protocol + ime-core `a_focus_in_without_a_focus_out_drops_the_held_letters` red → green |
| SEC-1 | pass | no logging added |
| SEC-2 | pass | dropped letters wiped via `forget_word` (zeroize) |
| SEC-4 | pass | no text stored; offsets only |
| BASE-10 | pass | related crates only (fe-ibus, ime-core) per brief |
| BASE-11 | pass | nothing staged/committed |
| BASE-14 | pass | no sleep loops; runs finished in the foreground limit |
| BASE-15 | pass | nothing started that outlives the commands |
| BASE-16 | pass | reused `stop_waiting`, `forget_word` |
| BASE-17 | pass | no dependency or tool change |
| BASE-18 | pass | no sub-agents |
| BASE-19 | pass | progress lines under Quick pass 1 |
| BASE-24 | pass | nothing staged |
| BASE-25 | pass | guard exactly as written → exit 0 |
| BASE-38 | pass | rustfmt on the 4 changed files only |
| BASE-51 | pass | copies of the 4 files in qa-artifacts/FB-1/r1/qp1 before editing; no mutation needed (tests written before the fix) |
| BASE-54 | pass | guard log in qa-artifacts/FB-1/r1/qp1 |
| COST-8 | pass | Edit tool for code |
| COST-9 | pass | nothing left running |
| COST-26 | pass | related tests only, no workspace or e2e run |
| COST-31 | pass | self-review: FocusIn path is the only behaviour change; `focus_in` with no held word untouched |
n-a: BASE-1, BASE-2, BASE-3, BASE-4, BASE-5, BASE-6, BASE-7, BASE-8, BASE-9, BASE-12, BASE-13, BASE-20, BASE-21, BASE-22, BASE-23, BASE-26, BASE-27, BASE-28, BASE-29, BASE-30, BASE-31, BASE-32, BASE-33, BASE-34, BASE-35, BASE-36, BASE-37, BASE-39, BASE-40, BASE-41, BASE-42, BASE-43, BASE-44, BASE-45, BASE-46, BASE-47, BASE-48, BASE-49, BASE-50, BASE-52, BASE-53, BASE-55 (not exercised: no commit, no dependency, no UI, no denial, no live-app replay per brief) · COST-1, COST-2, COST-3, COST-4, COST-5, COST-6, COST-7, COST-10, COST-11, COST-12, COST-13, COST-14, COST-15, COST-16, COST-17, COST-18, COST-19, COST-20, COST-21, COST-22, COST-23, COST-24, COST-25, COST-27, COST-28, COST-29, COST-30, COST-32, COST-33, COST-34, COST-35, COST-36, COST-37, COST-38, COST-39 (not exercised by this pass)

Decisions: D-FB-2 pass (held letters never reach another field, now also on FocusIn); D35 pass.
Guard output: `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0.

DONE FB-1
