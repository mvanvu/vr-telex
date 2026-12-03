# FB-2 Install with apt (second method, one line)
Task: release publishes vr-telex-apt.sh + vr-telex.gpg + vr-telex.sources; postinst handles hand-placed files; README "Install with apt"; apt test.

## Progress
- read: spec FB-2 section, D-APT-2/3, packaging/deb/{postinst,postrm,prerm,vr-telex.sources}, release.yml, tests/apt/run.sh, tests/deb/run.sh, README Install, RELEASING.md
- prototype: unprivileged `dpkg --root --force-not-root --force-script-chrootless` and `apt-get install` via `Dir::Bin::dpkg` wrapper work (dpkg 1.23.7, apt 3.2.1); dpkg overwrites an unowned hand-placed keyring silently; `wget -qO` leaves a 0-byte file on failure; apt accepts an empty .sources.
- originals copied to qa-artifacts/FB-2/orig.* before edits
- red tests/deb (empty source) -> postinst fix -> green
- red tests/apt (README line flow + release.yml) written
- 11:19 SCOPE CHANGE from leader (user): no long `&&` chain; a short POSIX script packaging/get/vr-telex-apt.sh, released as an asset in signed SHA256SUMS, run as `wget -qO- https://github.com/mvanvu/vr-telex/releases/latest/download/vr-telex-apt.sh | sh`; refuse root; downloads to a temp file then `sudo install -m 0644`; `sudo apt update`; `sudo apt install -y vr-telex`; `vr-telex-setup` as the user. Replaces AC-6b. vr-telex-install.sh unchanged. The README-line flow in tests/apt was replaced by a script flow (PATH stubs).
- script + test flow, release.yml, README, RELEASING -> green; mutation red-proofs; final runs; guard rc 0
- leader addition: test.yml shellcheck list + vr-telex-apt.sh; YAML ok; original in qa-artifacts/FB-2/orig..github_workflows_test.yml

## Change summary
- `packaging/get/vr-telex-apt.sh` (new, 30 lines with comments): `set -eu`; whole body in `main` (a truncated `| sh` download runs nothing); refuses uid 0; `mktemp -d` (removed on exit, HUP/INT/TERM exit); wget both files as the user into the temp dir (a failed download changes nothing on the system); `sudo install -m 0644` to `/usr/share/keyrings/vr-telex.gpg` and `/etc/apt/sources.list.d/vr-telex.sources`; `sudo apt update`; `sudo apt install -y vr-telex`; `vr-telex-setup` without sudo. No test seams (no env-overridable URL).
- `packaging/deb/postinst`: an existing source that is an empty regular file (what a failed download by hand leaves) is written like a missing one; a symlink or non-empty file is kept as before (an edit is kept, byte-identical copy is silent). The source template `packaging/deb/vr-telex.sources` is deliberately NOT changed: any byte change would make postinst print "kept your …" on every upgrade of an existing install.
- `packaging/deb/postrm`: unchanged — it already removes the source on remove/purge, and dpkg removes the keyring (a package file that overwrote the hand-placed copy). Proven by tests/apt.
- `.github/workflows/release.yml`: build job collects `packaging/get/vr-telex-apt.sh packaging/deb/vr-telex.gpg packaging/deb/vr-telex.sources` with the .deb and install script, and shellchecks vr-telex-apt.sh; publish job requires exactly these 5 files, refuses a `vr-telex.gpg` that is not byte-equal to the pinned key (`gpg --dearmor packaging/apt/vr-telex.asc`, fpr already checked = 2C30E91F…5329B85) and refuses either apt file when it differs from the copy inside the .deb (`dpkg-deb -x`); SHA256SUMS covers the .deb, both scripts and both apt files (signed as before); 12 files expected; both upload paths (create, re-run with --clobber) carry the 3 new assets. Gates unchanged: environment `apt-release`, tag-on-master check, pinned fingerprint; secrets only in the publish step.
- `README.md`: new "### Install with apt" section right after the existing release install (the wget|sh install line stays the main method): the one line, what it does, root refusal, Signed-By only, fingerprint `2C30E91F97E5A566BEFF373736C30B9165329B85` + `gpg --show-keys /usr/share/keyrings/vr-telex.gpg`, how to read the script first, "run vr-telex-setup yourself if you install another way" (AC-8), update/remove as above (remove takes the key and source too).
- `packaging/get/RELEASING.md`: asset list + the apt-script paragraph, "twelve files".
- `tests/deb/run.sh`: hand-placed identical source (silent take-over, postrm removes it) and empty source (replaced) cases.
- `tests/apt/run.sh`: `new_aptroot` (throwaway root; apt-get install runs real dpkg into it as the user via `Dir::Bin::dpkg` wrapper); a section that runs `sh < vr-telex-apt.sh` under `env -i` with PATH stubs (sudo: only the two `install -m 0644` targets and `apt update` / `apt install -y vr-telex`, mapped into the clean root; wget: only latest/download URLs, mapped to the loopback GitHub-like server; `apt` without sudo refused; vr-telex-setup records the installed status) against a stand-in package with the real maintainer scripts; release.yml static checks for the new assets.

