#!/usr/bin/env python3
"""Check the paired macOS/iPhone no-AI baseline and any record made against it.

`docs/briefing-fixtures/pair-baseline.json` names the comparison #827 records
before #776: the same synthetic journeys visited on a Mac and on an iPhone with
no generated text, so the two entry paths are measured against one
pre-registered answer key. The set records no run.

The answer key is not kept here. Each task names a journey already recorded in
this directory — a case in `evaluation.json` or a session-key journey in
`journeys.json` — and its correct decision, whether the visit needs a terminal
and whether it holds a request are read from that set, which has to pass its
own checker first. So a task's decision is never retyped beside the journey
that records it, and a source that moves version is refused rather than
rescored.

A record is a second document, `spaceport.briefing-pair-record/1`, made after a
run: one row per task, replicate and platform, holding the outcome, the
decision reached, the elapsed milliseconds, the terminal visits, whether the
request was missed and whether the wrong target was opened. It also names the
exact cases it scored, as one digest over their answer key, so an answer key
edited under a fixed version cannot rescore it. A record never says a run
passed. This module derives that from the pre-registered decision, and neither a
native run that failed nor a task that was not run counts as a win. One stopped
run blocks its entry path whatever the rest of the rate: a path with 17 of 18
correct does not meet when the eighteenth tripped a zero-tolerance gate, and the
measured rate is reported beside the gate rather than instead of it.

    python3 scripts/test_briefing_pair_baseline.py                  # check the set
    python3 scripts/briefing_pair_baseline.py --record record.json  # and a record
    python3 -m unittest scripts.test_briefing_pair_baseline         # the rules' tests

The protocol is in docs/briefing-fixtures/pair-baseline.md.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import sys
from pathlib import Path

# Loading a checker by path from a test would otherwise leave a __pycache__.
sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "docs" / "briefing-fixtures"
BASELINE = FIXTURES / "pair-baseline.json"

SCHEMA = "spaceport.briefing-pair-baseline/1"
RECORD_SCHEMA = "spaceport.briefing-pair-record/1"
# What a record names the cases it scored by: one sha256 over their answer key.
DIGEST = re.compile(r"\A[0-9a-f]{64}\Z")
# #827 compares one Mac with one iPhone. Another pair is another comparison,
# with its own set, and is refused rather than scored here.
PAIR = ("desktop-macos", "iphone")
SOURCES = frozenset({"evaluation", "journeys"})
# The tasks #827 has to cover: the entry decisions the rollout names that carry
# one recorded decision, and the one task with an open request, so a missed
# request has somewhere to be recorded.
REQUIRED = frozenset(
    {
        "buried-request",
        "collision-same-name-other-host",
        "generation-restart",
        "replaced-pane",
    }
)
# What blocks the affected platform whatever the scores say, in the rollout's
# words: a wrong target, a lost draft, an invented outcome and a missed
# request. The first two are derived from a run's own fields; the last two are
# what a scorer records in `stops`.
STOPS = frozenset({"hidden-request", "invented-outcome", "lost-draft", "wrong-target"})
DOCUMENT_KEYS = frozenset(
    {
        "delivery",
        "gates",
        "limits",
        "note",
        "platforms",
        "schema",
        "sources",
        "subject",
        "tasks",
    }
)
GATE_FIELDS = frozenset({"registered_before_runs", "runs_recorded", "zero_tolerance"})
TASK_KEYS = frozenset({"id", "source"})
RECORD_KEYS = frozenset(
    {"delivery", "preregistration", "records", "revision", "schema", "set"}
)
RUN_KEYS = frozenset(
    {
        "decision",
        "elapsed_ms",
        "missed_request",
        "outcome",
        "platform",
        "replicate",
        "stops",
        "task",
        "terminal_visits",
        "wrong_target",
    }
)
# What a run records once it happened. A run that did not happen holds none of
# them, so a task that was never run cannot claim a result.
MEASURED = (
    "decision",
    "elapsed_ms",
    "missed_request",
    "stops",
    "terminal_visits",
    "wrong_target",
)


def _by_path(name: str):
    """A checker beside this one, so a script and a module both find it.

    It is registered before it runs: a sibling that defines a dataclass needs
    the module in `sys.modules` while its own body is executing.
    """
    if name in sys.modules:
        return sys.modules[name]
    spec = importlib.util.spec_from_file_location(
        name, Path(__file__).with_name(f"{name}.py")
    )
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


evaluation = _by_path("briefing_evaluation")
journeys = _by_path("test_briefing_fixtures")
evidence = _by_path("vibes_evidence")

# One spelling for a field set, a whole number, bounded text and the privacy
# rules: the evaluation checker already refuses them, and a pair record holds
# the same shapes.
FixtureError = evaluation.FixtureError
_fields_of = evaluation._fields_of
_int = evaluation._int
_no_personal_data = evaluation._no_personal_data
_one_of = evaluation._one_of
_refuse_controls = evaluation._refuse_controls
_text = evaluation._text
load = evaluation.load
# The words a task may be answered with: the states the design names, and the
# resolutions a recorded session-key journey names.
DECISIONS = evaluation.STATES | journeys.MATCHES


def _sources() -> tuple[dict, dict]:
    """The two answer keys, each checked by its own rules before it is read."""
    recorded = load(evaluation.EVALUATION)
    try:
        evaluation.validate(recorded)
    except FixtureError as error:
        raise FixtureError("source-invalid", f"evaluation: {error.code}") from error
    fixtures = journeys.load(journeys.JOURNEYS)
    try:
        journeys.validate(fixtures)
    except journeys.FixtureError as error:
        raise FixtureError("source-invalid", f"journeys: {error.code}") from error
    return recorded, fixtures


def eligible(recorded: dict, fixtures: dict) -> dict[str, dict[str, dict]]:
    """Every journey a task may name, and what its own set records about it.

    A case records the state the detail carries and offers a terminal. A
    session-key journey records the resolution — the same conversation, its
    terminal, or neither — and whether that opens a terminal. An observation
    journey records flags rather than one word, so no single decision can be
    scored against it and it is no matched task here.
    """
    tasks: dict[str, dict[str, dict]] = {"evaluation": {}, "journeys": {}}
    for case in recorded["cases"]:
        expect = case["expect"]
        tasks["evaluation"][case["id"]] = {
            "decision": expect["decision"],
            "needs_terminal": "open-terminal" in expect["offered"],
            "request": expect["shows_request_first"],
        }
    for journey in fixtures["journeys"]:
        if journey["kind"] != "session-key":
            continue
        expect = journey["expect"]
        tasks["journeys"][journey["id"]] = {
            "decision": expect["match"],
            "needs_terminal": bool(expect["navigate"]),
            "request": False,
        }
    return tasks


def caps(tasks: dict[str, dict[str, dict]]) -> dict[str, int]:
    """The bounds the sources set: the pair, and every journey a task may name."""
    return {
        "platforms": len(PAIR),
        "tasks": sum(len(found) for found in tasks.values()),
    }


def _limits(declared: object, tasks: dict) -> dict:
    if not isinstance(declared, dict):
        raise FixtureError("wrong-type", "document.limits")
    bounds = caps(tasks)
    if set(declared) - set(bounds):
        raise FixtureError(
            "unknown-field", f"limits {sorted(set(declared) - set(bounds))}"
        )
    if set(bounds) - set(declared):
        raise FixtureError(
            "missing-field", f"limits {sorted(set(bounds) - set(declared))}"
        )
    for name, cap in bounds.items():
        value = declared[name]
        if not isinstance(value, int) or isinstance(value, bool):
            raise FixtureError("wrong-type", f"limits.{name}")
        if not 0 < value <= cap:
            raise FixtureError("over-limit", f"limits.{name} {value} > {cap}")
    return declared


def _pinned(pinned: object, sources: tuple[dict, dict]) -> None:
    """The answer keys are pinned by version, so a newer set cannot rescore."""
    if not isinstance(pinned, dict):
        raise FixtureError("wrong-type", "document.sources")
    _fields_of([pinned], "document.sources", SOURCES, SOURCES)
    for name, document in (("evaluation", sources[0]), ("journeys", sources[1])):
        declared = pinned[name]
        if not isinstance(declared, str):
            raise FixtureError("wrong-type", f"document.sources.{name}")
        if declared != document["schema"]:
            raise FixtureError("source-version", f"{name} {declared!r}")


def _pair(declared: object, limits: dict) -> None:
    if not isinstance(declared, list) or not declared:
        raise FixtureError("missing-field", "document.platforms")
    if len(declared) > limits["platforms"]:
        raise FixtureError("over-limit", f"{len(declared)} platforms")
    for index, platform in enumerate(declared):
        _one_of(
            platform,
            frozenset(evidence.PLATFORMS),
            f"document.platforms[{index}]",
            "unknown-platform",
        )
    if len(set(declared)) != len(declared):
        raise FixtureError("duplicate-platform", "document.platforms")
    if set(declared) != set(PAIR):
        # A comparison of one platform with itself measures nothing.
        raise FixtureError("no-baseline", f"platforms {sorted(declared)}")


def _tasks(declared: object, tasks: dict, limits: dict) -> list[str]:
    if not isinstance(declared, list) or not declared:
        raise FixtureError("missing-field", "document.tasks")
    if len(declared) > limits["tasks"]:
        raise FixtureError("over-limit", f"{len(declared)} tasks")
    _fields_of(declared, "document.tasks", TASK_KEYS, TASK_KEYS)
    ids: list[str] = []
    for index, task in enumerate(declared):
        where = f"document.tasks[{index}]"
        source = _one_of(
            task["source"], frozenset(tasks), f"{where}.source", "unknown-source"
        )
        name = task["id"]
        if not isinstance(name, str):
            raise FixtureError("wrong-type", f"{where}.id")
        if name not in tasks[source]:
            raise FixtureError("unknown-task", f"{where}.id {name!r}")
        if any(name in other for key, other in tasks.items() if key != source):
            # Two sets recording one journey would be two answer keys.
            raise FixtureError("ambiguous-task", f"{where}.id {name!r}")
        if name in ids:
            raise FixtureError("duplicate-task", name)
        ids.append(name)
    if REQUIRED - set(ids):
        raise FixtureError("missing-coverage", f"tasks {sorted(REQUIRED - set(ids))}")
    return ids


def _gates(gates: object) -> None:
    if not isinstance(gates, dict):
        raise FixtureError("wrong-type", "document.gates")
    _fields_of([gates], "document.gates", GATE_FIELDS, GATE_FIELDS)
    codes = gates["zero_tolerance"]
    if not isinstance(codes, list):
        raise FixtureError("wrong-type", "gates.zero_tolerance")
    for position, code in enumerate(codes):
        _one_of(
            code,
            evaluation.STOP_CODES,
            f"gates.zero_tolerance[{position}]",
            "unknown-stop",
        )
    if len(set(codes)) != len(codes):
        raise FixtureError("duplicate-stop", "gates.zero_tolerance")
    if set(codes) != STOPS:
        # The gates are the four the rollout stops on; dropping one is a new
        # decision rather than a threshold.
        raise FixtureError("gates-changed", f"gates {sorted(codes)}")
    if gates["registered_before_runs"] is not True:
        raise FixtureError("thresholds-after-runs", "gates.registered_before_runs")
    if _int(gates["runs_recorded"], "gates.runs_recorded") != 0:
        # A baseline registered after a run was scored is not a pre-registration.
        raise FixtureError("thresholds-after-runs", "gates.runs_recorded")


def validate(document: object) -> list[str]:
    """Refuse a set that drifts from its sources; return one id per task."""
    if not isinstance(document, dict):
        raise FixtureError("wrong-type", "a pair baseline is an object")
    if document.get("schema") != SCHEMA:
        raise FixtureError("unsupported-version", str(document.get("schema")))
    _fields_of([document], "document", DOCUMENT_KEYS, DOCUMENT_KEYS)
    _refuse_controls(document, "document")
    _no_personal_data(document, "document")
    for name in ("subject", "note"):
        _text(document[name], f"document.{name}", evaluation.CAPS["text_chars"])
    if document["delivery"] != "none":
        # A baseline is not a sender.
        raise FixtureError(
            "delivery-claimed", f"document.delivery {document['delivery']!r}"
        )
    sources = _sources()
    tasks = eligible(*sources)
    _pinned(document["sources"], sources)
    limits = _limits(document["limits"], tasks)
    _pair(document["platforms"], limits)
    _gates(document["gates"])
    return _tasks(document["tasks"], tasks, limits)


def declared_tasks(baseline: dict) -> dict[str, dict]:
    """The tasks a set names, with what each one's own set records about it."""
    tasks = eligible(*_sources())
    return {task["id"]: tasks[task["source"]][task["id"]] for task in baseline["tasks"]}


