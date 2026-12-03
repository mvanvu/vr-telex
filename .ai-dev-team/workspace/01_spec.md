# Bug spec — repeated prefixes in a web search box (FB-1)

has_ui: false
security_sensitive: false

## Report (user, 2026-12-03 11:08)
Typing `media` in the search box of the Argo CD web UI
(https://fastboyplatform.com/applications?proj=&sync=…, needs a login) gives
`mmemedmedimediamedia` instead of `media`.

## Observation
The result is every prefix of the word, one after the other: `m` + `me` + `med` + `medi` +
`media` + `media`. Text vr-telex already put in the field is not removed before the next,
longer version of the word is inserted. Other fields work (no complaint so far). The box is a
React-controlled input with autocomplete suggestions (it re-renders its value on each key).
Browser and session type (Wayland/X11) not yet given by the user — the developer reads the
session type on this machine and tries Chromium-based browsers (Chrome) and Firefox.

## Expected
Typing in such a field shows exactly the word typed, with Telex applied as in any other field.

## Acceptance criteria
- AC-1: Typing `media` in a controlled input that rewrites its value on each key (Argo CD
  search box, or a local page that reproduces it) leaves `media` in the field.
- AC-2: Telex words still convert in that field: `vieejt` → `việt`, `dduowcj` → `được`, and
  BackSpace inside a word behaves as in a plain field.
- AC-3: No change in plain inputs, terminals and the frontends already supported (fe-ibus,
  fe-fcitx, fe-xim): the existing test suites pass.
- AC-4: A regression test covers the case that failed (the mechanism the fix relies on), so
  it cannot come back unnoticed.

## Browser (user, 11:10)
Google Chrome on GNOME Wayland.

---

# Feature — install with apt (FB-2, user 11:10: "thêm cách cài apt luôn")

Second install method beside `wget -qO- …/vr-telex-install.sh | sh` (which stays the main one):
add the repo's key and apt source first, then `sudo apt update && sudo apt install vr-telex`,
then `vr-telex-setup` as the user.

- AC-5: Each release publishes `vr-telex.gpg` (the release key, binary keyring, fpr
  2C30E91F97E5A566BEFF373736C30B9165329B85) and `vr-telex.sources` (same content the package
  writes) as assets under releases/latest/download.
- AC-6: On a clean system, the README commands (keyring to /usr/share/keyrings/vr-telex.gpg,
  source to /etc/apt/sources.list.d/vr-telex.sources, then
  `sudo apt update && sudo apt install vr-telex`) install the package; apt verifies the repo
  with that key only (Signed-By).
- AC-6c (user 11:19: "Viết 1 script sh cài đặt ngắn thôi, gì mà && 1 đống vậy") — REPLACES
  AC-6b: a short POSIX sh script `packaging/get/vr-telex-apt.sh` (release asset, in signed
  SHA256SUMS), run as `wget -qO- …/releases/latest/download/vr-telex-apt.sh | sh`: refuses root,
  sudo-installs keyring + source (temp file, then install -m 0644), apt update, apt install -y
  vr-telex, then vr-telex-setup as the user. vr-telex-install.sh unchanged.
- (superseded) AC-6b (user 11:11: "gọn chỉ với 1 dòng lệnh như cách cài wget"): the README gives the apt
  install as ONE copy-paste line, run as the user (not root), chaining with `&&`: the two
  `sudo wget -qO <path> <url>` downloads, `sudo apt update`, `sudo apt install -y vr-telex`, and
  `vr-telex-setup` (as the user, without sudo). Any failure stops the chain. No new bootstrap
  script (leader's reading: the wget|sh line already exists; the apt line stays readable).
- AC-7: Installing the package over the hand-placed files leaves exactly one working source
  and keyring (no duplicate-source warning, no dpkg conflict); `sudo apt remove vr-telex` still
  removes the source and key as today; a source file the user edited is still kept as today.
- AC-8: After `apt install`, the user is told to run `vr-telex-setup` (README, and the
  package's install message when installed without the script).
- AC-9: README gets an "Install with apt" section; the apt test (tests/apt) covers the flow
  with a local fake release.

---

# FB-3 — Ctrl+Shift is the only toggle (user 11:57)
Ctrl+Space still switches VI/EN because it is GNOME's input-source switch shortcut (xkb:us ↔ vr-telex). D-FB-3.
- AC-10: after `vr-telex-setup` / `./install.sh`, GNOME's switch-input-source and switch-input-source-backward bindings are empty, so no key but Ctrl+Shift changes VI/EN; the previous values are saved.
- AC-11: `vr-telex-setup --remove` / `./uninstall.sh` restore the saved bindings; a value the user changed since install is kept (keep-user-edits rule); a re-run of setup never overwrites the saved original; migration paths (vr-talex, package mode) keep working.
- AC-12: the install message no longer tells the user a switch shortcut works; README says Ctrl+Shift is the only toggle and how to get the GNOME shortcut back.
