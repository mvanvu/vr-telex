# Review FB-2 — Install with apt

Verdict: CHANGES_REQUESTED (code) / SECURE (security)

Tools used: Read, Bash (git diff via rule-checks.sh task-diff, grep, shellcheck 0.11.0, gpg --dearmor into the scratchpad), Skill.

## Findings

[blocker] tests/apt/run.sh:599, :600, :718, :721, :723 — shellcheck fails, which breaks CI lint and the release build job
Scenario: test.yml:44 and release.yml:70 run `shellcheck -x … tests/apt/run.sh …` at the default severity. `shellcheck -x tests/apt/run.sh` now exits 1 with five SC2016 (info) hits: the `printf '#!/bin/sh\n… "$*" …'` stubs at 599/600 and the single-quoted `grep -qE '…"\$TAG"…'`, `'…"\$DEB"…'`, `'…"\$PINNED"…'` at 718/721/723. The HEAD version of the file exits 0, and the other files in the list also exit 0. So every push fails the lint step. On a `v*` tag the build job stops before the .deb is built, and no release (with the new assets) can be published. The notes say shellcheck was "not-run — not installed", but the brief puts it on PATH.
Fix: add `# shellcheck disable=SC2016` (with a one-line reason: the text is literal on purpose) above each of those lines, or write the two stubs with a quoted heredoc (`cat >… <<'EOF'`) as the sudo stub already does. Then rerun the exact CI shellcheck command and paste its rc into the notes.

[major] packaging/get/vr-telex-apt.sh:21-22 — a failed download exits without any message
Scenario: the user runs `wget -qO- …/vr-telex-apt.sh | sh` while GitHub is unreachable or rate-limited, or while the latest release does not yet carry vr-telex.gpg or vr-telex.sources. `wget -q` prints nothing, `set -e` exits with status 8 and the EXIT trap removes the temp dir, so the shell prompt simply comes back. No error appears and vr-telex is not installed, and the user cannot tell whether anything happened. vr-telex-install.sh in the same folder reports this case (`die "download of … failed (network down, or no release yet?)"`). The test `stops_at_download` checks only the steps and the empty system, not a message.
Fix: `wget -qO "$tmp/vr-telex.gpg" "$url/vr-telex.gpg" || { echo "vr-telex: download of $url/vr-telex.gpg failed (network down, or no release yet?); nothing changed." >&2; exit 1; }` (same for the .sources file), and assert in `stops_at_download` that `$APT_SH_OUT` contains it.

[minor] packaging/get/vr-telex-apt.sh:25 / README.md:137-138 — after a failed `apt update` the key and source stay behind without the package
Scenario: `sudo apt update` exits 100 for any broken source on the machine, including an unrelated dead PPA. The script stops with the keyring and source already placed, and no package owns them. If the user gives up at that point, `apt remove vr-telex` cannot clean them up. The README only says "a failed download changes nothing".
Fix: one README sentence: "If `apt update` fails, fix it and run the line again, or remove the two files." Nothing in the behaviour needs to change.

Checked and fine:
- Under `| sh`, the whole body is parsed inside `main` before anything runs. sudo prompts on /dev/tty, `apt install -y` asks nothing, and anything that reads the drained pipe gets EOF without eating script text.
- The URL is a literal. Only TMPDIR (mktemp -d, mode 0700) comes from the environment.
- The installer and vr-telex-update pick the .deb out of SHA256SUMS by name (sed/awk), so the three extra lines do not break installs or updates already in the field.
- The committed packaging/deb/vr-telex.gpg is byte-identical to `gpg --dearmor packaging/apt/vr-telex.asc` (checked locally; fpr 2C30E91F97E5A566BEFF373736C30B9165329B85), so the new `cmp` gate passes.
- The `apt-release` environment, the tag-on-master check and secret scoping are unchanged.

