#!/usr/bin/env bash
# ABOUTME: Merge sha256sum manifests for one release without dropping another platform's lines.
# ABOUTME: The first file naming an asset wins, so a publisher passes its own manifests first.
set -euo pipefail

if [ "$#" -lt 2 ]; then
    echo "usage: merge-checksums.sh OUTPUT MANIFEST [MANIFEST ...]" >&2
    exit 2
fi

output=$1
shift
tmp=$(mktemp "${TMPDIR:-/tmp}/spaceport-checksums.XXXXXX")
trap 'rm -f "$tmp"' EXIT

for manifest in "$@"; do
    [ -f "$manifest" ] || continue
    while IFS= read -r line || [ -n "$line" ]; do
        if [[ ! "$line" =~ ^([0-9a-f]{64})\ \ ([^[:space:]]+)$ ]]; then
            printf 'merge-checksums: malformed line in %s: %s\n' "$manifest" "$line" >&2
            exit 1
        fi
        printf '%s  %s\n' "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}"
    done < "$manifest"
done | awk '!seen[$2]++' | sort -k2,2 > "$tmp"
if [ ! -s "$tmp" ]; then
    echo "merge-checksums: no checksum lines" >&2
    exit 1
fi

cat "$tmp" > "$output"
