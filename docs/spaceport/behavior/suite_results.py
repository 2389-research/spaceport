#!/usr/bin/env python3
# ABOUTME: Records a nextest JUnit run against behavior-spec.csv rows that name existing tests.
# ABOUTME: A row passes only when every test it names was found in the run and passed.
"""Apply a nextest JUnit report to behavior-spec.csv.

Run the suite first (see README.md, "Running the suite"), then:

  suite_results.py LABEL JUNIT_XML... [--dry-run]

Pass every report of one run together (for example the suite and the live
tests), so a row naming tests from both is matched in full.

Each row's `evidence` names tests as function names or test file paths.
A function name matches a test whose path ends with it.
A file path matches every test in that module.
Rules, applied only to rows whose status is Spec'd:
  - Every named test was found and passed, and the row has no suspected defect:
    status becomes Tested-Pass.
  - A named test failed: status becomes Tested-Fail.
  - Nothing matched, or the row has a suspected defect: status is left alone.
The evidence column gains one line saying what matched, tagged with LABEL.
"""

import re
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import spec_csv  # noqa: E402

PATH_PATTERN = re.compile(r"(?:crates/)?([\w-]+/)?(?:src/)?([\w/]+)\.rs")
FUNCTION_PATTERN = re.compile(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+){2,}\b")


def load_junit(path):
    """Return {(binary, test path): passed}; binary is nextest's `crate::bin/x` id."""
    results = {}
    for case in ElementTree.parse(path).getroot().iter("testcase"):
        crate = case.get("classname", "")
        failed = case.find("failure") is not None or case.find("error") is not None
        if case.find("skipped") is not None:
            continue
        results[(crate, case.get("name", ""))] = not failed
    return results


def module_of(file_path):
    """Return (crate, binary, module) for a test file path.

    `crates/x/src/a/tests/c.rs` is ('x', None, 'a::tests::c').
    `crates/x/tests/live/observer.rs` is the integration binary `x::live`,
    so it is ('x', 'x::live', 'observer').
    """
    parts = Path(file_path).with_suffix("").parts
    crate = parts[parts.index("crates") + 1] if "crates" in parts else None
    if "src" in parts:
        inner, binary = parts[parts.index("src") + 1:], None
    elif "tests" in parts and crate:
        rest = parts[parts.index("tests") + 1:]
        binary, inner = f"{crate}::{rest[0]}", rest[1:]
    else:
        inner, binary = parts, None
    inner = [part for part in inner if part not in ("mod", "main", "lib")]
    return crate, binary, "::".join(inner)


def in_module(binary_id, name, crate, binary, module):
    if binary_id.startswith("?::"):
        # A CI log names an integration binary but not its crate.
        if not binary or binary_id[3:] != binary.split("::")[-1]:
            return False
    elif crate and binary_id.split("::")[0] != crate:
        return False
    elif binary and binary_id != binary:
        return False
    if not module:
        return True
    return name == module or name.startswith(module + "::") or f"::{module}::" in f"::{name}"


def matches_for(evidence, results):
    """Return (matched {name: passed}, unmatched [references])."""
    matched, unmatched = {}, []
    text = evidence.removeprefix("existing tests:")
    for reference in re.findall(r"[\w/.-]+\.rs", text):
        crate, binary, module = module_of(reference)
        hits = {
            name: passed for (binary_id, name), passed in results.items()
            if in_module(binary_id, name, crate, binary, module)
        }
        matched.update(hits) if hits else unmatched.append(reference)
    for function in set(FUNCTION_PATTERN.findall(text)):
        hits = {
            name: passed for (_, name), passed in results.items()
            if name.endswith("::" + function) or f"::{function}::" in f"::{name}"
        }
        matched.update(hits) if hits else unmatched.append(function)
    return matched, unmatched


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    label, dry_run = argv[1], "--dry-run" in argv
    results = {}
    for junit in (arg for arg in argv[2:] if arg != "--dry-run"):
        results.update(load_junit(junit))
    rows = spec_csv.load()
    tally = {"Tested-Pass": 0, "Tested-Fail": 0, "unmatched": 0, "held": 0}
    held_reasons = []
    for row in rows:
        if row["status"] != "Spec'd" or not row["evidence"].startswith("existing tests"):
            continue
        matched, unmatched = matches_for(row["evidence"].splitlines()[0], results)
        failed = sorted(name for name, passed in matched.items() if not passed)
        if not matched:
            tally["unmatched"] += 1
            continue
        note = f"[{label}] suite: {len(matched) - len(failed)}/{len(matched)} matched tests passed"
        if unmatched:
            note += f"; not found: {', '.join(sorted(unmatched))}"
        if failed:
            row["status"] = "Tested-Fail"
            note += f"; failed: {', '.join(failed)}"
        elif row["defects"] or unmatched:
            tally["held"] += 1
            held_reasons.append(f"{row['id']}: {'suspected defect' if row['defects'] else 'not found ' + ', '.join(unmatched)}")
        else:
            row["status"] = "Tested-Pass"
        if row["status"] != "Spec'd":
            tally[row["status"]] += 1
        row["evidence"] = f"{row['evidence']}\n{note}"
    print(tally)
    print("\n".join(held_reasons))
    if not dry_run:
        spec_csv.save(rows)


if __name__ == "__main__":
    main(sys.argv)