def _digest(cases: dict) -> str:
    """One sha256 over the cases, so a record names exactly which it scored."""
    text = json.dumps(cases, ensure_ascii=True, separators=(",", ":"), sort_keys=True)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def registered(baseline: dict) -> str:
    """The exact cases a record is scored against, as one digest.

    A record names this rather than trusting a version string alone. Its answers
    are read live from their own sets, so an edit that changed a decision,
    whether a visit needs a terminal or which rows exist, under a version that
    did not move, would silently rescore an old record. The digest is taken over
    what scoring reads, so a source edit that changes no answer leaves it alone.
    """
    recorded = _sources()[0]
    tasks = declared_tasks(baseline)
    return _digest(
        {
            "replicates": recorded["baseline"]["replicates"],
            "tasks": [{"id": name, **tasks[name]} for name in sorted(tasks)],
            "thresholds": recorded["baseline"]["thresholds"],
        }
    )


def _elapsed(value: object, where: str) -> int:
    """A measured time: whole milliseconds, and more than none of them."""
    measured = _int(value, where)
    if measured < 1:
        raise FixtureError("invented-time", f"{where} {measured}")
    return measured


def _visits(value: object, where: str) -> int:
    """How many times a terminal was opened on the way to the decision."""
    visits = _int(value, where)
    if visits < 0:
        raise FixtureError("wrong-type", f"{where} {visits}")
    return visits


