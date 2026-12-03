# Review FB-1 — fields that take the preedit (commit cb41300)

Verdict: CHANGES_REQUESTED (code) · ISSUES_FOUND (security: one low)
Tools used: Read, Bash (git show/grep, gresource extract of the installed gnome-shell inputMethod.js), Write (this file), Skill.

## Findings

### 1. [major] crates/ime-core/src/ime.rs:391-415 (focus_out / reset in Hold) + crates/fe-ibus/src/session.rs:751-760 — a held word is committed after the field lost focus: it is dropped, or typed into the next field (a password field, another app)
Confirmed against the installed GNOME Shell 50 `inputMethod.js`: `vfunc_focus_out()` sets `_currentFocus = null` (ClutterInputMethod drops its focus) and then calls `_fullReset()` → `this._context.reset()` and `focus_out()` (async D-Bus). The engine's `CommitText` answer is handled by `_onCommitText` → `this.commit(text)`, which goes to whatever has focus when it arrives: nothing (click on a button, a tile, the page) → the word is lost; a field focused in the same main-loop turn (click into another input, another Chrome tab, another Wayland app) → the word is inserted there. `emit`'s own doc comment (session.rs ~930) already states this ("a CommitText sent after the field lost focus arrives too late"); in Preedit mode Mutter commits the preedit itself, in the new Hold mode nothing does.
Scenario: React login form whose username input is controlled (bakes like the Argo CD box). Type `admin` (taken `a`, `dmin` held), click the password field → username field keeps `a`, `dmin` lands in the password field ahead of the password; login fails, the user cannot see why (masked). Click a search button / result after `media` → search runs with `m`. A click inside the same field mid-word (Reset) inserts the held part at the click position, not after the word.
Not covered by D-FB-1 (its accepted cost is only `dđược`); the notes list it as a residual risk, so it needs a fix or the user's decision.
Fix options (cost each):
- a) Idle commit: in a field that takes the preedit, commit the held letters after ~300–500 ms without a key (timer in fe-ibus, `SharedIme` call that ends the word at the cursor). The word is in the field before a hand reaches the mouse; also gives live-filter boxes something to filter. Cost: a Telex key after the pause appends (same shape as `dđược`).
- b) In a taken field, drop the held part on Reset/FocusOut (never sent to another field; cost: the unfinished word is lost, the first letter stays).
- c) Keep as is and record it in decisions.md as a second accepted cost (user decision).

### 2. [major, uncertain] crates/fe-ibus/src/session.rs:886-930 (`field_report`) — detection assumes no GNOME Shell field reports its preedit as text; an app that does loses letters
`RequireSurroundingText` makes the shell forward reports for every Wayland app (one shell context). A report during a preedit whose cursor moved past the word start by a prefix of the word is read as "the field took it" → `HidePreedit` with no commit. In an app that includes its own preedit in the surrounding text (likely LibreOffice Writer on gtk3/Wayland: Writer inserts the ExtTextInput into the paragraph and `GetSurroundingText` returns the sentence, cursor after the preedit; GTK3 imwayland re-sends surrounding after a preedit change), the hide removes the letters from the document: `vieejt␣` → `iệt ` (first letter of the first word lost once per focus), then the field stays in Hold mode. Chrome `<input>`, Firefox, GTK/Qt line edits and ClutterText exclude the preedit, so they are fine. Not verified (LibreOffice not installed here).
Fix: qc checks LibreOffice Writer (and one Electron editor) on GNOME Wayland with the fix binary; if confirmed, require a second report before acting (a real bake shows the field growing by more than the current preedit — `m` then `mmed` — an in-place preedit never does), or commit the taken text instead of hiding when the next report shows the preedit replaced in place.

### 3. [minor, uncertain] real-stack coverage gaps of the detection
- Units: offsets are taken as characters; a controlled field that already holds Vietnamese text before the first word of a focus was not replayed in real Chrome (protocol test only). If the shell passed bytes, detection fails safe (FB-1 symptom stays). qc: focus a controlled field holding `được `, type `media`.
- The first word is detected only if the field's empty-text report reaches the engine before the first preedit (Shell 50 forwards `''`; Shell 46, which D35 targets, not checked). Without it the first word comes out `mmedia`.
- A bake report that arrives after the next key's preedit was also baked gives one duplicated prefix (`mmedia`); inherent race, no fix without deletes (D35) — note only.

