# Review FB-3 — Ctrl+Shift is the only VI/EN toggle (commit e285e98)

Tools used: Read, Bash (git show, grep, sed; read-only `gsettings get` on the live session), Skill, Write (this report only).
Skills loaded: ai-dev-team:code-review-checklist, ai-dev-team:security-review-checklist.

Verdict: CHANGES_REQUESTED (code) · SECURE (security)

## Findings

[major] packaging/common.sh:1546-1567 — Uninstall without a backup leaves GNOME's switch shortcuts off and says nothing about it
Scenario: install (shortcuts set to `@as []`). Then `~/.local/share/vr-telex/backup` is deleted by hand, and the user runs `./uninstall.sh` or `vr-telex-setup --remove`. `remove_without_backup` runs: it warns about the input sources but not the shortcuts, and prints "removed". The daemon is gone, so Ctrl+Shift no longer switches anything, and Super+Space / Ctrl+Space stay unbound. The user can only switch from the top-bar menu and gets no hint why. Before FB-3 this path left the shortcut working.
Fix: in `remove_without_backup`, for each key in `SWITCH_KEYS` where `gs_get` reads `$SWITCH_OFF`, add a warning: "GNOME's input-source switch shortcuts are off; set them in Settings > Keyboard > Keyboard Shortcuts > Typing, or run 'gsettings reset org.gnome.desktop.wm.keybindings switch-input-source' (and -backward)". Do not reset them blindly, because the user may have had `[]` before install. Add a check for that warning to `t_setup_remove_without_backup` (tests/install/run.sh:1810).

[minor] tests/install/run.sh:298,309,378,684,727,1047,1079,1337,1548,1559 — Check names still say "byte for byte" / "byte-identical", but the checks now run `same_kf`
Scenario: a reader trusts a name that claims a stronger check than the one that runs.
Fix: rename them to "keyfile restored (same groups, keys and values)" or similar.
Judgment on the `same_kf` / `snap()` change (asked in the brief): it does not weaken any earlier check in a way a user could notice. `norm_keyfile` drops only group headers with no keys and blank lines. GKeyFile ignores both, and dconf on a real session never writes them. The checks still compare every key, value, comment line and key order, and which group each key sits in. `snap()` still records each keyfile's presence and mode through the `find -printf` listing. The empty `[org/gnome/desktop/wm/keybindings]` header is real: `fresh_no_fcitx5`, `empty_sources` and `switch_keys_default` reset never-set keys, and the keyfile keeps the empty header. One thing is no longer caught: install leaving an empty group of its own. That changes nothing a user can see.

[minor, uncertain] README.md:189-191 — "so no other key switches between Vietnamese and English" is not always true
Scenario: a user has an xkb group-toggle option in `org.gnome.desktop.input-sources xkb-options`, such as `grp:alt_shift_toggle` or `grp:ctrl_shift_toggle` (GNOME Tweaks > "Switching to another layout"). gnome-shell treats it as a source switch, so that key still switches xkb:us and vr-telex. `grp:ctrl_shift_toggle` even competes with Ctrl+Shift. This does not happen on the live machine (`xkb-options` is `@as []`). D-FB-3 limits the change to the two bindings, so whether to handle these options is the leader's or user's call.
Fix: either change the README to "GNOME's switch shortcuts no longer switch…" and mention `xkb-options` `grp:` toggles, or extend D-FB-3 to warn at install when `xkb-options` holds a `grp:*toggle`.

Note for the leader (not a code defect): the live session already has both bindings at `@as []` (set by hand at 11:58). When this build of `vr-telex-setup` runs again there, `backup_switch_keys` saves `@as []` as the original, so `--remove` will leave the shortcuts off for good. Before that re-run, the user should put back the D-FB-3 undo values (`['<Control>space']` / `['<Shift><Control>space']`). Install then saves the right original.

Checked, no finding:
- Upgrade from a backup made before FB-3: the re-run adds the bindings to the manifest. The `grep ^gs\t<key>\t` anchor cannot match `-backward` by mistake.
- A saved original is never replaced.
- The order `clear_switch_keys` → `start_daemon` sits inside `ROLLBACK=1`, so rollback restores the bindings.
- A migration rollback restores them from `MIG_SNAP/gs` through `gs_put`, which resets a value that equals the default.
- Package mode uses the same `install_main` / `uninstall_main`.
- `@as []` matches `gsettings get` output (dev probe; read on the live session too).
- A schema that cannot be read is skipped the same way in backup, clear and snapshot. In practice it cannot happen, because `wm.keybindings` and `input-sources` come from the same package and preflight already requires the latter.
- Per-user gsettings: other users are not affected.
- `record_installed_gs` keeps the other keys' records, which the old `printf >` truncated.
- `load_manifest` whitelist: the two new keys are added exactly.
- Security: gsettings prints values as GVariant text with control characters escaped, so a value cannot inject a tab or newline into the manifest. Values go back to gsettings only as arguments, never through `eval`. Everything stays in the user's 0700 backup dir. No dependency changed.

## Rule check FB-3

