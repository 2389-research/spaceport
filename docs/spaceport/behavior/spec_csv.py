#!/usr/bin/env python3
# ABOUTME: Maintains behavior-spec.csv, the single canonical behavior spec for the desktop app.
# ABOUTME: Merges cataloged rows, updates row status in place, and prints a status summary.
"""Maintain docs/spaceport/behavior/behavior-spec.csv.

Use this tool instead of editing the CSV by hand, so that the column order and
status values stay valid.

  spec_csv.py merge ROWS.jsonl...   Add rows from JSON Lines; existing IDs keep
                                    their status, defects and evidence.
  spec_csv.py set ID FIELD=VALUE... Update fields of one row in place.
  spec_csv.py note ID STATUS TEXT   Set a row's status and append TEXT to evidence.
  spec_csv.py summary               Count rows by area and status.
  spec_csv.py check                 Validate columns, IDs and status values.
"""

import csv
import json
import sys
from collections import Counter
from pathlib import Path

CSV_PATH = Path(__file__).with_name("behavior-spec.csv")
COLUMNS = [
    "id", "area", "feature", "user_story", "expected_behavior", "source",
    "test_method", "status", "defects", "defect_type", "open_questions",
    "evidence", "acceptance_refs",
]
STATUSES = {"Spec'd", "Tested-Pass", "Tested-Fail", "Fixed", "Verified", "Blocked"}
METHODS = {"e2e-cli", "live", "gpui-headless", "unit", "native-gui", "static"}
# Fields the loop owns; a re-merge of catalog rows must not reset them.
LOOP_FIELDS = ("status", "defects", "defect_type", "evidence")


def load():
    if not CSV_PATH.exists():
        return []
    with CSV_PATH.open(newline="", encoding="utf-8") as handle:
        return list(csv.DictReader(handle))


def save(rows):
    rows.sort(key=lambda row: row["id"])
    with CSV_PATH.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=COLUMNS, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def from_catalog(record):
    """Convert one catalog JSON object into a CSV row."""
    row = {column: "" for column in COLUMNS}
    for column in COLUMNS:
        value = record.get(column, "")
        row[column] = "; ".join(value) if isinstance(value, list) else str(value)
    row["status"] = "Spec'd"
    defects = record.get("suspected_defects") or ""
    if isinstance(defects, list):
        defects = "; ".join(defects)
    if defects:
        row["defects"] = f"suspected (unverified): {defects}"
    tests = record.get("existing_tests") or ""
    if isinstance(tests, list):
        tests = "; ".join(tests)
    if tests and tests != "none":
        row["evidence"] = f"existing tests: {tests}"
    return row


def merge(paths):
    rows = {row["id"]: row for row in load()}
    added = 0
    for path in paths:
        for number, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
            if not line.strip():
                continue
            try:
                record = json.loads(line)
            except json.JSONDecodeError as error:
                sys.exit(f"{path}:{number}: invalid JSON: {error}")
            row = from_catalog(record)
            if not row["id"]:
                sys.exit(f"{path}:{number}: row has no id")
            if row["id"] in rows:
                for field in LOOP_FIELDS:
                    row[field] = rows[row["id"]][field]
            else:
                added += 1
            rows[row["id"]] = row
    save(list(rows.values()))
    print(f"merged; {added} new rows, {len(rows)} total")


def set_fields(row_id, assignments):
    rows = load()
    matches = [row for row in rows if row["id"] == row_id]
    if not matches:
        sys.exit(f"no row with id {row_id}")
    for assignment in assignments:
        field, separator, value = assignment.partition("=")
        if not separator or field not in COLUMNS:
            sys.exit(f"bad assignment {assignment!r}; use FIELD=VALUE with FIELD in {COLUMNS}")
        if field == "status" and value not in STATUSES:
            sys.exit(f"bad status {value!r}; use one of {sorted(STATUSES)}")
        matches[0][field] = value
    save(rows)


def note(row_id, status, text):
    rows = load()
    matches = [row for row in rows if row["id"] == row_id]
    if not matches:
        sys.exit(f"no row with id {row_id}")
    if status not in STATUSES:
        sys.exit(f"bad status {status!r}; use one of {sorted(STATUSES)}")
    matches[0]["status"] = status
    matches[0]["evidence"] = "\n".join(filter(None, [matches[0]["evidence"], text]))
    save(rows)


def summary():
    rows = load()
    print(f"{len(rows)} rows")
    print("by status:", dict(Counter(row["status"] for row in rows)))
    by_area = Counter((row["area"], row["status"]) for row in rows)
    for (area, status), count in sorted(by_area.items()):
        print(f"  {area} / {status}: {count}")


def check():
    rows = load()
    problems = []
    seen = set()
    for row in rows:
        if row["id"] in seen:
            problems.append(f"duplicate id {row['id']}")
        seen.add(row["id"])
        if row["status"] not in STATUSES:
            problems.append(f"{row['id']}: bad status {row['status']!r}")
        if row["test_method"] not in METHODS:
            problems.append(f"{row['id']}: bad test_method {row['test_method']!r}")
        for column in ("area", "feature", "user_story", "expected_behavior", "source"):
            if not row[column].strip():
                problems.append(f"{row['id']}: empty {column}")
    print("\n".join(problems) or f"ok: {len(rows)} rows")
    sys.exit(1 if problems else 0)


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    command, args = argv[1], argv[2:]
    if command == "merge" and args:
        merge(args)
    elif command == "set" and len(args) >= 2:
        set_fields(args[0], args[1:])
    elif command == "note" and len(args) == 3:
        note(*args)
    elif command == "summary":
        summary()
    elif command == "check":
        check()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
