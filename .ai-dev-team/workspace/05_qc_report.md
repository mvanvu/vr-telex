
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