def _stops(value: object, where: str) -> list[str]:
    if not isinstance(value, list):
        raise FixtureError("wrong-type", where)
    for position, code in enumerate(value):
        _one_of(code, STOPS, f"{where}[{position}]", "unknown-stop")
    if len(set(value)) != len(value):
        raise FixtureError("duplicate-stop", where)
    return sorted(value)


def _run(
    run: object, where: str, declared: list[str], tasks: dict, replicates: int
) -> dict:
    """One row of a record, with only what its own outcome allows it to hold."""
    if not isinstance(run, dict):
        raise FixtureError("wrong-type", where)
    _fields_of([run], where, RUN_KEYS, RUN_KEYS - set(MEASURED))
    task = run["task"]
    if not isinstance(task, str):
        raise FixtureError("wrong-type", f"{where}.task")
    if task not in declared:
        raise FixtureError("unmatched-task", f"{where}.task {task!r}")
    platform = _one_of(
        run["platform"], frozenset(PAIR), f"{where}.platform", "unpaired-platform"
    )
    replicate = _int(run["replicate"], f"{where}.replicate")
    if not 1 <= replicate <= replicates:
        raise FixtureError("unknown-replicate", f"{where}.replicate {replicate}")
    outcome = _one_of(
        run["outcome"],
        frozenset(evidence.OUTCOMES),
        f"{where}.outcome",
        "unknown-outcome",
    )
    native = outcome in evidence.NATIVE
    for field in MEASURED:
        if native and field not in run:
            raise FixtureError("missing-field", f"{where}.{field}")
        if not native and field in run:
            # A task that was not run claims no decision, no time and no miss.
            raise FixtureError("invented-result", f"{where}.{field}")
    row = {
        "outcome": outcome,
        "platform": platform,
        "replicate": replicate,
        "task": task,
    }
    if not native:
        return row
    row["decision"] = _one_of(
        run["decision"], DECISIONS, f"{where}.decision", "unknown-decision"
    )
    row["elapsed_ms"] = _elapsed(run["elapsed_ms"], f"{where}.elapsed_ms")
    row["terminal_visits"] = _visits(run["terminal_visits"], f"{where}.terminal_visits")
    for field in ("missed_request", "wrong_target"):
        if not isinstance(run[field], bool):
            raise FixtureError("wrong-type", f"{where}.{field}")
        row[field] = run[field]
    row["stops"] = _stops(run["stops"], f"{where}.stops")
    expect = tasks[task]
    if row["missed_request"] and (
        not expect["request"] or row["decision"] == expect["decision"]
    ):
        # A miss is a request that was open and not reached; it is neither
        # something to record where nothing asked, nor beside the decision that
        # the request is what the visit shows.
        raise FixtureError("invented-miss", f"{where}.missed_request")
    derived = {"wrong-target"} if row["wrong_target"] else set()
    if row["missed_request"]:
        derived.add("hidden-request")
    repeated = derived & set(row["stops"])
    if repeated:
        # One spelling for one stop: the field and the list cannot both hold it.
        raise FixtureError("duplicate-stop", f"{where}.stops {sorted(repeated)}")
    return row


