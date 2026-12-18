#!/usr/bin/env bash
# ABOUTME: Assembles the manual Spaceport Linux archive from a built app and helper.
# ABOUTME: Preserves build-specific artwork and installs shared desktop metadata.
set -euo pipefail
source "$(dirname -- "$0")/common.sh"
[[ $# == 5 ]] || fail 'Usage: bash package-linux.sh VERSION TARGET BINARY OUTPUT_DIR THIRD_PARTY_NOTICES'
version_check "$1"
case $2 in x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu) ;; *) fail 'Unsupported Linux target';; esac
[[ -f $3 && -d $4 ]] || fail 'Binary file and existing output directory required'
[[ -f $5 && -s $5 ]] || fail 'Nonempty third-party notices file required'
# The app starts chats with sheprd-acp beside its executable.
companions=(sheprd-acp)
for companion in "${companions[@]}"; do
    [[ -f $(dirname -- "$3")/$companion ]] || fail "A $companion beside the binary required"
done
out=$(cd -- "$4" && pwd)/Spaceport-$1-$2.tar.gz
new_output "$out"
# Every format ships this archive, so the release identity the executable
# embeds - never a packaging default - names the desktop entry. A development
# build is refused here rather than installed as a release.
app_id=$(python3 "$release_root/scripts/release/release-app-id.py" "$3") || fail 'Could not read the release build identity'
selection=$(python3 "$release_root/scripts/release/build-icon.py" linux "$3")
icon=${selection%$'\n'*}
icon_path=${selection##*$'\n'}
[[ -f $icon && $icon_path == share/* ]] || fail 'Could not select the Linux icon'
tmp=$(mktemp -d "${out%/*}/.spaceport-linux.XXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
name=Spaceport-$1-$2
root=$tmp/$name
mkdir -p "$root/bin" "$root/share/applications" "$root/${icon_path%/*}" "$root/share/licenses/spaceport"
cp "$3" "$root/bin/spaceport"
chmod 755 "$root/bin/spaceport"
for companion in "${companions[@]}"; do
    cp "$(dirname -- "$3")/$companion" "$root/bin/$companion"
    chmod 755 "$root/bin/$companion"
done
cp "$icon" "$root/$icon_path"
# The desktop entry is installed as `<app id>.desktop` and reports that same id
# as the class its window sets, so launchers match the running app.
cp "$release_root/scripts/release/spaceport.desktop" "$root/share/applications/$app_id.desktop"
entry=$root/share/applications/$app_id.desktop
sed -e "s|^StartupWMClass=.*|StartupWMClass=$app_id|" "$entry" > "$entry.tmp"
mv "$entry.tmp" "$entry"
grep -qx "StartupWMClass=$app_id" "$entry" || fail 'The desktop entry did not take the package app id'
cp "$release_root/crates/spaceport-protocol/LICENSE-APACHE" "$release_root/crates/spaceport-protocol/NOTICE.md" "$root/share/licenses/spaceport/"
cp "$release_root/LICENSE" "$release_root/NOTICE" "$release_root/assets/icons/LICENSE-octicons" "$root/share/licenses/spaceport/"
cp "$5" "$root/share/licenses/spaceport/THIRD-PARTY-NOTICES.txt"
cp "$release_root/crates/spaceport-sound/SOUND-NOTICE.md" "$root/share/licenses/spaceport/"
COPYFILE_DISABLE=1 tar -C "$tmp" -czf "$tmp/archive.tar.gz" "$name"
mv "$tmp/archive.tar.gz" "$out"
printf '%s\n' "$out"
