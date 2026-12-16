#!/usr/bin/env python3
"""Copy the named synthetic fixture images out of a simulator test run.

`SyntheticDraftFixtureTests` and `SyntheticBriefingRosterFixtureTests` render a
stranded draft's Home row and the Briefing roster as XCT attachments,
`AlertCaptureTests` screenshots Home's five alerts over that row, and
`HostRemovalCardCaptureTests` screenshots Home's own saved-host removal card over
the fixture screen, before it opens, while it is shown and after Cancel closes
it. A simulator's app container never reaches the runner, so the test result
bundle is the only way such an image leaves the run. `xcrun xcresulttool export
attachments` writes every attachment plus a `manifest.json`; this script reads
that manifest, keeps exactly the attachments the fixtures name, checks each one
is a PNG inside the export directory, and copies it under a fixed file name in
the output directory. Nothing else is copied, so a workflow can upload the
output directory without publishing a test log, a result bundle or another
test's attachment.

    xcrun xcresulttool export attachments --path target/ios-pr-tests.xcresult \\
        --output-path target/ios-fixture-attachments
    python3 scripts/ios-fixture-images.py \\
        target/ios-fixture-attachments target/ios-fixture-images
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

# The only attachments this script copies, keyed by the name the Swift tests set
# on each `XCTAttachment`, with the file name each one is written under. A test
# that renames a capture fails the export instead of publishing a stale image.
ROW_PHONE = "synthetic-draft-home-row-phone"
ROW_IPAD = "synthetic-draft-home-row-ipad"
# One Home alert each: the row before it opens, the alert itself, and the row
# after Cancel returns.
ALERT_STATES = ("before", "shown", "cancelled")
ALERT_SLUGS = ("removal", "eviction", "disconnect", "replacement", "rename")
# Home's saved-host removal card: the fixture screen before the card opens, the
# card itself, and the screen after its own Cancel closes it.
CARD_STATES = ("before", "shown", "cancelled")
IMAGES = {
    "synthetic-briefing-roster-duplicate-names-ipad":
        "synthetic-briefing-roster-duplicate-names-ipad.png",
    "synthetic-briefing-roster-duplicate-names-phone":
        "synthetic-briefing-roster-duplicate-names-phone.png",
    "synthetic-briefing-roster-offline-ipad": "synthetic-briefing-roster-offline-ipad.png",
    "synthetic-briefing-roster-offline-phone": "synthetic-briefing-roster-offline-phone.png",
    ROW_IPAD: ROW_IPAD + ".png",
    ROW_PHONE: ROW_PHONE + ".png",
    **{f"synthetic-alert-{slug}-{state}": f"synthetic-alert-{slug}-{state}.png"
       for slug in ALERT_SLUGS for state in ALERT_STATES},
    **{f"synthetic-draft-host-removal-{state}": f"synthetic-draft-host-removal-{state}.png"
       for state in CARD_STATES},
}
# The tests whose attachments may be copied, as the class and method the result
# bundle names. A capture another test attaches is never read, whatever it is
# called, and a fixture that adds a capture fails the export until its method is
# listed here.
TESTS = {
    ("AlertCaptureTests", "testEachHomeAlertPresentsOverTheSyntheticRow()"),
    ("HostRemovalCardCaptureTests",
     "testTheHostRemovalCardListsBothSyntheticDraftsAndCancelKeepsThem()"),
    ("SyntheticBriefingRosterFixtureTests",
     "testRosterRendersEachStateForPhoneAndIPadWithoutAHost()"),
    ("SyntheticDraftFixtureTests", "testHomeRowRendersForPhoneAndIPadWithoutAHost()"),
}
MANIFEST = "manifest.json"
SIGNATURE = b"\x89PNG\r\n\x1a\n"
# A PNG opens with that signature and one IHDR chunk: 25 more bytes for the
# chunk's length, type, its 13 data bytes and the CRC.
HEADER_BYTES = len(SIGNATURE) + 25
# A phone or iPad fixture image renders to a few kilobytes, a full-screen alert
# or card capture to a few hundred; both stay far below this ceiling.
MAX_BYTES = 8 * 1024 * 1024


class ExportError(Exception):
    """A reason the export cannot name one of the fixture's images safely."""


def attachments_in(export: Path) -> list[dict[str, object]]:
    """Every attachment of an allowed test, in the manifest's own order."""
    manifest = export / MANIFEST
    try:
        data = json.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ExportError(f"{manifest}: {error}") from error
    if not isinstance(data, list):
        raise ExportError(f"{manifest}: expected a list of tests")
    records: list[dict[str, object]] = []
    for test in data:
        entries = test.get("attachments") if isinstance(test, dict) else None
        if not isinstance(entries, list):
            raise ExportError(f"{manifest}: a test entry has no attachments list")
        identifier = test.get("testIdentifier")
        if isinstance(identifier, str) and tuple(identifier.split("/")[-2:]) in TESTS:
            records += [entry for entry in entries if isinstance(entry, dict)]
    return records


# xcresulttool may append an index and UUID to the attachment's display name.
EXPORTED_SUFFIX = re.compile(
    r"_[0-9]+_[0-9A-Fa-f]{8}(?:-[0-9A-Fa-f]{4}){3}-[0-9A-Fa-f]{12}\.png\Z"
)


def named(records: list[dict[str, object]]) -> dict[str, dict[str, object]]:
    """The records to copy, by name, rejecting a name that repeats."""
    found: dict[str, dict[str, object]] = {}
    for record in records:
        name = record.get("suggestedHumanReadableName")
        if not isinstance(name, str):
            continue
        name = EXPORTED_SUFFIX.sub('', name)
        if name not in IMAGES:
            continue
        if name in found:
            raise ExportError(f"two attachments are named {name}")
        found[name] = record
    missing = sorted(set(IMAGES) - set(found))
    if missing:
        raise ExportError(f"the export has no attachment named {', '.join(missing)}")
    return found


def exported_file(export: Path, record: dict[str, object]) -> Path:
    """The record's PNG, resolved, refusing any path outside the export."""
    name = record.get("exportedFileName")
    if not isinstance(name, str) or not name.endswith(".png"):
        raise ExportError(f"exportedFileName {name!r} is not a PNG file name")
    path = (export / name).resolve()
    if export not in path.parents:
        raise ExportError(f"exportedFileName {name!r} points outside {export}")
    return path


def png_bytes(path: Path) -> bytes:
    """The file's bytes, checked to start like a PNG and to be a plausible size."""
    try:
        with path.open('rb') as source:
            data = source.read(MAX_BYTES + 1)
    except OSError as error:
        raise ExportError(f"{path}: {error}") from error
    if len(data) < HEADER_BYTES or not data.startswith(SIGNATURE):
        raise ExportError(f"{path}: not a PNG")
    if len(data) > MAX_BYTES:
        raise ExportError(f"{path}: {len(data)} bytes is larger than {MAX_BYTES}")
    return data


def parse(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("export", type=Path,
                        help="directory `xcresulttool export attachments` wrote")
    parser.add_argument("output", type=Path,
                        help="directory to write the named PNGs into")
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse(argv)
    export = args.export.resolve()
    try:
        found = named(attachments_in(export))
        # Read and check every image before writing, so a rejected export
        # leaves no partial set behind for an upload step to find.
        images = {name: png_bytes(exported_file(export, record))
                  for name, record in found.items()}
        args.output.mkdir(parents=True, exist_ok=False)
        for name in sorted(images):
            destination = args.output / IMAGES[name]
            destination.write_bytes(images[name])
            print(f"{destination}  {destination.stat().st_size} bytes")
    except (ExportError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
