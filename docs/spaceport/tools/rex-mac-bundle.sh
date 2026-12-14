#!/bin/bash
# ABOUTME: Give the isolated interactive preview a separate Mac application identity.
# ABOUTME: Print the bundled executable path without installing or changing the user's app.
set -euo pipefail
umask 077
gui=$1
app=$2
bundle="$gui/Spaceport Rex.app/Contents"
mkdir -p "$bundle/MacOS"
cp "$app" "$bundle/MacOS/spaceport"
app="$bundle/MacOS/spaceport"
plist="$bundle/Info.plist"
plutil -create xml1 "$plist"
plutil -insert CFBundleExecutable -string spaceport "$plist"
plutil -insert CFBundleIdentifier -string ai.2389.spaceport.rex-preview "$plist"
plutil -insert CFBundleName -string 'Spaceport Rex' "$plist"
plutil -insert CFBundlePackageType -string APPL "$plist"
plutil -insert NSHighResolutionCapable -bool YES "$plist"
printf '%s\n' "$app"
