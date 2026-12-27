#!/usr/bin/env bash
# Writes the licences of all dependencies to dist/THIRD-PARTY-LICENSES.txt.
# Needs cargo-about, see https://github.com/EmbarkStudios/cargo-about.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
mkdir -p dist

cargo about generate --workspace --locked --fail \
    --config packaging/about.toml \
    --output-file dist/THIRD-PARTY-LICENSES.txt \
    packaging/about.hbs