| Rule | Status | Evidence |
|---|---|---|
| AC-10 | pass | `clear_switch_keys` (common.sh:1291) sets both keys to `@as []` on every run, in `install_main` (:1506) shared by install.sh and vr-telex-setup. `backup_switch_keys` (:1090) adds `gs` lines to the manifest next to sources/mru-sources. Tests: switch_keys_off, setup_fresh, switch_keys_default. |
| AC-11 | pass | `restore_all` (:507) restores the bindings through `gs_restore`: install's value still in place → saved value (reset when it is the default); a value the user changed → kept with a message (:294). A re-run never replaces a saved line (:1093). Upgrade from a pre-FB-3 backup adds the lines. vr-talex migration: `legacy_snapshot` / `restore_legacy` (:1350, :1371). Rollback: broken_daemon / legacy_rollback `expect_switch_keys_back`. Uninstall without a backup: see the major finding (nothing was saved there, so this is outside AC-11's wording). |
| AC-12 | pass | `switch_shortcut()` and the "(… switches sources)" hint are removed; the new text is "Ctrl+Shift is the only switch…" (:1517). README Usage gives the Settings path and `gsettings set` lines to get the shortcut back. Overclaim: see the minor README finding. |
| D-FB-3 | pass | Only `org.gnome.desktop.wm.keybindings` switch-input-source / -backward are written. Input sources get no new write (select_source / reselect_source unchanged apart from the record helper). Test "input sources: only vr-telex added (D-FB-3)". |
| BASE-2 | pass | Manifest / installed.gs format kept (tab lines, kind `gs`); only new keys were added. |
| BASE-9 | pass | gsettings values are passed as arguments, never eval'd. The manifest key whitelist is exact. |
| BASE-16 | pass | Reuses `gs_get`/`gs_put`/`gs_restore`/`installed_gs` and the manifest `gs` entries, extended with `gs_schema`. |
| BASE-6 | pass | New comments say why the code does what it does, with no bug history. |
| Code checklist | fail | One major (no-backup uninstall, silent) and two minors above. Test change judged above: no material weakening. |

## Files read
- packaging/common.sh — read (diff plus the callers and callees it touches: gs helpers, installed_gs, restore_all, load_manifest, backup_state, select/reselect_source, legacy_rewrite_backup / legacy_copy_backup, on_exit, legacy_snapshot / restore_legacy, plan_migration, install_main, remove_without_backup, uninstall_main, preflight / check_platform)
- tests/install/run.sh — read (whole diff; t_setup_remove_without_backup for the finding)
- README.md — read
- uninstall.sh — read (comment only)
- .ai-dev-team/workspace/04_dev_FB-3.md — read (dev notes)
- .ai-dev-team/workspace/01_spec.md — read (§ FB-3)
- .ai-dev-team/workspace/02_tasks.md — skipped (board bookkeeping)
- .ai-dev-team/workspace/05_review_FB-1.md — skipped (another task's review record)
- decisions.md § D-FB-3 — read

REVIEW_FAIL FB-3

## Re-check round 1 (commit 5ccab5f, diff only)

Verdict: APPROVED

- Finding 1 [major] remove without a backup — fixed. In `remove_without_backup` (packaging/common.sh:1568-1575), each `SWITCH_KEYS` key that reads `@as []` gets a warning naming the key, the Settings > Keyboard > Keyboard Shortcuts > Typing path and `gsettings reset org.gnome.desktop.wm.keybindings <key>`. Nothing is reset automatically. A failed `gs_get` inside `[ ]` does not trip `set -e`, and `|| continue` skips the key. An install made before FB-3 has the binding still set, so it gets no warning. Test: `t_setup_remove_without_backup` (run.sh:1825-1833) checks both keys stay off, each warning, each reset command and the Settings path. Dev notes show it red, then green, and the full suite at 61/0.
- Finding 2 [minor] check names — fixed. No `same_kf` line still says "byte"; the remaining "byte for byte" check (line 286) uses a real `cmp` on .xinputrc.
- Finding 3 [minor] README — fixed with wording only, as the leader chose. README.md:189-194 says an xkb `grp:` toggle is not changed and still switches layouts, and that `grp:ctrl_shift_toggle` competes with Ctrl+Shift. "This is the only VI/EN switch" in the Usage table is now qualified by that paragraph.
- Nothing new found.

| Rule | Status | Evidence |
|---|---|---|
| AC-10 | pass | unchanged this round |
| AC-11 | pass | unchanged; the no-backup path now tells the user how to get the shortcuts back (common.sh:1568-1575, run.sh:1825-1833) |
| AC-12 | pass | README.md:189-194 states the `grp:` toggle limit |
| D-FB-3 | pass | no new gsettings write; the no-backup path only reads |
| BASE-2 / BASE-6 / BASE-9 / BASE-16 | pass | warning only, no eval; the comment says why; reuses `gs_get`, `SWITCH_KEYS`, `SWITCH_OFF`, `KB_SCHEMA` |
| Code checklist | pass | the major is fixed with a test; both minors are fixed |

Files read this round: packaging/common.sh (diff), tests/install/run.sh (diff), README.md (diff), .ai-dev-team/workspace/04_dev_FB-3.md (fix-round section). Skipped: 02_tasks.md (board), 05_review_FB-3.md (this report).

REVIEW_PASS FB-3
