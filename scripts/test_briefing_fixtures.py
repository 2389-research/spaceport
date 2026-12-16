#!/usr/bin/env python3
"""Check the synthetic Briefing journeys and the decisions they record.

`docs/briefing-fixtures/journeys.json` holds one bounded, versioned set of
invented journeys for Briefing: the same display name and pane id on another
host, a rebooted daemon, a replaced pane, a replaced conversation in the same
pane, a conversation with no pane that comes back unchanged, a display-only
rename, a connection that restarted, a pending full survey, a deadline that has
passed, a request with no deadline and a session with no retained history.

This checks fixture data and its invariants. It is not a router: it never
decides whether a reading is a conversation, a terminal or stale, and it reads
no Rust. Each journey carries the decision a client should reach, and the
checker refuses a set that contradicts itself or the Briefing boundaries:

  - a draft or an answer may only be carried where host, place and the
    identified conversation all agree;
  - a reading compared across a restart of the connection is stale, whatever
    else still agrees;
  - a stale reading opens nothing, and a terminal is only opened where the
    reading still has a place: the place the recording named for a compared
    reading, and the observed session's own place for an observation;
  - a reading that is the same session is never recorded as a replacement, and
    the same place in one generation is never recorded as stale;
  - selecting a journey never sends, and no journey offers raw input;
  - a request at or past its deadline offers no editing, deferral or
    submission, an undated one never expires, and a gap is stated rather than
    drawn as nothing happened;
  - an observation with no request offers no editing, deferral or submission:
    marking a reading reviewed is a mark on the reading, not an answer to a
    question that does not exist.

It validates the schema and the closed vocabularies, that every identifier is
synthetic, the bounds, the time windows and the expectation table. A value of
another type is refused by type before it reaches a lookup, so a list where a
word belongs draws a code rather than a traceback. It needs no build, no
daemon, no client, no device and no network.

    python3 scripts/test_briefing_fixtures.py

The fixture contract is in docs/briefing-fixtures/README.md.
"""

from __future__ import annotations

import json
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "docs" / "briefing-fixtures"
JOURNEYS = FIXTURES / "journeys.json"
MALFORMED = FIXTURES / "malformed.json"

SCHEMA = "spaceport.briefing-fixtures/1"
# The declared limits may only tighten these.
CAPS = {
    "events_per_history": 6,
    "fields_per_request": 6,
    "id_chars": 64,
    "journeys": 12,
    "offered_per_journey": 6,
    "options_per_field": 6,
    "text_chars": 200,
}
# The journeys #722 names, so the set cannot quietly lose one.
REQUIRED = frozenset(
    {
        "collision-same-name-other-host",
        "display-only-rename",
        "expired-question",
        "generation-restart",
        "missing-history",
        "no-expiry-question",
        "pane-less-replacement",
        "pane-less-return",
        "pending-full-survey",
        "reboot-reuses-pane",
        "replaced-conversation-in-place",
        "replaced-pane",
    }
)
KINDS = frozenset({"session-key", "observation"})
PLACES = frozenset({"herdr", "none"})
PROVIDERS = frozenset({"claude", "codex", "pi"})
MATCHES = frozenset({"conversation", "terminal", "stale"})
# What each match word keeps with the recording: its draft and its answers.
# Whether a reading navigates follows the place it names, never these flags: an
# unplaced conversation keeps its draft and opens no terminal, so a kept draft
# is no evidence of a terminal to open.
CARRIES = {
    "conversation": (True, True),
    "terminal": (False, False),
    "stale": (False, False),
}
HISTORY = frozenset({"retained", "none"})
STATED = frozenset({"shown", "missing"})
REQUESTS = frozenset({"question", "survey"})
# What Briefing may offer over an observed session.
ACTIONS = frozenset({"defer", "edit", "open_terminal", "review", "submit"})
# What would reach the agent by itself. Selecting a row never sends.
FORBIDDEN = frozenset({"approve", "confirm", "reply", "replay", "retry", "send_input"})
# The actions that answer a request. Each needs a request to answer, and an
# expired one is closed to all of them.
ANSWERS = frozenset({"defer", "edit", "submit"})
DELIVERY = "none"
DOCUMENT_KEYS = frozenset(
    {"delivery", "journeys", "limits", "note", "schema", "subject"}
)
SESSION_KEYS = frozenset(
    {"expect", "generation", "id", "kind", "live", "question", "recorded"}
)
OBSERVATION_KEYS = frozenset(
    {"expect", "id", "kind", "observation", "observed_session", "question"}
)
KEY_FIELDS = frozenset({"conversation", "display_name", "host", "place"})
PLACE_FIELDS = frozenset({"boot", "kind", "pane"})
CONVERSATION_FIELDS = frozenset({"provider", "session"})
GENERATION_FIELDS = frozenset({"now", "read"})
SESSION_EXPECT = frozenset(
    {"carry_answers", "carry_draft", "match", "meaning", "navigate"}
)
OBSERVATION_EXPECT = frozenset(
    {"history_stated", "meaning", "offered", "shows_expiry", "shows_request_first"}
)
OBSERVATION_FIELDS = frozenset(
    {"evaluated_at_ms", "history", "last_checked_at_ms", "last_seen_at_ms", "request"}
)
REQUEST_FIELDS = frozenset({"expired", "expires_at_ms", "fields", "kind"})
FIELD_FIELDS = frozenset({"id", "label", "options", "required"})
HISTORY_FIELDS = frozenset({"coverage", "events"})
EVENT_FIELDS = frozenset({"at_ms", "id", "summary"})
# A journey id is the name a report uses, so it stays lower case and readable.
ID = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
# Controls and direction overrides would let recorded text read as something
# other than what it says.
CONTROL = re.compile("[\x00-\x1f\x7f-\x9f\u2028\u2029]")
OVERRIDE = re.compile("[\u202a-\u202e\u2066-\u2069\u200e\u200f\u061c]")
HOME = re.compile(r"/Users/|/home/|\\\\Users\\\\|\$HOME|~/")


