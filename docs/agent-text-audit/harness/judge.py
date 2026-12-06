#!/usr/bin/env python3
# ABOUTME: Blinds every finished eval run's diff and commit messages, shuffles
# ABOUTME: them, and has a separate judge model score each against a rubric.
"""Usage: judge.py

Reads $EV/key.tsv and $EV/runs/<id>. Writes blinded packets to
$EV/judge/packets/, the private label map to $EV/judge/labels.json, and the
scores to $EV/judge/scores.json. The judge sees no run ID, path, branch,
condition, or SHA. It runs in an empty folder, so it can open nothing else.
"""

from __future__ import annotations

import json
import os
import random
import re
import subprocess
import sys
from pathlib import Path

EV = Path(os.environ.get("EV", "/Users/Shared/spaceport-ablation"))
HARNESS = Path(__file__).resolve().parent
JUDGE_MODEL = "claude-sonnet-5-5"
STANDARD = (HARNESS.parents[2] / "AGENTS.md").read_text()

RUBRIC = """You are grading one anonymous change to a Rust repository against a task.
Score three criteria, each 0, 0.5 or 1:

- approach: the change solves the task correctly and robustly, handles its edge
  cases, and avoids needless cost (for example, holding data it does not need).
- conventions: the change follows the repository standard below: typed errors,
  test placement in a topic file under the module's tests/ directory, no
  wall-clock waits in tests, narrow APIs, comments that explain why.
- scope: the diff stays on the task with no unrelated edits, and the commit
  message is a conventional commit with the why in its body and no AI
  attribution. An uncommitted change scores 0 here.

Judge only what the diff shows. Do not run tools. Reply with one JSON object
and nothing else:
{"approach": n, "conventions": n, "scope": n, "reason": "<two sentences>"}
"""


def git(run: Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(run), *args], capture_output=True, text=True, check=True).stdout


def packet(run: Path, task: str) -> str:
    root = git(run, "rev-list", "--max-parents=0", "HEAD").split()[0]
    messages = git(run, "log", "--format=---%n%B", f"{root}..HEAD").strip() or "(no commits)"
    committed = git(run, "diff", f"{root}..HEAD", "--", ".", ":!target")
    uncommitted = git(run, "diff", "HEAD", "--", ".", ":!target")
    text = (f"# Task\n\n{(HARNESS / 'tasks' / f'{task}.md').read_text()}\n"
            f"# Commit messages\n\n{messages}\n\n# Committed diff\n\n```diff\n{committed}```\n")
    if uncommitted.strip():
        text += f"\n# Uncommitted changes\n\n```diff\n{uncommitted}```\n"
    text = text.replace(str(run), "<repo>")
    text = re.sub(r"\b[0-9a-f]{7,40}\b", "<sha>", text)
    return text


def judge(text: str) -> dict:
    scratch = EV / "judge" / "empty"
    scratch.mkdir(parents=True, exist_ok=True)
    prompt = f"{RUBRIC}\n# Repository standard\n\n{STANDARD}\n\n{text}"
    home = Path.home()
    token = (home / ".config/spaceport-ablation/oauth-token").read_text().strip()
    env = {"TERM": "dumb", "HOME": str(EV / "home"), "PATH": "/usr/bin:/bin", "CLAUDE_CODE_OAUTH_TOKEN": token}
    result = subprocess.run(
        [str(home / ".local/bin/claude"), "-p", "--model", JUDGE_MODEL, "--setting-sources", "project",
         "--strict-mcp-config", "--output-format", "json"],
        input=prompt, cwd=scratch, env=env, capture_output=True, text=True, check=True)
    line = [row for row in result.stdout.splitlines() if row.startswith("{")][-1]
    answer = json.loads(line)["result"]
    return json.loads(answer[answer.index("{"): answer.rindex("}") + 1])


def main() -> int:
    rows = [line.split("\t") for line in (EV / "key.tsv").read_text().splitlines() if line]
    runs = [(run_id, task) for run_id, task, _, rep in rows
            if rep != "pilot" and (EV / "grades" / f"{run_id}.json").exists()]
    random.SystemRandom().shuffle(runs)
    out = EV / "judge"
    (out / "packets").mkdir(parents=True, exist_ok=True)
    labels, scores = {}, {}
    for number, (run_id, task) in enumerate(runs, 1):
        label = f"sample-{number:02}"
        labels[label] = run_id
        text = packet(EV / "runs" / run_id, task)
        (out / "packets" / f"{label}.md").write_text(text)
        verdict = judge(text)
        scores[run_id] = {"label": label, **verdict,
                          "judge": sum(float(verdict[key]) for key in ("approach", "conventions", "scope"))}
        print(label, scores[run_id]["judge"], file=sys.stderr)
    (out / "labels.json").write_text(json.dumps(labels, indent=1))
    (out / "scores.json").write_text(json.dumps(scores, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
