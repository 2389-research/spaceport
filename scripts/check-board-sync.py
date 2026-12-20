#!/usr/bin/env python3
"""Fail when GitHub's issues and the spaceport-crew board disagree (g1414).

The board is the kanban of record and GitHub is its mirror, and nothing failed
when the two drifted: on 2026-12-19 thirty open issues had no card at all. This
is the gate for that, as a check rather than another sweep.

Three findings, kept apart because two of them are somebody's decision:

  uncarded      an open issue has no card (key `g<number>`) - a failure; the
                card is added in `backlog` when asked with `--create`
  done-open     a `done` card points at a still-open issue - a failure
  open-closed   a card that is not `done` points at a closed issue - reported,
                never closed here: the owner or a person decides

No network in the unit suite: the issue list and the board's `tasks` collection
are files (`--issues`, `--board`). With neither given, the live lists are read:
`gh issue list --state all` and `$ARTIFACT_HOST_URL/api/v1/artifacts/
spaceport-crew/data/tasks`.

Exit: 0 clean or reported-only, 1 a failure (uncarded or done-open), 2 unreadable
input.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from datetime import datetime, timezone

REPO = "2389-research/spaceport"
SLUG = "spaceport-crew"
# A card is keyed `g<issue number>`; anything else on the board names no issue.
CARD_PREFIX = "g"
# The envelope keys a board record never carries: a GET response piped back
# into a PUT wraps a record in them (scripts/board-guard.py).
ENVELOPE = {"commit_revision", "revision", "value"}
# How long the live reads may take before the gate gives up.
TIMEOUT_SECONDS = 30
# A new card starts unclaimed, in the backlog, at the board's default priority.
NEW_CARD_PRIORITY = 2
# The board's own `created_by` for a card made by this check.
CREATED_BY = "clintecker@github:check-board-sync"


@dataclass
class Finding:
    """What one drift means, in the words a person reads."""

    uncarded: list[int] = field(default_factory=list)
    done_open: list[int] = field(default_factory=list)
    open_closed: list[int] = field(default_factory=list)

    def failures(self) -> bool:
        """Whether the check fails: an uncarded issue or a done card on an open issue."""
        return bool(self.uncarded or self.done_open)

    def lines(self) -> list[str]:
        """The findings, one per line, in their three groups."""
        out: list[str] = []
        if self.uncarded:
            out.append(f"uncarded: {len(self.uncarded)} open issue(s) have no card on {SLUG}:")
            out += [f"  g{number}" for number in self.uncarded]
            out.append("  add them with --create, or card each by hand")
        if self.done_open:
            out.append(f"done-open: {len(self.done_open)} done card(s) point at an open issue:")
            out += [f"  g{number}" for number in self.done_open]
            out.append("  reopen the card, or close the issue: a person decides")
        if self.open_closed:
            out.append(f"open-closed: {len(self.open_closed)} card(s) point at a closed issue:")
            out += [f"  g{number}" for number in self.open_closed]
            out.append("  reported only - move the card or leave it: the owner decides")
        return out


def read_issues(path: str | None) -> list[dict]:
    """The issue list: a file of `{number, state}` records, or `gh issue list --state all`."""
    if path is not None:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    else:
        result = subprocess.run(
            ["gh", "issue", "list", "-R", REPO, "--state", "all", "--limit", "5000",
             "--json", "number,title,state"],
            capture_output=True, text=True, check=True, timeout=TIMEOUT_SECONDS,
        )
        data = json.loads(result.stdout)
    if not isinstance(data, list):
        raise ValueError("the issue list is not a JSON array")
    issues: list[dict] = []
    for issue in data:
        if not isinstance(issue, dict) or not isinstance(issue.get("number"), int) or issue.get("state") not in ("OPEN", "CLOSED"):
            raise ValueError(f"the issue list holds a record without an integer number and an OPEN or CLOSED state: {issue!r}")
        issues.append(issue)
    return issues


def read_tasks(path: str | None) -> dict[str, dict]:
    """The board's `tasks` collection, by card key: a file, or the live collection."""
    if path is not None:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    else:
        host = os.environ.get("ARTIFACT_HOST_URL", "").rstrip("/")
        if not host:
            raise ValueError("$ARTIFACT_HOST_URL is not set")
        url = f"{host}/api/v1/artifacts/{SLUG}/data/tasks"
        with urllib.request.urlopen(urllib.request.Request(url, headers={"accept": "application/json"}), timeout=TIMEOUT_SECONDS) as answer:
            data = json.load(answer)
    items = data.get("items") if isinstance(data, dict) else None
    if not isinstance(items, list):
        raise ValueError("the board's tasks collection has no items")
    return {item["key"]: item.get("value", {}) for item in items if isinstance(item, dict) and "key" in item}