class FixtureError(Exception):
    """A refused fixture: a code the README lists, and where it was found."""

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


def _word(value: object, where: str, words: frozenset[str], unknown: str) -> str:
    """One word from a closed vocabulary: a list or a number is not a word.

    The vocabulary is looked up only once the value is text, so a malformed type
    in that slot is refused by type instead of reaching the lookup.
    """
    if not isinstance(value, str):
        raise FixtureError("wrong-type", where)
    if value not in words:
        raise FixtureError(unknown, f"{where} {value!r}")
    return value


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


def _text(value: object, where: str, limit: int) -> str:
    """A required piece of text: present, not blank, inside the bound."""
    if not isinstance(value, str):
        raise FixtureError("wrong-type", where)
    if not value.strip():
        raise FixtureError("missing-field", f"{where} is blank")
    if len(value) > limit:
        raise FixtureError("over-limit", f"{where} {len(value)} characters")
    return value


def _journey_id(value: object, limit: int) -> str:
    """The name a report and a document use for one journey."""
    if not isinstance(value, str):
        raise FixtureError("wrong-type", "journey.id")
    if not ID.match(value) or len(value) > limit:
        raise FixtureError("unknown-id", f"journey.id {value!r}")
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


def _place(key: dict, where: str, limits: dict) -> dict:
    place = key["place"]
    _fields_of([place], f"{where}.place", PLACE_FIELDS, PLACE_FIELDS)
    kind = _word(place["kind"], f"{where}.place", PLACES, "unknown-place")
    if kind == "herdr":
        limits_id = limits["id_chars"]
        _fixture_id(place["boot"], f"{where}.place.boot", limits_id)
        _fixture_id(place["pane"], f"{where}.place.pane", limits_id)
    elif place["boot"] is not None or place["pane"] is not None:
        # A place that is not a pane names no pane; an id here would be guessed.
        raise FixtureError("unknown-place", f"{where}.place carries a pane id")
    return place


def _conversation(key: dict, where: str, limits: dict) -> dict | None:
    conversation = key["conversation"]
    if conversation is None:
        return None
    _fields_of(
        [conversation],
        f"{where}.conversation",
        CONVERSATION_FIELDS,
        CONVERSATION_FIELDS,
    )
    _word(
        conversation["provider"],
        f"{where}.conversation",
        PROVIDERS,
        "unknown-provider",
    )
    _fixture_id(
        conversation["session"], f"{where}.conversation.session", limits["id_chars"]
    )
    return conversation


