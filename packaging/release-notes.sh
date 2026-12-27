#!/usr/bin/env bash
# Prints the text of a release: how to install it, and the commits since the last one.
#
# Usage: release-notes.sh TAG
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
tag=$1

cat packaging/release-notes.md

if previous=$(git describe --tags --abbrev=0 --match 'v*' "$tag^" 2> /dev/null); then
    printf '\n## Changes since %s\n\n' "$previous"
    git log --reverse --no-merges --format='- %s' "$previous..$tag"
fi