### 4. [low] security — CWE-668: typed text delivered to another field / app (same mechanism as finding 1)
Data path: Hold buffer → `CommitText` after FocusOut/Reset → shell `_onCommitText` → newly focused ClutterInputFocus. Not attacker-triggerable beyond what a page can already read of its own keystrokes; impact is the user's own text in another field (possibly another site's or app's input, or a password field). Fixed by option 1a or 1b.

## Rule check FB-1
| Rule | Result | Evidence |
|---|---|---|
| D-FB-1 | pass (with finding 1 outside its accepted cost) | session.rs `ask_surrounding` / `field_report` keep only `cursor`/`word_start`; ime.rs `preedit_taken` hides without commit, `edit_with` → Hold until `focus_out`; no DeleteSurroundingText path added (`DeleteSurrounding { .. } if shell => Ok(())` unchanged, `caps` keeps `surrounding_text: !shell`) |
| D35 | pass | no new `DeleteSurroundingText`; shell caps never Surrounding |
| AC-1 | pass (code) | protocol `a_field_that_takes_the_preedit_into_its_text_gets_each_letter_once`; e2e `controlled`; real run = qc |
| AC-2 | pass (code) | `telex_goes_on_over_letters_the_field_took`, taken.rs Telex/BackSpace cases; BackSpace pass-through when `composer == taken` (ime.rs ~498) |
| AC-3 | uncertain | plain Chrome/GTK/Qt fields unchanged by construction; other clients' SetSurroundingText still unread (`watches_fields` only for `gnome-shell`); fcitx/xim untouched; LibreOffice-type apps: finding 2 |
| AC-4 | pass | 5 protocol tests + 8 ime-core tests, red evidence in notes |
| SEC-1 | pass | no log/trace/Debug added (grep: no logging in session.rs/ime.rs; `Context` structs derive nothing); e2e PASS line prints `${#exp}` only (run.sh:563); FAIL line prints test words like the existing AC-7 line |
| SEC-2 | pass | `taken` zeroized in `forget_word`/`preedit_taken`; no Display/Debug of key data |
| SEC-4 | pass | surrounding text borrowed from the message (`text_string`, `char_span`) and compared only while a preedit is shown; only `cursor`/`word_start` (u32) kept; non-shell contexts drop the message unread (session.rs ~783) |
| (a) focus-change leak | fail | finding 1 / 4 |
| (b) false positive | uncertain | selection → `at=None`; non-prefix reports only move `word_start` (tested); apps that report the preedit: finding 2 |
| (c) reset on focus / toggle | pass | `focus_out` clears `takes_preedit`; Ctrl+Shift `flush` commits in the same field; `set_enabled(false)` flushes to `pending`; `set_caps` compares `edit()` with `edit_with()` |
| (d) bounded state | pass | `taken` ≤ word (≤ `MAX_WORD_KEYS`), per-context fixed fields, span length capped by `longest` |
| forbid(unsafe_code) | pass | ime-core/src/lib.rs:42, fe-ibus/src/lib.rs:19 unchanged |
| BASE-16 | pass | reuses `Edit::Hold`, test client helpers |

## Files read
- crates/fe-ibus/src/ibus.rs — read
- crates/fe-ibus/src/session.rs — read (diff + `context_call`, `emit`, `caps`, `is_shell`)
- crates/fe-ibus/tests/common/mod.rs — read
- crates/fe-ibus/tests/protocol.rs — read
- crates/ime-core/src/ime.rs — read (diff + `Edit`, `end_word`, `compose`, `focus_*`, `reset`, `process_key`, `set_enabled`)
- crates/ime-core/src/shared.rs — read
- crates/ime-core/tests/taken.rs — read
- tests/e2e/run.sh, tests/e2e/README.md — read
- .ai-dev-team/capabilities.md — read
- .ai-dev-team/workspace/04_dev_FB-1.md — read (notes)
- .ai-dev-team/workspace/02_tasks.md — skipped (board row only)
- outside the diff: /org/gnome/shell/misc/inputMethod.js from the installed libshell-18.so (focus_out/reset/commit order)

