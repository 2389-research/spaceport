#!/usr/bin/env python3
"""Enforce the repository conventions a machine can check.

Each finding is `rule<TAB>path`. A rule replaces prose that agents were
asked to follow by hand:

  description           every crate's Cargo.toml says what the crate owns;
                        `just crates` prints them as the architecture map
  workspace-dependency  member crates inherit dependency versions from the
                        root `[workspace.dependencies]`
  gpui-dependency       only the crates in GPUI_CRATES may depend on gpui
  error-export          a crate with `src/error.rs` exports
                        `pub use error::{Error, Result}` from its root
  inline-tests          production files declare `mod tests;`, never a body
  string-error          production code never uses `String`/`&str` as the
                        error type of a `Result`
  test-sleep            tests never call `thread::sleep`

The last three predate this check. Their existing findings are listed in
scripts/conventions-baseline.txt, which may only shrink: a new finding
fails, and so does a listed one that no longer occurs.

    python3 scripts/check-conventions.py
"""

from __future__ import annotations

import re
import subprocess
import sys
import tomllib
from pathlib import Path

BASELINE = Path(__file__).with_name("conventions-baseline.txt")

# The UI layer. A crate outside this list that depends on gpui fails; adding
# one here is a deliberate architecture decision, made in review.
GPUI_CRATES = frozenset(
    {
        # keep-sorted start
        "spaceport-browser",
        "spaceport-commands",
        "spaceport-gpui",
        "spaceport-icons",
        "spaceport-keymap",
        "spaceport-menu",
        "spaceport-settings-window",
        "spaceport-sidebar",
        "spaceport-textfield",
        "spaceport-widgets",
        # keep-sorted end
    }
)
DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")
ERROR_EXPORT = re.compile(r"^pub(\(crate\))? use (self::)?error::\{[^}]*\bError\b[^}]*\bResult\b[^}]*\};", re.MULTILINE)
INLINE_TESTS = re.compile(r"^\s*mod tests\s*\{", re.MULTILINE)
STRING_ERROR = re.compile(r"\bResult<[^;{}]*,\s*(String|&(\s*'\w+)?\s*str)\s*>")
SLEEP = re.compile(r"\bthread::sleep\(")


def is_test_file(path: str) -> bool:
    parts = path.split("/")
    return (
        any(part == "tests" or part.endswith("_tests") for part in parts[:-1])
        or parts[-1] in ("tests.rs",)
        or parts[-1].endswith("_tests.rs")
    )


def dependency_tables(manifest: dict) -> list[dict]:
    tables = [manifest.get(name, {}) for name in DEPENDENCY_TABLES]
    for target in manifest.get("target", {}).values():
        tables.extend(target.get(name, {}) for name in DEPENDENCY_TABLES)
    return tables


def manifest_findings(root: Path, path: str) -> list[str]:
    manifest = tomllib.loads((root / path).read_text())
    if "package" not in manifest:
        return []
    found = []
    if not manifest["package"].get("description", "").strip():
        found.append(f"description\t{path}")
    names = set()
    for table in dependency_tables(manifest):
        for name, spec in table.items():
            names.add(name)
            if not isinstance(spec, dict) or not (spec.get("workspace") or "path" in spec):
                found.append(f"workspace-dependency\t{path} {name}")
    if "gpui" in names and manifest["package"]["name"] not in GPUI_CRATES:
        found.append(f"gpui-dependency\t{path}")
    crate = Path(path).parent
    if (root / crate / "src/error.rs").exists():
        roots = [crate / "src" / name for name in ("lib.rs", "main.rs") if (root / crate / "src" / name).exists()]
        if roots and not any(ERROR_EXPORT.search((root / entry).read_text()) for entry in roots):
            found.append(f"error-export\t{roots[0].as_posix()}")
    return found


def source_findings(root: Path, path: str) -> list[str]:
    text = (root / path).read_text(errors="replace")
    found = []
    if is_test_file(path):
        if SLEEP.search(text):
            found.append(f"test-sleep\t{path}")
        return found
    production = text.split("#[cfg(test)]\nmod tests {")[0]
    if INLINE_TESTS.search(text):
        found.append(f"inline-tests\t{path}")
    if STRING_ERROR.search(production):
        found.append(f"string-error\t{path}")
    return found


def findings(root: Path, files: list[str], baseline: set[str]) -> list[str]:
    """Every finding not in the baseline, then every stale baseline entry."""
    found: list[str] = []
    for path in files:
        if not path.startswith("crates/"):
            continue
        if path.endswith("/Cargo.toml"):
            found.extend(manifest_findings(root, path))
        elif path.endswith(".rs"):
            found.extend(source_findings(root, path))
    current = set(found)
    new = [finding for finding in found if finding not in baseline]
    stale = [f"stale-baseline\t{entry}" for entry in sorted(baseline - current)]
    return new + stale


def parse_baseline(text: str) -> set[str]:
    return {line for line in text.splitlines() if line.strip() and not line.startswith("#")}


def main() -> int:
    root = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip())
    files = subprocess.run(["git", "ls-files", "crates"], cwd=root, capture_output=True, text=True, check=True).stdout.split()
    files = [path for path in files if (root / path).is_file()]
    problems = findings(root, files, parse_baseline(BASELINE.read_text()))
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        print(
            f"\n{len(problems)} convention finding(s); see the rules in {Path(__file__).name}.\n"
            "Fix new findings. Remove `stale-baseline` entries from "
            f"{BASELINE.relative_to(root)}; never add to it.",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