def key_shape(key: object, where: str, limits: dict) -> dict:
    """A session key: the host, the place in its daemon, and the conversation."""
    if not isinstance(key, dict):
        raise FixtureError("wrong-type", where)
    _fields_of([key], where, KEY_FIELDS, KEY_FIELDS)
    _fixture_id(key["host"], f"{where}.host", limits["id_chars"])
    place = _place(key, where, limits)
    conversation = _conversation(key, where, limits)
    _text(key["display_name"], f"{where}.display_name", limits["text_chars"])
    if place["kind"] == "none" and conversation is None:
        raise FixtureError("no-identity", f"{where} names only a host")
    return key


def identity(key: dict) -> tuple:
    """Everything a client compares, minus the display text it must ignore."""
    place = key["place"]
    conversation = key["conversation"]
    session = (
        None
        if conversation is None
        else (
            conversation["provider"],
            conversation["session"],
        )
    )
    return (key["host"], place["kind"], place["boot"], place["pane"], session)


def _consequence(expect: dict, where: str) -> tuple[bool, bool, bool]:
    for name in ("navigate", "carry_draft", "carry_answers"):
        if not isinstance(expect[name], bool):
            raise FixtureError("wrong-type", f"{where}.{name}")
    return (expect["navigate"], expect["carry_draft"], expect["carry_answers"])


def _generation(generation: object, where: str) -> tuple[int, int]:
    """The connection counter a recording was made in, and the one read now.

    The counter says how many times the connection to one host has started, and
    it is compared beside the key rather than inside it: a pane and a
    conversation read after a restart are not the recording of before it.
    """
    if not isinstance(generation, dict):
        raise FixtureError("wrong-type", where)
    _fields_of([generation], where, GENERATION_FIELDS, GENERATION_FIELDS)
    counts: list[int] = []
    for name in ("read", "now"):
        count = _int(generation[name], f"{where}.{name}")
        if count < 0:
            # A count of starts begins at zero and never runs backwards.
            raise FixtureError("generation-order", f"{where}.{name} {count}")
        counts.append(count)
    return (counts[0], counts[1])


def _session_expect(journey: dict, limits: dict) -> None:
    where = journey["id"]
    recorded = key_shape(journey["recorded"], f"{where}.recorded", limits)
    live = key_shape(journey["live"], f"{where}.live", limits)
    read, now = _generation(journey["generation"], f"{where}.generation")
    expect = journey["expect"]
    _fields_of([expect], f"{where}.expect", SESSION_EXPECT, SESSION_EXPECT)
    match = _word(expect["match"], f"{where}.expect", MATCHES, "unknown-match")
    held = _consequence(expect, f"{where}.expect")
    same_place = identity(live)[:4] == identity(recorded)[:4]
    same_key = identity(live) == identity(recorded)
    identified = (
        recorded["conversation"] is not None and live["conversation"] is not None
    )
    placed = live["place"]["kind"] != "none"
    if read != now and match != "stale":
        # The counter is meaningful only inside the window that counted it.
        raise FixtureError("generation-changed", f"{where}: {match} after a restart")
    # Nothing recorded travels to a reading that differs in any identity part.
    if any(held[1:]) and not (identified and same_key):
        raise FixtureError("carried-across-sessions", f"{where} carries nothing alike")
    if read == now and same_key and identified and match != "conversation":
        raise FixtureError("same-reading-replaced", f"{where}: {match}")
    if held[0] and not placed:
        raise FixtureError("no-place-to-navigate", f"{where}.live")
    # A terminal is opened only where the fresh reading still has the place the
    # recording named: another host, boot or pane is another terminal, and a
    # conversation with no pane has none at all.
    if match == "terminal" and not (same_place and placed):
        raise FixtureError("terminal-elsewhere", f"{where}")
    if read == now and same_place and placed and match == "stale":
        raise FixtureError("same-place-stale", where)
    if match == "stale" and any(held):
        raise FixtureError("stale-navigates", f"{where}.expect")
    wanted = (placed and match != "stale",) + CARRIES[match]
    if held != wanted:
        raise FixtureError(
            "match-carries-mismatch", f"{where}.expect {match} {list(held)}"
        )