REVIEW_FAIL FB-1

## Re-check round 1 (commit 2a77eab, base cb41300)
Verdict: APPROVED (code) · SECURE (no open security finding). Earlier findings:

- **1 / 4 (focus-change leak): closed.** `end_word_on_leave` (ime.rs) drops the held part on `reset` and `focus_out` when `takes_preedit` and sends nothing; other Hold clients still commit (B3). Paths: FocusOut → `stop_waiting` + drop; Reset → same; Destroy → context removed, `stop_waiting`, `destroy_context` actions dropped unsent; a FocusIn of another field is always preceded by `vfunc_focus_out` in the installed shell (ClutterInputMethod focuses out first), so drop + timer clear have already run. Timer: `next_event` polls messages before the pause, so a FocusOut/Reset already on the socket wins; Ctrl+Shift / boundary / `set_enabled(false)` end the word → `holds_back` false → `commit_held` is a no-op. Residual risk, accepted under D-FB-2: a pause commit already sent when the click lands within the same few ms can still arrive after the shell moved focus. Red tests (FocusOut leak, pause) failed on cb41300 and pass now.
- **2 (in-place preedit apps): addressed; the deviation is sound.** The rule I suggested (wait for growth) would bring `mmedia` back in Chrome, because the first bake report looks the same as an in-place one. Acting on the first report and undoing through `preedit_returned` when the cursor comes back to `took_from` gives no letter loss and no stuck Hold for an app that drops its in-place text with the preedit. What the user sees there: the first preedit of a focus flickers once (hidden, shown again); the field is then left alone (`reports_preedit`) until the next focus. Chrome never triggers the undo: baked text keeps the cursor past `took_from`, libibus does not resend an identical report, and a commit or FocusIn clears `took_from`. Residual risk (minor, uncertain): (a) a word-end key or Reset that comes before the app's undo report (within a round trip) still loses the taken letters in such an app; (b) a page that briefly writes an old value back with the cursor at the word start (the async `restore` model) triggers the undo, and FB-1's repeated prefixes come back for that focus. Still unverified on a real LibreOffice.
- **3: covered as far as possible.** Protocol test `a_controlled_field_that_holds_vietnamese_text_gets_each_letter_once` (character offsets) added; a real-Chrome replay with Vietnamese text before the word and the Shell 46 empty-text report stay as notes (if it is missing, the field behaves as before the fix; no loss).

New in the diff:
- [minor] crates/fe-ibus/src/session.rs FocusIn handler (~776): it neither clears `pause` nor drops held letters. If a FocusIn ever came without a FocusOut while letters are held, the pause would commit them into the new field. The installed shell always sends FocusOut first, so this is not reachable today. Fix (defensive): `self.stop_waiting(number)` in FocusIn, and drop held letters in `Ime::focus_in` when `takes_preedit`.
- `Limits.held_commit_pause` is a new public field; every struct literal elsewhere uses `..Limits::default()` (security.rs:390, tests/common), so nothing breaks. The sandbox sets 60 s and the pause test 150 ms with `unasked(pause*4)`, which leaves enough margin.
- SEC-4: `took_from` is a u32 offset; the surrounding text is still only borrowed; `taken` is zeroized before every overwrite (`commit_held`, `preedit_returned`) and dropped letters are wiped through `forget_word`. No logging added.

