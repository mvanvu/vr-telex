# FB-3 Ctrl+Shift only toggle: setup clears GNOME switch-input-source bindings (saved, restored on remove); message + README
task-base FB-3 88d846816496ef5d60c6bd5f9d84c19aad97a175

## Progress
- read: spec FB-3, D-FB-3, capabilities (gs_get/gs_restore/installed.gs), packaging/common.sh, tests/install/run.sh, README Usage/Uninstall
- probe (keyfile backend, isolated HOME in qa-artifacts): wm.keybindings defaults ['<Super>space', 'XF86Keyboard'] / ['<Shift><Super>space', '<Shift>XF86Keyboard']; set "@as []" reads back "@as []"; reset of the last key leaves an empty "[org/gnome/desktop/wm/keybindings]" group header in the keyfile (dconf has no such artifact)
- red: tests/install/run.sh switch_keys_off switch_keys_user_edit switch_keys_upgrade switch_keys_default fresh_fcitx5 -> 5 FAIL (shortcut not off, nothing saved, no message, user edit not reported); empty_sources PASS (defaults untouched before the fix)
- code: packaging/common.sh (SWITCH_KEYS, gs_schema, record_installed_gs, backup_switch_keys, clear_switch_keys, gs_restore keep-edit branch, legacy snapshot); green: the 6 scenarios PASS
- README: Usage (Ctrl+Shift only, how to get the GNOME shortcut back), install steps 4-5, Uninstall; shellcheck CI flags: common.sh rc=0, install.sh uninstall.sh vr-telex-setup rc=0; full tests/install/run.sh started via run-heavy.sh (background)
- full run 1: 60/61 PASS, symlinked_config FAIL (snap normalised only ./.config keyfile path; ~/.config symlink -> dotfiles/config). Fixed snap() to normalise every */glib-2.0/settings/keyfile; 6 snapshot scenarios PASS. Red-proof mutation of legacy_snapshot switch keys: legacy_rollback FAIL (6 checks), restored by cp, cmp identical. uninstall.sh header comment updated.
- final: tests/install/run.sh (all 61 scenarios, through run-heavy.sh) PASS; guard PASS (both in qa-artifacts/FB-3/final.out)

## Change summary
- Install (`./install.sh` and `vr-telex-setup`, shared `install_main`) turns GNOME's `org.gnome.desktop.wm.keybindings` `switch-input-source` and `switch-input-source-backward` off (`@as []`) on every run, after the source selection and before the daemon starts (inside the rollback window). The input-sources list gets no extra change (D-FB-3).
- Saved originals: `backup_switch_keys` adds `gs<TAB>switch-input-source…<TAB><value>` lines to the backup manifest on the first install, and on a re-run over a backup that has none yet (an install made before FB-3). A saved value is never replaced.
- Recorded value: `clear_switch_keys` records `@as []` in `installed.gs` before it writes (new `record_installed_gs`, which replaces one key's line and leaves an unchanged record alone; `select_source` uses it too, so the two keys no longer clobber each other's records).
- Restore (`restore_all`, used by uninstall, `--remove` and rollback): after the input sources, each saved binding goes back through `gs_restore`. If the key still holds install's value, the saved value is written back (or reset when it is the default). If the user changed it since, it is kept and the user is told ("kept your change to GNOME's input-source switch shortcut (key)").
- Migration from vr-talex: `legacy_snapshot` saves both bindings in `MIG_SNAP/gs`, so a failed move (`restore_legacy`) puts them back as well. The vr-talex backup copy has no binding lines, so the re-run rule saves them.
- `gs_get` / `gs_default` / `gs_put` now pick the schema per key (`gs_schema`); the manifest loader accepts the two new keys.
- Message (AC-12): `switch_shortcut()` and the "(… switches sources)" hint are removed (the only callers were in common.sh; `tests/install/legacy/install.sh` keeps its own frozen copy). Install now says "Ctrl+Shift is the only switch between Vietnamese and English", and, when it changed something, "turned off GNOME's input-source switch shortcuts; <uninstall cmd> turns them back on".
- README: install steps 4–5; the Usage table drops the Ctrl+Space row and says Ctrl+Shift is the only VI/EN switch, with a paragraph on how to get the GNOME shortcut back (uninstall / `--remove` restores it, Settings path, `gsettings set` lines); the Uninstall section names the shortcuts.
- uninstall.sh: header comment names the shortcuts (no code change). packaging/vr-telex-setup and install.sh: no change needed (they call the shared logic).

