# REL: version 0.1.4

## Change
- Cargo.toml: workspace version 0.1.3 -> 0.1.4 (line 13).
- Cargo.lock: 6 workspace crate entries 0.1.3 -> 0.1.4 via `cargo update --workspace --offline` (12 lines, same shape as 14bff2a). No dependency changes.

## Commands
- `cargo update --workspace --offline`: updated fe-xim, ime-core, telex-core, vr-telex (plus fe-ibus, fe-fcitx) only.
- `cargo metadata --locked --offline`: not-run-clean, fails with "failed to download bumpalo v3.20.4" (a crate not in the offline cache; unrelated to the bump). Lock consistency is instead proven by the guard below, which ran with `--locked`.
- Guard `cargo fmt --check && cargo clippy --workspace --all-targets --locked --offline -- -D warnings` via run-heavy.sh: passed, all crates checked at v0.1.4.

## Grep for 0.1.3 (excluding target, .git, .ai-dev-team)
Only Cargo.toml:13 (edited) and the 6 Cargo.lock entries (updated). No other file pins it.

## Rule compliance
| Rule | Status |
|---|---|
| BASE-24 | pass: nothing staged or committed |
| BASE-25 | pass: scope limited to Cargo.toml and Cargo.lock |
| others | n-a: small bump |
