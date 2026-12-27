#!/usr/bin/env bash
# Prints the version of the programs.
#
# Usage: version.sh [TAG]   Fails if TAG is not this version with a "v" in front.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version=$(sed -n '/^\[workspace\.package\]/,/^\[workspace\.dep/ s/^version = "\([^"]*\)".*/\1/p' Cargo.toml)

if (($# > 0)) && [[ $1 != "v$version" ]]; then
    echo "error: the tag is $1, but Cargo.toml says $version" >&2
    exit 1
fi

echo "$version"
