#!/usr/bin/env python3
"""Check which agent-status cases were tested on each platform.

The agent-status fixtures (#638) name the cases; every native client should
record what happened for each case on each platform it can run. This script
checks those records offline. It copies no fixture and reads no other worktree:
the caller passes the case ids it means to cover, so one set of rules outlives
any one fixture set.

    python3 scripts/vibes_evidence.py --evidence evidence.json \\
        --case working --case blocked

Both `verified` and `failed` require proof of a native run. Record the
pinned build revision the run used, the device, the OS, the input method and an
https link to the capture. `source-only`, `not-run` and `blocked` are recorded
honestly and never count as a pass: a platform that exists, a section read in
source, or an installed build is not a run. A result from another revision is
`stale-revision`; re-run it at the pinned revision or record it as `not-run`.
Links must be https and name no local path, so a capture on one machine is never
offered as proof for another. Nothing here publishes, renders or invents a
result.

The platforms are `desktop-macos`, `desktop-linux`, `desktop-windows`, `iphone`,
`ipad` and `android`, and every supplied case needs a record for each. A
document is `spaceport.vibes-evidence/1`, and its `limits` may only tighten the
caps in `CAPS`.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

SCHEMA = "spaceport.vibes-evidence/1"
VERIFIED = "verified"
BLOCKED = "blocked"
NOT_RUN = "not-run"
SOURCE_ONLY = "source-only"
# What a record may say happened; only the first counts as a native result.
FAILED = "failed"
NATIVE = (VERIFIED, FAILED)
OUTCOMES = (*NATIVE, BLOCKED, NOT_RUN, SOURCE_ONLY)
PLATFORMS = (
    "desktop-macos",
    "desktop-linux",
    "desktop-windows",
    "iphone",
    "ipad",
    "android",
)
# The declared limits may only tighten these.
CAPS = {"capture_chars": 400, "field_chars": 120, "note_chars": 400, "records": 256}
CASE_CHARS = 64
# A verified record says where it ran, on what, with what, and where the proof is.
PROOF = ("build_revision", "capture", "device", "input", "os")
DOCUMENT_KEYS = frozenset({"limits", "records", "revision", "schema"})
RECORD_KEYS = frozenset(
    {
        "build_revision",
        "capture",
        "case",
        "device",
        "input",
        "note",
        "os",
        "outcome",
        "platform",
    }
)
# Controls and direction overrides would let a device name or a link read as
# something other than what it is.
CONTROL = re.compile("[\x00-\x1f\x7f-\x9f\u061c\u200e\u200f\ufeff\u202a-\u202e\u2066-\u2069\u2028\u2029]")
LOCAL_PATH = re.compile(
    r"(?:^file:|^~|^/(?!/)|^[A-Za-z]:[\\/]|^\\\\|/Users/|/home/|\$HOME)"
)
LINK = re.compile(r"^https://(?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,}(?::\d{1,5})?(?:/\S*)?$")
# Version 1 pins full Git object IDs in this repository's SHA-1 format.
REVISION = re.compile(r"^[0-9a-f]{40}$")


class EvidenceError(Exception):
    """A refused document: one code, and the place it was found."""

    def __init__(self, code: str, detail: str) -> None:
        super().__init__(f"{code}: {detail}")
        self.code = code
        self.detail = detail


@dataclass(frozen=True)
class Evidence:
    """One recorded outcome for one case on one platform."""

    case: str
    outcome: str
    platform: str

    @property
    def is_native_pass(self) -> bool:
        """Whether this record is a native run, and so the only kind of pass."""
        return self.outcome == VERIFIED


def _unique_pairs(pairs: list[tuple[str, object]]) -> dict:
    seen: dict = {}
    for key, value in pairs:
        if key in seen:
            raise EvidenceError("duplicate-key", key)
        seen[key] = value
    return seen


def loads(text: str) -> object:
    """Parse JSON, refusing a repeated key that `json` would silently keep last."""
    try:
        return json.loads(text, object_pairs_hook=_unique_pairs)
    except (ValueError, RecursionError) as error:
        raise EvidenceError("unparseable", str(error)) from error


def load(path: Path) -> dict:
    document = loads(path.read_text(encoding="utf-8"))
    if not isinstance(document, dict):
        raise EvidenceError("wrong-type", f"{path.name} is not an object")
    return document


def _text(value: object, where: str, limit: int) -> str:
    """A bounded piece of untrusted text, or the code that refuses it."""
    if not isinstance(value, str):
        raise EvidenceError("wrong-type", f"{where} is not text")
    if CONTROL.search(value):
        raise EvidenceError("control-char", where)
    if len(value) > limit:
        raise EvidenceError("over-limit", f"{where} is {len(value)} characters")
    return value


def _revision(value: object, where: str) -> str:
    if not isinstance(value, str) or not REVISION.match(value):
        raise EvidenceError("bad-revision", where)
    return value


def _cases(cases: list[str]) -> tuple[str, ...]:
    """The case ids the caller means to cover, without a fixture to copy."""
    if not cases:
        raise EvidenceError("missing-cases", "no case ids were supplied")
    seen: set[str] = set()
    for case in cases:
        _text(case, "case", CASE_CHARS)
        if case in seen:
            raise EvidenceError("duplicate-case", case)
        seen.add(case)
    return tuple(cases)


def _limits(document: dict) -> dict:
    declared = document.get("limits")
    if not isinstance(declared, dict):
        raise EvidenceError("wrong-type", "limits is not an object")
    limits = dict(CAPS)
    for key, value in declared.items():
        if key not in CAPS:
            raise EvidenceError("unknown-field", f"limits.{key}")
        if not isinstance(value, int) or isinstance(value, bool):
            raise EvidenceError("wrong-type", f"limits.{key}")
        if value > CAPS[key]:
            raise EvidenceError("over-limit", f"limits.{key} widens the cap")
        limits[key] = value
    return limits


def _record_shape(record: object, where: str) -> dict:
    if not isinstance(record, dict):
        raise EvidenceError("wrong-type", f"{where} is not an object")
    unknown = sorted(set(record) - RECORD_KEYS)
    if unknown:
        raise EvidenceError("unknown-field", f"{where}.{unknown[0]}")
    for key in ("case", "outcome", "platform"):
        if key not in record:
            raise EvidenceError("missing-field", f"{where}.{key}")
    return record


def _link(record: dict, where: str, limit: int) -> str | None:
    """A capture link, if the record names one at all."""
    value = record.get("capture")
    if value is None:
        return None
    text = _text(value, f"{where}.capture", limit)
    if not text.strip():
        return None
    if LOCAL_PATH.search(text):
        raise EvidenceError("local-path", f"{where}.capture")
    if not LINK.match(text):
        raise EvidenceError("unsafe-link", f"{where}.capture")
    return text


def _proven(record: dict, where: str) -> None:
    """Every proof field is present and says something."""
    for field in PROOF:
        value = record.get(field)
        if not isinstance(value, str) or not value.strip():
            raise EvidenceError("missing-proof", f"{where}.{field}")


def validate(document: dict, cases: list[str]) -> list[Evidence]:
    """Refuse a document that reports anything as more than it is."""
    if not isinstance(document, dict):
        raise EvidenceError("wrong-type", "an evidence document is an object")
    supplied = _cases(list(cases))
    unknown = sorted(set(document) - DOCUMENT_KEYS)
    if unknown:
        raise EvidenceError("unknown-field", unknown[0])
    missing = sorted(DOCUMENT_KEYS - set(document))
    if missing:
        raise EvidenceError("missing-field", missing[0])
    if document["schema"] != SCHEMA:
        raise EvidenceError("unsupported-version", f"{document['schema']!r}")
    revision = _revision(document["revision"], "revision")
    limits = _limits(document)
    records = document["records"]
    if not isinstance(records, list):
        raise EvidenceError("wrong-type", "records is not a list")
    if len(records) > limits["records"]:
        raise EvidenceError("over-limit", f"{len(records)} records")
    rows: list[Evidence] = []
    recorded: set[tuple[str, str]] = set()
    captures: dict[str, str] = {}
    for index, raw in enumerate(records):
        where = f"records[{index}]"
        record = _record_shape(raw, where)
        case = _text(record["case"], f"{where}.case", CASE_CHARS)
        platform = _text(record["platform"], f"{where}.platform", CASE_CHARS)
        outcome = _text(record["outcome"], f"{where}.outcome", CASE_CHARS)
        if case not in supplied:
            raise EvidenceError("unknown-case", f"{where}.case")
        if platform not in PLATFORMS:
            raise EvidenceError("unknown-platform", f"{where}.platform")
        if outcome not in OUTCOMES:
            raise EvidenceError("unknown-outcome", f"{where}.outcome")
        if (case, platform) in recorded:
            raise EvidenceError("duplicate-result", f"{case} on {platform}")
        recorded.add((case, platform))
        for field in ("device", "input", "os"):
            if field in record:
                _text(record[field], f"{where}.{field}", limits["field_chars"])
        note = _text(record.get("note", ""), f"{where}.note", limits["note_chars"])
        if outcome in (SOURCE_ONLY, BLOCKED) and not note.strip():
            raise EvidenceError("missing-note", f"{where}.note: {case} on {platform}")
        link = _link(record, where, limits["capture_chars"])
        if outcome in NATIVE:
            _proven(record, where)
            used = _revision(record["build_revision"], f"{where}.build_revision")
            if used != revision:
                raise EvidenceError("stale-revision", f"{where}.build_revision")
            if link is not None and link in captures:
                raise EvidenceError(
                    "duplicate-capture", f"{where}.capture repeats {captures[link]}"
                )
            captures[link] = where
        rows.append(Evidence(case, outcome, platform))
    for case in supplied:
        for platform in PLATFORMS:
            if (case, platform) not in recorded:
                raise EvidenceError("missing-coverage", f"{case} on {platform}")
    return rows


def summary(rows: Iterable[Evidence]) -> dict[str, int]:
    """How many records of each kind, so a pass is counted apart from the rest."""
    counts = dict.fromkeys(OUTCOMES, 0)
    for row in rows:
        counts[row.outcome] += 1
    return counts


def _count(number: int, noun: str) -> str:
    """A count and its noun, so a report of one does not read as a crowd."""
    return f"{number} {noun}" if number == 1 else f"{number} {noun}s"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check agent-status evidence for each platform."
    )
    parser.add_argument("--evidence", type=Path, required=True)
    parser.add_argument(
        "--case",
        action="append",
        default=[],
        dest="cases",
        metavar="ID",
        help="an agent-status case id; repeat it for each case",
    )
    args = parser.parse_args(argv)
    try:
        rows = validate(load(args.evidence), args.cases)
    except (OSError, EvidenceError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    counts = summary(rows)
    print(
        f"{SCHEMA}: {_count(counts[VERIFIED] + counts[FAILED], 'native result')} "
        f"({counts[VERIFIED]} passed, {counts[FAILED]} failed), "
        f"{_count(len(rows), 'record')}, {_count(len(args.cases), 'case')}"
    )
    print(
        "  not a native result: "
        + ", ".join(
            f"{outcome} {counts[outcome]}"
            for outcome in OUTCOMES
            if outcome not in NATIVE
        )
    )
    for row in rows:
        print(f"  {row.case} on {row.platform}: {row.outcome}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
