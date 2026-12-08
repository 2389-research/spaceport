#!/usr/bin/env python3
"""Report upstream sheprd's commits since the last census, worst impact first.

Spaceport is a fork of sheprd-labs/sheprd, so every upstream commit that
touches a path we still have is a port candidate. This script follows the
method of docs/investigations/upstream-snatch-triage-2026-11-30.md without
re-deciding anything: the subject prefix sorts a commit into bug-shaped
(`fix`, `perf`), feature (`feat`), or skipped (everything else, an unprefixed
subject included). A commit is in scope when at least one of its paths,
renamed `sheprd-` to `spaceport-`, exists in this tree. The mapping leaves
`docs/`, `mobile/`, `scripts/` and `.github/` alone, since those did not take
the crate rename. A path exists when the file does, or — because upstream may
add a file to a crate we still have — when its crate root does.

A merge commit's diff is read against its first parent, since `git diff-tree`
prints nothing for a merge; that is the mechanisms document's method note.

The count of those paths is the port-cost proxy, and a bug fix is listed by
impact first, cost second: the subject's own words score the damage, so a
crash, panic or data loss leads a wrong or missing thing, which leads any
other fix, and a crash spanning four files outranks a one-file test-gate fix.
Cost breaks the tie. Items sharing their first path of ours render as one line
with a count, since that path is the batch they would form, and a clusters
table after the listing tallies the in-scope fixes per crate or area. That
ranking is the whole point of the tool, so treat its output as a queue, not a
verdict: the triage's WANT/HAVE/DIVERGED/SKIP decision for each area still has
to be made by reading the patch.

Read-only. `git fetch` belongs to the recipe (`just upstream-census`), because
a reporter that fetches cannot be run over a ref someone else prepared; this
script only reads. It needs the `upstream` remote fetched blob-free, and its
state file (docs/investigations/upstream-census-state.json) holds the last
reviewed sha, which `--write-state` advances once the report is written.

    python3 scripts/upstream-census.py --dry-run
    python3 scripts/upstream-census.py --since <sha> --max 20
    python3 scripts/upstream-census.py --out /tmp/census.md
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STATE = ROOT / "docs" / "investigations" / "upstream-census-state.json"

# Fetch-only: the fork never pushes to upstream, and `no-push` fails loudly
# if anything tries.
ADD_UPSTREAM = (
    "git remote add upstream https://github.com/sheprd-labs/sheprd.git"
    " && git remote set-url --push upstream no-push"
)
FETCH_UPSTREAM = "git fetch --filter=blob:none --no-tags upstream main"

# Directories that did not take the `sheprd-` to `spaceport-` rename.
UNTOUCHED = ("docs/", "mobile/", "scripts/", ".github/")

BUG_PREFIXES = ("fix", "perf")
FEATURE_PREFIXES = ("feat",)
PREFIX = re.compile(r"^([a-z]+)(\([^)]*\))?!?:")
RENAME = ("sheprd-", "spaceport-")

# Impact is read from the subject alone. Matching from the start of a word
# keeps `trace` out of `race`, `change` out of `hang`, `almost` out of `lost`.
WORST = re.compile(
    r"\b(crash|segfault|panic|deadlock|hang|freeze|data loss|lost|truncat|corrupt|leak)"
)
BAD = re.compile(r"\b(race|wrong|missing|drop|never|stale|perf|slow)")

DEFAULT_MAX = 40
# A collapsed line names this many shas, then counts the rest.
GROUP_SHAS = 3
# How much of a subject a collapsed line keeps.
GROUP_SUBJECT = 56
# Areas the clusters table lists before it withholds the tail.
CLUSTER_MAX = 12


class GitError(Exception):
    """A read-only git command failed."""


@dataclass(frozen=True)
class Commit:
    """One upstream commit: its sha, subject, touched upstream paths, and whether it merged."""

    sha: str
    subject: str
    paths: tuple[str, ...]
    merged: bool = False


@dataclass(frozen=True)
class Item:
    """A commit with its verdict and the paths of ours it would touch."""

    commit: Commit
    kind: str
    port: tuple[str, ...]


def map_path(path: str) -> str:
    """Our path for an upstream one."""
    if path.startswith(UNTOUCHED):
        return path
    return path.replace(*RENAME)


def in_tree(root: Path, path: str) -> bool:
    """Whether a mapped path is in our tree: the file, or its crate root."""
    if (root / path).is_file():
        return True
    parts = path.split("/")
    return parts[0] == "crates" and len(parts) > 1 and (root / "crates" / parts[1]).is_dir()


def port_paths(paths: tuple[str, ...], root: Path) -> tuple[str, ...]:
    """The paths of ours a commit would touch, in path order."""
    return tuple(ours for ours in (map_path(path) for path in paths) if in_tree(root, ours))


def kind_of(subject: str) -> str:
    """`bug`, `feature`, or `skipped`, from the subject prefix alone."""
    match = PREFIX.match(subject)
    if match is None:
        return "skipped"
    if match.group(1) in BUG_PREFIXES:
        return "bug"
    if match.group(1) in FEATURE_PREFIXES:
        return "feature"
    return "skipped"


def impact(subject: str) -> int:
    """How much damage a bug's subject names: 3 worst, 2 real, 1 the rest."""
    text = subject.lower()
    if WORST.search(text):
        return 3
    if BAD.search(text):
        return 2
    return 1


