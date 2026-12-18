#!/usr/bin/env python3
# ABOUTME: Read the release app identity a Linux package's executable embeds.
# ABOUTME: Refuse to name a package after the development identity.
"""Print the app ID a packaged Linux build reports, or fail.

Linux desktop metadata is installed under the app ID the binary embeds, so the
desktop entry, its StartupWMClass and the window's Wayland/X11 class cannot
drift apart. A build carrying the development identity is refused: a release
package that claims `spaceport.development` is indistinguishable from a local
build.
"""
import importlib.util
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
DEVELOPMENT_APP_ID = (ROOT / "crates/spaceport-gpui/development-app-id").read_text().strip()
# The same shape crates/spaceport-gpui/preview_identity.rs requires of an app ID
# file: dotted, lowercase, and safe to install as a file name and a sed value.
APP_ID = re.compile(r"[a-z0-9-]+(?:\.[a-z0-9-]+)+")


def _sibling(name, path):
    """Load a sibling script by path, since its dashed name is not a module."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_common = _sibling("release_common", Path(__file__).with_name("_release_common.py"))


def release_app_id(binary):
    """The app ID `binary` reports, which its desktop entry is named by."""
    identity = _common.embedded_identity(binary)
    if identity["id"] == DEVELOPMENT_APP_ID:
        raise ValueError(
            f"{Path(binary).name} carries the development app identity; package a release build"
        )
    if not APP_ID.fullmatch(identity["id"]):
        raise ValueError(f"{Path(binary).name} carries an invalid app identity: {identity['id']!r}")
    return identity["id"]


if __name__ == '__main__':
    try:
        if len(sys.argv) != 2:
            raise ValueError('Usage: release-app-id.py BINARY')
        print(release_app_id(sys.argv[1]))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
