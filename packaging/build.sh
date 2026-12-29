#!/usr/bin/env bash
# Builds the Debian, RPM or Arch Linux package from the release binary in dist/.
# Usage: packaging/build.sh <deb|rpm|arch>
#
# Nothing is compiled or downloaded: the package carries exactly the binary that
# the release publishes. When dpkg-deb, rpmbuild or makepkg is not installed,
# that last step runs in a container.
#
#   TILDR_PKGREL     package revision (default: 1)
#   TILDR_CONTAINER  container program (default: docker, then podman)
set -euo pipefail

cd "$(dirname -- "$0")/.."

readonly DEB_IMAGE=ubuntu:24.04
readonly RPM_IMAGE=fedora:latest
readonly ARCH_IMAGE=archlinux:base-devel

format="${1:-}"
case "$format" in
deb | rpm | arch) ;;
*)
  echo "Usage: $0 <deb|rpm|arch>" >&2
  exit 2
  ;;
esac

version=$(tools/scripts/version.sh)
pkgrel="${TILDR_PKGREL:-1}"
binary="dist/tildr-${version}-linux-x86_64"

die() {
  echo "Error: $1" >&2
  exit 1
}

[ -x "$binary" ] || die "$binary not found. Run: make dist"
[ "$("$binary" --version)" = "tildr $version" ] || die "$binary is not version $version"
[ -f docs/man/dist/tildr.1 ] || die "docs/man/dist/tildr.1 not found. Run: make man"

# The same input always produces the same files.
SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || date +%s)}"
export SOURCE_DATE_EPOCH

mkdir -p target/package
work=$(mktemp -d "$PWD/target/package/${format}.XXXXXX")
root="$work/root"

# Newest glibc symbol version that the binary needs.
glibc_version() {
  grep -aoE 'GLIBC_2\.[0-9]+' "$binary" | sed 's/GLIBC_//' | sort -Vu | tail -n 1
}

# install_file <source> <path in the package> [mode]
install_file() {
  install -Dm"${3:-644}" "$1" "$root/$2"
}

# install_gz <source> <path in the package>
install_gz() {
  install -d "$(dirname -- "$root/$2")"
  gzip -9n <"$1" >"$root/$2"
}

