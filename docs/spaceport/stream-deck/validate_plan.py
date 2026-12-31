#!/usr/bin/env python3
"""Validate the local Stream Deck planning handoff graph (stdlib only)."""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
TASKS = HERE / "tasks.json"
CURRENT_FILES = ("PRD.md", "SEQUENCE.md", "REVIEW.md", "README.md", "mockup.html")
DONE_IDS = ("SD01", "SD02")
READY_IDS = ("SD03", "SD04", "SD07")
REQUIRED_SD26_DEPENDENTS = ("SD11", "SD23")

BLANKET_ICEBOX = (
    re.compile(r"(?i)\b(?:all|every)\s+(?:(?:26|24)\s+)?(?:children|child|tasks|tickets|cards)\b[^\n.]{0,60}\bicebox\b"),
    re.compile(r"(?i)\bicebox[-\s]+planning[-\s]+only\b"),
    re.compile(r"(?i)\bno\s+task\s+is\s+approved\s+to\s+start\b"),
)


def dependency_tokens(text: str) -> list[str]:
    if text.strip().lower() == "none":
        return []
    return re.findall(r"SD\d{2}", text)


def body_dependencies(body: str) -> tuple[list[str] | None, str]:
    """Return the task body's dependency list and the prose source."""
    approach = re.search(
        r"Planning ID \*\*(SD\d+)\*\*, phase \*\*\d+\*\*\. Dependencies: ([^\n]+?)\.",
        body,
    )
    if approach:
        return dependency_tokens(approach.group(2)), "Approach"
    depends = re.search(r"\bDepends on (.+?)\.", body)
    if depends:
        return dependency_tokens(depends.group(1)), "Depends on"
    return None, ""


def revisit_dependencies(body: str) -> list[str] | None:
    match = re.search(r"Dependencies\s+([^\n.]+?)\s+accepted\s+and\s+product owner", body)
    return dependency_tokens(match.group(1)) if match else None


