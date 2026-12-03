# Task board — FB (web search box bug)

| ID | Task | Owner | Depends on | Tags | Rules | Files | Verify with | Status | Rounds |
|----|------|-------|-----------|------|-------|-------|-------------|--------|--------|
| FB-1 | Typing `media` in the Argo CD search box gives `mmemedmedimediamedia`: reproduce (local page), find root cause, fix, regression test | be | - | - | AC-1..AC-4 | crates/** (as the root cause requires), tests for it | cargo test --workspace --locked, guard | review | 0 |
| FB-2 | Install with apt: release publishes vr-telex.gpg + vr-telex.sources; postinst/postrm handle hand-placed files; README "Install with apt"; apt test | be | - | security | AC-5..AC-9, D-APT-3 | packaging/deb/**, .github/workflows/release.yml, tests/apt/**, tests/deb/run.sh, README.md | tests/apt/run.sh, tests/deb/run.sh, guard | done | 1 |

## Notes
- phase0 (11:09): paths ✓ (TEAM_BIN 1.0.51) · profile ✓ (2026-11-24, stack unchanged) · local fields ✓ · temporary values ✓ (none) · tree clean at 14bff2a · archive: workspace → workspace_20261203-1108, uncommitted · plugin ✓ (1.0.51 newest) · fable-policy: ask (not set this run)
- route: bug (non-trivial) → FB-1; apt-install question (item 2) answered, waiting on user's yes.
- held for user: browser + Wayland/X11; apt-install option (add as second install method?).
- FB-1 model: opus (engine/frontend logic, root cause unknown).
- 11:11 user: browser Chrome (Wayland) → sent to FB-1. FB-2 opened (user: add apt install). parallel: FB-1 ∥ FB-2 — files disjoint (FB-1 crates/**; FB-2 packaging/deb/**, release.yml, tests/apt/**, tests/deb/run.sh, README.md). FB-2 model opus (security: release key + system apt config). No version bump in FB-2 (release step later, user approves).
- 11:22 FB-1 BLOCKED needs-user-decision: reproduced in real Chrome 158 / Wayland sandbox (value-rewriting input: media → mmedmediamedia); root cause: Chrome bakes the preedit into the field without Reset/FocusOut, only signal is surrounding text (fe-ibus has needs_surrounding_text=false); fixing needs DeleteSurroundingText (D35 forbids) or a UX trade-off. Options to user: 1 detect-and-hold (proposed), 2 detect-and-stop-composing, 3 revisit D35, 4 hold everywhere, 5 no change. No files changed.
- 11:19 user: short sh script instead of the && chain → FB-2 revised (AC-6c: new packaging/get/vr-telex-apt.sh, release asset; files + packaging/get/vr-telex-apt.sh, tests/get/** for it).
- 11:24 user chose option 1 (detect-and-hold, D-FB-1) → FB-1 resumed on the same developer.
- 11:28 FB-2 DONE gate: guard-line ok, rule table ok (notes-table ok per dev), files +packaging/get/vr-telex-apt.sh, RELEASING.md, test.yml (shellcheck line, leader asked). shellcheck installed by leader in TEAM_TOOLS/shellcheck-py (0.11). Reviewer opus (security) ∥ qc sonnet spawned. Commits: not yet decided this run.
- 11:29 FB-2 qc: sonnet QC_FAIL, rule table present; all AC pass (apt 98 ok, deb strict 102 ok); D1: shellcheck SC2016 x5 in tests/apt/run.sh (599,600,718,721,723) fails CI shellcheck line. Round 1 waits for the review verdict (merge into one round).
- 11:30 user: "xong thì release v0.1.4 luôn" → approvals: local commits one per task (at DONE), then version bump 0.1.4 (Cargo.toml + Cargo.lock, sonnet dev), push master, tag v0.1.4 once FB-1 and FB-2 are done; publish job approval in env apt-release stays the user's click.
- 11:32 FB-2 review: opus REVIEW_FAIL, rule table ✓ — blocker shellcheck SC2016 (same as qc D1), major silent exit on failed download, minor leftover key/source when apt update fails; no security finding. Round 1 opened to the same developer with all three; re-check: reviewer (diff) + qc (shellcheck + tests/apt).
- 11:32 answers (user, hand-off): release = push master + tag v0.1.4 when FB-1 and FB-2 pass (publish approval stays the user's click in env apt-release); fable-policy: auto (user); install on this machine: user wants it at once → needs sudo (apt upgrade) and the published release (publish waits for the user's approval) → held for user's return with the ready command.
- presence: away (/hangs-up, 11:32)
- hand-off: ready (11:32)
- held for user: publish approval of v0.1.4 (GitHub env apt-release); install on this machine (sudo apt update && sudo apt upgrade, then systemctl --user restart vr-telex)
- 11:36 FB-2 round 1 DONE: shellcheck CI lines rc 0, apt 98 ok (red→green for 2 new asserts), guard-foreign: fmt diff only in crates/fe-ibus/tests (FB-1, running) — rerun at release. Committed; re-check to reviewer (diff) + qc (shellcheck + tests/apt).
- 11:37 FB-2 qc re-check: QC_PASS (CI shellcheck rc 0, apt 98 ok, both messages asserted). Waiting on review re-check.
- 11:37 FB-2 verdict gate: opus re-check REVIEW_PASS + qc QC_PASS, rule tables ✓. FB-2 done. Release waits for FB-1.
- 11:48 FB-1 DONE gate: guard-line ok, rule table ok (notes-table), workspace 266 passed, e2e Chrome before FAIL / after PASS. Dev context 319k (sizing signal). Risk for review: held word committed on Reset/FocusOut may land in the next field. Committed; reviewer opus (SEC-4 surrounding text, engine) + qc sonnet.