def _request(
    request: dict, evaluated: int, offered: list[str], limits: dict, where: str
) -> None:
    _fields_of([request], where, REQUEST_FIELDS, REQUEST_FIELDS)
    _word(request["kind"], f"{where}.kind", REQUESTS, "unknown-request")
    expires = request["expires_at_ms"]
    if expires is not None:
        _int(expires, f"{where}.expires_at_ms")
    if not isinstance(request["expired"], bool):
        raise FixtureError("wrong-type", f"{where}.expired")
    # A request is dead at its deadline, not after it, and an undated one never
    # expires on the clock; either way the fields, the kind and the actions are
    # still checked below.
    expired = expires is not None and evaluated >= expires
    if request["expired"] != expired:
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
    refused = set(offered) & ANSWERS
    if expired and refused:
        raise FixtureError("expired-offers-action", f"{where}: {sorted(refused)}")


def _history(history: dict, window: tuple[int, int], limits: dict, where: str) -> int:
    """The delta held for `last_checked_at_ms .. evaluated_at_ms`, and its size.

    `retained` is what was kept for that interval, not the whole life of the
    session: an event inside it has been seen since the last check, an event
    before it was already counted, and an event read after it has not happened.
    Both ends of the interval are inside this delta.
    """
    _fields_of([history], where, HISTORY_FIELDS, HISTORY_FIELDS)
    coverage = _word(history["coverage"], where, HISTORY, "unknown-coverage")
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
    for index, event in enumerate(events):
        at = f"{where}.events[{index}]"
        event_id = _fixture_id(event["id"], f"{at}.id", limits["id_chars"])
        if event_id in seen:
            raise FixtureError("duplicate-event", f"{at}.id {event_id!r}")
        seen.add(event_id)
        when = _int(event["at_ms"], f"{at}.at_ms")
        if not checked <= when <= evaluated:
            # Outside the delta: already counted, or not seen yet.
            raise FixtureError("event-window", f"{at}.at_ms {when}")
        _text(event["summary"], f"{at}.summary", limits["text_chars"])
    return len(events)


def _observation_expect(journey: dict, limits: dict) -> None:
    where = journey["id"]
    session = key_shape(
        journey["observed_session"], f"{where}.observed_session", limits
    )
    observation = journey["observation"]
    _fields_of([observation], where, OBSERVATION_FIELDS, OBSERVATION_FIELDS)
    evaluated = _int(observation["evaluated_at_ms"], f"{where}.evaluated_at_ms")
    checked = _int(observation["last_checked_at_ms"], f"{where}.last_checked_at_ms")
    if checked > evaluated:
        raise FixtureError("time-order", f"{where}.last_checked_at_ms")
    seen = observation["last_seen_at_ms"]
    if seen is not None and _int(seen, f"{where}.last_seen_at_ms") > evaluated:
        raise FixtureError("time-order", f"{where}.last_seen_at_ms")
    expect = journey["expect"]
    _fields_of([expect], f"{where}.expect", OBSERVATION_EXPECT, OBSERVATION_EXPECT)
    offered = expect["offered"]
    if not isinstance(offered, list):
        raise FixtureError("wrong-type", f"{where}.expect.offered")
    if len(offered) > limits["offered_per_journey"]:
        raise FixtureError("over-limit", f"{where} offers {len(offered)}")
    for position, action in enumerate(offered):
        at = f"{where}.expect.offered[{position}]"
        if not isinstance(action, str) or action in FORBIDDEN:
            raise FixtureError("forbidden-action", f"{at} {action!r}")
        if action not in ACTIONS:
            raise FixtureError("unknown-action", f"{at} {action!r}")
    if len(set(offered)) != len(offered):
        raise FixtureError("duplicate-action", f"{where}.expect.offered")
    # One observation is one session, so a terminal is offered only where that
    # session has a place: a conversation with no pane has no terminal to open,
    # and its offer would prescribe opening something nothing identified.
    if session["place"]["kind"] == "none" and "open_terminal" in offered:
        raise FixtureError("no-place-to-navigate", f"{where}.expect.offered")
    stated = _word(
        expect["history_stated"], f"{where}.expect", STATED, "unknown-coverage"
    )
    events = _history(
        observation["history"], (checked, evaluated), limits, f"{where}.history"
    )
    if stated != ("shown" if events else "missing"):
        raise FixtureError("history-mismatch", f"{where}.expect {stated!r}")
    request = observation["request"]
    for name in ("shows_request_first", "shows_expiry"):
        if not isinstance(expect[name], bool):
            raise FixtureError("wrong-type", f"{where}.expect.{name}")
    if expect["shows_request_first"] != (request is not None):
        raise FixtureError("request-first-mismatch", f"{where}.expect")
    if request is None:
        # Nothing is open to be answered. A review is still a mark on the
        # reading, so only the actions that would answer a request are refused.
        answered = set(offered) & ANSWERS
        if answered:
            raise FixtureError(
                "no-request-offers-action",
                f"{where}.expect.offered: {sorted(answered)}",
            )
    else:
        _request(request, evaluated, offered, limits, f"{where}.request")
    shown = request is not None and request["expires_at_ms"] is not None
    if expect["shows_expiry"] != shown:
        raise FixtureError("expiry-mismatch", f"{where}.expect.shows_expiry")


