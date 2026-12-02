#!/usr/bin/env python3
# ABOUTME: Applies a claim-to-test re-map to behavior-spec.csv rows, checked against recorded runs.
# ABOUTME: A row becomes Verified only when every claim has a test that ran and passed.
"""Apply claim-level re-map results to behavior-spec.csv.

  remap_results.py LABEL REMAP.jsonl... --runs JUNIT_XML... [--dry-run]

Each REMAP line is {"id", "claims": [{"claim", "tests": [...]}], "note"}.
A test reference counts when its function name (the last `::` segment before
any space or parenthesis) names a test that passed in one of the runs.
Rules, applied to rows whose status is Spec'd:
  - Every claim has a counted test: status becomes Verified.
  - Otherwise the row stays Spec'd, and evidence lists the uncovered claims.
Rows with other statuses are only annotated.
"""

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import spec_csv  # noqa: E402
import suite_results  # noqa: E402


def function_of(reference):
    """`crate::bin/x module::tests::fn (file:line)` -> `fn`."""
    text = reference.split("(", 1)[0].strip()
    path = text.split()[-1] if text.split() else ""
    return path.rsplit("::", 1)[-1]


def passed_functions(junit_paths):
    passed, failed = set(), set()
    for path in junit_paths:
        for (_, name), ok in suite_results.load_junit(path).items():
            (passed if ok else failed).add(name.rsplit("::", 1)[-1])
    return passed - failed


def main(argv):
    if "--runs" not in argv or len(argv) < 4:
        sys.exit(__doc__)
    split = argv.index("--runs")
    label, remaps = argv[1], argv[2:split]
    dry_run = "--dry-run" in argv
    runs = [arg for arg in argv[split + 1:] if arg != "--dry-run"]
    passed = passed_functions(runs)
    rows = {row["id"]: row for row in spec_csv.load()}
    tally = {"verified": 0, "partial": 0, "missing_row": 0, "claims": 0, "covered": 0}
    for path in remaps:
        for line in Path(path).read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            record = json.loads(line)
            row = rows.get(record["id"])
            if row is None:
                tally["missing_row"] += 1
                continue
            uncovered = []
            for claim in record.get("claims", []):
                tally["claims"] += 1
                if any(function_of(test) in passed for test in claim.get("tests", [])):
                    tally["covered"] += 1
                else:
                    uncovered.append(claim["claim"])
            total = len(record.get("claims", []))
            note = f"[{label}] {total - len(uncovered)}/{total} claims asserted by tests that ran and passed"
            if uncovered:
                note += "; untested: " + " | ".join(uncovered)
            if record.get("note"):
                note += f"; note: {record['note']}"
            row["evidence"] = f"{row['evidence']}\n{note}"
            if row["status"] == "Spec'd" and total and not uncovered:
                row["status"] = "Verified"
                tally["verified"] += 1
            elif row["status"] == "Spec'd":
                tally["partial"] += 1
    print(tally)
    if not dry_run:
        spec_csv.save(list(rows.values()))


if __name__ == "__main__":
    main(sys.argv)
