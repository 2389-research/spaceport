#!/usr/bin/env python3
"""Name the failing `mobile/apple` test line the iOS PR test log recorded.

`xcodebuild test` writes each XCTest failure as a location, a marker and then
whatever text the assertion carried:

    /Users/runner/work/spaceport/spaceport/mobile/apple/Tests/SyntheticDraftFixtureTests.swift:152: error: -[SpaceportMobileTests.SyntheticDraftFixtureTests testHomeRowRendersForPhoneAndIPadWithoutAHost] : XCTAssertEqual failed: ...

The workflow's failure branch used to print that location for the two UI
capture classes only, so a failing unit-test class such as
`SyntheticDraftFixtureTests` named no file at all. This reads the log the run
already keeps and prints one repo-relative `path:line` per distinct failure
under `mobile/apple/`, and never the text after the marker: an assertion
message can carry captured screen text or a device name, and the run must not
publish either.

Nothing else leaves the log. When no failure names a test file the script
prints the log's own `TEST FAILED` verdict, or a fixed sentence, so it is never
silent about a failed run.

    python3 scripts/ios-failure-lines.py target/ios-unit-tests.log
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Iterable

# The tree this log belongs to. A location from anywhere else — a DerivedData
# copy, a vendored SDK, another checkout named in a stale log — is dropped.
SUITE = "mobile/apple/"
# One path segment: this repository's file names stay inside this alphabet, so a
# location carrying anything else is refused rather than printed.
SEGMENT = re.compile(r"[A-Za-z0-9._+-]+\Z")
# A failure location as xcodebuild writes it: the Swift file, its line, the
# column the compiler adds, then the marker. Matching reaches no further than
# the marker, so the assertion text after it is never read.
LOCATION = re.compile(
    r"\s*(?P<path>\S+\.swift):(?P<line>[1-9][0-9]{0,5})(?::[0-9]{1,6})?:"
    r"\s*(?:error|failed)\b"
)
# The run's own verdict, which xcodebuild prints as `** TEST FAILED **`.
SUMMARY = re.compile(r"\s*\**\s*(?P<result>TEST (?:SUCCEEDED|FAILED))\b")
# Only the start of a line can hold a location, so a long line — a captured view
# hierarchy, a terminal dump — is cut before either pattern sees it.
PREFIX = 4096
# A run can fail in dozens of tests; the first few name the cause.
MAX_LINES = 20
NO_FAILURE = "no failing test line in the log"


def test_file(path: str) -> str | None:
    """The repo-relative path, or None when the location is outside the tree."""
    index = path.find(SUITE)
    if index < 0 or (index > 0 and path[index - 1] != "/"):
        return None
    parts = path[index:].split("/")
    if any(part in {".", ".."} for part in parts):
        return None
    if not all(SEGMENT.match(part) for part in parts):
        return None
    return "/".join(parts)


def diagnostic(log: Iterable[str]) -> list[str]:
    """The lines to print for one log: its failure locations, else its verdict."""
    lines: list[str] = []
    seen: set[str] = set()
    verdict = ""
    for text in log:
        head = text[:PREFIX]
        location = LOCATION.match(head)
        if location is not None:
            path = test_file(location["path"])
            if path is not None:
                line = f"{path}:{location['line']}"
                if line not in seen:
                    seen.add(line)
                    lines.append(line)
            continue
        summary = SUMMARY.match(head)
        if summary is not None and not verdict:
            verdict = summary["result"]
    if not lines:
        return [verdict or NO_FAILURE]
    if len(lines) > MAX_LINES:
        counted = len(lines) - MAX_LINES
        return lines[:MAX_LINES] + [f"and {counted} more failure lines"]
    return lines


def parse(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("log", type=Path,
                        help="the xcodebuild test log the run kept")
    return parser.parse_args(argv)


def read_log(path: Path) -> list[str]:
    """The log's lines, decoding a stray byte rather than refusing the file."""
    with path.open(encoding="utf-8", errors="replace") as log:
        return diagnostic(log)


def main(argv: list[str]) -> int:
    args = parse(argv)
    try:
        lines = read_log(args.log)
    except OSError as error:
        print(f"error: cannot read {args.log}: {error.strerror}", file=sys.stderr)
        return 1
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