def validate_journey(journey: object, limits: dict) -> str:
    """Refuse a journey its own expectations contradict; return its id."""
    if not isinstance(journey, dict):
        raise FixtureError("wrong-type", "journey")
    kind = _word(journey.get("kind"), "journey.kind", KINDS, "unknown-kind")
    declared = SESSION_KEYS if kind == "session-key" else OBSERVATION_KEYS
    _fields_of([journey], "journey", declared, declared)
    where = _journey_id(journey["id"], limits["id_chars"])
    _bounded(journey, where, limits["text_chars"])
    _refuse_controls(journey, where)
    _no_personal_data(journey, where)
    _text(journey["question"], f"{where}.question", limits["text_chars"])
    expect = journey["expect"]
    if not isinstance(expect, dict):
        raise FixtureError("wrong-type", f"{where}.expect")
    if kind == "session-key":
        _session_expect(journey, limits)
    else:
        _observation_expect(journey, limits)
    meaning = expect["meaning"]
    if not isinstance(meaning, str):
        raise FixtureError("wrong-type", f"{where}.expect.meaning")
    if not meaning.strip():
        raise FixtureError("empty-meaning", where)
    return where


def _document_shape(document: dict) -> None:
    if document.get("schema") != SCHEMA:
        raise FixtureError("unsupported-version", str(document.get("schema")))
    _fields_of([document], "document", DOCUMENT_KEYS, DOCUMENT_KEYS)
    for name in ("subject", "note"):
        _text(document[name], f"document.{name}", CAPS["text_chars"])
    if document["delivery"] != DELIVERY:
        # No journey delivers anything: a fixture set is not a sender.
        raise FixtureError(
            "delivery-claimed", f"document.delivery {document['delivery']!r}"
        )
    limits = document["limits"]
    if not isinstance(limits, dict):
        raise FixtureError("wrong-type", "limits")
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
    journeys = document["journeys"]
    if not isinstance(journeys, list) or not journeys:
        raise FixtureError("missing-field", "document.journeys")
    if len(journeys) > limits["journeys"]:
        raise FixtureError("over-limit", f"{len(journeys)} journeys")


def validate(document: object) -> list[str]:
    """Refuse a whole journey set that drifts; return one id per journey."""
    if not isinstance(document, dict):
        raise FixtureError("wrong-type", "a journey set is an object")
    _document_shape(document)
    # Each journey is scanned by `validate_journey`; the rest of the document is
    # scanned once here rather than twice.
    rest = {name: value for name, value in document.items() if name != "journeys"}
    _refuse_controls(rest, "document")
    _no_personal_data(rest, "document")
    limits = document["limits"]
    ids: list[str] = []
    for journey in document["journeys"]:
        where = validate_journey(journey, limits)
        if where in ids:
            raise FixtureError("duplicate-id", where)
        ids.append(where)
    if REQUIRED - set(ids):
        raise FixtureError(
            "missing-coverage", f"journeys {sorted(REQUIRED - set(ids))}"
        )
    kinds = {journey["kind"] for journey in document["journeys"]}
    if KINDS - kinds:
        raise FixtureError("missing-coverage", f"kinds {sorted(KINDS - kinds)}")
    return ids


