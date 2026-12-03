#!/bin/sh
# Install vr-telex with apt (README > Install with apt). Run as your own user:
#   wget -qO- https://github.com/mvanvu/vr-telex/releases/latest/download/vr-telex-apt.sh | sh
# Adds the release key (fingerprint 2C30E91F97E5A566BEFF373736C30B9165329B85) and
# the apt source the package itself writes, then runs `sudo apt update`,
# `sudo apt install -y vr-telex` and `vr-telex-setup`. apt checks the repository
# with that key only (Signed-By). Both files are downloaded before sudo, so a
# failed download changes nothing. The body is one function, so a truncated
# download runs nothing.
set -eu

main() {
  url=https://github.com/mvanvu/vr-telex/releases/latest/download
  if [ "$(id -u)" = 0 ]; then
    echo "vr-telex: run this as your own user, not root; it asks sudo when needed." >&2
    exit 1
  fi
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/vr-telex-apt.XXXXXX")
  trap 'rm -rf -- "$tmp"' EXIT
  trap 'exit 130' HUP INT TERM
  wget -qO "$tmp/vr-telex.gpg" "$url/vr-telex.gpg"
  wget -qO "$tmp/vr-telex.sources" "$url/vr-telex.sources"
  sudo install -m 0644 "$tmp/vr-telex.gpg" /usr/share/keyrings/vr-telex.gpg
  sudo install -m 0644 "$tmp/vr-telex.sources" /etc/apt/sources.list.d/vr-telex.sources
  sudo apt update
  sudo apt install -y vr-telex
  vr-telex-setup
}

main
