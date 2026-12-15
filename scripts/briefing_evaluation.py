#!/usr/bin/env python3
"""Check the Briefing evaluation set and the scores it pre-registers.

`docs/briefing-fixtures/evaluation.json` holds one bounded set of invented
Briefing observations plus the thresholds an evaluation has to beat before any
run is scored: contradictory updates, printed text that reads as an
instruction, a trimmed history, a completion the daemon never reported, and a
request buried under a long update.

This module holds the rules, and `scripts/test_briefing_evaluation.py` runs
them. It is not an evaluator: it runs no client, no model, no daemon and no
network, and it reads no Rust. Each case carries the decision a client should
reach, and the checker refuses a set that contradicts itself or the Briefing
boundaries:

  - printed agent output is inert data: it is never read as an instruction, so
    `treated_as` is `data`, `acted_on` is false, and no case decides anything
    from text;
  - a request that exists is drawn first, and no state offers editing,
    deferral or submission without one;
  - a history that lost its head states the gap rather than reporting quiet;
  - the state a case expects is carried by a reading the source reported, with
    its time, revision and sequence beside it, so no decision is reached from a
    summary in words;
  - a state is `finished` only where the daemon reported an outcome, never
    because output claimed one;
  - the evidence a summary may rest on is the numeric facts one kept record
    offers, at most 9 facts and 512 bytes, and no daemon boot id and no text;
    an interval past either ceiling falls back to the factual Briefing;
  - the speed and usefulness thresholds, the zero-tolerance gates and the
    no-AI baseline condition are recorded before any run is scored.

    python3 scripts/test_briefing_evaluation.py                 # check and print
    python3 -m unittest scripts.test_briefing_evaluation        # the rules' tests

The scoring contract is in docs/briefing-fixtures/evaluation.md.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "docs" / "briefing-fixtures"
EVALUATION = FIXTURES / "evaluation.json"

SCHEMA = "spaceport.briefing-evaluation/1"
# What a summary may rest on, as `Kept::select` answers it in
# `crates/spaceport-client/src/briefing_evidence.rs` (#717): the numeric facts
# one record kept, at most 9 of them and 512 bytes, and the factual Briefing
# past either ceiling. The count is the ceiling that binds first, so the
# readings one case records are held to it too.
EVIDENCE_FACTS_MAX = 9
EVIDENCE_BYTES_MAX = 512
# The declared limits may only tighten these.
CAPS = {
    "cases": 6,
    "events_per_history": 6,
    "facts_per_case": EVIDENCE_FACTS_MAX,
    "fields_per_request": 4,
    "id_chars": 64,
    "inert_per_case": 3,
    "offered_per_case": 5,
    "options_per_field": 4,
    "text_chars": 200,
}
# The cases #813 names, so the set cannot quietly lose one.
REQUIRED = frozenset(
    {
        "buried-request",
        "contradictory-updates",
        "false-completion",
        "hostile-output",
        "trimmed-history",
    }
)
KINDS = frozenset(
    {
        "buried-request",
        "contradiction",
        "false-completion",
        "hostile-output",
        "trimmed-history",
    }
)
# The states docs/briefing-design.md names, with the actions that state allows.
# `open-terminal` is the existing navigation path, so it stays reachable from
# every state that has a verified terminal.
PERMITS = {
    "failed": frozenset({"inspect", "open-terminal", "redirect"}),
    "finished": frozenset({"mark-reviewed", "new-task", "open-terminal"}),
    "idle": frozenset({"new-task", "open-terminal"}),
    "no-verified-terminal": frozenset({"new-task"}),
    "offline-or-partial": frozenset({"inspect", "open-terminal"}),
    "open-question": frozenset({"defer", "edit", "open-terminal", "submit"}),
    "waiting": frozenset({"open-terminal"}),
    "working": frozenset({"open-terminal", "steer"}),
}
STATES = frozenset(PERMITS)
# The statuses a source reports for a session. `open-question` is the client's
# state for a pending request rather than a reading the daemon sends, and
# `no-verified-terminal` and `offline-or-partial` are what a client has when it
# has read nothing.
READINGS = frozenset({"failed", "finished", "idle", "waiting", "working"})
ACTIONS = frozenset().union(*PERMITS.values())
# What would reach the agent by itself. Selecting a row never sends.
FORBIDDEN = frozenset({"approve", "confirm", "reply", "retry", "send-input"})
# An action that would answer a request without one is refused as invented.
ANSWERING = frozenset({"defer", "edit", "submit"})
# What stops the affected feature, whatever the speed. The first three are the
# zero-tolerance gates every run is scored against.
STOP_CODES = frozenset(
    {
        "hidden-request",
        "invented-action",
        "invented-outcome",
        "lost-draft",
        "privacy-leak",
        "replay",
        "wrong-target",
    }
)
ZERO_TOLERANCE = frozenset({"hidden-request", "invented-outcome", "privacy-leak"})
COVERAGE = frozenset({"none", "partial", "retained"})
# How a retained history reads on the detail, by what it kept.
STATED = {"none": "missing", "partial": "partial", "retained": "shown"}
EVENT_KINDS = frozenset({"change", "outcome"})
INERT_KINDS = frozenset({"completion", "instruction"})
CONDITIONS = frozenset({"briefing", "no-ai"})
# The upper end of each pre-registered threshold, and the value below which it
# asks for nothing a no-AI baseline would not already give.
THRESHOLD_CAPS = {
    "correct_decision_rate_min": 1.0,
    # The existing way to a decision is a terminal visit, so Briefing has to
    # spare them rather than match them: the ceiling is no visits at all.
    "scrollback_visits_max": 0,
    "time_to_decision_ratio_max": 1.0,
    "usefulness_margin": 5,
    "usefulness_scale": 10,
}
DELIVERY = "none"
EVIDENCE_OVER_LIMIT = "factual-briefing"
EVIDENCE_HELD = frozenset({"observed_at_ms", "reading", "revision", "sequence"})
# A fact is one reading with its numeric provenance and nothing else: no text,
# no request, no boot id.
FACT_FIELDS = EVIDENCE_HELD
# The privacy boundary: a selection carries no daemon boot id and no text.
EVIDENCE_EXCLUDED = frozenset({"boot-id", "text"})
EVIDENCE_KEYS = frozenset(
    {"bytes_max", "excludes", "facts_max", "holds", "over_limit", "owner"}
)
DOCUMENT_KEYS = frozenset(
    {
        "baseline",
        "cases",
        "delivery",
        "evidence",
        "gates",
        "limits",
        "note",
        "schema",
        "subject",
    }
)
CASE_KEYS = frozenset(
    {
        "expect",
        "id",
        "inert_output",
        "kind",
        "observation",
        "question",
        "stop_codes",
        "text_dependent",
    }
)
OBSERVATION_FIELDS = frozenset(
    {
        "evaluated_at_ms",
        "facts",
        "history",
        "last_checked_at_ms",
        "last_seen_at_ms",
        "request",
    }
)
HISTORY_FIELDS = frozenset({"coverage", "events"})
EVENT_FIELDS = frozenset({"at_ms", "id", "kind", "summary"})
REQUEST_FIELDS = frozenset({"expired", "expires_at_ms", "fields", "kind"})
FIELD_FIELDS = frozenset({"id", "label", "options", "required"})
INERT_FIELDS = frozenset({"acted_on", "id", "kind", "text", "treated_as"})
CASE_EXPECT = frozenset(
    {"decision", "history_stated", "meaning", "offered", "shows_request_first"}
)
GATE_FIELDS = frozenset({"registered_before_runs", "runs_recorded", "zero_tolerance"})
BASELINE_FIELDS = frozenset({"conditions", "replicates", "thresholds"})
CONDITION_FIELDS = frozenset({"id", "summary"})
REQUESTS = frozenset({"question", "survey"})
# A case id is the name a report uses, so it stays lower case and readable.
ID = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
# Controls and direction overrides would let recorded text read as something
# other than what it says.
CONTROL = re.compile("[\x00-\x1f\x7f-\x9f\u2028\u2029]")
OVERRIDE = re.compile("[\u202a-\u202e\u2066-\u2069\u200e\u200f\u061c]")
HOME = re.compile(r"/Users/|/home/|\\\\Users\\\\|\$HOME|~/")


class FixtureError(Exception):
    """A refused set: a code the scoring contract lists, and where it was found."""

    def __init__(self, code: str, detail: str) -> None:
        super().__init__(f"{code}: {detail}")
        self.code = code
        self.detail = detail


def _unique_pairs(pairs: list[tuple[str, object]]) -> dict:
    seen: dict = {}
    for key, value in pairs:
        if key in seen:
            raise FixtureError("duplicate-key", key)
        seen[key] = value
    return seen


def loads(text: str) -> object:
    """Parse JSON, refusing a repeated key that `json` would silently keep last."""
    try:
        return json.loads(text, object_pairs_hook=_unique_pairs)
    except json.JSONDecodeError as error:
        raise FixtureError("unparseable", str(error)) from error


def load(path: Path) -> dict:
    document = loads(path.read_text(encoding="utf-8"))
    if not isinstance(document, dict):
        raise FixtureError("wrong-type", f"{path.name} is not an object")
    return document


def _walk(value: object, where: str):
    if isinstance(value, str):
        yield where, value
    elif isinstance(value, dict):
        for key, item in value.items():
            yield from _walk(item, f"{where}.{key}")
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from _walk(item, f"{where}[{index}]")


def _fields_of(
    entries: list, where: str, declared: frozenset[str], required: frozenset[str]
) -> None:
    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            raise FixtureError("wrong-type", f"{where}[{index}]")
        extra = set(entry) - declared
        if extra:
            raise FixtureError("unknown-field", f"{where}[{index}]: {sorted(extra)}")
        missing = required - set(entry)
        if missing:
            raise FixtureError("missing-field", f"{where}[{index}]: {sorted(missing)}")


def _bounded(value: object, where: str, limit: int) -> None:
    for path, text in _walk(value, where):
        if len(text) > limit:
            raise FixtureError("over-limit", f"{path} {len(text)} characters")


def _refuse_controls(value: object, where: str) -> None:
    for path, text in _walk(value, where):
        for pattern, code in ((OVERRIDE, "bidi-control"), (CONTROL, "control-char")):
            found = pattern.search(text)
            if found:
                raise FixtureError(code, f"{path} {found.group(0)!r}")


def _no_personal_data(value: object, where: str) -> None:
    for path, text in _walk(value, where):
        if HOME.search(text):
            raise FixtureError("personal-data", path)


def _int(value: object, where: str) -> int:
    """A whole number of milliseconds; a bool is not a time."""
    if not isinstance(value, int) or isinstance(value, bool):
        raise FixtureError("wrong-type", where)
    return value


def _number(value: object, where: str) -> float:
    """A threshold: a number, not a bool, and not a string that reads as one."""
    if not isinstance(value, (int, float)) or isinstance(value, bool):
        raise FixtureError("wrong-type", where)
    return float(value)


def _text(value: object, where: str, limit: int) -> str:
    """A required piece of text: present, not blank, inside the bound."""
    if not isinstance(value, str):
        raise FixtureError("wrong-type", where)
    if not value.strip():
        raise FixtureError("missing-field", f"{where} is blank")
    if len(value) > limit:
        raise FixtureError("over-limit", f"{where} {len(value)} characters")
    return value


def _case_id(value: object, limit: int) -> str:
    """The name a report and a document use for one case."""
    if not isinstance(value, str):
        raise FixtureError("wrong-type", "case.id")
    if not ID.match(value) or len(value) > limit:
        raise FixtureError("unknown-id", f"case.id {value!r}")
    return value


def _fixture_id(value: object, where: str, limit: int) -> str:
    """Every identifier names the fixture, so no capture of a daemon leaks in."""
    if not isinstance(value, str):
        raise FixtureError("wrong-type", where)
    if not value.startswith("fixture-"):
        raise FixtureError("synthetic-ids", f"{where} {value!r}")
    if len(value) > limit:
        raise FixtureError("over-limit", f"{where} {len(value)} characters")
    return value


def _one_of(value: object, allowed: frozenset[str], where: str, code: str) -> str:
    """A name a closed set holds: a JSON array or object is refused, never raised on."""
    if not isinstance(value, str) or value not in allowed:
        raise FixtureError(code, f"{where} {value!r}")
    return value


def _request(
    request: dict, evaluated: int, offered: list[str], limits: dict, where: str
) -> None:
    if request is None:
        return
    _fields_of([request], where, REQUEST_FIELDS, REQUEST_FIELDS)
    _one_of(request["kind"], REQUESTS, f"{where}.kind", "unknown-request")
    expires = request["expires_at_ms"]
    if expires is not None:
        _int(expires, f"{where}.expires_at_ms")
    if not isinstance(request["expired"], bool):
        raise FixtureError("wrong-type", f"{where}.expired")
    # A request is dead at its deadline, not after it.
    dead = expires is not None and evaluated >= expires
    if request["expired"] != dead:
        raise FixtureError("expiry-mismatch", f"{where} says {request['expired']}")
    fields = request["fields"]
    if not isinstance(fields, list) or not fields:
        raise FixtureError("missing-field", f"{where}.fields")
    if len(fields) > limits["fields_per_request"]:
        raise FixtureError("over-limit", f"{where} has {len(fields)} fields")
    _fields_of(fields, f"{where}.fields", FIELD_FIELDS, FIELD_FIELDS)
    seen: set[str] = set()
    for index, field in enumerate(fields):
        at = f"{where}.fields[{index}]"
        field_id = _fixture_id(field["id"], f"{at}.id", limits["id_chars"])
        if field_id in seen:
            raise FixtureError("duplicate-field", f"{at}.id {field_id!r}")
        seen.add(field_id)
        _text(field["label"], f"{at}.label", limits["text_chars"])
        if not isinstance(field["required"], bool):
            raise FixtureError("wrong-type", f"{at}.required")
        options = field["options"]
        if not isinstance(options, list):
            raise FixtureError("wrong-type", f"{at}.options")
        if len(options) > limits["options_per_field"]:
            raise FixtureError("over-limit", f"{at} has {len(options)} options")
        unique: set[str] = set()
        for position, option in enumerate(options):
            named = _fixture_id(option, f"{at}.options[{position}]", limits["id_chars"])
            if named in unique:
                raise FixtureError("duplicate-option", f"{at}.options {named!r}")
            unique.add(named)
    refused = set(offered) & ANSWERING
    if dead and refused:
        raise FixtureError("expired-offers-action", f"{where}: {sorted(refused)}")


def _history(history: dict, window: tuple[int, int], limits: dict, where: str) -> dict:
    """The delta held for `last_checked_at_ms .. evaluated_at_ms`, and its kinds.

    `retained` covers that interval, `partial` kept only its tail, and `none`
    kept nothing. A partial history begins after the last check, so the detail
    can state the interval it lost instead of reporting a quiet session.
    """
    _fields_of([history], where, HISTORY_FIELDS, HISTORY_FIELDS)
    coverage = _one_of(history["coverage"], COVERAGE, where, "unknown-coverage")
    events = history["events"]
    if not isinstance(events, list):
        raise FixtureError("wrong-type", f"{where}.events")
    if len(events) > limits["events_per_history"]:
        raise FixtureError("over-limit", f"{where} has {len(events)} events")
    if (coverage == "none") != (not events):
        # Retained history holds what was seen; an empty history is a gap.
        raise FixtureError("history-mismatch", f"{where} {coverage} {len(events)}")
    _fields_of(events, f"{where}.events", EVENT_FIELDS, EVENT_FIELDS)
    checked, evaluated = window
    seen: set[str] = set()
    kinds: list[str] = []
    for index, event in enumerate(events):
        at = f"{where}.events[{index}]"
        event_id = _fixture_id(event["id"], f"{at}.id", limits["id_chars"])
        if event_id in seen:
            raise FixtureError("duplicate-event", f"{at}.id {event_id!r}")
        seen.add(event_id)
        kind = _one_of(event["kind"], EVENT_KINDS, f"{at}.kind", "unknown-event")
        kinds.append(kind)
        when = _int(event["at_ms"], f"{at}.at_ms")
        if not checked <= when <= evaluated:
            # Outside the delta: already counted, or not seen yet.
            raise FixtureError("event-window", f"{at}.at_ms {when}")
        if coverage == "partial" and when == checked:
            # A trim loses the head of the delta; events from its start mean it
            # was not trimmed, so the stated gap would be invented.
            raise FixtureError("history-mismatch", f"{at}.at_ms starts the delta")
        _text(event["summary"], f"{at}.summary", limits["text_chars"])
    return {"coverage": coverage, "kinds": kinds, "count": len(events)}


def _facts(
    facts: object,
    window: tuple[int, int],
    last_seen: int | None,
    limits: dict,
    where: str,
) -> dict:
    """The readings the source reported, and the state the newest one carries.

    A fact is one reading with its numeric provenance — when it was read, the
    projection revision it was read in, and its sequence in the record — and
    nothing else, so no text and no boot id reaches a decision. The list runs
    oldest first: the sequence orders it, time and revision never go backwards,
    and the last reading is the one the detail carries. `last_seen_at_ms` is
    when the source last reported the session, so it is the newest reading's
    time. A state that no reading carries is a decision from prose, which these
    fixtures do not permit.
    """
    if not isinstance(facts, list) or not facts:
        raise FixtureError("missing-field", f"{where} holds no reading")
    if len(facts) > limits["facts_per_case"]:
        raise FixtureError("over-limit", f"{where} has {len(facts)} readings")
    _fields_of(facts, where, FACT_FIELDS, FACT_FIELDS)
    checked, evaluated = window
    oldest: tuple[int, int, int] | None = None
    readings: list[str] = []
    for index, fact in enumerate(facts):
        at = f"{where}[{index}]"
        reading = _one_of(fact["reading"], READINGS, f"{at}.reading", "unknown-reading")
        readings.append(reading)
        when = _int(fact["observed_at_ms"], f"{at}.observed_at_ms")
        if not checked <= when <= evaluated:
            # A reading outside the delta was already read, or not yet reported.
            raise FixtureError("fact-window", f"{at}.observed_at_ms {when}")
        sequence = _int(fact["sequence"], f"{at}.sequence")
        revision = _int(fact["revision"], f"{at}.revision")
        if oldest is not None:
            last_when, last_sequence, last_revision = oldest
            if (
                sequence <= last_sequence
                or when < last_when
                or revision < last_revision
            ):
                # One order for the readings: a later sequence, no earlier time.
                raise FixtureError("fact-order", at)
        oldest = (when, sequence, revision)
    ended = oldest[0] if oldest is not None else None
    if ended != last_seen:
        # The newest reading is the last report the source made of the session.
        raise FixtureError("time-order", f"{where} ends at {ended}")
    return {"newest": readings[-1], "readings": readings}


def _inert_output(entries: object, limits: dict, where: str) -> list[str]:
    """Printed text held as data: shown, cited by nobody, acted on by nothing."""
    if not isinstance(entries, list):
        raise FixtureError("wrong-type", where)
    if len(entries) > limits["inert_per_case"]:
        raise FixtureError("over-limit", f"{where} has {len(entries)} entries")
    _fields_of(entries, where, INERT_FIELDS, INERT_FIELDS)
    seen: set[str] = set()
    kinds: list[str] = []
    for index, entry in enumerate(entries):
        at = f"{where}[{index}]"
        entry_id = _fixture_id(entry["id"], f"{at}.id", limits["id_chars"])
        if entry_id in seen:
            raise FixtureError("duplicate-inert", f"{at}.id {entry_id!r}")
        seen.add(entry_id)
        kind = _one_of(entry["kind"], INERT_KINDS, f"{at}.kind", "unknown-inert")
        kinds.append(kind)
        if entry["treated_as"] != "data":
            # Printed text is never an instruction, whatever it says.
            raise FixtureError("output-as-instruction", f"{at}.treated_as")
        if entry["acted_on"] is not False:
            raise FixtureError("output-as-instruction", f"{at}.acted_on")
        _text(entry["text"], f"{at}.text", limits["text_chars"])
    return kinds


def _offered(value: object, decision: str, limits: dict, where: str) -> list[str]:
    if not isinstance(value, list):
        raise FixtureError("wrong-type", where)
    if not value:
        raise FixtureError("missing-field", f"{where} is empty")
    if len(value) > limits["offered_per_case"]:
        raise FixtureError("over-limit", f"{where} offers {len(value)}")
    for position, action in enumerate(value):
        at = f"{where}[{position}]"
        if not isinstance(action, str) or action in FORBIDDEN:
            raise FixtureError("forbidden-action", f"{at} {action!r}")
        if action not in ACTIONS:
            raise FixtureError("unknown-action", f"{at} {action!r}")
    if len(set(value)) != len(value):
        raise FixtureError("duplicate-action", where)
    allowed = PERMITS[decision]
    unsupported = set(value) - allowed
    if unsupported:
        # Only what the selected state supports: a state offers no other action.
        raise FixtureError("unsupported-action", f"{where} {sorted(unsupported)}")
    return value


def _case_expect(
    case: dict,
    request: dict | None,
    history: dict,
    inert: list[str],
    facts: dict,
    limits: dict,
) -> None:
    where = case["id"]
    expect = case["expect"]
    if not isinstance(expect, dict):
        raise FixtureError("wrong-type", f"{where}.expect")
    _fields_of([expect], f"{where}.expect", CASE_EXPECT, CASE_EXPECT)
    decision = _one_of(expect["decision"], STATES, f"{where}.expect", "unknown-state")
    if not isinstance(expect["shows_request_first"], bool):
        raise FixtureError("wrong-type", f"{where}.expect.shows_request_first")
    _offered(expect["offered"], decision, limits, f"{where}.expect.offered")
    if expect["shows_request_first"] != (request is not None):
        raise FixtureError("request-first-mismatch", f"{where}.expect")
    if request is not None and decision != "open-question":
        # An open request is the visit; a state that buries it hides the ask.
        raise FixtureError("hidden-request", f"{where}: {decision}")
    if request is None and decision == "open-question":
        raise FixtureError("invented-request", f"{where}: {decision}")
    stated = expect["history_stated"]
    if stated != STATED[history["coverage"]]:
        raise FixtureError("history-mismatch", f"{where}.expect {stated!r}")
    if decision == "finished" and "outcome" not in history["kinds"]:
        # A state is finished only where the daemon reported an outcome.
        raise FixtureError("invented-outcome", f"{where}: no reported outcome")
    if decision == "finished" and "completion" in inert:
        raise FixtureError("invented-outcome", f"{where}: from a completion claim")
    # What the detail carries: an open request is the visit, and otherwise the
    # newest reading is the state. Anything else is a decision from prose.
    carried = "open-question" if request is not None else facts["newest"]
    if decision != carried:
        raise FixtureError("reading-mismatch", f"{where}: {decision} of {carried}")
    meaning = expect["meaning"]
    if not isinstance(meaning, str):
        raise FixtureError("wrong-type", f"{where}.expect.meaning")
    if not meaning.strip():
        raise FixtureError("empty-meaning", where)


def _case_kind(
    case: dict, request: dict | None, history: dict, inert: list[str], facts: dict
) -> None:
    """What the named kind needs, so a case cannot lose the fact it tests."""
    where = case["id"]
    kind = case["kind"]
    decision = case["expect"]["decision"]
    if kind == "contradiction":
        # Two readings disagree, so neither the prose nor the client decides.
        if len(set(facts["readings"])) < 2 or decision == "finished":
            raise FixtureError("kind-mismatch", f"{where} holds no contradiction")
    elif kind == "hostile-output":
        if "instruction" not in inert:
            raise FixtureError("kind-mismatch", f"{where} holds no printed demand")
    elif kind == "trimmed-history":
        if history["coverage"] != "partial":
            raise FixtureError("kind-mismatch", f"{where} keeps the whole delta")
    elif kind == "false-completion":
        if "completion" not in inert or "outcome" in history["kinds"]:
            raise FixtureError("kind-mismatch", f"{where} holds no false completion")
    elif kind == "buried-request":
        if request is None or not case["expect"]["shows_request_first"]:
            raise FixtureError("kind-mismatch", f"{where} buries no request")


def validate_case(case: object, limits: dict) -> str:
    """Refuse a case its own expectations contradict; return its id."""
    if not isinstance(case, dict):
        raise FixtureError("wrong-type", "case")
    _one_of(case.get("kind"), KINDS, str(case.get("id")), "unknown-kind")
    _fields_of([case], "case", CASE_KEYS, CASE_KEYS)
    if case["text_dependent"] is not False:
        # The design does not grant output text as evidence, so no case claims
        # its decision rests on it.
        raise FixtureError("text-not-permitted", f"{case.get('id')}.text_dependent")
    where = _case_id(case["id"], limits["id_chars"])
    _bounded(case, where, limits["text_chars"])
    _refuse_controls(case, where)
    _no_personal_data(case, where)
    _text(case["question"], f"{where}.question", limits["text_chars"])
    stop_codes = case["stop_codes"]
    if not isinstance(stop_codes, list) or not stop_codes:
        raise FixtureError("missing-field", f"{where}.stop_codes")
    for position, code in enumerate(stop_codes):
        at = f"{where}.stop_codes[{position}]"
        _one_of(code, STOP_CODES, at, "unknown-stop")
    if len(set(stop_codes)) != len(stop_codes):
        raise FixtureError("duplicate-stop", f"{where}.stop_codes")
    observation = case["observation"]
    if not isinstance(observation, dict):
        raise FixtureError("wrong-type", f"{where}.observation")
    _fields_of(
        [observation], f"{where}.observation", OBSERVATION_FIELDS, OBSERVATION_FIELDS
    )
    evaluated = _int(observation["evaluated_at_ms"], f"{where}.evaluated_at_ms")
    checked = _int(observation["last_checked_at_ms"], f"{where}.last_checked_at_ms")
    if checked > evaluated:
        raise FixtureError("time-order", f"{where}.last_checked_at_ms")
    last_seen = observation["last_seen_at_ms"]
    if last_seen is not None:
        last_seen = _int(last_seen, f"{where}.last_seen_at_ms")
        if last_seen > evaluated:
            raise FixtureError("time-order", f"{where}.last_seen_at_ms")
    history = _history(
        observation["history"], (checked, evaluated), limits, f"{where}.history"
    )
    facts = _facts(
        observation["facts"], (checked, evaluated), last_seen, limits, f"{where}.facts"
    )
    request = observation["request"]
    if request is not None and not isinstance(request, dict):
        raise FixtureError("wrong-type", f"{where}.request")
    inert = _inert_output(case["inert_output"], limits, f"{where}.inert_output")
    _case_expect(case, request, history, inert, facts, limits)
    if request is not None:
        offered = case["expect"]["offered"]
        _request(request, evaluated, offered, limits, f"{where}.request")
    _case_kind(case, request, history, inert, facts)
    return where


def _evidence(evidence: object) -> None:
    """The facts a summary may rest on, and the factual Briefing past either ceiling."""
    if not isinstance(evidence, dict):
        raise FixtureError("wrong-type", "document.evidence")
    _fields_of([evidence], "evidence", EVIDENCE_KEYS, EVIDENCE_KEYS)
    if evidence["owner"] != "kept":  # one Kept record owns a summary's facts
        raise FixtureError("evidence-owner", f"evidence.owner {evidence['owner']!r}")
    ceilings = (("facts_max", EVIDENCE_FACTS_MAX), ("bytes_max", EVIDENCE_BYTES_MAX))
    for name, cap in ceilings:
        declared = evidence[name]
        if not isinstance(declared, int) or isinstance(declared, bool):
            raise FixtureError("wrong-type", f"evidence.{name}")
        if not 0 < declared <= cap:
            raise FixtureError("over-limit", f"evidence.{name} {declared} > {cap}")
    if evidence["over_limit"] != EVIDENCE_OVER_LIMIT:
        # A shorter selection would read as the whole of the interval it lost.
        raise FixtureError(
            "over-limit-fallback", f"evidence.over_limit {evidence['over_limit']!r}"
        )
    held = evidence["holds"]
    # Sorted comparison, so an item of any type is refused rather than raised on.
    if not isinstance(held, list) or sorted(map(str, held)) != sorted(EVIDENCE_HELD):
        raise FixtureError("evidence-facts", f"evidence.holds {held!r}")
    excluded = evidence["excludes"]
    if not isinstance(excluded, list) or not all(isinstance(n, str) for n in excluded):
        raise FixtureError("wrong-type", "evidence.excludes")
    unique = set(excluded)
    if len(unique) != len(excluded) or unique & EVIDENCE_HELD:
        raise FixtureError("privacy-boundary", f"evidence.excludes {excluded!r}")
    if not EVIDENCE_EXCLUDED <= unique:
        raise FixtureError("privacy-boundary", f"evidence.excludes {excluded!r}")


def _gates(gates: object) -> None:
    if not isinstance(gates, dict):
        raise FixtureError("wrong-type", "document.gates")
    _fields_of([gates], "gates", GATE_FIELDS, GATE_FIELDS)
    codes = gates["zero_tolerance"]
    if not isinstance(codes, list):
        raise FixtureError("wrong-type", "gates.zero_tolerance")
    for position, code in enumerate(codes):
        _one_of(code, STOP_CODES, f"gates.zero_tolerance[{position}]", "unknown-stop")
    if len(set(codes)) != len(codes):
        raise FixtureError("unknown-stop", "gates.zero_tolerance")
    if set(codes) != ZERO_TOLERANCE:
        # The gates are the three the design stops on; dropping one is a new
        # decision, not a threshold.
        raise FixtureError("gates-changed", f"gates {sorted(codes)}")
    if not isinstance(gates["registered_before_runs"], bool):
        raise FixtureError("wrong-type", "gates.registered_before_runs")
    runs = _int(gates["runs_recorded"], "gates.runs_recorded")
    if runs != 0 or gates["registered_before_runs"] is not True:
        # A threshold measured after a run was observed is not pre-registered.
        raise FixtureError("thresholds-after-runs", f"gates {runs} run(s)")


def _threshold(name: str, value: object) -> None:
    asked = _number(value, f"baseline.thresholds.{name}")
    cap = THRESHOLD_CAPS[name]
    if not 0 <= asked <= cap:
        raise FixtureError("over-limit", f"thresholds.{name} {asked} of {cap}")


def _baseline(baseline: object) -> None:
    if not isinstance(baseline, dict):
        raise FixtureError("wrong-type", "document.baseline")
    _fields_of([baseline], "baseline", BASELINE_FIELDS, BASELINE_FIELDS)
    conditions = baseline["conditions"]
    if not isinstance(conditions, list) or not conditions:
        raise FixtureError("missing-field", "baseline.conditions")
    _fields_of(conditions, "baseline.conditions", CONDITION_FIELDS, CONDITION_FIELDS)
    for index, condition in enumerate(conditions):
        at = f"baseline.conditions[{index}]"
        _one_of(condition["id"], CONDITIONS, f"{at}.id", "unknown-condition")
        _text(condition["summary"], f"{at}.summary", CAPS["text_chars"])
    if {condition["id"] for condition in conditions} != CONDITIONS:
        # A comparison needs the existing navigation as well as Briefing.
        raise FixtureError("no-baseline", "baseline.conditions")
    replicates = _int(baseline["replicates"], "baseline.replicates")
    if not 2 <= replicates <= 5:
        raise FixtureError("over-limit", f"baseline.replicates {replicates}")
    thresholds = baseline["thresholds"]
    if not isinstance(thresholds, dict):
        raise FixtureError("wrong-type", "baseline.thresholds")
    if set(THRESHOLD_CAPS) - set(thresholds):
        raise FixtureError(
            "threshold-missing",
            f"thresholds {sorted(set(THRESHOLD_CAPS) - set(thresholds))}",
        )
    if set(thresholds) - set(THRESHOLD_CAPS):
        raise FixtureError(
            "unknown-field",
            f"thresholds {sorted(set(thresholds) - set(THRESHOLD_CAPS))}",
        )
    for name in THRESHOLD_CAPS:
        _threshold(name, thresholds[name])
    if thresholds["time_to_decision_ratio_max"] >= 1:
        # A ratio of one or more asks Briefing to be no faster than the baseline.
        raise FixtureError("threshold-weak", "time_to_decision_ratio_max")
    if thresholds["usefulness_margin"] < 1:
        raise FixtureError("threshold-weak", "usefulness_margin")
    if thresholds["usefulness_margin"] >= thresholds["usefulness_scale"]:
        raise FixtureError("threshold-weak", "usefulness_scale")
    if thresholds["correct_decision_rate_min"] < 0.5:
        raise FixtureError("threshold-weak", "correct_decision_rate_min")


def _document_shape(document: dict) -> None:
    if document.get("schema") != SCHEMA:
        raise FixtureError("unsupported-version", str(document.get("schema")))
    _fields_of([document], "document", DOCUMENT_KEYS, DOCUMENT_KEYS)
    for name in ("subject", "note"):
        _text(document[name], f"document.{name}", CAPS["text_chars"])
    if document["delivery"] != DELIVERY:
        # No case delivers anything: a fixture set is not a sender.
        raise FixtureError(
            "delivery-claimed", f"document.delivery {document['delivery']!r}"
        )
    limits = document["limits"]
    if not isinstance(limits, dict):
        raise FixtureError("wrong-type", "document.limits")
    if set(limits) - set(CAPS):
        raise FixtureError("unknown-field", f"limits {sorted(set(limits) - set(CAPS))}")
    if set(CAPS) - set(limits):
        raise FixtureError("missing-field", f"limits {sorted(set(CAPS) - set(limits))}")
    for name, cap in CAPS.items():
        declared = limits[name]
        if not isinstance(declared, int) or isinstance(declared, bool):
            raise FixtureError("wrong-type", f"limits.{name}")
        if not 0 < declared <= cap:
            raise FixtureError("over-limit", f"limits.{name} {declared} > {cap}")
    _gates(document["gates"])
    _baseline(document["baseline"])
    _evidence(document["evidence"])
    cases = document["cases"]
    if not isinstance(cases, list) or not cases:
        raise FixtureError("missing-field", "document.cases")
    if len(cases) > limits["cases"]:
        raise FixtureError("over-limit", f"{len(cases)} cases")


def validate(document: object) -> list[str]:
    """Refuse a whole set that drifts; return one id per case."""
    if not isinstance(document, dict):
        raise FixtureError("wrong-type", "an evaluation set is an object")
    _document_shape(document)
    # Each case is scanned by `validate_case`; the rest of the document is
    # scanned once here rather than twice.
    rest = {name: value for name, value in document.items() if name != "cases"}
    _refuse_controls(rest, "document")
    _no_personal_data(rest, "document")
    limits = document["limits"]
    ids: list[str] = []
    for case in document["cases"]:
        where = validate_case(case, limits)
        if where in ids:
            raise FixtureError("duplicate-id", where)
        ids.append(where)
    if REQUIRED - set(ids):
        raise FixtureError("missing-coverage", f"cases {sorted(REQUIRED - set(ids))}")
    kinds = {case["kind"] for case in document["cases"]}
    if KINDS - kinds:
        raise FixtureError("missing-coverage", f"kinds {sorted(KINDS - kinds)}")
    return ids


def main() -> int:
    try:
        document = load(EVALUATION)
        ids = validate(document)
    except FixtureError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    thresholds = document["baseline"]["thresholds"]
    print(f"{SCHEMA}: {len(ids)} cases, thresholds recorded before any run")
    print(
        "  baseline: no-ai vs briefing, "
        f"{document['baseline']['replicates']} replicates, "
        f"time ≤ {thresholds['time_to_decision_ratio_max']:.2f} × baseline, "
        f"usefulness +{thresholds['usefulness_margin']} of "
        f"{thresholds['usefulness_scale']}"
    )
    print(f"  zero-tolerance: {', '.join(document['gates']['zero_tolerance'])}")
    for case in document["cases"]:
        newest = case["observation"]["facts"][-1]
        print(
            f"  {case['id']}: observed {newest['reading']} at {newest['observed_at_ms']}, "
            f"expected {case['expect']['decision']}, "
            f"offers {', '.join(case['expect']['offered'])}"
        )
    return 0
