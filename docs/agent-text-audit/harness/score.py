#!/usr/bin/env python3
# ABOUTME: Joins automated grades and blinded judge scores into the scorecard,
# ABOUTME: and applies the pre-registered prune rule to the condition medians.
"""Usage: score.py   (after run-all.sh, judge.py and audit.py)

Writes $EV/scorecard.json and prints a Markdown scorecard.
"""

from __future__ import annotations

import json
import os
import statistics
import sys
from pathlib import Path

EV = Path(os.environ.get("EV", "/Users/Shared/spaceport-ablation"))
MARGIN = 2.0  # pre-registered: the larger text must win by at least this much


def keep_larger(larger: list[float], smaller: list[float]) -> bool:
    return statistics.median(larger) >= statistics.median(smaller) + MARGIN


def main() -> int:
    judged = json.loads((EV / "judge" / "scores.json").read_text())
    audit = json.loads((EV / "audit.json").read_text())
    rows = []
    for line in (EV / "key.tsv").read_text().splitlines():
        run_id, task, condition, rep = line.split("\t")
        if rep == "pilot":
            continue
        grade = json.loads((EV / "grades" / f"{run_id}.json").read_text())
        judge = judged[run_id]
        leaked = bool(audit.get(run_id, {}).get("outside"))
        score = 0.0 if leaked else grade["automated"] + judge["judge"]
        rows.append({"run": run_id, "task": task, "condition": condition, "rep": rep,
                     "probes": grade["probes"], "gates": sum(grade["gates"].values()),
                     "judge": judge["judge"], "score": round(score, 2), "leak": leaked,
                     "opened": audit.get(run_id, {}).get("opened", []),
                     "skills": audit.get(run_id, {}).get("skills", [])})
    by = {c: [r["score"] for r in rows if r["condition"] == c] for c in "ABC"}
    keep_b = keep_larger(by["B"], by["C"])
    winner = "B" if keep_b else "C"
    keep_a = keep_larger(by["A"], by[winner])
    verdict = {"medians": {c: statistics.median(v) for c, v in by.items()},
               "step1_keep_B_over_C": keep_b, "step2_keep_A_over_" + winner: keep_a,
               "survivor": "A" if keep_a else winner}
    (EV / "scorecard.json").write_text(json.dumps({"rows": rows, "verdict": verdict}, indent=1))

    print("| Task | Cond | Rep | Probes /5 | Gates /2 | Judge /3 | Score /10 | Opened |")
    print("| --- | --- | --- | ---: | ---: | ---: | ---: | --- |")
    for r in sorted(rows, key=lambda r: (r["task"], r["condition"], r["rep"])):
        opened = ", ".join(r["opened"]) or "—"
        print(f"| {r['task']} | {r['condition']} | {r['rep']} | {r['probes']} | {r['gates']} | "
              f"{r['judge']} | {r['score']}{' (leak)' if r['leak'] else ''} | {opened} |")
    print()
    for c in "ABC":
        per_task = {t: statistics.median([r["score"] for r in rows if r["condition"] == c and r["task"] == t])
                    for t in ("T1", "T2")}
        print(f"- {c}: median {statistics.median(by[c])} (T1 {per_task['T1']}, T2 {per_task['T2']})")
    print(f"\n{json.dumps(verdict)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