def why_skipped(subject: str) -> str:
    """The group a skipped commit is counted under: its prefix, or none."""
    match = PREFIX.match(subject)
    return match.group(1) if match else "no conventional prefix"


def survey(commits: list[Commit], root: Path) -> list[Item]:
    """Verdict and our paths for each commit; no ranking yet."""
    return [
        Item(commit, kind_of(commit.subject), port_paths(commit.paths, root))
        for commit in commits
    ]


def cost(item: Item) -> tuple[int, str]:
    """Sort key: fewest paths of ours first, then sha, so a listing is stable."""
    return (len(item.port), item.commit.sha)


def rank(item: Item) -> tuple[int, int, str]:
    """Sort key: worst impact, then fewest paths of ours, then sha."""
    return (-impact(item.commit.subject), *cost(item))


def in_scope(items: list[Item], kind: str) -> list[Item]:
    """Items of one kind that touch something we have, in the order to work them.

    A bug fix leads with impact, so a crash spanning four files outranks a
    one-file test-gate fix. A feature has no such signal in its subject, so it
    stays cheapest first, and cost breaks a fix's tie.
    """
    found = [item for item in items if item.kind == kind and item.port]
    return sorted(found, key=rank if kind == "bug" else cost)


def out_of_scope(items: list[Item]) -> list[Item]:
    """Fixes and features whose paths are all gone from this fork."""
    return [item for item in items if item.kind != "skipped" and not item.port]


def skipped(items: list[Item]) -> list[Item]:
    """Commits whose subject prefix is neither `fix` nor `perf`."""
    return [item for item in items if item.kind == "skipped"]


def render_row(item: Item) -> str:
    """One listing line: sha, subject, and the paths of ours it touches."""
    files = ", ".join(f"`{path}`" for path in item.port)
    return f"- `{item.commit.sha}` {item.commit.subject} — {files}"


def shorten(subject: str) -> str:
    """A subject cut to `GROUP_SUBJECT`, an ellipsis marking the cut."""
    if len(subject) <= GROUP_SUBJECT:
        return subject
    return subject[: GROUP_SUBJECT - 1].rstrip() + "…"


def collapse(ranked: list[Item]) -> list[list[Item]]:
    """Ranked items grouped by their first path of ours, in rank order.

    That path is the batch: three commits gating the same file's test helpers
    are one line, not three.
    """
    groups: dict[str, list[Item]] = {}
    for item in ranked:
        groups.setdefault(item.port[0], []).append(item)
    return list(groups.values())


def render_group(group: list[Item]) -> str:
    """One line: the row itself, or the path, its count, and a few shas."""
    if len(group) == 1:
        return render_row(group[0])
    listed = "; ".join(
        f"`{item.commit.sha}` {shorten(item.commit.subject)}" for item in group[:GROUP_SHAS]
    )
    more = f"; +{len(group) - GROUP_SHAS} more" if len(group) > GROUP_SHAS else ""
    return f"- `{group[0].port[0]}` ×{len(group)} — {listed}{more}"


def render_section(title: str, ranked: list[Item], limit: int) -> list[str]:
    """A capped listing of collapsed groups, saying how many it withheld."""
    lines = [f"## {title} ({len(ranked)})", ""]
    if not ranked:
        return [*lines, "None.", ""]
    groups = collapse(ranked)
    lines += [render_group(group) for group in groups[:limit]]
    if len(groups) > limit:
        withheld = len(groups) - limit
        lines += ["", f"{withheld} of {len(groups)} withheld (`--max {limit}`)."]
    return [*lines, ""]


def area(path: str) -> str:
    """The crate or area a path belongs to: `crates/<crate>`, or its top entry."""
    parts = path.split("/")
    if parts[0] == "crates" and len(parts) > 1:
        return f"crates/{parts[1]}"
    return parts[0]


