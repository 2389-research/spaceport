#!/usr/bin/env python3
# ABOUTME: Writes Doctor Biz's decisions on open questions into behavior-spec.csv rows.
# ABOUTME: Records each decision, and the decided target behavior for rows that must change.
"""Apply decisions.tsv and decided-targets.jsonl to behavior-spec.csv.

  apply_decisions.py DATE

Run it after exporting the decisions page to decisions.tsv and writing a target
for every row whose decision changes code or docs. For each decided row:
  - open_questions becomes "Decided DATE: <decision>. <note>".
  - A row with a target gets "Decided target (DATE, not built yet): <target>"
    appended to expected_behavior, and a changing row has defects set to the
    decided change. A Verified row whose code must change returns to Spec'd,
    since its tests prove the old behavior; docs-only changes keep their status.
Rows already carrying this DATE's marker are skipped, so a rerun changes nothing.
"""

import csv
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import spec_csv  # noqa: E402

HERE = Path(__file__).parent
CHANGES = {"Change code", "Change docs", "Do the recommendation", "Defer"}


def load_decisions():
    with (HERE / "decisions.tsv").open(encoding="utf-8") as handle:
        return {row["id"]: row for row in csv.DictReader(handle, delimiter="\t")}


def load_targets():
    lines = (HERE / "decided-targets.jsonl").read_text(encoding="utf-8").splitlines()
    return {record["id"]: record for record in map(json.loads, filter(str.strip, lines))}


def main(argv):
    if len(argv) != 2:
        sys.exit(__doc__)
    date = argv[1]
    decisions, targets = load_decisions(), load_targets()
    missing = sorted(i for i, d in decisions.items() if d["decision"] in CHANGES and i not in targets)
    if missing:
        sys.exit(f"decided changes without a target in decided-targets.jsonl: {', '.join(missing)}")
    rows = {row["id"]: row for row in spec_csv.load()}
    unknown = sorted(set(decisions) - set(rows))
    if unknown:
        sys.exit(f"decisions name rows the CSV lacks: {', '.join(unknown)}")
    counts = {"decided": 0, "targeted": 0, "demoted": 0, "skipped": 0}
    marker = f"Decided {date}:"
    for row_id, decision in decisions.items():
        row = rows[row_id]
        if row["open_questions"].startswith(marker):
            counts["skipped"] += 1
            continue
        row["open_questions"] = f"{marker} {decision['decision']}. {decision['notes']}"
        counts["decided"] += 1
        target = targets.get(row_id)
        if target is None:
            continue
        row["expected_behavior"] += f"\nDecided target ({date}, not built yet): {target['target']}"
        if decision["decision"] in CHANGES:
            row["defects"] = "; ".join(filter(None, [row["defects"], f"decided change ({date}, package {target['package']})"]))
        if row["status"] == "Verified" and decision["decision"] == "Change code":
            row["status"] = "Spec'd"
            counts["demoted"] += 1
        counts["targeted"] += 1
    spec_csv.save(list(rows.values()))
    print(counts)


if __name__ == "__main__":
    main(sys.argv)
