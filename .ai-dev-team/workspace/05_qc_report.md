
## QC FB-2
Engine: shell only (no browser). .deb = qa-artifacts/FB-2/repack.sh output (v0.1.2 release .deb with working-tree files; cargo-deb absent). Logs in qa-artifacts/FB-2/qc/.
- AC-5: release.yml static grep: build collects the 3 new files (l.110), publish requires exactly 5 files (l.157-158), pinned-key and in-.deb cmp checks (l.184-191), SHA256SUMS covers them (l.194), both upload paths carry them (l.240, create via files[] l.223). tests/apt checks pass. PASS
- AC-6/6c: `tests/apt/run.sh <deb>` via run-heavy: rc 0, PASS, 98 ok, 0 FAIL (apt.log): script exits 0 clean, order download -> sudo install -> apt update -> apt install -> vr-telex-setup as user, refuses root, failed download leaves nothing/temp dir gone, failed apt update stops. PASS
- AC-7: same run + `VR_TELEX_DEB_STRICT=1 tests/deb/run.sh <deb>`: rc 0, PASS, 102 ok, 0 FAIL (deb.log): identical hand-placed files -> one source/keyring, no "kept your"/warning; empty source replaced; edited source kept and removed on remove; remove deletes source + key. PASS
- AC-8/AC-9: README.md l.108-133 "Install with apt": one line, root refusal, fingerprint, "run vr-telex-setup yourself afterwards; the install says so too". Install message check in tests/apt ok. PASS
- Shell quality: `dash -n` vr-telex-apt.sh rc 0. shellcheck 0.11 clean on vr-telex-apt.sh, postinst, postrm, tests/deb/run.sh. tests/apt/run.sh: 5 SC2016 (info) at l.599, 600, 718, 721, 723, exit 1.

### Defect D1 (CI-breaking, low effort)
CI (test.yml l.44-46 and release.yml l.70) runs `shellcheck -x` with no `-S`, so info-level findings fail the step. The same set of files, using the exact CI command, exits 1 with only these 5 SC2016 findings, all in tests/apt/run.sh (lines 599, 600, 718, 721, 723; intentional literal single-quoted strings). The original HEAD tests/apt/run.sh had 0 findings. Repro: `shellcheck -x <CI file list>`. Fix: add `# shellcheck disable=SC2016` before each (with a reason) or use double-quoted strings. Not fixed by QC (no project edits).

## Rule check FB-2
| Rule | Result | Evidence |
|---|---|---|
| AC-5 | pass | release.yml grep, tests/apt static checks ok |
| AC-6 / AC-6c | pass | tests/apt 98 ok, 0 FAIL |
| AC-7 | pass | tests/apt + tests/deb 102 ok, 0 FAIL |
| AC-8 / AC-9 | pass | README l.108-133 |
| Shell quality | FAIL | CI shellcheck exits 1: 5 x SC2016 in tests/apt/run.sh (D1); dash -n ok |

QC_FAIL FB-2

## QC FB-2 re-check round 1 (commit 52bce33)
- CI shellcheck (test.yml:44-46): both commands rc 0, no findings -> D1 closed.
- `tests/apt/run.sh` via run-heavy: rc 0, PASS, 98 ok, 0 FAIL (qc/apt2.log). New asserts present and ok: "a failed download stops ... says so and that nothing changed" and "a failed apt update stops ... and says how to fix or undo it".

| Rule | Result | Evidence |
|---|---|---|
| Shell quality (CI shellcheck) | pass | rc 0 on both CI commands |
| AC-6 / AC-6c (failure messages) | pass | apt2.log lines 87-88 |
| AC-5, AC-7, AC-8, AC-9 | pass | unchanged; tests/apt 98 ok |

QC_PASS FB-2