def cluster_tally(items: list[Item]) -> list[tuple[str, int, int]]:
    """In-scope fixes per area, most first: how many, and their upstream shas.

    A fix counts in every area its paths touch, once per area; the sha set is
    what keeps that one count when two paths of one area arrive in one commit.
    """
    areas: dict[str, list[Item]] = {}
    for item in in_scope(items, "bug"):
        for name in {area(path) for path in item.port}:
            areas.setdefault(name, []).append(item)
    rows = [
        (name, len(found), len({item.commit.sha for item in found}))
        for name, found in areas.items()
    ]
    return sorted(rows, key=lambda row: (-row[1], row[0]))


def render_clusters(items: list[Item]) -> list[str]:
    """The areas a batch could form in, most in-scope fixes first."""
    rows = cluster_tally(items)
    lines = [f"## Clusters ({len(rows)})", ""]
    if not rows:
        return [*lines, "None.", ""]
    lines += [
        "| area | fixes | upstream shas |",
        "| --- | --- | --- |",
        *[f"| `{name}` | {fixes:,} | {shas:,} |" for name, fixes, shas in rows[:CLUSTER_MAX]],
    ]
    if len(rows) > CLUSTER_MAX:
        lines += ["", f"{len(rows) - CLUSTER_MAX} of {len(rows)} areas withheld."]
    return [*lines, ""]


def render_counts(items: list[Item]) -> list[str]:
    """The header table: what the range held, by verdict."""
    bugs = [item for item in items if item.kind == "bug"]
    features = [item for item in items if item.kind == "feature"]
    rows = [
        ("commits in range", len(items)),
        ("merges", sum(1 for item in items if item.commit.merged)),
        ("bug-shaped (`fix`/`perf`)", len(bugs)),
        ("bug-shaped in our tree", sum(1 for item in bugs if item.port)),
        ("features (`feat`)", len(features)),
        ("features in our tree", sum(1 for item in features if item.port)),
        ("out of scope (no path in our tree)", len(out_of_scope(items))),
        ("skipped (not a fix)", len(skipped(items))),
    ]
    lines = ["| what | count |", "| --- | --- |"]
    lines += [f"| {what} | {count:,} |" for what, count in rows]
    return [*lines, ""]


def render_hidden(items: list[Item]) -> list[str]:
    """The collapsed remainder: why nothing else is listed."""
    groups = Counter(why_skipped(item.commit.subject) for item in skipped(items))
    lines = [
        "<details>",
        f"<summary>Out of scope and skipped ({len(out_of_scope(items)) + len(skipped(items)):,} commits)</summary>",
        "",
        "Out of scope: bug fixes and features whose paths the fork no longer has —",
        "a deleted crate, or a product family (mobile, relay, worktrees) removed at",
        "the fork point.",
        "",
        "Skipped, not a fix: the subject prefix is not `fix` or `perf`.",
        "",
        "| why | count |",
        "| --- | --- |",
    ]
    lines += [f"| {why} | {count:,} |" for why, count in groups.most_common()]
    return [*lines, "", "</details>", ""]


def render(items: list[Item], since: str, reviewed: str, day: str, limit: int) -> str:
    """The whole report."""
    lines = [
        f"# Upstream census — {day}",
        "",
        f"Range: `{since}` to `{reviewed}` on `upstream/main`.",
        "",
        "Every commit in it is classified the way the 2026-11-30 triage",
        "classified its range: a `fix` or `perf` subject is bug-shaped, `feat` is",
        "a feature, and everything else is skipped. A commit is in scope when at",
        "least one of its paths, renamed `sheprd-` to `spaceport-`, exists in this",
        "tree — the file itself, or a crate we still have. That count is the",
        "port-cost proxy, so fewer paths means a cheaper port. Bug fixes rank by",
        "impact before cost: the subject's words score a crash, panic or data loss",
        "above a wrong or missing thing above any other fix, so a crash spanning",
        "four files still leads a one-file test-gate fix. Items sharing their first",
        "path render as one line with a count, since that path is the batch they",
        "would form, and the clusters table tallies those paths' crates and areas.",
        "The verdict for each area (want, have, diverged, skip) still needs a",
        "reading of the patch; see",
        "[the triage](upstream-snatch-triage-2026-11-30.md).",
        "",
        *render_counts(items),
        *render_section("In-scope bug fixes", in_scope(items, "bug"), limit),
        *render_section("In-scope features", in_scope(items, "feature"), limit),
        *render_clusters(items),
        *render_hidden(items),
    ]
    return "\n".join(lines)


def git(*args: str) -> str:
    """stdout of a read-only git command in this checkout."""
    result = subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, check=False
    )
    if result.returncode:
        raise GitError(f"git {' '.join(args)}: {result.stderr.strip()}")
    return result.stdout


def resolve(ref: str) -> str | None:
    """A ref's commit sha, or None when this checkout does not have it."""
    result = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    return result.stdout.strip() or None


