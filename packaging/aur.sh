#!/usr/bin/env bash
# Prepares, tests and publishes the AUR package tildr-bin.
# Usage: packaging/aur.sh <build|publish>
#
#   build    writes PKGBUILD and .SRCINFO in target/aur/ and builds the package
#   publish  shows the changes, asks for confirmation and pushes them to the AUR
#
# The GitHub release of the version in Cargo.toml must already exist.
#   TILDR_PKGREL  package revision (default: 1)
set -euo pipefail

cd "$(dirname -- "$0")/.."

readonly AUR_URL=ssh://aur@aur.archlinux.org/tildr-bin.git
readonly FILES=(PKGBUILD .SRCINFO tildr.install)

version=$(tools/scripts/version.sh)
pkgrel="${TILDR_PKGREL:-1}"
out=target/aur

die() {
  echo "Error: $1" >&2
  exit 1
}

# sha256_of <url>
sha256_of() {
  local file
  file=$(mktemp "$out/download.XXXXXX")
  curl -fsSL --retry 3 --output "$file" "$1" || die "could not download $1. Was v$version released?"
  sha256sum "$file" | cut -d' ' -f1
  rm -f -- "$file"
}

build() {
  command -v makepkg >/dev/null || die "makepkg is required (Arch Linux)"
  [ "$(id -u)" -ne 0 ] || die "do not run as root"
  mkdir -p "$out"

  local repo=https://github.com/orbitbits/tildr binary source
  binary=$(sha256_of "$repo/releases/download/v$version/tildr-$version-linux-x86_64")
  source=$(sha256_of "$repo/archive/refs/tags/v$version.tar.gz")

  sed -e "s/@VERSION@/$version/" -e "s/@PKGREL@/$pkgrel/" \
    -e "s/@SHA256_BINARY@/$binary/" -e "s/@SHA256_SOURCE@/$source/" \
    packaging/aur/PKGBUILD.in >"$out/PKGBUILD"
  cp packaging/aur/tildr.install "$out/"
  (
    cd "$out"
    makepkg --printsrcinfo >.SRCINFO
    makepkg --force --cleanbuild
  )
  echo "Built in $out. To publish: make aur-publish"
}

publish() {
  grep -qx "pkgver=$version" "$out/PKGBUILD" 2>/dev/null ||
    die "version $version was not built. Run: make aur"

  local work answer
  work=$(mktemp -d "$PWD/$out/publish.XXXXXX")
  git clone --quiet "$AUR_URL" "$work"
  cp "${FILES[@]/#/$out/}" "$work/"
  git -C "$work" add -- "${FILES[@]}"
  if git -C "$work" diff --cached --quiet; then
    echo "The AUR already has this package."
    return
  fi
  git -C "$work" --no-pager diff --cached
  read -r -p "Publish tildr-bin $version-$pkgrel to the AUR? [y/N] " answer
  [ "$answer" = y ] || die "nothing was published"
  git -C "$work" commit --quiet -m "Update to $version-$pkgrel"
  git -C "$work" push --quiet origin HEAD:master
  echo "Published tildr-bin $version-$pkgrel"
}

case "${1:-}" in
build | publish) "$1" ;;
*) die "usage: $0 <build|publish>" ;;
esac