def _apply(changed: dict, path: str, change: dict) -> None:
    """Walk one edit's path and set, or remove, what it names."""
    target = changed
    walk = path.split(".")
    for step in walk[:-1]:
        target = target[int(step)] if isinstance(target, list) else target[step]
    last = walk[-1]
    if change.get("remove"):
        if isinstance(target, list):
            del target[int(last)]
        else:
            del target[last]
    elif isinstance(target, list):
        target[int(last)] = change["value"]
    else:
        target[last] = change["value"]


def edit(journey: dict, edits: list[dict]) -> dict:
    """Apply one malformed example's edits to a copy of the journey it names."""
    changed = json.loads(json.dumps(journey))
    for change in edits:
        path = change.get("path")
        if not isinstance(path, str):
            # An edit names the place it changes as text; a number or an absent
            # path names nothing to walk.
            raise FixtureError("unknown-path", f"path {path!r}")
        try:
            _apply(changed, path, change)
        except (IndexError, KeyError, TypeError, ValueError) as error:
            # A path that misses names no place in the fixture it edits.
            raise FixtureError("unknown-path", f"{path}: {error}") from error
    return changed


def refusals() -> list[tuple[str, str]]:
    """Validate every malformed example; return its name with the code it drew."""
    examples = load(MALFORMED)["examples"]
    document = load(JOURNEYS)
    by_id = {journey["id"]: journey for journey in document["journeys"]}
    refused = []
    for example in examples:
        try:
            if "document" in example:
                validate(example["document"])
            else:
                source = by_id.get(example["from"])
                if source is None:
                    raise FixtureError("unknown-journey", example["from"])
                validate_journey(edit(source, example["edits"]), document["limits"])
        except FixtureError as error:
            if error.code != example["expect_error"]:
                raise FixtureError(
                    "expected-error",
                    f"{example['name']}: {error.code} not {example['expect_error']}",
                ) from error
            refused.append((example["name"], error.code))
        else:
            raise FixtureError("expected-error", f"{example['name']} was accepted")
    return refused


def main() -> int:
    try:
        document = load(JOURNEYS)
        ids = validate(document)
        refused = refusals()
    except FixtureError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(f"{SCHEMA}: {len(ids)} journeys, {len(refused)} malformed examples refused")
    for journey in document["journeys"]:
        if journey["kind"] == "session-key":
            said = journey["expect"]["match"]
        else:
            said = journey["expect"]["history_stated"]
        print(f"  {journey['id']}: {journey['kind']}, {said}")
    return 0