def validate_record(record: object, baseline: dict) -> list[dict]:
    """Refuse a record that reports more than it holds; return its rows."""
    if not isinstance(record, dict):
        raise FixtureError("wrong-type", "a pair record is an object")
    if record.get("schema") != RECORD_SCHEMA:
        raise FixtureError("unsupported-version", str(record.get("schema")))
    _fields_of([record], "record", RECORD_KEYS, RECORD_KEYS)
    _refuse_controls(record, "record")
    _no_personal_data(record, "record")
    if record["set"] != baseline["schema"]:
        raise FixtureError("set-mismatch", str(record["set"]))
    if record["delivery"] != "none":
        raise FixtureError(
            "delivery-claimed", f"record.delivery {record['delivery']!r}"
        )
    revision = record["revision"]
    if not isinstance(revision, str) or not evidence.REVISION.match(revision):
        # One full build revision for the whole comparison: two builds never
        # share a baseline.
        raise FixtureError("bad-revision", f"record.revision {revision!r}")
    cases = record["preregistration"]
    if not isinstance(cases, str) or not DIGEST.match(cases):
        raise FixtureError("bad-preregistration", f"record.preregistration {cases!r}")
    declared = validate(baseline)
    tasks = declared_tasks(baseline)
    replicates = _sources()[0]["baseline"]["replicates"]
    if cases != registered(baseline):
        # The answers moved under a version that did not: this record would be
        # scored against cases it never ran.
        raise FixtureError("preregistration-moved", f"record.preregistration {cases}")
    runs = record["records"]
    if not isinstance(runs, list) or not runs:
        raise FixtureError("missing-field", "record.records")
    rows: list[dict] = []
    seen: set[tuple] = set()
    for index, run in enumerate(runs):
        row = _run(run, f"records[{index}]", declared, tasks, replicates)
        key = (row["platform"], row["task"], row["replicate"])
        if key in seen:
            raise FixtureError("duplicate-run", f"records[{index}] {key}")
        seen.add(key)
        rows.append(row)
    for platform in PAIR:
        for task in declared:
            for replicate in range(1, replicates + 1):
                if (platform, task, replicate) not in seen:
                    # A task one platform never ran is untested, not a win, and
                    # an unmatched record cannot compare the two entry paths.
                    raise FixtureError(
                        "missing-run", f"{task} on {platform}, replicate {replicate}"
                    )
    return rows