def card_for(number: int, tasks: dict[str, dict]) -> dict | None:
    """The card that carries `number`: the `g<number>` key, or a card whose body
    links the issue. Older rows (jst1, q9dd, zfkr) predate the key convention and
    still hold their issue; matching them stops a sync from carding them twice."""
    card = tasks.get(f"{CARD_PREFIX}{number}")
    if card is not None:
        return card
    link = re.compile(rf"{re.escape(f'https://github.com/{REPO}/issues/{number}')}(?!\d)")
    for value in tasks.values():
        body = value.get("body") if isinstance(value, dict) else None
        if isinstance(body, str) and link.search(body):
            return value
    return None


def drift(issues: list[dict], tasks: dict[str, dict]) -> Finding:
    """The three drifts between the issue list and the board's tasks."""
    finding = Finding()
    for issue in sorted(issues, key=lambda issue: issue["number"]):
        number = issue["number"]
        card = card_for(number, tasks)
        if card is None:
            if issue["state"] == "OPEN":
                finding.uncarded.append(number)
            continue
        status = card.get("status")
        if issue["state"] == "OPEN" and status == "done":
            finding.done_open.append(number)
        if issue["state"] == "CLOSED" and status != "done":
            finding.open_closed.append(number)
    # A card that names an issue the list does not hold at all is not drift: the
    # list is every issue, so only the three shapes above are compared.
    return finding


def new_cards(issues: list[dict], numbers: list[int]) -> dict[str, dict]:
    """The bare records for the uncarded issues, keyed `g<number>` (g1414)."""
    by_number = {issue["number"]: issue for issue in issues}
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    records: dict[str, dict] = {}
    for number in numbers:
        title = by_number[number].get("title") or f"issue {number}"
        record = {
            "blocks": [],
            "body": f"GitHub: https://github.com/{REPO}/issues/{number}\n\n{title}",
            "created_at": stamp,
            "created_by": CREATED_BY,
            "labels": [],
            "owner": "",
            "priority": NEW_CARD_PRIORITY,
            "status": "backlog",
            "title": title,
            "updated_at": stamp,
        }
        if ENVELOPE & set(record):
            raise ValueError("a board record never carries an envelope")
        records[f"{CARD_PREFIX}{number}"] = record
    return records


def create(records: dict[str, dict]) -> list[str]:
    """Puts each bare record on the board as its own card, and names the keys it made."""
    host = os.environ.get("ARTIFACT_HOST_URL", "").rstrip("/")
    if not host:
        raise ValueError("$ARTIFACT_HOST_URL is not set")
    made: list[str] = []
    for key, record in records.items():
        if ENVELOPE & set(record):
            raise ValueError(f"a board record never carries an envelope: {key}")
        url = f"{host}/api/v1/artifacts/{SLUG}/data/tasks/{key}"
        request = urllib.request.Request(
            url, data=json.dumps(record).encode(), method="PUT",
            headers={"content-type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS) as answer:
            answer.read()
        made.append(key)
    return made


def main(argv: list[str]) -> int:
    """Reads both sides, prints the findings, and returns the exit code."""
    parser = argparse.ArgumentParser(description="Fail when GitHub issues and the spaceport-crew board drift apart.")
    parser.add_argument("--issues", help="a file of {number, state} records; by default, gh issue list --state all")
    parser.add_argument("--board", help="a file of the tasks collection; by default, the live collection")
    parser.add_argument("--create", action="store_true", help="add the missing cards in backlog")
    args = parser.parse_args(argv)
    try:
        issues = read_issues(args.issues)
        tasks = read_tasks(args.board)
    except (OSError, ValueError, json.JSONDecodeError, urllib.error.URLError, subprocess.CalledProcessError) as error:
        print(f"check-board-sync: {error}", file=sys.stderr)
        return 2
    finding = drift(issues, tasks)
    for line in finding.lines():
        print(line)
    if args.create and finding.uncarded:
        records = new_cards(issues, finding.uncarded)
        try:
            made = create(records)
        except (OSError, ValueError, urllib.error.URLError) as error:
            print(f"check-board-sync: stopped while creating cards: {error}", file=sys.stderr)
            return 2
        print(f"created {len(made)} card(s) in backlog: {', '.join(sorted(made))}")
    return 1 if finding.failures() else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