def has_remote(name: str) -> bool:
    """Whether the checkout has this remote configured."""
    result = subprocess.run(
        ["git", "remote", "get-url", name], cwd=ROOT, capture_output=True, text=True, check=False
    )
    return result.returncode == 0


def diff_paths(*args: str) -> tuple[str, ...]:
    """The paths one diff names."""
    return tuple(git("diff-tree", "--no-commit-id", "--name-only", "-r", *args).splitlines())


def touched(sha: str, parent: str | None) -> tuple[str, ...]:
    """The paths a commit changed, read the triage's way.

    `diff-tree` prints no diff for a merge commit, so a merge is read against
    its first parent, as the mechanisms document's method note reads them.
    """
    paths = diff_paths(sha)
    if paths or parent is None:
        return paths
    return diff_paths(parent, sha)


def list_commits(since: str, ref: str) -> list[Commit]:
    """Every commit in `since..ref`, newest first, with its touched paths."""
    commits = []
    for line in git("log", "--format=%H%x00%P%x00%s", f"{since}..{ref}").splitlines():
        sha, parents, subject = line.split("\x00")
        first = parents.split(" ")[0] or None
        commits.append(Commit(sha, subject, touched(sha, first), " " in parents))
    return commits


def read_state(path: Path) -> dict:
    """The state file's JSON, as `--write-state` leaves it."""
    return json.loads(path.read_text(encoding="utf-8"))


def write_state(path: Path, reviewed: str, day: str) -> None:
    """Record the sha this run reviewed, so the next run starts after it."""
    path.write_text(
        json.dumps({"last_seen": reviewed, "reviewed_at": day}, indent=2) + "\n",
        encoding="utf-8",
    )


def missing_ref(ref: str) -> int:
    """Say how to get the ref, then fail without touching anything."""
    if not has_remote("upstream"):
        print(
            f"error: no `upstream` remote, so `{ref}` cannot resolve.\n\n"
            f"    {ADD_UPSTREAM}\n\nthen run `just upstream-census`.",
            file=sys.stderr,
        )
    else:
        print(
            f"error: `{ref}` is not fetched in this checkout.\n\n"
            f"    {FETCH_UPSTREAM}\n\nthen run `just upstream-census`.",
            file=sys.stderr,
        )
    return 2


def summary(items: list[Item], report: Path) -> str:
    """One line for the terminal: where the report went and what it holds."""
    bugs = in_scope(items, "bug")
    features = in_scope(items, "feature")
    shown = report.relative_to(ROOT) if report.is_relative_to(ROOT) else report
    return (
        f"wrote {shown}: {len(items):,} commits, "
        f"{len(bugs):,} in-scope bug fixes, {len(features):,} in-scope features, "
        f"{len(out_of_scope(items)):,} out of scope, {len(skipped(items)):,} skipped."
    )


def parse_args(argv: list[str]) -> argparse.Namespace:
    """The command line."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--since", help="sha to review after (default: the state file's last_seen)")
    parser.add_argument("--max", type=int, default=DEFAULT_MAX, help=f"rendered lines per section (default {DEFAULT_MAX})")
    parser.add_argument("--out", help="report path (default docs/investigations/upstream-census-<date>.md)")
    parser.add_argument("--write-state", action="store_true", help="advance the state file to the reviewed sha")
    parser.add_argument("--ref", default="upstream/main", help="git ref to review (default upstream/main)")
    parser.add_argument("--dry-run", action="store_true", help="print the report, write nothing")
    args = parser.parse_args(argv)
    if args.max < 1:
        parser.error("--max must be at least 1")
    return args


def main(argv: list[str]) -> int:
    """Report the range, then write the report and state unless told not to."""
    args = parse_args(argv)
    reviewed = resolve(args.ref)
    if reviewed is None:
        return missing_ref(args.ref)

    try:
        since = args.since or read_state(STATE)["last_seen"]
    except (OSError, json.JSONDecodeError, KeyError) as error:
        print(
            f"error: no reviewed sha to start from ({error}).\n"
            "Pass `--since <sha>`, or restore docs/investigations/upstream-census-state.json.",
            file=sys.stderr,
        )
        return 2
    if resolve(since) is None:
        print(f"error: `{since}` is not in this checkout; fetch it first.", file=sys.stderr)
        return 2

    try:
        items = survey(list_commits(since, args.ref), ROOT)
    except GitError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2

    day = date.today().isoformat()
    report = Path(args.out) if args.out else ROOT / "docs" / "investigations" / f"upstream-census-{day}.md"
    text = render(items, since, reviewed, day, args.max)
    if args.dry_run:
        print(text, end="")
        return 0

    report.parent.mkdir(parents=True, exist_ok=True)
    report.write_text(text, encoding="utf-8")
    if args.write_state:
        write_state(STATE, reviewed, day)
    print(summary(items, report))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
