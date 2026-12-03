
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
