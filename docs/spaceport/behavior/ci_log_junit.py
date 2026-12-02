#!/usr/bin/env python3
# ABOUTME: Converts `cargo test` output in a GitHub Actions run log into JUnit XML.
# ABOUTME: Lets suite_results.py credit Linux and Windows tests that cannot run on a Mac.
"""Turn a CI run's cargo test output into JUnit XML for suite_results.py.

  gh run view RUN_ID --log > run.log
  ci_log_junit.py run.log OUT.xml [JOB_PREFIX...]
  ci_log_junit.py --nextest nextest.log OUT.xml

`--nextest` reads a local `cargo nextest run` console log instead. Use it when
the run's junit.xml was overwritten, for example by another run sharing the
same CARGO_TARGET_DIR and profile.

Only lines from jobs whose name starts with a JOB_PREFIX are read; by default,
the Linux and Windows jobs. A test that passed in one job and failed in another
counts as failed. Integration-test binaries have no crate in cargo's output,
so their class name is `?::<binary>`; suite_results.py matches those by binary.
"""

import re
import sys
import xml.etree.ElementTree as ElementTree

DEFAULT_JOBS = (
    "Format, lint, and test (ubuntu",
    "Windows check",
    "Windows native GUI",
)
RUNNING = re.compile(r"Running (unittests src[/\\](?:lib|main)\.rs|tests[/\\][\w/\\]+\.rs) \(.*deps[/\\](\w+?)-[0-9a-f]+")
RESULT = re.compile(r"^test (\S+) \.\.\. (ok|FAILED)$")
# Binaries whose name differs from their crate.
BINARY_CRATES = {"spaceport": "spaceport-gpui::bin/spaceport", "sheprd_acp": "spaceport-acp::bin/sheprd-acp"}


def class_name(kind, binary):
    if binary in BINARY_CRATES:
        return BINARY_CRATES[binary]
    if kind.startswith("unittests"):
        return binary.replace("_", "-")
    return f"?::{binary}"


def parse(log_path, jobs):
    """Return {(class name, test path): passed}."""
    results, current = {}, {}
    with open(log_path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            job, _, rest = line.partition("\t")
            if not job.startswith(jobs):
                continue
            text = rest.split("\t", 1)[-1]
            text = re.sub(r"^\S+Z ", "", text).strip()
            running = RUNNING.search(text)
            if running:
                current[job] = class_name(*running.groups())
                continue
            result = RESULT.match(text)
            if result and job in current:
                key = (current[job], result.group(1))
                results[key] = results.get(key, True) and result.group(2) == "ok"
    return results


NEXTEST = re.compile(r"^\s*(PASS|FAIL|SIGSEGV|SIGABRT|TIMEOUT) \[[^\]]*\] (?:\(\s*\d+/\d+\) )?(\S+) (\S+)\s*$")


def parse_nextest(log_path):
    """Return {(binary id, test path): passed} from a nextest console log."""
    results = {}
    with open(log_path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            match = NEXTEST.match(line)
            if match:
                key = (match.group(2), match.group(3))
                results[key] = results.get(key, True) and match.group(1) == "PASS"
    return results


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    if argv[1] == "--nextest":
        write(parse_nextest(argv[2]), argv[3])
        return
    jobs = tuple(argv[3:]) or DEFAULT_JOBS
    write(parse(argv[1], jobs), argv[2])


def write(results, out_path):
    suite = ElementTree.Element("testsuites")
    for (classname, name), passed in sorted(results.items()):
        case = ElementTree.SubElement(suite, "testcase", classname=classname, name=name)
        if not passed:
            ElementTree.SubElement(case, "failure")
    ElementTree.ElementTree(suite).write(out_path)
    print(f"{len(results)} tests, {sum(not passed for passed in results.values())} failed")


if __name__ == "__main__":
    main(sys.argv)