class ContractTests(unittest.TestCase):
    """The faults a journey cannot state, and the set the checker must accept.

    A journey records its own decision, so `validate` proves the set agrees with
    itself. These tests cover what a journey cannot carry: a whole document,
    and the rules a client would otherwise be free to drop without a fixture
    noticing.
    """

    def setup_journeys(self) -> list[dict]:
        return load(JOURNEYS)["journeys"]

    def journey(self, name: str) -> dict:
        return next(j for j in self.setup_journeys() if j["id"] == name)

    def limits(self) -> dict:
        return load(JOURNEYS)["limits"]

    def accepted(self) -> dict:
        """A mutable copy of the set, so a test can break one thing at a time."""
        return json.loads(json.dumps(load(JOURNEYS)))

    def with_value(self, name: str, path: str, value: object) -> dict:
        """The whole set with one value replaced inside the journey that names it."""
        document = self.accepted()
        journeys = document["journeys"]
        index = next(i for i, j in enumerate(journeys) if j["id"] == name)
        journeys[index] = edit(journeys[index], [{"path": path, "value": value}])
        return document

    def test_the_set_is_versioned_and_bounded(self) -> None:
        document = load(JOURNEYS)
        self.assertEqual(document["schema"], SCHEMA)
        self.assertEqual(document["delivery"], DELIVERY)
        self.assertLessEqual(document["limits"]["journeys"], CAPS["journeys"])
        self.assertLessEqual(len(document["journeys"]), document["limits"]["journeys"])
        self.assertEqual(len(validate(document)), len(document["journeys"]))

    def test_every_journey_722_names_is_in_the_set(self) -> None:
        self.assertEqual(set(validate(load(JOURNEYS))), REQUIRED)

    def test_an_unchanged_pane_less_conversation_keeps_its_draft(self) -> None:
        journey = self.journey("pane-less-return")
        self.assertEqual(identity(journey["recorded"]), identity(journey["live"]))
        self.assertEqual(journey["expect"]["match"], "conversation")
        self.assertFalse(journey["expect"]["navigate"])
        self.assertTrue(journey["expect"]["carry_draft"])
        self.assertEqual(validate_journey(journey, self.limits()), "pane-less-return")

    def test_a_restarted_connection_stales_an_identical_reading(self) -> None:
        journey = self.journey("generation-restart")
        self.assertEqual(identity(journey["recorded"]), identity(journey["live"]))
        self.assertNotEqual(journey["generation"]["read"], journey["generation"]["now"])
        self.assertEqual(journey["expect"]["match"], "stale")
        self.assertEqual(
            (
                journey["expect"]["navigate"],
                journey["expect"]["carry_draft"],
                journey["expect"]["carry_answers"],
            ),
            (False, False, False),
        )

    def test_a_request_with_no_expiry_never_expires(self) -> None:
        document = self.accepted()
        unexpiring = [
            journey
            for journey in document["journeys"]
            if journey["kind"] == "observation"
            and journey["observation"]["request"] is not None
            and journey["observation"]["request"]["expires_at_ms"] is None
        ]
        self.assertTrue(unexpiring, "the set records no request without an expiry")
        observation = unexpiring[0]["observation"]
        # Long past every other time in the set and still not expired: no
        # deadline cannot run out on the clock. The rest is still validated.
        observation["evaluated_at_ms"] = 2**62
        validate(document)
        observation["request"]["expired"] = True
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "expiry-mismatch")

    def test_a_history_delta_holds_both_of_its_boundaries(self) -> None:
        document = self.accepted()
        journey = next(
            j for j in document["journeys"] if j["id"] == "pending-full-survey"
        )
        observation = journey["observation"]
        events = observation["history"]["events"]
        events[0]["at_ms"] = observation["last_checked_at_ms"]
        events[1]["at_ms"] = observation["evaluated_at_ms"]
        validate(document)

    def test_a_malformed_edit_whose_path_misses_is_named(self) -> None:
        journey = self.journey("display-only-rename")
        # A path that adds a field is an edit; a path that names nothing at all
        # is reported rather than raised as a bare KeyError or TypeError.
        misses = [
            {"path": "expect.nope.value", "value": True},
            {"path": "recorded.place.boot.extra", "value": True},
            {"path": "live.conversation.session.id", "value": True},
            {"path": "expect.nope", "remove": True},
            {"path": 7, "value": True},
            {"value": True},
        ]
        for change in misses:
            with self.subTest(edit=change):
                with self.assertRaises(FixtureError) as raised:
                    edit(journey, [change])
                self.assertEqual(raised.exception.code, "unknown-path")

    def test_every_malformed_example_is_refused_with_its_code(self) -> None:
        refused = dict(refusals())
        self.assertEqual(len(refused), len(load(MALFORMED)["examples"]))
        for code in (
            "carried-across-sessions",
            "expired-offers-action",
            "generation-changed",
            "no-place-to-navigate",
            "no-request-offers-action",
            "terminal-elsewhere",
            "unsupported-version",
            "wrong-type",
        ):
            self.assertIn(code, refused.values())

    def test_a_malformed_example_changes_only_the_journey_it_names(self) -> None:
        # `edit` resolves every path against the named journey, so a path that
        # does not exist fails here rather than in a refusal nobody vetted.
        by_id = {j["id"]: j for j in self.setup_journeys()}
        for example in load(MALFORMED)["examples"]:
            if "document" in example:
                continue
            with self.subTest(example=example["name"]):
                source = by_id[example["from"]]
                changed = edit(source, example["edits"])
                self.assertEqual(changed["id"], source["id"])
                self.assertNotEqual(changed, source)

    def test_an_observation_with_no_place_offers_no_terminal(self) -> None:
        document = self.accepted()
        journey = next(j for j in document["journeys"] if j["id"] == "missing-history")
        # An observation reads one session, so the place it names decides the
        # terminal the same way a compared reading does: pane-less, its only
        # offer names nothing to open.
        journey["observed_session"]["place"] = {
            "kind": "none",
            "boot": None,
            "pane": None,
        }
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "no-place-to-navigate")
        journey["expect"]["offered"] = ["review"]
        validate(document)

    def test_a_reading_with_no_request_offers_no_answer(self) -> None:
        # `missing-history` has no request open, so only the terminal and a mark
        # remain. Editing, deferring or submitting would answer nothing, so each
        # is refused; marking the reading reviewed answers no request and stays.
        for answered in (["edit"], ["defer"], ["submit"], ["defer", "edit", "submit"]):
            with self.subTest(offered=answered):
                document = self.with_value(
                    "missing-history", "expect.offered", ["open_terminal", *answered]
                )
                with self.assertRaises(FixtureError) as raised:
                    validate(document)
                self.assertEqual(raised.exception.code, "no-request-offers-action")
        kept = self.with_value(
            "missing-history", "expect.offered", ["open_terminal", "review"]
        )
        self.assertEqual(
            validate(kept), [journey["id"] for journey in load(JOURNEYS)["journeys"]]
        )

    def test_a_closed_vocabulary_holds_words_not_a_list(self) -> None:
        # Every closed set is looked up only after its value is text, so a list
        # in one of those slots is refused by type instead of reaching the
        # lookup as an unhashable key.
        for name, path in [
            ("collision-same-name-other-host", "kind"),
            ("collision-same-name-other-host", "recorded.place.kind"),
            ("collision-same-name-other-host", "recorded.conversation.provider"),
            ("collision-same-name-other-host", "expect.match"),
            ("missing-history", "observation.history.coverage"),
            ("missing-history", "expect.history_stated"),
            ("pending-full-survey", "observation.request.kind"),
        ]:
            with self.subTest(path=path):
                document = self.with_value(name, path, ["fixture-word"])
                with self.assertRaises(FixtureError) as raised:
                    validate(document)
                self.assertEqual(raised.exception.code, "wrong-type")

    def test_a_meaning_must_be_text(self) -> None:
        document = self.with_value("display-only-rename", "expect.meaning", 7)
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "wrong-type")

    def test_a_repeated_journey_id_is_refused(self) -> None:
        document = self.accepted()
        journeys = document["journeys"]
        journeys[1]["id"] = journeys[0]["id"]
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "duplicate-id")

    def test_unreadable_documents_are_refused(self) -> None:
        for text, code in [
            ('{"schema": "spaceport.briefing-fixtures/1",', "unparseable"),
            ("[]", "wrong-type"),
            (
                '{"schema": "spaceport.briefing-fixtures/1", "journeys": []}',
                "missing-field",
            ),
        ]:
            with self.subTest(text=text[:24]):
                with self.assertRaises(FixtureError) as raised:
                    validate(loads(text))
                self.assertEqual(raised.exception.code, code)

    def test_a_repeated_key_is_refused(self) -> None:
        with self.assertRaises(FixtureError) as raised:
            loads(
                '{"schema": "spaceport.briefing-fixtures/1", "journeys": [], "journeys": []}'
            )
        self.assertEqual(raised.exception.code, "duplicate-key")

    def test_a_fixture_cannot_name_a_home_directory(self) -> None:
        document = self.accepted()
        document["journeys"][0]["recorded"]["host"] = "/home/example/host"
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "personal-data")
        self.assertNotIn("example", str(raised.exception))


if __name__ == "__main__":
    sys.exit(main())