install_common() {
  install_file "$binary" usr/bin/tildr 755
  local page
  for page in docs/man/dist/*.1; do
    install_gz "$page" "usr/share/man/man1/$(basename -- "$page").gz"
  done
  install_file tools/plugins/nautilus/tildr.py usr/share/nautilus-python/extensions/tildr.py
  install_file tools/plugins/dolphin/tildr.desktop usr/share/kio/servicemenus/tildr.desktop
  install_file README.md usr/share/doc/tildr/README.md
  install_file LICENSE-THIRD-PARTY.md usr/share/doc/tildr/LICENSE-THIRD-PARTY.md
}

# in_container <image> <command...>: runs with the work directory at /work. Its
# owner is this user, whatever the number is inside the container (rootless or not).
in_container() {
  local image="$1" program="${TILDR_CONTAINER:-}"
  shift
  if [ -z "$program" ]; then
    program=$(command -v docker || command -v podman) ||
      die "install the packaging tool of this format, or docker or podman"
  fi
  echo "Using $image"
  "$program" run --rm --volume "$work:/work" --workdir /work \
    --env SOURCE_DATE_EPOCH "$image" "$@"
}

build_deb() {
  local package="tildr_${version}-${pkgrel}_amd64.deb"

  install_common
  # Debian has no shared copy of the AGPL, so the package carries the whole text.
  {
    cat packaging/deb/copyright.in
    sed -e 's/^[[:space:]]*$/./' -e 's/^/ /' LICENSE
  } >"$work/copyright"
  install_file "$work/copyright" usr/share/doc/tildr/copyright
  install_gz CHANGELOG.md usr/share/doc/tildr/changelog.gz
  printf 'tildr (%s-%s) stable; urgency=medium\n\n  * See /usr/share/doc/tildr/changelog.gz.\n\n -- %s  %s\n' \
    "$version" "$pkgrel" "$(sed -n 's/^Maintainer: //p' packaging/deb/control.in)" \
    "$(LC_ALL=C date -u -R -d "@$SOURCE_DATE_EPOCH")" >"$work/changelog"
  install_gz "$work/changelog" usr/share/doc/tildr/changelog.Debian.gz

  local size
  size=$(du -sk --apparent-size "$root" | cut -f1)
  mkdir -p "$root/DEBIAN"
  sed -e "s/@VERSION@/${version}-${pkgrel}/" -e "s/@GLIBC@/$(glibc_version)/" \
    -e "s/@INSTALLED_SIZE@/$size/" packaging/deb/control.in >"$root/DEBIAN/control"
  (cd "$root" && find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum >DEBIAN/md5sums)
  find "$root" -type d -exec chmod 755 {} +

  if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb -Zxz --root-owner-group --build "$root" "$work/$package"
  else
    # shellcheck disable=SC2016 # expanded inside the container
    in_container "$DEB_IMAGE" sh -ec '
      dpkg-deb -Zxz --root-owner-group --build root "$1"
      chown -R --reference=/work /work' sh "$package"
  fi
  install -m644 "$work/$package" "dist/$package"
  echo "Generated dist/$package"
}

build_rpm() {
  local package="tildr-${version}-${pkgrel}.x86_64.rpm"

  install_common
  install_file LICENSE usr/share/licenses/tildr/LICENSE
  install_file CHANGELOG.md usr/share/doc/tildr/CHANGELOG.md
  install -m644 packaging/rpm/tildr.spec "$work/tildr.spec"

  # @TOP@ is the work directory, which has another path in the container.
  local args=(
    --define "_topdir @TOP@/rpmbuild"
    --define "tildr_root @TOP@/root"
    --define "tildr_version $version"
    --define "tildr_release $pkgrel"
    --define "tildr_date $(LC_ALL=C date -u -d "@$SOURCE_DATE_EPOCH" '+%a %b %d %Y')"
    --target x86_64
    -bb tildr.spec
  )
  if command -v rpmbuild >/dev/null 2>&1; then
    (cd "$work" && rpmbuild "${args[@]//@TOP@/$work}")
  else
    # shellcheck disable=SC2016 # expanded inside the container
    in_container "$RPM_IMAGE" sh -ec '
      dnf --quiet --assumeyes install rpm-build
      rpmbuild "$@"
      chown -R --reference=/work /work' sh "${args[@]//@TOP@//work}"
  fi
  install -m644 "$work/rpmbuild/RPMS/x86_64/$package" "dist/$package"
  echo "Generated dist/$package"
}

build_arch() {
  local package="tildr-${version}-${pkgrel}-x86_64.pkg.tar.zst"

  install_common
  install_file LICENSE usr/share/licenses/tildr/LICENSE
  install_file CHANGELOG.md usr/share/doc/tildr/CHANGELOG.md
  sed -e "s/@VERSION@/$version/" -e "s/@PKGREL@/$pkgrel/" \
    packaging/arch/PKGBUILD.in >"$work/PKGBUILD"

  # --nodeps: nothing is compiled, so the dependencies are not needed here.
  local command=(
    env PKGEXT=.pkg.tar.zst "PACKAGER=$(sed -n 's/^# Maintainer: //p' packaging/arch/PKGBUILD.in)"
    makepkg --nodeps --nosign
  )
  if command -v makepkg >/dev/null 2>&1; then
    (cd "$work" && PKGDEST="$work" BUILDDIR="$work/build" "${command[@]}")
  else
    # makepkg refuses to run as root, so it works on a copy owned by another user.
    # shellcheck disable=SC2016 # expanded inside the container
    in_container "$ARCH_IMAGE" sh -ec '
      package=$1
      shift
      useradd --create-home builder
      cp -r root PKGBUILD /home/builder/
      chown -R builder: /home/builder
      cd /home/builder
      setpriv --reuid=builder --regid=builder --init-groups env HOME=/home/builder "$@"
      install -m644 "$package" /work/
      chown --reference=/work "/work/$package"' sh "$package" "${command[@]}"
  fi
  install -m644 "$work/$package" "dist/$package"
  echo "Generated dist/$package"
}

"build_$format"
