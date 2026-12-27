#!/usr/bin/env bash
# Runs after Claude edits a file: formats Rust code and checks its structure.
# Exit code 2 shows the messages to Claude.
set -uo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
file=$(jq -r '.tool_input.file_path // empty')

case $file in
    "$CLAUDE_PROJECT_DIR"/crates/*.rs) ;;
    *) exit 0 ;;
esac

cd "$CLAUDE_PROJECT_DIR" || exit 0
rustfmt --edition 2024 --config-path rustfmt.toml "$file" >&2 || exit 2
scripts/check-structure.sh "$file" || exit 2