## QC FB-1
Engine: real Chrome in the tests/e2e headless GNOME Shell sandbox, daemon built at cb41300 (`qa-artifacts/FB-1/qc/target/release/vr-telex`), seed 20261124, 300 words, 1 run. Command: `VR_TELEX_BIN=... run-heavy.sh bash tests/e2e/run.sh --ime daemon --apps chrome --runs 1 --words 300 --seed 20261124 --scenarios "controlled focus focus-kept toggle password fb1x" --skip-install --allow-incomplete` from a copy of tests/e2e (copy adds a plain input `q` and scenario `fb1x`; project tree untouched). Log: `qa-artifacts/FB-1/qc/e2e-qc2.log`. (First run e2e-qc.log had an empty corpus because my copy lacked the golden file; discarded.)
- AC-1 PASS: `RESULT FB-1 PASS controlled input holds the 22 characters typed, each once` (`media được việt media `, after BackSpace/a/Space).
- AC-2 PASS: same run: `vieejt`->`việt`, later `dduowcj`->`được`, `medix`+BackSpace+`a`->`media`. Extra: X1/X2 below.
- AC-3 PASS: AC-3 (window switch `việt`, click elsewhere `đường`), AC-4 toggle (VI->EN 3 ms, EN->VI 1 ms), AC-7 PASS. AC-2:chrome-1 FAIL `replaced 2` (Doer, known, also on base). AC-3:kept FAIL "terminal window did not appear" (sandbox, known). Base-build comparison skipped: dev's e2e-base FAIL / e2e-fix PASS logs exist.
- D-FB-1 cost: PARTIALLY CONFIRMED. X5 fresh focus: `dduowcj aas ` -> `dđược aas ` (cost on the first word, as accepted). But X3c: after Ctrl+Shift to EN and back to VI in the same focus, the first word `dduowcj` again came out `dđược` (c=`media việt vieejt dđược việt `). So the cost recurs after each EN->VI toggle, not only once per focus.
- Extra, focus switch mid-word: X1a typed `media vieejt` in controlled c, Tab: c=`media việt`, q=`` (held word committed into the field it was typed in); X1b typing in q afterwards `việt ` fine. X2a `vieejt dduowcj` in plain q, Shift+Tab: q=`việt được`, c=`` (nothing leaked); X2b typing in c then `việt được ` fine. No word landed in the wrong field. Caveat: Tab in the sandbox keeps the keyboard in the same injection; the dev's noted residual risk (late commit after real focus change) is not excluded for a desktop.
- Extra, Ctrl+Shift: X3a toggle to EN after `media việt `: indicator EN, field unchanged; EN word typed raw (`vieejt`), back to VI indicator VI, works (but see cost above). X4 toggle mid-word: held `việt` committed on toggle (`media việt`), EN typing raw, back to VI `việt` ok.
- SEC-1: scan run: 60 tokens, 4042 files, 617 journal lines, 1 hit: `/tmp/claude-1000/-home-vu-dev-DEV-vr-ide/.../scratchpad/vi.toml` (another project's session scratchpad, 94 KB, mtime during the run; not a product output). All run logs (ime/daemon stderr+stdout, shell, systemd, stderr) clean. Treated as environmental false positive, product SEC-1 pass; the PASS line prints only a length.

## Rule check FB-1
| Rule | Result | Evidence |
|---|---|---|
| AC-1 | pass | FB-1 PASS in e2e-qc2.log |
| AC-2 | pass | FB-1 PASS (Telex, BackSpace); only known `Doer` mismatch |
| AC-3 | pass | AC-3, AC-4, AC-7 PASS; plain q field in fb1x correct |
| D-FB-1 cost | partial | once per focus confirmed (X5); recurs after EN->VI toggle (X3c `dđược`) |
| SEC-1 | pass (env hit) | run logs clean; sole hit is a foreign scratchpad file |

Defects: DEF-1 (minor, within D-FB-1 spirit but wider than stated): accepted cost `dđược` recurs on the first word after an EN->VI toggle inside a held controlled field. Repro: focus controlled input, type `media `, Ctrl+Shift, Ctrl+Shift, type `dduowcj ` -> `dđược`. Artifact: qa-artifacts/FB-1/qc/e2e-qc2.log (X3c). Leader decides accept/fix.

QC_PASS FB-1

## QC FB-3
Engine: bash scenarios of tests/install/run.sh (env -i sandbox, keyfile backend) via run-heavy.sh; logs in qa-artifacts/FB-3/qc/run/. No project file changed.
- AC-10 PASS: switch_keys_off, setup_fresh, fresh_fcitx5 -> both keys `[]` after install, originals saved in manifest (checks "manifest saves switch-input-source[-backward]").
- AC-11 PASS: switch_keys_off (uninstall restores Ctrl+Space / Shift+Ctrl+Space; re-run keeps first saved original), switch_keys_user_edit (user change kept, "kept your change" message), switch_keys_upgrade, switch_keys_default (`--remove` on unset original -> key reset), legacy_rollback.
- AC-12 PASS: install output "Ctrl+Shift is the only switch between Vietnamese and English" and "./uninstall.sh turns them back on"; README Usage table (line 187) has no Ctrl+Space row; remaining Ctrl+Space mentions (README 190-199) are only the restore instructions.
- Shellcheck PASS: both CI commands of test.yml exit 0 (rc 0, no output).
- Run: 7 scenarios, 0 failed.

## Rule check FB-3
| Rule | Result |
|---|---|
| AC-10 | PASS |
| AC-11 | PASS |
| AC-12 | PASS |
| Shell quality (CI shellcheck) | PASS |

Defects: none.
QC_PASS FB-3

## QC FB-1 re-check round 1
Build: `git archive 2a77eab` into qa-artifacts/FB-1/qc/tree2 (no packaging/install edits included), release binary in qc/target2. Sandbox real Chrome, seed 20261124, 300 words, scenarios `controlled focus toggle` + my `fb1y` (tree2 copy only, adds plain input `q`). Logs: qc/e2e-qc3.log; base-binary replay of fb1y: qc/e2e-base3.log.
- DEF-1 closed (harness artifact): Y1 with the toggles inside one injection (`media việt `, Ctrl+Shift, `vieejt `, Ctrl+Shift, `dduowcj ...`): c=`media việt vieejt được việt `, no `dđược`. Base binary shows the original bug on the same steps.
- D-FB-2 (a): `media vie e` then Tab within ~15 ms/key (<400 ms): c=`media viee`, q=`` (nothing in the other field). Typing in q afterwards `việt ` ok. Note: the part left in c is the raw keys `viee`, not `viê`; the same plain-field case (Y2b, Shift+Tab from plain q mid-word) gives `viee` on the base binary too, so it is the engine's Tab handling, not this change. Held part dropped, not committed elsewhere: pass.
- D-FB-2 (b): `media`, 800 ms, Tab: c=`media`, q=``. `vieejt`, 800 ms, Tab: c=`việt`. Pass. Cost as decided: `vie`, pause, `jt` gives `viêviệt` (letters committed after the pause cannot be changed).
- (c): `RESULT FB-1 PASS` (44 characters), `AC-3 PASS`, `AC-4 PASS`, `AC-7`-not-run this time; `SEC-1 PASS ... 93 files, 299 journal lines, 0 hits`. `AC-2:chrome-1` `Doer` replaced 2 is the known base mismatch.

| Rule | Result | Evidence |
|---|---|---|
| AC-1 | pass | FB-1 PASS on 2a77eab |
| AC-2 | pass | FB-1 PASS; Y1/Y3b |
| AC-3 | pass | AC-3 PASS; plain Y2b same as base |
| D-FB-1 | pass | DEF-1 withdrawn; Y1 one-injection toggle gives `được` |
| D-FB-2 | pass | Y2a nothing in other field; Y3/Y3b held text kept after pause |
| SEC-1 | pass | scan 0 hits |

QC_PASS FB-1

## QC FB-3 re-check round 1 (commit 5ccab5f)
- setup_remove_without_backup, uninstall_without_backup: PASS (2 scenarios, 0 failed; logs qa-artifacts/FB-3/qc/run2/).
- Both print, per key, "GNOME's input-source switch shortcut <key> is still off; set it in Settings > Keyboard > Keyboard Shortcuts > Typing, or run: gsettings reset org.gnome.desktop.wm.keybindings <key>"; checks "left off (no value to restore)" prove nothing is reset automatically.
- CI shellcheck commands: both rc 0.

## Rule check FB-3 (re-check)
| Rule | Result |
|---|---|
| AC-11 (no-backup warning, no auto reset) | PASS |
| Shell quality (CI shellcheck) | PASS |

QC_PASS FB-3

## Sign-off
Commit 3905059 (v0.1.4). Engine: shell + real Chrome in the e2e sandbox. Logs in qa-artifacts/signoff/. Build dir was /tmp/vrs-t (the fe-fcitx bus tests bind a unix socket under CARGO_TARGET_TMPDIR; a target dir inside the workspace exceeds the 108-byte socket path limit, a first run there failed 15 bus tests for that reason only). Removed afterwards.
1. `cargo test --workspace --locked`: rc 0, 278 passed, 0 failed, 1 ignored (1-test.log)
2. `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings`: rc 0 (2-guard.log)
3. `bash tests/install/run.sh`: rc 0, 61 scenarios, 0 failed (3-install.log)
4. `bash tests/apt/run.sh`: rc 0, PASS (4-apt.log)
5. `repack.sh` (v0.1.2 binary, working-tree files, version 0.1.4-1; binary not rebuilt) + `VR_TELEX_DEB_STRICT=1 bash tests/deb/run.sh <deb>`: rc 0, PASS, 101 ok, 0 FAIL (5-deb.log)
6. `bash tests/get/run.sh`: rc 0, PASS (6-get.log)
7. CI shellcheck (both commands, shellcheck 0.11.0): rc 0, no findings (7-sc1.log, 7-sc2.log)
8. e2e Chrome, `--ime daemon --apps chrome --runs 1 --words 300 --seed 20261124 --scenarios "controlled focus toggle"` with release daemon built at HEAD: FB-1 PASS (44 chars, each once), AC-3 PASS (việt / đường), AC-4 PASS (toggle VI->EN 2 ms, EN->VI 1 ms), SEC-1 PASS; AC-2:chrome-1 FAIL (1907 vs 1906 chars, replaced 2, known unrelated Doer); AC-10 INCOMPLETE (unit-measured). (8-e2e.log)

## Rule check sign-off
| Rule | Status | Evidence |
|---|---|---|
| AC-1 | pass | e2e FB-1 PASS, controlled input each char once |
| AC-2 | pass | FB-1 task QC (vieejt/dduowcj/BackSpace) + e2e window-switch/controlled PASS; chrome-1 Doer diff known unrelated |
| AC-3 | pass | cargo test 278/0; e2e AC-3, AC-4 PASS |
| AC-4 | pass | regression tests in cargo test (0 failed) + FB-1 e2e scenario |
| AC-5 | pass | tests/apt release.yml checks ok; FB-2 QC |
| AC-6 / AC-6c | pass | tests/apt PASS, tests/get PASS |
| AC-7 | pass | tests/deb strict 101 ok, 0 FAIL |
| AC-8 / AC-9 | pass | tests/apt install message + README check ok |
| AC-10 | pass | tests/install 61/0 (switch_keys_* scenarios) |
| AC-11 | pass | tests/install switch_keys_user_edit/upgrade/default PASS; FB-3 re-check |
| AC-12 | pass | tests/install message checks; FB-3 QC |

Unverified: .deb binary is the v0.1.2 release binary (cargo-deb absent), so the packaged binary at 0.1.4 is not exercised by tests/deb; terminal e2e checks not run (sandbox); AC-2:chrome-1 mismatch pre-existing.

QC_PASS sign-off

## QC P5-1 (commit 64a7f84)
Engine: shell only. Logs in qa-artifacts/P5-1/ (apt.log, get.log, deb.log, install.log). Short dirs not needed: no cargo build was run.
- `tests/apt/run.sh`: rc 0, PASS, 119 ok, 0 FAIL.
- `tests/get/run.sh`: rc 0, PASS.
- repack.sh (v0.1.2 binary, working-tree files) + `VR_TELEX_DEB_STRICT=1 tests/deb/run.sh`: rc 0, PASS, 0 FAIL.
- `tests/install/run.sh switch_keys_off legacy_source_order`: rc 0, 2 scenarios, 0 failed.
- CI shellcheck, both commands: rc 0, no findings.
- vr-telex-apt.sh refusals (apt.log l.98-105, each asserts nothing placed/installed, no sudo call): keyring with another key, keyring with release key plus one more, real fingerprint against throwaway-key release, source not matching signed SHA256SUMS (tampered source), keyring bytes not listed, SHA256SUMS bad signature, SHA256SUMS signed by another key, SUMS missing the source: all refused. Root refusal and failed-download stop before sudo also ok (l.94, l.97).
- Edited source kept: l.87-89 (rerun over edited source `Enabled: no` exits 0, source untouched, one-line "kept" message) and l.95 (package keeps a user-placed edited source and says so).

## Rule check P5-1
| Rule | Status | Evidence |
|---|---|---|
| Wrong key refused before sudo, nothing installed | pass | apt.log l.98-100 |
| Tampered source refused before sudo | pass | apt.log l.101 |
| Bad signature refused before sudo | pass | apt.log l.103-104 |
| Edited source kept | pass | apt.log l.87-89, l.95 |
| AC-6/6c/7 not regressed | pass | tests/apt 119 ok, tests/deb PASS, tests/get PASS |
| Shell lint | pass | shellcheck rc 0 |
| switch_keys_off, legacy_source_order | pass | install.log |

QC_PASS P5-1
