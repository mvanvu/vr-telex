#!/bin/sh
# Install vr-telex with apt (README > Install with apt). Run as your own user:
#   wget -qO- https://github.com/mvanvu/vr-telex/releases/latest/download/vr-telex-apt.sh | sh
# Downloads the release key vr-telex.gpg, the apt source vr-telex.sources (the
# one the package itself writes), SHA256SUMS and SHA256SUMS.asc. Before any
# sudo it checks that the keyring holds the release key KEY_FPR and no other
# key, that SHA256SUMS is signed by it (gpgv with that keyring only) and that
# both files match SHA256SUMS; a failed download or check changes nothing.
# Then it places them, keeping a source you edited (README > Update), and
# runs `sudo apt update`, `sudo apt install -y vr-telex` and `vr-telex-setup`.
# apt checks the repository with that key only (Signed-By). The body is one
# function, so a truncated download runs nothing.
set -eu

KEY_FPR=2C30E91F97E5A566BEFF373736C30B9165329B85

die() {
  echo "vr-telex: $*" >&2
  exit 1
}

main() {
  url=https://github.com/mvanvu/vr-telex/releases/latest/download
  src=/etc/apt/sources.list.d/vr-telex.sources
  [ "$(id -u)" != 0 ] || die "run this as your own user, not root; it asks sudo when needed."
  for tool in gpg gpgv sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool not found; nothing was changed."
  done
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/vr-telex-apt.XXXXXX")
  trap 'rm -rf -- "$tmp"' EXIT
  trap 'exit 130' HUP INT TERM
  for f in SHA256SUMS SHA256SUMS.asc vr-telex.gpg vr-telex.sources; do
    wget -qO "$tmp/$f" "$url/$f" || die "could not download $url/$f; nothing was changed."
  done

  # apt trusts every key in a Signed-By keyring: exactly one, the release key.
  mkdir "$tmp/gnupg"
  keys=$(GNUPGHOME=$tmp/gnupg gpg --batch --no-tty --show-keys --with-colons "$tmp/vr-telex.gpg" 2>/dev/null |
    awk -F: '$1 == "pub" { p = 1; next } p && $1 == "fpr" { print $10; p = 0 }') || keys=
  [ "$keys" = "$KEY_FPR" ] || die "vr-telex.gpg is not the vr-telex release key ($KEY_FPR); nothing was changed."
  # With --keyring and an empty home of its own, gpgv uses that key only.
  if ! GNUPGHOME=$tmp/gnupg gpgv --keyring "$tmp/vr-telex.gpg" \
    "$tmp/SHA256SUMS.asc" "$tmp/SHA256SUMS" >"$tmp/gpgv.log" 2>&1; then
    sed 's/^/  /' "$tmp/gpgv.log" >&2
    die "the signature of SHA256SUMS does not verify with the vr-telex release key; nothing was changed."
  fi
  for f in vr-telex.gpg vr-telex.sources; do
    want=$(awk -v n="$f" 'NF == 2 && $2 == n { print $1 }' "$tmp/SHA256SUMS")
    got=$(sha256sum <"$tmp/$f")
    if [ -z "$want" ] || [ "$want" != "${got%% *}" ]; then
      die "$f does not match the signed SHA256SUMS; nothing was changed."
    fi
  done

  sudo install -m 0644 "$tmp/vr-telex.gpg" /usr/share/keyrings/vr-telex.gpg
  # Missing or empty: write it, as postinst does. Read as root: an edited
  # source need not be readable by the user.
  if ! sudo test -s "$src"; then
    sudo install -m 0644 "$tmp/vr-telex.sources" "$src"
  elif ! sudo cmp -s -- "$src" "$tmp/vr-telex.sources"; then
    echo "vr-telex: kept your $src; it differs from the release copy (README > Update)."
  fi
  sudo apt update || die "apt update failed (see above). Fix the source it names and run this again," \
    "or undo with: sudo rm /usr/share/keyrings/vr-telex.gpg $src"
  sudo apt install -y vr-telex
  vr-telex-setup
}

main
