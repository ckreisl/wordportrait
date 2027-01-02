# Shared by the packaging scripts, which source this file.
# shellcheck shell=bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

target=${CARGO_TARGET_DIR:-$root/target}
work=$target/packaging
dist=$root/dist
version=$(packaging/version.sh)

# Copies the documents that belong into every package.
copy_documents() {
    local folder=$1

    if [[ ! -f $dist/THIRD-PARTY-LICENSES.txt ]]; then
        echo "error: run packaging/licenses.sh first" >&2
        return 1
    fi
    cp LICENSE "$dist/THIRD-PARTY-LICENSES.txt" "$folder/"
    cp crates/core/assets/DejaVuSans-Bold.LICENSE.txt "$folder/"
    cp crates/gui/assets/IBMPlexSans.LICENSE.txt "$folder/"
}

# Stops if a program does not start or has another version.
check_program() {
    [[ $("$1" --version | tr -d '\r') == "wordportrait $version" ]] || {
        echo "error: $1 does not work" >&2
        return 1
    }
}

# Downloads a file and refuses it if its content is not the expected one.
download() {
    local url=$1 checksum=$2 file=$3

    curl --fail --silent --show-error --location --retry 3 --output "$file" "$url"
    echo "$checksum  $file" | sha256sum --check --quiet
}

rm -rf "${target:?}/packaging"
mkdir -p "$work" "$dist"