## Files
- packaging/common.sh
- tests/install/run.sh
- README.md
- uninstall.sh (comment only)

## Tests (tests/install/run.sh)
- New scenarios: `switch_keys_off` (AC-10/11/12, install.sh: off after install, manifest saves originals, installed.gs record, messages, a re-run after the user set Alt+Space keeps the manifest byte-identical and turns it off again, uninstall restores Ctrl+Space, files and keyfile restored), `switch_keys_user_edit` (AC-11 keep-user-edit + message), `switch_keys_upgrade` (install made before FB-3: the re-run saves the bindings, uninstall restores them), `switch_keys_default` (vr-telex-setup with keys never set: off, then `--remove` gives the defaults and keys unset).
- `pre_state_fcitx5` now carries the user's D33 bindings (Ctrl+Space / Shift+Ctrl+Space), so every fcitx5 scenario (rollback, re-run, migration, legacy rollback, setup) exercises save, clear and restore. Explicit `expect_switch_keys_off/back` checks were added to fresh_fcitx5, broken_daemon, legacy_migrate, legacy_rollback and setup_fresh; empty_sources checks the defaults come back. setup_fresh checks the AC-12 message; reselect_keeps_user_edits now asserts that no shortcut is named (it replaces the D33 "names the user's shortcut" check).
- The keyfile backend leaves an empty `[org/gnome/desktop/wm/keybindings]` header after it resets the last key (dconf on a real session leaves nothing; probe above). So keyfile comparisons use `same_kf` (empty groups and blank lines dropped; keys, values and order still compared), and `snap()` hashes each `*/glib-2.0/settings/keyfile` the same way. The expected keyfiles in fresh_fcitx5, fresh_no_fcitx5 and setup_fresh gain the keybindings group.
- Red → green:
  - red (before the code): `switch_keys_off`, `switch_keys_user_edit`, `switch_keys_upgrade`, `switch_keys_default` and `fresh_fcitx5` FAIL. Failing checks: "GNOME switch-input-source shortcut off" x5, "manifest saves switch-input-source", "installed.gs records the value install wrote", "says Ctrl+Shift is the only switch", "offers no switch shortcut (AC-12)", "says it kept the user's change", "re-run saved switch-input-source". Log: qa-artifacts/FB-3/red/.
  - green: the same 6 scenarios PASS.
  - Red proof for the migration snapshot: the `SWITCH_KEYS` loop in `legacy_snapshot` was removed from a copy (qa-artifacts/FB-3/common.sh.green) → `legacy_rollback` FAIL ("switch-input-source back to the user's Ctrl+Space", "input sources back to vr-talex (keyfile byte-identical)", +4). Then `cp` back; `cmp` reported the file identical.
  - Full run 1: `symlinked_config` FAIL, because snap normalised only the `./.config` keyfile path while ~/.config is a symlink there. `snap()` now normalises every keyfile path. Then 6 snapshot scenarios PASS.

## Commands + results (trimmed)
```
$ VR_TELEX_TEST_DIR=$Q/full2 $TEAM_BIN/run-heavy.sh bash tests/install/run.sh
PASS fresh_fcitx5 … PASS switch_keys_off
PASS switch_keys_user_edit
PASS switch_keys_upgrade
PASS switch_keys_default
--- 61 scenarios, 0 failed          (967 "ok" checks across the logs)
$ $TEAM_BIN/run-heavy.sh bash -c 'cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings'
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
guard exit 0
$ shellcheck -x -S warning -e SC2034,SC2174 packaging/common.sh            -> rc=0 (no output)
$ shellcheck -x install.sh uninstall.sh packaging/vr-telex-setup           -> rc=0 (no output)
$ shellcheck -x -S warning tests/install/run.sh  (not in the CI list)      -> only SC2088/SC2120 warnings on lines this task did not write; the original file gives the same result
```
Install output (switch_keys_off / switch_keys_user_edit logs):
```
vr-telex: turned off GNOME's input-source switch shortcuts; ./uninstall.sh turns them back on
vr-telex: Ctrl+Shift is the only switch between Vietnamese and English
vr-telex: kept your change to GNOME's input-source switch shortcut (switch-input-source)
```
Guard output line: `guard exit 0` (cargo fmt --check clean; clippy `-D warnings` Finished).

