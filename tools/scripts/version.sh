#!/usr/bin/env sh
# Prints the version of the project. Cargo.toml is its only source.
set -eu

manifest="$(dirname -- "$0")/../../Cargo.toml"
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)"$/\1/p' "$manifest")

if ! printf '%s\n' "$version" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+'; then
  echo "Invalid or missing version in Cargo.toml: '$version'" >&2
  exit 1
fi
printf '%s\n' "$version"
