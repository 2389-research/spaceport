#!/usr/bin/env python3
"""Print the shell exports that give `just check-rex-perf` its default budgets.

Each cell's default is the recorded p95 from
docs/spaceport/evidence/rex-p1-perf-baselines.json times 1.5. An explicit
SPACEPORT_REX_PERF_* variable in the environment wins over the default, so a
caller can compare against its own number — the acceptance run for a slowed cell
does exactly that. The output is a shell fragment the recipe evals.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINES = ROOT / "docs" / "spaceport" / "evidence" / "rex-p1-perf-baselines.json"
# The headroom over the recorded p95: the three quiet runs moved p95 by 6-30%
# (evidence/rex-p1-perf-baselines.md, "Calibration"), so a cell at its recorded
# number passes and a real slowdown fails.
MULTIPLIER = 1.5


def budgets(baselines: dict) -> list[tuple[str, float]]:
    variables = baselines["budgets"]["variables"]
    out: list[tuple[str, float]] = []
    for cell in baselines["cells"]:
        path = cell["path"]
        name = path if path in variables else next(
            (name for name in variables if path.startswith(f"{name} ")), None
        )
        if name is None:
            raise SystemExit(
                f"rex-p1-perf-baselines.json cell {path!r} has no SPACEPORT_REX_PERF_* variable"
            )
        out.append((variables[name], round(cell["p95"] * MULTIPLIER, 1)))
    unused = sorted(set(variables) - {name for name in variables if any(
        cell["path"] == name or cell["path"].startswith(f"{name} ")
        for cell in baselines["cells"]
    )})
    if unused:
        raise SystemExit(
            f"rex-p1-perf-baselines.json names variables with no cell: {', '.join(unused)}"
        )
    return out


def main() -> int:
    baselines = json.loads(BASELINES.read_text())
    for variable, budget in budgets(baselines):
        print(f'export {variable}="${{{variable}:-{budget}}}"')
    return 0


if __name__ == "__main__":
    sys.exit(main())
