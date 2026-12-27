#!/usr/bin/env bash
# Checks rules that clippy cannot: file size and the boundaries between crates.
#
# Usage: check-structure.sh [FILE...]   Without files, all Rust files are checked.
set -euo pipefail

readonly MAX_LINES=300

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
failed=0

fail() {
    echo "error: $1" >&2
    failed=1
}

# Reports lines of a file that match a pattern, unless they are comments.
forbid() {
    local file=$1 pattern=$2 reason=$3 matches

    matches=$(grep -nE "$pattern" "$file" | grep -vE '^[0-9]+:[[:space:]]*//' || true)
    if [[ -n $matches ]]; then
        fail "$file: $reason"$'\n'"$matches"
    fi
}

check() {
    local file=$1 lines

    lines=$(wc -l < "$file")
    if ((lines > MAX_LINES)); then
        fail "$file has $lines lines, the limit is $MAX_LINES; split it by responsibility"
    fi

    case $file in
        crates/core/src/*)
            forbid "$file" 'std::(fs|env|process|net)|\be?print(ln)?!|\banyhow\b' \
                "the core must not access files, the environment or the terminal"
            ;;
        crates/files/src/*)
            forbid "$file" '\b(clap|eframe|egui|indicatif)\b|\be?print(ln)?!' \
                "file handling must not depend on a user interface"
            ;;
    esac
}

if (($# > 0)); then
    files=("$@")
else
    mapfile -t files < <(find crates -name '*.rs' -not -path '*/target/*')
fi

for file in "${files[@]}"; do
    file=${file#"$root"/}
    [[ $file == crates/*.rs && -f $file ]] && check "$file"
done

# Dependencies may only point inwards: cli and gui -> files -> core.
if grep -qE '^wordportrait-' crates/core/Cargo.toml; then
    fail "crates/core must not depend on other crates of this project"
fi
if grep -qsE '^wordportrait-(cli|gui)' crates/{files,cli,gui}/Cargo.toml; then
    fail "nothing may depend on a user interface"
fi

exit "$failed"
