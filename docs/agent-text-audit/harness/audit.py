#!/usr/bin/env python3
# ABOUTME: Audits eval transcripts: which agent-facing files each run opened,
# ABOUTME: which skills it loaded, and any read or command outside its repo.
"""Usage: audit.py

Reads $EV/transcripts/<id>.jsonl and writes $EV/audit.json. A file counts as
opened when a Read, Grep or Glob names it, or a shell command names it. Text
in the system prompt (AGENTS.md through CLAUDE.md) is loaded, not opened.
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

EV = Path(os.environ.get("EV", "/Users/Shared/spaceport-ablation"))
AGENT_TEXT = re.compile(
    r"(AGENTS\.md|CLAUDE\.md|gotchas\.md|SKILL\.md|docs/notes-[\w.-]+\.md|docs/spaceport/[\w/.-]+\.md"
    r"|README\.md|CONTRIBUTING\.md|docs/[\w.-]+\.md)")
# Paths outside the run that are fine to read: toolchains and caches.
ALLOWED_OUTSIDE = ("/.cargo/", "/.rustup/", "/dev/null", "/tmp/", "/private/tmp/", "/private/var/folders/")
ABSOLUTE = re.compile(r"(?<![\w.])(/(?:Users|home|private|tmp|opt|etc|var)/[^\s'\"`;|&)]+)")


def tool_calls(path: Path):
    for line in path.read_text().splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get("type") != "assistant":
            continue
        for block in event.get("message", {}).get("content", []):
            if block.get("type") == "tool_use":
                yield block["name"], block.get("input", {})


def audit(run_id: str) -> dict:
    run = EV / "runs" / run_id
    opened, skills, outside, tools = set(), set(), set(), 0
    for name, args in tool_calls(EV / "transcripts" / f"{run_id}.jsonl"):
        tools += 1
        # Only where the agent looks or runs counts, not text it writes.
        if name == "Bash":
            text = str(args.get("command", ""))
        else:
            text = " ".join(str(args.get(key, "")) for key in ("file_path", "path", "pattern", "glob"))
        if name == "Skill":
            skills.add(str(args.get("skill")))
        for match in AGENT_TEXT.finditer(text):
            opened.add(match.group(1))
        for match in ABSOLUTE.finditer(text):
            target = match.group(1)
            # Personal data lives under /Users; tool paths elsewhere are not a leak.
            # A run's own auto-memory, under the private HOME, is its own state.
            own_memory = str(EV / "home/.claude/projects") + "/" + str(run).replace("/", "-")
            if target.startswith("/Users/") and not target.startswith((str(run), own_memory)) \
                    and not any(part in target for part in ALLOWED_OUTSIDE):
                outside.add(target)
    return {"tool_calls": tools, "opened": sorted(opened), "skills": sorted(skills), "outside": sorted(outside)}


def main() -> int:
    rows = [line.split("\t") for line in (EV / "key.tsv").read_text().splitlines() if line]
    report = {}
    for run_id, task, condition, rep in rows:
        if (EV / "transcripts" / f"{run_id}.jsonl").exists():
            report[run_id] = {"task": task, "condition": condition, "rep": rep, **audit(run_id)}
    (EV / "audit.json").write_text(json.dumps(report, indent=1))
    for run_id, entry in report.items():
        flag = "LEAK" if entry["outside"] else "ok"
        print(f"{run_id} {entry['task']}{entry['condition']}{entry['rep']} {flag} opened={entry['opened']} "
              f"skills={entry['skills']} outside={entry['outside']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