## Files changed
- packaging/get/vr-telex-apt.sh (new)
- packaging/deb/postinst
- .github/workflows/release.yml
- .github/workflows/test.yml (leader addition after the DONE gate: shellcheck list + packaging/get/vr-telex-apt.sh)
- README.md
- packaging/get/RELEASING.md
- tests/apt/run.sh
- tests/deb/run.sh
- .ai-dev-team/capabilities.md (index line)

## Tests added (red before, green after)
tests/deb/run.sh (red: deb-red.log, 2 real failures; green: deb-final.log):
```
FAIL    ... postinst writes the packaged source over it          (empty source, before the postinst fix)
FAIL    ... and does not say it kept a file
-> after: ok  empty source (a failed download): postinst configure exits 0 / ... writes the packaged source over it / ... does not say it kept a file
ok    hand-placed source identical to the packaged one: postinst configure exits 0 / ... is the packaged one / ... does not say it kept a file / ... postrm remove deletes it
```
tests/apt/run.sh (red: apt-red2.log; green: apt-green.log, apt-final-deb.log):
```
red:  FAIL README has an "Install with apt" section / ... with the one line / ... fingerprint
      FAIL release.yml takes vr-telex-apt.sh … / uploads … / lists them in the signed SHA256SUMS
green checks include:
ok    vr-telex-apt.sh exits 0 on a clean system
ok      ... downloads both files as the user, places them with sudo install -m 0644, sudo apt update, sudo apt install -y, then vr-telex-setup as the user
ok      ... the keyring and source came from the latest release's assets
ok    one apt source and one keyring, the packaged ones
ok      ... the keyring is now a file of the package (apt remove takes it away)
ok      ... used only through Signed-By (nothing in trusted.gpg.d)
ok    no *.dpkg-new / -old / -dist files left
ok    no apt warning or error, nothing about kept files, conflicts or conffiles
ok    the install tells the user to run vr-telex-setup
ok    apt-get update after the install: no warning (no duplicate source)
ok    running vr-telex-apt.sh again exits 0 (still one source/keyring, installed)
ok    apt-get remove vr-telex removes the source and the keyring the script placed
ok    vr-telex-apt.sh refuses to run as root (nothing downloaded or changed)
ok    source the user placed and edited before the install: the package keeps it and says so / apt-get remove still removes it
ok    a failed download stops vr-telex-apt.sh before sudo (nothing placed or installed, temp dir gone)
ok    a failed apt update stops vr-telex-apt.sh before the install (vr-telex-setup not run)
ok    release.yml checks the published keyring is the pinned release key
```
Script written before its tests, so red proven by mutation (copy qa-artifacts/FB-2/script.copy, restored, `cmp` ok):
- mut1 (root check removed): `FAIL vr-telex-apt.sh refuses to run as root (nothing downloaded or changed)` (mut1.log)
- mut2 (keyring installed before the 2nd download): `FAIL a failed download stops vr-telex-apt.sh before sudo …`, `FAIL a failed apt update stops …`, 2 step-order checks (mut2.log)

