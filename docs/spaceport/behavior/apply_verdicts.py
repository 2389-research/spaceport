#!/usr/bin/env python3
# ABOUTME: Applies test-step verdicts (pass, fail, blocked, spec-wrong) to behavior-spec.csv rows.
# ABOUTME: Used after an agent writes or finds tests for rows that had none.
"""Apply test-step verdicts to behavior-spec.csv.

  apply_verdicts.py LABEL VERDICTS.jsonl... [--partial ID,ID...]

Each line is {"id", "verdict", "tests", "evidence", "defect", "defect_type",
"corrected_behavior"}. Verdicts map to statuses:
  pass       -> Verified (a test written or found for this row passed)
  fail       -> Tested-Fail, with the defect recorded
  blocked    -> Blocked
  spec-wrong -> Spec'd, with expected_behavior replaced by the correction
`--partial` keeps the listed pass rows at Spec'd; use it when a test covers
only part of a row's claims.
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import spec_csv  # noqa: E402

STATUS = {"pass": "Verified", "fail": "Tested-Fail", "blocked": "Blocked", "spec-wrong": "Spec'd"}


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    label, args = argv[1], argv[2:]
    partial = set()
    if "--partial" in args:
        index = args.index("--partial")
        partial = set(args[index + 1].split(","))
        args = args[:index] + args[index + 2:]
    rows = {row["id"]: row for row in spec_csv.load()}
    counts = {}
    for path in args:
        for line in Path(path).read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            verdict = json.loads(line)
            row = rows.get(verdict["id"])
            if row is None:
                sys.exit(f"{path}: unknown row {verdict['id']}")
            kind = verdict["verdict"]
            if kind not in STATUS:
                sys.exit(f"{path}: {verdict['id']} has unknown verdict {kind!r}")
            tests = verdict.get("tests") or []
            note = f"[{label}] {kind}: {verdict.get('evidence', '')}"
            if tests:
                note += f"; tests: {', '.join(tests)}"
            status = STATUS[kind]
            if kind == "pass" and verdict["id"] in partial:
                status = "Spec'd"
                note += "; partial: covers only part of the row's claims"
            if kind == "fail":
                row["defects"] = verdict.get("defect", "")
                row["defect_type"] = verdict.get("defect_type", "")
            if kind == "spec-wrong" and verdict.get("corrected_behavior"):
                row["expected_behavior"] = verdict["corrected_behavior"]
            row["status"] = status
            row["evidence"] = "\n".join(filter(None, [row["evidence"], note]))
            counts[status] = counts.get(status, 0) + 1
    spec_csv.save(list(rows.values()))
    print(counts)


if __name__ == "__main__":
    main(sys.argv)