def validate_task_graph(data: dict) -> list[str]:
    errors: list[str] = []
    children = data.get("children")
    if not isinstance(children, list) or not children:
        return ["tasks.json: children must be a non-empty list"]

    ids = [child.get("id") for child in children]
    issues = [child.get("issue") for child in children]
    duplicate_ids = sorted({task_id for task_id in ids if ids.count(task_id) > 1})
    duplicate_issues = sorted({issue for issue in issues if issues.count(issue) > 1})
    if duplicate_ids:
        errors.append(f"duplicate task ids: {duplicate_ids}")
    if duplicate_issues:
        errors.append(f"duplicate issue numbers: {duplicate_issues}")

    id_set = {task_id for task_id in ids if isinstance(task_id, str)}
    for child in children:
        task_id = child.get("id")
        if not isinstance(task_id, str) or not re.fullmatch(r"SD\d{2}", task_id):
            errors.append(f"invalid task id: {task_id!r}")
        if not isinstance(child.get("issue"), int):
            errors.append(f"{task_id}: issue must be an integer")

    deps_by_id: dict[str, list[str]] = {}
    for child in children:
        task_id = child.get("id")
        deps = child.get("dependencies")
        if not isinstance(deps, list) or any(not isinstance(dep, str) for dep in deps):
            errors.append(f"{task_id}: dependencies must be a list of task ids")
            continue
        if len(deps) != len(set(deps)):
            errors.append(f"{task_id}: duplicate dependencies {deps}")
        for dep in deps:
            if dep not in id_set:
                errors.append(f"{task_id}: unknown dependency {dep}")
            if dep == task_id:
                errors.append(f"{task_id}: self dependency")
        deps_by_id[task_id] = deps

    # Cycle detection on the dependency graph.
    color: dict[str, int] = {}

    def visit(node: str, stack: list[str]) -> None:
        color[node] = 1
        stack.append(node)
        for dep in deps_by_id.get(node, []):
            if dep not in deps_by_id:
                continue
            if color.get(dep) == 1:
                cycle = stack[stack.index(dep):] + [dep]
                errors.append(f"dependency cycle: {' -> '.join(cycle)}")
            elif color.get(dep, 0) == 0:
                visit(dep, stack)
        stack.pop()
        color[node] = 2

    for task_id in deps_by_id:
        if color.get(task_id, 0) == 0:
            visit(task_id, [])

    for child in children:
        task_id = child.get("id")
        deps = deps_by_id.get(task_id)
        if deps is None:
            continue
        body = child.get("body", "")
        prose_deps, source = body_dependencies(body)
        if prose_deps is None:
            errors.append(f"{task_id}: missing dependency prose")
        elif set(prose_deps) != set(deps):
            errors.append(
                f"{task_id}: {source} dependencies {prose_deps} != array {deps}"
            )
        revisit_deps = revisit_dependencies(body)
        if revisit_deps is not None and set(revisit_deps) != set(deps):
            errors.append(
                f"{task_id}: revisit dependencies {revisit_deps} != array {deps}"
            )

    for task_id in REQUIRED_SD26_DEPENDENTS:
        if task_id not in deps_by_id:
            errors.append(f"missing required task {task_id}")
        elif "SD26" not in deps_by_id[task_id]:
            errors.append(f"{task_id}: must include SD26 dependency")

    ready = sorted(
        child.get("id") for child in children if child.get("status") == "ready"
    )
    if tuple(ready) != READY_IDS:
        errors.append(
            f"ready tasks {ready} != promoted Ready policy {list(READY_IDS)}"
        )
    done = sorted(
        child.get("id") for child in children if child.get("status") == "done"
    )
    if tuple(done) != DONE_IDS:
        errors.append(f"done tasks {done} != completed study set {list(DONE_IDS)}")
    others_bad = [
        child.get("id")
        for child in children
        if child.get("id") not in READY_IDS + DONE_IDS
        and child.get("status") != "icebox"
    ]
    if others_bad:
        errors.append(f"non-promoted tasks not Icebox: {sorted(others_bad)}")

    top_status = str(data.get("status", ""))
    if not re.search(r"\bready\b", top_status, re.I):
        errors.append("tasks.json top-level status must name the Ready policy")
    if not re.search(r"icebox", top_status, re.I):
        errors.append("tasks.json top-level status must state the remaining Icebox state")
    if re.search(r"icebox\s+planning\s+only", top_status, re.I):
        errors.append("tasks.json top-level status has obsolete Icebox-planning-only wording")

    return errors


def validate_current_instructions() -> list[str]:
    errors: list[str] = []
    for filename in CURRENT_FILES:
        path = HERE / filename
        if not path.exists():
            errors.append(f"missing current instruction file: {filename}")
            continue
        for lineno, line in enumerate(path.read_text().splitlines(), 1):
            for pattern in BLANKET_ICEBOX:
                if pattern.search(line):
                    errors.append(f"{filename}:{lineno}: blanket Icebox wording: {line.strip()}")
    for filename in ("PRD.md", "SEQUENCE.md", "REVIEW.md", "README.md"):
        path = HERE / filename
        if path.exists() and not re.search(r"\bready\b", path.read_text(), re.I):
            errors.append(f"{filename}: missing current Ready state")
    return errors


def main() -> int:
    try:
        data = json.loads(TASKS.read_text())
    except (OSError, json.JSONDecodeError) as error:
        print(f"FAIL: tasks.json: {error}")
        return 1
    if not isinstance(data, dict):
        print("FAIL: tasks.json: expected an object")
        return 1
    errors = validate_task_graph(data) + validate_current_instructions()
    if errors:
        for error in errors:
            print(f"FAIL: {error}")
        print(f"{len(errors)} validation error(s)")
        return 1
    children = data["children"]
    statuses = Counter(child.get("status") for child in children)
    edges = sum(len(child.get("dependencies", [])) for child in children)
    ready = ", ".join(READY_IDS)
    done = ", ".join(DONE_IDS)
    print(
        f"PASS: {len(children)} tasks; Ready: {ready}; Done: {done}; "
        f"Icebox: {statuses.get('icebox', 0)}; {edges} dependency edges"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