## Deviations
- tests/install/run.sh keyfile comparisons now drop empty groups (`same_kf`, `snap`) instead of comparing bytes: a keyfile-backend artifact (see Tests). Every key and value is still compared.

## Out-of-scope noticed
- The brief's AC-10/AC-11 text is longer than the spec's (01_spec.md § FB-3: install.sh named, migration paths, "never overwrites"). The leader may sync the spec (BASE-45).
- On the live machine the bindings are already `[]` (leader, 11:58). The next re-run of setup there will save `[]` as the original, so uninstall then gives `[]`. The README `gsettings set` lines cover that case.

## Reuse
| Needed | Looked in | Result |
|---|---|---|
| save/restore a gsetting with keep-user-edits | capabilities.md (common.sh helpers), `grep -n gs_ packaging/common.sh` | reused `gs_get`/`gs_put`/`gs_restore`/`installed_gs`, manifest `gs` entries; extended with `gs_schema`; new `record_installed_gs` (one-key record writer) |
| migration rollback of settings | `legacy_snapshot`/`restore_legacy` | reused `MIG_SNAP/gs` (key-generic loop) |
| sandbox harness, keyfile backend | tests/install/run.sh | reused; added `kb`, `norm_keyfile`, `same_kf`, `expect_switch_keys_off/back` |

## Self-review (COST-31)
- Correctness: the clear step runs inside ROLLBACK=1 before start_daemon, so a failed health check restores the bindings (broken_daemon, rerun_failure, reselect_rerun_failure, setup_broken_daemon are green with the Ctrl+Space pre-state and exact keyfile compares). The migrating failure path restores them from MIG_SNAP (mutation proof above).
- Edge cases: keys never set → reset, not explicit defaults (switch_keys_default, empty_sources). No GNOME schema → gs_get fails → the key is neither saved nor changed. A manifest without a final newline → a newline is added first. A re-run → no installed.gs rewrite when values are equal (reselect_keeps_user_edits "installed.gs not rewritten"). A saved original is never replaced (switch_keys_off manifest byte-identical).
- Security: values come from `gsettings get` (GVariant text, control characters escaped, so no raw tab or newline can break the manifest). They go back only as arguments to `gsettings set`, never through eval. Writes stay under $HOME and go through the user's own settings (SEC-20 unchanged).
- Error handling: a failed save, record or write dies (rolls back when inside the window). A restore failure is listed as "GNOME's input-source switch shortcut (key)" and keeps the backup.
- Tests: one test per entry path (install.sh, vr-telex-setup, rollback, re-run, upgrade, migration, migration rollback, uninstall, --remove).

