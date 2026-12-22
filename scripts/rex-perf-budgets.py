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
    cells = {cell["path"]: cell for cell in baselines["cells"]}
    out: list[tuple[str, float]] = []
    for name, variable in baselines["budgets"]["variables"].items():
        cell = cells.get(name) or next(
            (cell for path, cell in cells.items() if path.startswith(f"{name} ")), None
        )
        if cell is None:
            raise SystemExit(f"rex-p1-perf-baselines.json names no cell for {name!r}")
        out.append((variable, round(cell["p95"] * MULTIPLIER, 1)))
    return out


def main() -> int:
    baselines = json.loads(BASELINES.read_text())
    for variable, budget in budgets(baselines):
        print(f'export {variable}="${{{variable}:-{budget}}}"')
    return 0


if __name__ == "__main__":
    sys.exit(main())