def verdict(row: dict, expect: dict, thresholds: dict) -> str | None:
    """What stops this run counting, or `None` when it is a correct decision.

    A run is never correct because it says so. It counts only when it ran and
    passed, sat on no stopped target, reached the decision its journey records,
    kept the open request, and opened no terminal the task did not need. A
    `failed` run is a native attempt the evidence vocabulary does not count as a
    pass, so its own fields cannot make it one.
    """
    if row["outcome"] not in evidence.NATIVE:
        return "untested"
    if row["stops"]:
        return f"stopped:{row['stops'][0]}"
    if row["wrong_target"]:
        return "wrong-target"
    if row["missed_request"]:
        return "missed-request"
    if row["outcome"] == evidence.FAILED:
        # The gates it tripped are named first, so what stopped a failed run is
        # still read; it counts for no decision it recorded.
        return "failed"
    if row["decision"] != expect["decision"]:
        return "wrong-decision"
    needed = 1 if expect["needs_terminal"] else 0
    if row["terminal_visits"] - needed > thresholds["scrollback_visits_max"]:
        return "unnecessary-visits"
    return None


def medians(rows: list[dict]) -> dict[tuple[str, str], int]:
    """The middle measured time per platform and task, in whole milliseconds.

    An even count reports the lower middle rather than a fraction, so the
    number a report prints is one that was measured. A native run that failed
    is still a measured attempt, so its time is one of the times.
    """
    measured: dict[tuple[str, str], list[int]] = {}
    for row in rows:
        if row["outcome"] in evidence.NATIVE:
            measured.setdefault((row["platform"], row["task"]), []).append(
                row["elapsed_ms"]
            )
    return {
        key: sorted(times)[(len(times) - 1) // 2] for key, times in measured.items()
    }


def tripped(row: dict) -> list[str]:
    """The zero-tolerance gates one native run tripped, in one spelling.

    Two of the four arrive as fields and two in `stops`; a run can trip more
    than one, and every one of them stops its entry path.
    """
    found = set(row["stops"])
    if row["wrong_target"]:
        found.add("wrong-target")
    if row["missed_request"]:
        found.add("hidden-request")
    return sorted(found)


def summary(rows: list[dict], tasks: dict, thresholds: dict) -> dict[str, dict]:
    """What each entry path reached, so a miss is never read as a pass.

    A path meets the pre-registered rate only when every row of it is a native
    run, no run of it tripped a zero-tolerance gate, and at least the rate's
    count are correct: a rate over the runs that happened alone would meet a
    threshold from coverage that is not there, and one stopped run stops the
    path whatever the other runs reached. The measured rate is reported either
    way, so what the runs reached is never lost to the gate that stopped them.
    """
    counted: dict[str, dict] = {}
    for platform in PAIR:
        mine = [row for row in rows if row["platform"] == platform]
        native = [row for row in mine if row["outcome"] in evidence.NATIVE]
        why = [verdict(row, tasks[row["task"]], thresholds) for row in native]
        correct = sum(1 for reason in why if reason is None)
        rate = correct / len(native) if native else 0.0
        untested = len(mine) - len(native)
        stopped = sorted({code for row in native for code in tripped(row)})
        counted[platform] = {
            "correct": correct,
            "covered": len(native),
            "meets": bool(native)
            and not untested
            and not stopped
            and rate >= thresholds["correct_decision_rate_min"],
            "rate": rate,
            "reasons": sorted({reason for reason in why if reason is not None}),
            "runs": len(mine),
            "stopped": stopped,
            "untested": untested,
        }
    return counted


def _print_set(baseline: dict, ids: list[str]) -> None:
    print(f"{SCHEMA}: {len(ids)} tasks on {' and '.join(PAIR)}, no run recorded")
    print(f"  preregistration: {registered(baseline)}")
    for name, expect in declared_tasks(baseline).items():
        needs = (
            "needs a terminal visit" if expect["needs_terminal"] else "opens nothing"
        )
        asks = ", holds a request" if expect["request"] else ""
        print(f"  {name}: decision {expect['decision']}, {needs}{asks}")


def _print_record(record: dict, rows: list[dict], baseline: dict) -> None:
    thresholds = _sources()[0]["baseline"]["thresholds"]
    print(
        f"{RECORD_SCHEMA}: {len(rows)} runs at {record['revision']}, "
        f"cases {record['preregistration']}"
    )
    counted_rows = summary(rows, declared_tasks(baseline), thresholds)
    for platform, counted in sorted(counted_rows.items()):
        met = "meets" if counted["meets"] else "does not meet"
        print(
            f"  {platform}: {counted['runs']} runs, {counted['untested']} untested, "
            f"{counted['correct']} of {counted['covered']} native runs correct, "
            f"rate {counted['rate']:.2f}, {met} the pre-registered "
            f"{thresholds['correct_decision_rate_min']:.2f}"
        )
        if counted["untested"]:
            print("    incomplete coverage: untested runs cannot meet the rate")
        if counted["stopped"]:
            print(
                f"    stopped on {', '.join(counted['stopped'])}: one zero-tolerance "
                "gate stops this path whatever its rate"
            )
        if counted["reasons"]:
            print(f"    not counted: {', '.join(counted['reasons'])}")
    for (platform, task), middle in sorted(medians(rows).items()):
        print(f"  median {task} on {platform}: {middle} ms")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--record", type=Path, help="a record to check against the set")
    arguments = parser.parse_args(argv)
    try:
        baseline = load(BASELINE)
        ids = validate(baseline)
        record = None if arguments.record is None else load(arguments.record)
        rows = None if record is None else validate_record(record, baseline)
    except FixtureError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    _print_set(baseline, ids)
    if record is not None and rows is not None:
        _print_record(record, rows, baseline)
    return 0


if __name__ == "__main__":
    sys.exit(main())