## Commands run + result
- `bash tests/deb/run.sh <deb>` with `VR_TELEX_DEB_STRICT=1` -> `PASS` (101 ok). cargo-deb is NOT installed here (`error: no such command: deb`; BASE-17, not installing), so the .deb is `qa-artifacts/FB-2/repack.sh`: the verified v0.1.2 release .deb (gpgv "Good signature" with packaging/apt/vr-telex.asc, sha256 OK) with every repo-sourced file and maintainer script replaced by the working tree's copy, version 0.1.3-1, tar headers 0/0 like cargo-deb. Only the binary is not rebuilt. CI builds the real one.
- `bash tests/apt/run.sh` -> `PASS` (98 ok); `bash tests/apt/run.sh <repacked deb>` (as CI) -> `PASS` (98 ok)
- `dash -n` / `sh -n` packaging/get/vr-telex-apt.sh, packaging/deb/postinst -> ok; `bash -n` tests/apt/run.sh, tests/deb/run.sh -> ok
- release.yml: PyYAML `safe_load` ok; every `run:` block `bash -n` rc 0
- shellcheck: round 0 not-run (not installed); round 1: exact CI commands rc 0 with shellcheck 0.11.0 (see Fix round 1)
- test.yml (leader addition): PyYAML `safe_load` ok, every `run:` block `bash -n` rc 0; tests/apt does not read test.yml (`grep -n test.yml tests/apt/run.sh` -> no match), so it was not rerun
- guard `$TEAM_BIN/run-heavy.sh sh -c 'cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings'` -> `guard rc=0` (`Finished dev profile … in 10.26s`)

## Deviations from the plan (with reason)
- AC-6b replaced by the 11:19 scope change (script + one `wget | sh` line, see Progress).
- The script overwrites an existing `/etc/apt/sources.list.d/vr-telex.sources` (running it is an explicit request to (re)add the source). The "edited file is kept" rule (AC-7) stays a package rule (postinst), tested with a source placed and edited before `apt install`.
- packaging/deb/vr-telex.sources not changed (see Change summary).

## Out-of-scope issues noticed
- (resolved) `.github/workflows/test.yml` shellcheck list now includes `packaging/get/vr-telex-apt.sh` (leader added the file to the row). Its tests/apt run already has wget and dpkg; no new tool needed (the test uses no fakeroot).
- Release notes text in release.yml says "Install: see README.md (Install)" — still accurate, left as is.

## Reuse
| Needed | Looked in | Result |
|---|---|---|
| flat apt repo on release assets | capabilities.md (B3) | reused packaging/apt/build-flat-repo.sh + tests/apt GitHub-like loopback server, `build`, `publish`, `served`, `update_ok`, `policy_has` |
| apt root | tests/apt/run.sh | extended inline setup into `new_aptroot` (+ dpkg wrapper), reused for the old root |
| maintainer-script sandbox | tests/deb/run.sh `new_root`/`run_script`/`source_is_packaged` | reused for the new cases |
| install-script conventions (refuse root, temp dir, traps) | packaging/get/vr-telex-install.sh | followed; not changed |

## Self-review
- Diff limited to the row's files + new script (scope change) + RELEASING.md + capabilities index. No crates/**, Cargo.*, version change.
- Security: release key served = pinned key (cmp in publish job) and = the .deb's keyring; source = the .deb's; both in signed SHA256SUMS; script has no env-controlled URL/key; downloads happen as the user before sudo; root refused; apt uses the key only via Signed-By (test: nothing in trusted.gpg.d).
- New states: script temp dir (removed on EXIT; HUP/INT/TERM -> exit -> cleanup); partial run after apt-update failure leaves key+source placed (re-run fixes it; test "running it again installs").

