#!/usr/bin/env bash
# Checks the packages of the current version in dist/.
# Usage: packaging/check.sh <lint|test> <deb|rpm|arch>
#
#   lint  runs lintian, rpmlint or namcap
#   test  installs, runs and removes the package in clean containers
#
# Everything runs in containers; nothing is installed on this system.
#   TILDR_CONTAINER  container program (default: docker, then podman)
set -euo pipefail

cd "$(dirname -- "$0")/.."

readonly DEB_IMAGES=(debian:12 debian:13 ubuntu:22.04 ubuntu:24.04)
readonly RPM_IMAGES=(fedora:latest)
# --disable-sandbox below: the download sandbox of pacman needs kernel features that a
# container may not have.
readonly ARCH_IMAGE=archlinux:latest

action="${1:-}"
format="${2:-}"
version=$(tools/scripts/version.sh)
pkgrel="${TILDR_PKGREL:-1}"

die() {
  echo "Error: $1" >&2
  exit 1
}

case "$format" in
deb) package="tildr_${version}-${pkgrel}_amd64.deb" ;;
rpm) package="tildr-${version}-${pkgrel}.x86_64.rpm" ;;
arch) package="tildr-${version}-${pkgrel}-x86_64.pkg.tar.zst" ;;
*) die "usage: $0 <lint|test> <deb|rpm|arch>" ;;
esac
[ -f "dist/$package" ] || die "dist/$package not found. Run: make $format"

container="${TILDR_CONTAINER:-$(command -v docker || command -v podman || true)}"
[ -n "$container" ] || die "docker or podman is required"

# run <image> <script> [arguments]: package at /dist/$PACKAGE
run() {
  local image="$1" script="$2"
  shift 2
  echo "==> $image: $action $package"
  "$container" run --rm --volume "$PWD/dist:/dist:ro" \
    --volume "$PWD/packaging:/packaging:ro" \
    --env PACKAGE="$package" --env VERSION="$version" "$image" sh -ec "$script" sh "$@"
}

case "$action-$format" in
lint-deb)
  # shellcheck disable=SC2016 # expanded inside the container
  run debian:13 '
    apt-get -qq update
    apt-get -qq install -y lintian >/dev/null
    lintian --allow-root --fail-on error "/dist/$PACKAGE"'
  ;;
lint-rpm)
  # shellcheck disable=SC2016 # expanded inside the container
  run fedora:latest '
    dnf --quiet --assumeyes install rpmlint
    rpmlint --config /packaging/rpm/rpmlint.toml "/dist/$PACKAGE"'
  ;;
lint-arch)
  # namcap always exits with 0; its errors are the lines with " E: ". Those about the
  # Nautilus plugin are ignored: its dependencies are optional.
  # shellcheck disable=SC2016 # expanded inside the container
  run "$ARCH_IMAGE" '
    pacman -Syu --disable-sandbox --noconfirm --needed namcap >/dev/null
    namcap "/dist/$PACKAGE" | tee /tmp/namcap
    ! grep " E: " /tmp/namcap | grep -qv nautilus-python/extensions'
  ;;
test-deb)
  for image in "${DEB_IMAGES[@]}"; do
    # shellcheck disable=SC2016 # expanded inside the container
    run "$image" '
      apt-get -qq update
      apt-get -qq install -y --no-install-recommends "/dist/$PACKAGE" >/dev/null
      sh /packaging/smoke.sh "$VERSION"
      apt-get -qq purge -y tildr >/dev/null
      sh /packaging/smoke.sh removed'
  done
  ;;
test-rpm)
  for image in "${RPM_IMAGES[@]}"; do
    # shellcheck disable=SC2016 # expanded inside the container
    run "$image" '
      # util-linux has the setpriv that smoke.sh uses.
      dnf --quiet --assumeyes install util-linux "/dist/$PACKAGE"
      sh /packaging/smoke.sh "$VERSION"
      dnf --quiet --assumeyes remove tildr
      sh /packaging/smoke.sh removed'
  done
  ;;
test-arch)
  # -Syu: Arch Linux does not support installing on a partly updated system.
  # shellcheck disable=SC2016 # expanded inside the container
  run "$ARCH_IMAGE" '
    pacman -Syu --disable-sandbox --noconfirm >/dev/null
    pacman -U --noconfirm "/dist/$PACKAGE" >/dev/null
    sh /packaging/smoke.sh "$VERSION"
    pacman -R --noconfirm tildr >/dev/null
    sh /packaging/smoke.sh removed'
  ;;
*) die "usage: $0 <lint|test> <deb|rpm|arch>" ;;
esac