### Rule check FB-1 (round 1)
| Rule | Result | Evidence |
|---|---|---|
| D-FB-1 | pass | detect/hide/hold unchanged; in-place undo adds no commit or delete |
| D-FB-2 | pass | `end_word_on_leave` drops on Reset/FocusOut; `wait_for_pause` → `pause_ended` → `commit_held` after `HELD_COMMIT_PAUSE` 400 ms, only for `gnome-shell` contexts while `holding` |
| D35 | pass | no DeleteSurroundingText; `caps` unchanged |
| AC-1 | pass (code) | protocol pause/Vietnamese tests; e2e `controlled` extended (qc runs it) |
| AC-2 | pass (code) | Telex after toggle and after a pause (`a_word_goes_on_after_a_pause`); BackSpace pass-through unchanged |
| AC-3 | pass | the timer and the drop apply only when `takes_preedit`; in-place apps keep their preedit (`a_field_that_reports_its_preedit_in_place_keeps_its_preedit`); the plain preedit field gets no pause commit (test) |
| AC-4 | pass | 3 protocol tests red on cb41300 → green; ime-core drop tests red under mutation |
| SEC-1 / SEC-2 | pass | no log or Debug added; zeroize on drop and on overwrite |
| SEC-4 | pass | only `cursor`/`word_start`/`took_from` offsets kept |
| (a) leak | pass | finding 1/4 closed; residual few-ms race accepted by D-FB-2 |
| (b) false positive | pass (uncertain on real LibreOffice) | undo path; residual risk noted |
| (c) focus/toggle reset | pass | `focus_out` clears `takes_preedit`/`reports_preedit`; toggle keeps holding in the same focus (test) |
| (d) bounded state | pass | one `pause` per session; offsets only |
| forbid(unsafe_code) | pass | unchanged |

### Files read (round 1)
crates/fe-ibus/src/lib.rs, crates/fe-ibus/src/session.rs, crates/fe-ibus/tests/common/mod.rs, crates/fe-ibus/tests/protocol.rs (new tests), crates/fe-ibus/tests/security.rs:385-395 (Limits literal), crates/ime-core/src/ime.rs, crates/ime-core/src/shared.rs, tests/e2e/run.sh, tests/e2e/README.md — read; crates/ime-core/tests/taken.rs — skipped (covered by the notes' red/green evidence; the engine paths were read in ime.rs); team files (01_spec, 02_tasks, 05_qc_report, decisions, 04_dev notes §Fix round 1) — notes and D-FB-2 read, the rest skipped (not code).

REVIEW_PASS FB-1

## Re-check quick pass 1 (commit 5fbd70b)
Verdict: APPROVED. The round-1 FocusIn finding (minor) is fixed.
- crates/fe-ibus/src/session.rs FocusIn: `stop_waiting(number)` runs before `ime.focus_in`, so no pause commit can follow a FocusIn.
- crates/ime-core/src/ime.rs `Ime::focus_in`: when `takes_preedit` is set, the held letters are dropped (`forget_word` → zeroize); the existing empty-word branch then clears `takes_preedit` and `reports_preedit`, and the new field gets a preedit again. Nothing is committed, so nothing can land in the new field. A FocusIn after a normal FocusOut finds `takes_preedit` already false and is unchanged; the in-place undo path (`reports_preedit`, `takes_preedit` false) is untouched.
- Tests: protocol and ime-core `a_focus_in_without_a_focus_out_drops_the_held_letters` are red before the fix (`Commit("edia")`) and green after; no CommitText in the answer or within 4× the pause.
- Nothing new found. `overflowed` is reset along with the word, which matches `end_word_on_leave`.

### Rule check FB-1 (quick pass 1)
| Rule | Result | Evidence |
|---|---|---|
| D-FB-2 | pass | held letters never committed on FocusIn/FocusOut/Reset; timer stopped on all three |
| D35 | pass | no DeleteSurroundingText |
| AC-3 | pass | change only when `takes_preedit`; other FocusIn paths unchanged |
| AC-4 | pass | two red → green tests (notes, Quick pass 1) |
| SEC-1 / SEC-2 / SEC-4 | pass | no logging; dropped letters zeroized; no text stored |
| (a) leak | pass | FocusIn path closed |
| forbid(unsafe_code) | pass | unchanged |

### Files read (quick pass 1)
crates/fe-ibus/src/session.rs, crates/ime-core/src/ime.rs, crates/fe-ibus/tests/protocol.rs, crates/ime-core/tests/taken.rs — read (diff); team files (02_tasks, 04_dev notes, 05_qc_report) — notes § Quick pass 1 read, the rest skipped (not code).

REVIEW_PASS FB-1