## Rule compliance
| Rule | Status | Evidence |
|---|---|---|
| AC-10 | pass | switch_keys_off "GNOME switch-input-source shortcut off" + "manifest saves switch-input-source"; setup_fresh / switch_keys_default (vr-telex-setup) expect_switch_keys_off; common.sh `clear_switch_keys`, `backup_switch_keys` |
| AC-11 | pass | switch_keys_off (re-run keeps manifest, uninstall restores), switch_keys_user_edit (user value kept), switch_keys_upgrade, setup_fresh (`--remove`), legacy_migrate / legacy_rollback / setup_legacy_migrate PASS; round 1: setup_remove_without_backup checks the "still off" warning when no backup is left |
| AC-12 | pass | `switch_shortcut` removed, message "Ctrl+Shift is the only switch…"; checks "offers no switch shortcut (AC-12)", "setup says Ctrl+Shift is the only switch"; README Usage section; round 1: README says an xkb grp: toggle still switches layouts |
| BASE-1 | pass | diff: packaging/common.sh, tests/install/run.sh, README.md, uninstall.sh (row scope); crates/** and tests/e2e/** untouched |
| BASE-2 | pass | manifest/installed.gs format kept (tab lines, `gs` kind); new keys only; contracts of uninstall/--remove unchanged |
| BASE-3 | pass | red run qa-artifacts/FB-3/red (5 FAIL) before the code; legacy_snapshot mutation red-proof; round 1: setup_remove_without_backup FAIL (5 checks, fr1red/) before the warning existed |
| BASE-4 | pass | trimmed outputs above (suite 61/0, guard, shellcheck); round 1 outputs in § Fix round 1 |
| BASE-5 | pass | suite and guard ran through `$TEAM_BIN/run-heavy.sh`; nothing left running |
| BASE-6 | pass | comments in English and explain why (common.sh `clear_switch_keys`, `backup_switch_keys`, run.sh `norm_keyfile`); no bug history |
| BASE-9 | pass | values passed as arguments to gsettings, never eval'd; manifest key whitelist extended exactly (`load_manifest`) |
| BASE-10 | pass | related set = tests/install/run.sh (the only test that runs common.sh / install.sh / uninstall.sh / vr-telex-setup; `grep -rl common.sh tests` also hits tests/deb, which checks package file lists, not this logic) + guard |
| BASE-11 | pass | no stash/checkout/restore/reset used |
| BASE-14 | pass | long runs as background tasks with the turn ended; no sleep loops |
| BASE-15 | pass | no process stopped by name; sandbox stubs are stopped by the harness itself |
| BASE-16 | pass | Reuse table above |
| BASE-18 | pass | no agents started |
| BASE-19 | pass | notes created before the first change, progress lines per step |
| BASE-20 | pass | `switch_shortcut` removed after `grep -rn "switch_shortcut\|switches sources"` (only common.sh; legacy test copy has its own) |
| BASE-22 | pass | new names follow neighbours: `gs_schema`, `record_installed_gs`, `backup_switch_keys` (like `backup_state`), `t_switch_keys_*` |
| BASE-23 | pass | entry paths: install.sh (switch_keys_off), vr-telex-setup (setup_fresh, switch_keys_default), uninstall.sh, --remove, rollback, re-run, upgrade, vr-talex migration and its rollback |
| BASE-24 | pass | no git index/history command |
| BASE-25 | pass | guard `cargo fmt --check && cargo clippy --workspace --all-targets --locked -- -D warnings` as written → exit 0 |
| BASE-32 | pass | D-FB-3 kept: only the two wm.keybindings keys are written, input-sources list unchanged (switch_keys_off "input sources: only vr-telex added (D-FB-3)"); D33 hint text replaced per AC-12 (the brief's rule) |
| BASE-34 | pass | no blocked step |
| BASE-38 | pass | no formatter run on shell files; cargo fmt only in --check mode |
| BASE-48 | pass | messages name only what install did ("turned off …"); nothing claims the shell's state |
| BASE-49 | pass | gsettings behaviour learned from the isolated keyfile probe, not the live session |
| BASE-51 | pass | qa-artifacts/FB-3/common.sh.green copy, cp back, `cmp` → identical |
| BASE-54 | pass | sandboxes, logs, probes under qa-artifacts/FB-3/ |
| COST-1 | pass | suite and guard via run-heavy.sh |
| COST-3 | pass | no polling |
| COST-4 | pass | tests/install/run.sh is the task's named related test, run in full twice (after the fix and after the snap fix); smaller sets otherwise |
| COST-8 | pass | edits batched; perl -pi for the 19 keyfile compares |
| COST-9 | pass | both background tasks finished (exit 0); nothing left running |
| COST-10 | pass | `grep -rl` over tests for common.sh / install.sh / uninstall.sh / vr-telex-setup → tests/install/run.sh (+ tests/deb file list, unaffected) |
| COST-13 | pass | probe and copies in qa-artifacts/FB-3 |
| COST-16 | pass | full output in qa-artifacts/FB-3/final.out and full2/*.log; only summaries in context |
| COST-26 | pass | related set only (no cargo test, no e2e) |
| COST-31 | pass | Self-review section above |
| COST-39 | pass | the harness stops its stubs on exit (cleanup_stubs); run-heavy reported no leftovers |
n-a: BASE-7 (no commit) · BASE-8, BASE-17 (no dependency or toolchain change) · BASE-12 (nothing outside this repo) · BASE-13 (no untracked file deleted; the sandbox dirs are this task's own scratch) · BASE-21 (no secrets in output) · BASE-26 (no rewrite) · BASE-27, BASE-30 (no shared data written) · BASE-28 (no third-party code) · BASE-29, BASE-40, BASE-41 (no outside system, browser or credential) · BASE-31 (no container) · BASE-33 (no outside system state relied on; isolated sandbox) · BASE-35 (no user-rules lines for this area) · BASE-36 (no app scope line) · BASE-37 (not a runtime-defect replay; the leader already set the live bindings) · BASE-39 (no schema) · BASE-42 (test settings unchanged) · BASE-43 (no access rule) · BASE-44 (no client fake) · BASE-45 (spec text is the leader's; difference noted above) · BASE-46 (no runtime evidence on a commit; tests only) · BASE-47 (no computed value fixed) · BASE-50 (developer, not verifier) · BASE-52 (no request closed) · BASE-53 (no stored remote value) · BASE-55 (no screens)
n-a: COST-2, COST-6, COST-7, COST-19, COST-20, COST-21, COST-24 (qc / UI only) · COST-5 (no browser or server) · COST-11 (no e2e spec) · COST-12, COST-22, COST-27, COST-29, COST-32, COST-33, COST-34, COST-35, COST-36 (leader) · COST-14 (no CI wait) · COST-15, COST-17 (no goldens) · COST-18 (no doomed run) · COST-23 (runs under 30 min) · COST-25 (no load) · COST-28 (no flake) · COST-30 (reviewer) · COST-37, COST-38 (shell task; cargo only for the guard, through run-heavy)

## Skills loaded
- ai-dev-team:implementation

## Fix round 1
- read: 05_review_FB-3.md findings 1 (major, remove_without_backup hint), 2 (minor, check names), 3 (minor, README xkb grp: toggle)
- red (finding 1): setup_remove_without_backup FAIL — 'warns that switch-input-source is still off', 'names the gsettings reset command …' x2 each + 'names the Settings path'; 'left off' checks ok (log qa-artifacts/FB-3/fr1red/)
- code: packaging/common.sh remove_without_backup warns per SWITCH_KEYS key reading @as [] (Settings path + gsettings reset), no reset; tests/install/run.sh check names on same_kf lines renamed (keys and values); README grp: toggle wording; green: 6 related scenarios PASS (setup_remove_without_backup, uninstall_without_backup, uninstall_activation_gap_no_backup, legacy_without_backup, fresh_fcitx5, legacy_rollback_default_key); shellcheck CI flags rc=0; full suite + guard started (background)

### Findings
1. [major] fixed. `remove_without_backup` (packaging/common.sh) now prints a warning for each `SWITCH_KEYS` key that reads `@as []`, with the Settings path and the `gsettings reset org.gnome.desktop.wm.keybindings <key>` command. Nothing is reset automatically. Test: t_setup_remove_without_backup checks that both keys stay `@as []`, that a warning names each key and its reset command, and that the Settings path is named.
2. [minor] fixed. Every check name on a `same_kf` line says what is compared ("keyfile keys and values restored", "second install/setup leaves the keyfile keys and values unchanged", "(same keyfile keys and values)", "keyfile keys and values as before the run"). Line 286 stays "byte for byte" because it uses a real `cmp -s` on .xinputrc.
3. [minor] fixed. README now says the GNOME shortcuts are turned off; an xkb `grp:` toggle option (Tweaks / `org.gnome.desktop.input-sources xkb-options`) is not changed and, if set, still switches layouts; `grp:ctrl_shift_toggle` competes with Ctrl+Shift. No install-time warning was added.

### Files changed this round
- packaging/common.sh, tests/install/run.sh, README.md

### Commands + results (trimmed)
```
red:  bash tests/install/run.sh setup_remove_without_backup
      FAIL warns that switch-input-source is still off / names the gsettings reset command … (x2 keys) / names the Settings path
green: bash tests/install/run.sh setup_remove_without_backup uninstall_without_backup uninstall_activation_gap_no_backup legacy_without_backup fresh_fcitx5 legacy_rollback_default_key
      --- 6 scenarios, 0 failed
vr-telex: warning: GNOME's input-source switch shortcut switch-input-source is still off; set it in Settings > Keyboard > Keyboard Shortcuts > Typing, or run: gsettings reset org.gnome.desktop.wm.keybindings switch-input-source
shellcheck -x -S warning -e SC2034,SC2174 packaging/common.sh -> rc=0; shellcheck -x install.sh uninstall.sh packaging/vr-telex-setup -> rc=0
$TEAM_BIN/run-heavy.sh bash tests/install/run.sh  -> --- 61 scenarios, 0 failed   (qa-artifacts/FB-3/final-fr1.out)
guard (run-heavy.sh): cargo fmt --check && cargo clippy … -D warnings -> Finished … guard exit 0
```
- Nothing left running: both background tasks have ended.

DONE FB-3