## Rule check FB-2
| Rule | Result | Evidence |
|---|---|---|
| AC-5 | pass | release.yml:109-110 copies packaging/deb/vr-telex.gpg + vr-telex.sources; :179-192 `cmp` with the pinned key and with the .deb's own copies (`dpkg-deb -x`); :194 SHA256SUMS lists all 5; :223/:240 both upload paths; keyring = dearmored asc verified locally |
| AC-6 | pass | source `Signed-By: /usr/share/keyrings/vr-telex.gpg`; tests/apt "used only through Signed-By (nothing in trusted.gpg.d)", install on a clean root |
| AC-6c | pass | vr-telex-apt.sh is 30 lines of POSIX sh (dash -n ok, shellcheck clean); refuses uid 0; wget to a mktemp dir, then `sudo install -m 0644`; apt update; apt install -y vr-telex; vr-telex-setup without sudo; README line matches exactly; vr-telex-install.sh is not in the diff |
| AC-7 | pass | dpkg overwrites the unowned hand-placed keyring; postinst:23-30 takes an identical or empty source over silently and keeps an edited one with "kept your"; postrm removes the source; tests/apt one_source_one_key / removes_all / edited_kept; tests/deb identical/empty cases |
| AC-8 | pass | postinst:46-47 message; README:147-148; the script runs vr-telex-setup |
| AC-9 | pass | README "### Install with apt"; tests/apt section from :338 drives the script through stubs against a local fake release; tests/deb:578-594 |
| SEC (served key = committed key) | pass | release.yml:182 `cmp "$PINNED" "$REL/vr-telex.gpg"` after the fpr check |
| SEC (README fingerprint) | pass | README:142 |
| SEC (secret confined to apt-release) | pass | secrets only in the publish step env, `environment: apt-release` unchanged |
| SEC (publish gating) | pass | release.yml:46-53 tag-on-master check and :124 environment untouched |
| SEC (no env redirects URLs) | pass | vr-telex-apt.sh:13 literal URL; sudo resets env |
| SEC (curl-pipe trust documented) | pass | README:144-147 "trusted on HTTPS alone", with how to read the script first |
| BASE-17 / lint evidence | fail | notes: shellcheck "not-run"; it was available, and it fails (blocker above) |
| BASE-16 | pass | reuses build-flat-repo.sh and the tests/apt server helpers; capabilities line added |
| BASE-23 | pass | clean, re-run, root, failed download, failed update, edited and empty source all covered |

## Files read
- .github/workflows/release.yml — read (diff + publish step 120-215)
- .github/workflows/test.yml — read
- README.md — read
- packaging/deb/postinst — read (whole)
- packaging/deb/postrm — read (whole, unchanged; followed contract)
- packaging/deb/vr-telex.sources — read (unchanged; contract)
- packaging/get/RELEASING.md — read
- packaging/get/vr-telex-apt.sh — read (whole, untracked)
- tests/apt/run.sh — read (diff)
- tests/deb/run.sh — read (diff)
- .ai-dev-team/capabilities.md — read (diff)
- packaging/get/vr-telex-install.sh — read (SHA256SUMS parsing and get(), callee contract)

REVIEW_FAIL FB-2

## Re-check round 1
Diff: commit 52bce33, `packaging/get/vr-telex-apt.sh`, `tests/apt/run.sh`, `README.md` (`git status` shows these files are clean against the commit).

- SC2016 blocker: fixed. The two stubs are now quoted heredocs, and the three regexes use `[$]` instead of `\$`. In ERE `[$]` still matches a literal `$`, and each of the three regexes still matches release.yml (grep -c = 1 each). The CI commands from test.yml:44-47, run on the working tree, give `shellcheck -x …` rc=0 and `shellcheck -x -S warning -e SC2034,SC2174 packaging/common.sh` rc=0. `dash -n vr-telex-apt.sh` is ok.
- Silent download exit: fixed. vr-telex-apt.sh:24-26 now has `wget … || die "could not download $url/$f; nothing was changed."`, and `die` writes to stderr and exits 1. The EXIT trap still removes the temp dir. `stops_at_download` now asserts the message.
- Leftover key/source after an `apt update` failure: fixed. vr-telex-apt.sh:29-30 now says the update failed and gives the exact `sudo rm` undo, and the README "Install with apt" section has the same text. `stops_at_update` asserts both messages.
- New in this diff: nothing found. `die` is defined before `main`, so a truncated download still only defines functions and runs nothing. The root refusal is the same check written as `[ … != 0 ] || die`.

| Rule | Result | Evidence |
|---|---|---|
| BASE-17 / lint evidence | pass | CI shellcheck commands rc=0 (rerun here) |
| AC-6c | pass | script steps and order unchanged; failures now print a message; tests/apt step checks unchanged |
| AC-9 | pass | README section extended; tests/apt asserts the new messages |
| SEC (no env redirects URLs) | pass | `url` is still a literal; the `for f` loop uses fixed names |

REVIEW_PASS FB-2
