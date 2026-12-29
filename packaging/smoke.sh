#!/bin/sh
# Checks the installed package. Runs inside a disposable container, as root.
# Usage: smoke.sh <version|removed>
set -eu

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

nautilus=/usr/share/nautilus-python/extensions/tildr.py
dolphin=/usr/share/kio/servicemenus/tildr.desktop

if [ "$1" = removed ]; then
  for path in /usr/bin/tildr /usr/share/man/man1/tildr.1.gz /usr/share/doc/tildr \
    "$nautilus" "$dolphin"; do
    [ ! -e "$path" ] || fail "$path was left behind"
  done
  echo "OK: removed"
  exit 0
fi

HOME=$(mktemp -d)
export HOME
[ "$(tildr --version)" = "tildr $1" ] || fail "unexpected version"
tildr --help >/dev/null || fail "tildr --help failed"
for command in git less; do
  command -v "$command" >/dev/null || fail "$command was not installed"
done
for path in "$nautilus" "$dolphin"; do
  [ -s "$path" ] || fail "$path is missing"
done
# Minimal images are configured to leave the man pages out.
if [ -e /usr/share/man/man1/tildr.1.gz ]; then
  gzip -t /usr/share/man/man1/tildr*.1.gz || fail "a man page is damaged"
fi
echo "OK: tildr $1"