## Fix round 1 (review 05_review_FB-2.md + qc 05_qc_report.md § QC FB-2)
Originals of this round: qa-artifacts/FB-2/r1.{tests_apt_run.sh,vr-telex-apt.sh,README.md}.
1. [blocker] SC2016 in tests/apt/run.sh (stub writers at old 599/600, workflow greps at 718/721/723) — fixed: the `apt` and `id` stubs are written with quoted heredocs, and the regexes use `[$]` instead of `\$`. Exact CI commands, with shellcheck 0.11.0 from qa-tools/shellcheck-py/bin on PATH:
   - test.yml:44-46 (= release.yml:70-72) `shellcheck -x packaging/get/vr-telex-install.sh packaging/get/vr-telex-apt.sh packaging/get/embed-key.sh tests/get/run.sh tests/deb/run.sh tests/apt/run.sh packaging/apt/build-flat-repo.sh install.sh uninstall.sh packaging/vr-telex-setup packaging/deb/postinst packaging/deb/prerm packaging/deb/postrm` -> rc=0
   - test.yml:47 / release.yml:73 `shellcheck -x -S warning -e SC2034,SC2174 packaging/common.sh` -> rc=0
2. [major] silent failed download — fixed: `die` helper; each wget gives `vr-telex: could not download <url>; nothing was changed.` on stderr and exits 1. Test `stops_at_download` now also checks for that message. Red before (r1-apt-red.log: `FAIL a failed download stops vr-telex-apt.sh before sudo, says so and that nothing changed …`), green after (r1-apt-green.log ok).
3. [minor] apt update failure leaves the key and source behind — fixed: the script prints `vr-telex: apt update failed (see above). Fix the source it names and run this again, or undo with: sudo rm /usr/share/keyrings/vr-telex.gpg /etc/apt/sources.list.d/vr-telex.sources` and exits 1. The README Install-with-apt section gets the same advice (any source counts, e.g. a broken PPA). Test `stops_at_update` now also checks for both parts. Red before (`FAIL a failed apt update stops … and says how to fix or undo it`), green after.
- Script: 34 lines including comments; `dash -n` ok.
- `bash tests/apt/run.sh` -> `PASS` (98 ok). tests/deb not rerun: no file it tests changed in this round. The README copy in the .deb is compared only against a built package; CI rebuilds that.
- guard (exact, through run-heavy.sh) -> rc=1, **guard-foreign**: only `cargo fmt --check` diffs in `crates/fe-ibus/tests/common/mod.rs:473,485` and `crates/fe-ibus/tests/protocol.rs:843`. These are FB-1's files that are in progress (`git status`: crates/fe-ibus/**, crates/ime-core/** modified by FB-1). FB-2 touches no crates/** file. Previous round's guard: rc 0.
## New states (round 1)
- `die` paths: a failed download exits before sudo, with the temp dir removed by the EXIT trap (test: `no_temp_left`). A failed apt update exits after the two files are placed and names the undo command (test). No other new state.

## Brief rules without a standard ID
- AC-6b: pass — replaced by scope change 11:19: README line `wget -qO- …/vr-telex-apt.sh | sh` (tests/apt "with the one line" ok); script 30 lines; steps-order check ok
- SEC: pass — publish job `cmp -s -- "$PINNED" "$REL/vr-telex.gpg"` + cmp against the .deb; README fingerprint; environment/tag gates untouched (diff shows no change to `environment:`, tag check, secrets)

