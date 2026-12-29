#!/usr/bin/env bash
# ABOUTME: Build the live review page for the ambient sidebar styles.
# ABOUTME: Run it after changing a style, then open or publish the folder it names.
set -euo pipefail
if [[ "${1:-}" == "--help" || $# -gt 1 ]]; then
  echo "usage: scripts/ambient-review/build.sh [OUT_DIR]"
  echo "Builds the page with this checkout's styles beside the ones in AMBIENT_BEFORE"
  echo "(a Git revision, dc4cdaa4db by default). Needs the wasm32-unknown-unknown target."
  exit 0
fi
here="$(cd "$(dirname "$0")" && pwd)"
root="$(git -C "$here" rev-parse --show-toplevel)"
out="${1:-$root/target/ambient-review}"
before="${AMBIENT_BEFORE:-dc4cdaa4db}"
work="$root/target/ambient-review-build"
mkdir -p "$out" "$work"
rm -rf "${work:?}/source"
mkdir "$work/source"
git -C "$root" archive "$before" crates/spaceport-sidebar/src/ambient crates/spaceport-settings/src | tar -x -C "$work/source"
# Panic messages keep source paths, and the page is published: name none of this
# machine's folders in them.
sep=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=home$sep--remap-path-prefix=$root=spaceport"
build() { # name source
  AMBIENT_SOURCE="$2" CARGO_TARGET_DIR="$work/$1" cargo build --quiet --release \
    --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" || return 1
  cp "$work/$1/wasm32-unknown-unknown/release/ambient_review.wasm" "$out/$1.wasm"
}
# The wrapper is part of what the older build is made from.
stamp="$before $(cat "$here/src/lib.rs" "$here/build.rs" | shasum | cut -d' ' -f1)"
[[ -f "$work/before.rev" && "$(cat "$work/before.rev")" == "$stamp" && -f "$out/before.wasm" ]] || build before "$work/source"
echo "$stamp" > "$work/before.rev"
build after "$root"
cp "$here/page/index.html" "$out/index.html"
for wasm in "$out/before.wasm" "$out/after.wasm"; do
  if LC_ALL=C grep -aqF "$HOME" "$wasm"; then
    echo "error: $wasm names a folder under $HOME; do not publish it. Delete $work/before.rev and build again." >&2
    exit 1
  fi
done
# One file per redesigned style, gathered into the list the page reads.
jq -s . "$here"/styles/*.json > "$out/styles.json"
echo "$out"