## Rule compliance
| Rule | Status | Evidence |
|---|---|---|
| AC-5 | pass | release.yml collects packaging/deb/vr-telex.gpg + vr-telex.sources (+ vr-telex-apt.sh), SHA256SUMS line lists them, both upload paths; tests/apt "release.yml takes … / uploads … / lists them in the signed SHA256SUMS" ok |
| AC-6 | pass | tests/apt "vr-telex-apt.sh exits 0 on a clean system", "… installed", "used only through Signed-By (nothing in trusted.gpg.d)"; existing refusals for another key / no key still ok |
| AC-7 | pass | tests/apt "one apt source and one keyring", "no *.dpkg-* files left", "nothing about kept files, conflicts or conffiles", "no duplicate source", "apt-get remove … removes the source and the keyring", "edited … keeps it and says so"; tests/deb identical/empty cases |
| AC-8 | pass | postinst message (tests/deb "postinst configure points users to vr-telex-setup"; tests/apt "the install tells the user to run vr-telex-setup"); script runs vr-telex-setup last; README sentence |
| AC-9 | pass | README "### Install with apt" next to the release install; tests/apt covers the flow with a local fake release; tests/deb asserts the new postinst behavior (no new message text) |
| BASE-10 | pass | only tests/apt, tests/deb + guard run |
| BASE-11 | pass | no stage/commit/stash/checkout |
| BASE-14 | pass | guard and first deb build ran as background tasks, turn ended/resumed |
| BASE-15 | pass | only own background tasks; test HTTP server and gpg-agents stopped by the tests' traps |
| BASE-16 | pass | ## Reuse table; capabilities.md line added |
| BASE-17 | pass | cargo-deb and shellcheck missing: not installed, reported |
| BASE-18 | pass | no sub-agents |
| BASE-19 | pass | notes created before first change, progress lines per step |
| BASE-20 | pass | nothing removed (README `&&` draft never landed) |
| BASE-21 | pass | no secret in outputs; tests' passphrase checks still ok |
| BASE-22 | pass | vr-telex-apt.sh beside vr-telex-install.sh; test helpers follow neighbours (`new_root` -> `new_aptroot`) |
| BASE-23 | pass | each entry path tested: script on clean system, re-run, root, failed download, failed update, edited source, package over identical/empty source; round 1: failed-download and failed-update paths assert their messages |
| BASE-24 | pass | nothing staged |
| BASE-25 | pass | guard run exactly as written: round 0 rc 0; round 1 rc 1 guard-foreign (rustfmt diffs only in FB-1 crates/fe-ibus/tests/**, see Fix round 1) |
| BASE-34 | pass | no workaround of a denial; missing tools reported, not substituted by installs |
| BASE-38 | pass | no formatter run on others' files (shell files have no formatter in profile) |
| BASE-51 | pass | originals in qa-artifacts/FB-2/orig.*; mutations from script.copy, restored, `cmp` ok; round 1 originals r1.* in qa-artifacts/FB-2 |
| BASE-54 | pass | all scratch/logs/debs under qa-artifacts/FB-2 (TMPDIR there) |
| COST-8 | pass | Edit tool / perl -pi; no python heredoc edits |
| COST-9 | pass | nothing left running |
| COST-10 | pass | related set = tests naming changed files: tests/apt (release.yml, vr-telex-apt.sh, postinst), tests/deb (postinst) |
| COST-13 | pass | throwaway scripts in qa-artifacts/FB-2 only |
| COST-26 | pass | related tests only, no full suite |
| COST-31 | pass | ## Self-review present |
n-a: BASE-1, BASE-2, BASE-3, BASE-4, BASE-5, BASE-6, BASE-7, BASE-8, BASE-9, BASE-12, BASE-13, BASE-26, BASE-27, BASE-28, BASE-29, BASE-30, BASE-31, BASE-32, BASE-33, BASE-35, BASE-36, BASE-37, BASE-39, BASE-40, BASE-41, BASE-42, BASE-43, BASE-44, BASE-45, BASE-46, BASE-47, BASE-48, BASE-49, BASE-50, BASE-52, BASE-53, BASE-55 (not exercised: no UI, DB, network service, dependency, commit or merge in this task; BASE-37 no running-app defect replay)
n-a: COST-1, COST-2, COST-3, COST-4, COST-5, COST-6, COST-7, COST-11, COST-12, COST-14, COST-15, COST-16, COST-17, COST-18, COST-19, COST-20, COST-21, COST-22, COST-23, COST-24, COST-25, COST-27, COST-28, COST-29, COST-30, COST-32, COST-33, COST-34, COST-35, COST-36, COST-37, COST-38, COST-39 (not exercised: no browser, UI sweep, e2e, batch build mode or compiled-stack change in this task)

guard: `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings` -> rc 0

Skills loaded: ai-dev-team:implementation

Nothing left running.

DONE FB-2
