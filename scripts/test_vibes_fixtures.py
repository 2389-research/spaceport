#!/usr/bin/env python3
"""Check the synthetic agent-status fixtures against the clients' own projections.

`docs/vibes-fixtures/agent-status.json` holds one bounded, versioned set of
synthetic agents for working, blocked, done, idle, unknown, stale, unbranded
and offline, plus a long right-to-left name and a pane with no agent at all.
This script needs no build, no daemon and no device: it reads the fixtures and
the source declarations they project, and refuses anything that drifts.

What it reads, and why each source is authoritative:

  crates/spaceport-protocol/src/wire.rs          AgentStatus, ClientShell*
  mobile/rust/src/projection.rs                  MobileView, MobilePane, ...
  crates/spaceport-gpui/src/sidebar/accessibility.rs  the row name's parts
  crates/spaceport-sidebar/src/agents.rs         state labels and their bound
  crates/spaceport-i18n/locales/en-US/sidebar.ftl     the app's status words
  crates/spaceport-client/src/agent_idle.rs      the shared idle age bands
  mobile/apple/Sources/HomeAgent.swift           the rail's sections
  mobile/android/.../PhoneUi.kt                  the row's state text

    python3 scripts/test_vibes_fixtures.py

The fixture contract is in docs/vibes-fixtures/README.md.
"""

from __future__ import annotations

import json
import re
import sys
import unittest
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "docs" / "vibes-fixtures"
AGENT_STATUS = FIXTURES / "agent-status.json"
MALFORMED = FIXTURES / "malformed.json"
WIRE = ROOT / "crates" / "spaceport-protocol" / "src" / "wire.rs"
MOBILE = ROOT / "mobile" / "rust" / "src" / "projection.rs"
NAMES = ROOT / "crates" / "spaceport-gpui" / "src" / "sidebar" / "accessibility.rs"
WORDS = ROOT / "crates" / "spaceport-i18n" / "locales" / "en-US" / "sidebar.ftl"
IDLE = ROOT / "crates" / "spaceport-client" / "src" / "agent_idle.rs"
LABELS = ROOT / "crates" / "spaceport-sidebar" / "src" / "agents.rs"
APPLE = ROOT / "mobile" / "apple" / "Sources" / "HomeAgent.swift"
ANDROID = (
    ROOT
    / "mobile"
    / "android"
    / "app"
    / "src"
    / "main"
    / "java"
    / "ai"
    / "spaceport"
    / "mobile"
    / "PhoneUi.kt"
)

SCHEMA = "spaceport.vibes-fixtures/1"
# The declared limits may only tighten these.
CAPS = {
    "cases": 16,
    "label_chars": 200,
    "accessible_name_chars": 400,
    "meaning_chars": 300,
    "roster_agents": 4,
    "state_labels_per_agent": 3,
}
# A source of state that is not the daemon's snapshot: a cue, never the state.
COLOR_SOURCE = frozenset({"color", "colour", "icon", "paint", "style"})
TIMER_SOURCE = frozenset(
    {"timer", "clock", "elapsed", "age", "ms", "second", "minute", "seconds",
     "minutes"}
)
CASE_KEYS = frozenset(
    {"id", "status", "state_source", "view", "snapshot", "observe", "expect"}
)
EXPECT_KEYS = frozenset(
    {
        "meaning",
        "agent_name",
        "state_word",
        "desktop_accessible_name",
        "apple_group",
        "android_state_text",
        "status_shown",
        "agent_rows",
        "freshness",
        "freshness_source",
        "terminal_owner",
        "allowed_interactions",
        "approval",
    }
)
STATE_SOURCES = frozenset({"agents[].agent_status", "none"})
FRESHNESS = {"live": "roster_observed_at_ms", "stale": "roster_observed_at_ms",
             "unobserved": "disconnected"}
# A status fixture names inspection only: the daemon still owns every terminal.
ALLOWED_INTERACTIONS = frozenset({"focus_pane", "open_pane_menu"})
ANSWERED = frozenset(
    {"approve", "confirm", "submit", "send_input", "reply", "dismiss", "accept",
     "run_command"}
)
# `crates/spaceport-client/src/text.rs::unsafe_char`, the characters the app
# strips from untrusted text. A fixture that carries one is describing text no
# client would draw, and could fake the right-to-left case.
UNSAFE = re.compile(
    "[\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069\u200e\u200f\u061c\u2028\u2029]"
)
CONTROL = re.compile("[\x00-\x1f\x7f-\x9f\u2028\u2029]")
OVERRIDE = re.compile("[\u202a-\u202e\u2066-\u2069\u200e\u200f\u061c]")
HOME = re.compile(r"/Users/|/home/|\\\\Users\\\\|\$HOME|~/")
SYNTHETIC_ROOT = "/tmp/vibes-fixture"
RIGHT_TO_LEFT = re.compile("[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]")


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


@cache
def source(path: Path) -> str:
    return path.read_text(encoding="utf-8")


@cache
def fields(path: Path, name: str) -> frozenset[str]:
    """The public field names of `pub struct name` in `path`."""
    found = re.search(rf"^pub struct {name} \{{(.*?)^\}}", source(path), re.S | re.M)
    if not found:
        raise FixtureError("unknown-field", f"no struct {name} in {path.name}")
    return frozenset(re.findall(r"^\s*pub (\w+):", found.group(1), re.M))


@cache
def wire_statuses() -> frozenset[str]:
    found = re.search(r"^pub enum AgentStatus \{(.*?)^\}", source(WIRE), re.S | re.M)
    if not found:
        raise FixtureError("unknown-status", "AgentStatus is not in wire.rs")
    return frozenset(
        variant.lower() for variant in re.findall(r"^\s*(\w+),", found.group(1), re.M)
    )


@cache
def status_words() -> dict[str, str]:
    """The app's word for each status, as its own Fluent file spells it."""
    found = re.findall(r"^sidebar-status-(\w+) = (.+)$", source(WORDS), re.M)
    if not found:
        raise FixtureError("unknown-status", "no sidebar-status-* in sidebar.ftl")
    return dict(found)


@cache
def separator() -> str:
    """What the sidebar joins a row's spoken parts with."""
    found = re.search(r'^sidebar-spoken-separator = \{"(.*)"\}$', source(WORDS), re.M)
    if not found:
        raise FixtureError("no-parts", "no sidebar-spoken-separator")
    return found.group(1)


@cache
def state_label_limit() -> int:
    found = re.search(r"const STATE_LABEL_LIMIT: usize = (\d+);", source(LABELS))
    if not found:
        raise FixtureError("over-limit", "no STATE_LABEL_LIMIT in sidebar agents")
    return int(found.group(1))


@cache
def idle_bands() -> list[tuple[int, str]]:
    """The shared age bands, oldest first, as agent_idle.rs declares them."""
    found = [
        (int(limit.replace("_", "")), group)
        for limit, group in re.findall(
            r"(\d[\d_]*)\.\. => IdleAgeGroup::(\w+)", source(IDLE)
        )
    ]
    if not found:
        raise FixtureError("timer-source", "no IdleAgeGroup bands in agent_idle.rs")
    return found


@cache
def apple_sections() -> tuple[dict[str, str], dict[str, str], int]:
    """The rail's status-to-section switch, its titles, and its quiet age."""
    text = source(APPLE)
    sections = dict(re.findall(r'case "(\w+)": self = \.(\w+)', text))
    titles = dict(re.findall(r'^\s*case \.(\w+): "([^"]+)"$', text, re.M))
    quiet = re.search(r"confirmedAtMs - firstIdleMs >= (\d[\d_]*)", text)
    if not sections or not titles or not quiet:
        raise FixtureError("apple-group-mismatch", "HomeAgent.swift changed shape")
    return sections, titles, int(quiet.group(1).replace("_", ""))


@cache
def android_blocked_phrase() -> str:
    found = re.search(r'brand\.status == "blocked"\) "([^"]+)"', source(ANDROID))
    if not found:
        raise FixtureError("android-text-mismatch", "PhoneUi.kt changed shape")
    return found.group(1)


def idle_band(elapsed_ms: int, onset_observed: bool) -> str:
    """IdleObservation::group, for a roster confirmed `elapsed_ms` after onset."""
    for limit, group in idle_bands():
        if elapsed_ms >= limit:
            return group
    return "Recent" if onset_observed else "Unplaced"


def safe_text(text: str, limit: int) -> str:
    """text.rs::safe_text: at most `limit` characters, controls refused."""
    kept = "".join(c for c in text[:limit] if not UNSAFE.match(c))
    return kept


def caption(text: str | None) -> str | None:
    """text.rs::caption, for an agent title: a paste envelope is not a name."""
    if text is None:
        return None
    trimmed = text.strip()
    if not trimmed or trimmed == "</pasted_content>":
        return None
    prefix = "<pasted_content"
    if not trimmed.startswith(prefix):
        return text
    rest = trimmed[len(prefix):]
    if rest and rest[0] not in "> \t\n\r\f":
        return text
    if b">" not in trimmed.encode("utf-8")[:512]:
        return None
    body = trimmed.partition(">")[2].strip().removesuffix("</pasted_content>").strip()
    return body or None


def agent_name(agent: dict) -> str:
    """text.rs::agent_name: the first name the daemon gave, else its word."""
    candidates = [
        agent.get("display_agent"),
        agent.get("name"),
        agent.get("agent"),
        caption(agent.get("title")),
    ]
    for candidate in candidates:
        if candidate and candidate.strip():
            return candidate.strip()
    return "agent"


def state_word(agent: dict) -> str:
    """The sidebar's state label for an agent, else the app's word for it."""
    key = agent["agent_status"]
    word = status_words().get(key)
    if word is None:
        raise FixtureError("unknown-status", key)
    for state, label in agent.get("state_labels") or []:
        if state == key:
            own = safe_text(label, state_label_limit()).strip()
            if own:
                return own
    return word


def apple_group(agent: dict, view: dict) -> str:
    """The rail's section for an agent, from the roster it was confirmed at.

    HomeAgentSection's own switch names blocked, working and done; every other
    status falls to its `default`, and idle alone reads the idle age bands.
    """
    if agent is None:
        return None
    sections, titles, quiet = apple_sections()
    if agent["agent_status"] != "idle":
        return titles[sections.get(agent["agent_status"], "other")]
    pane = next(
        (p for p in view.get("panes") or [] if p.get("id") == agent["pane_id"]), {}
    )
    first = pane.get("idle_first_observed_ms")
    confirmed = view.get("roster_observed_at_ms")
    if first is None or confirmed is None or confirmed < first:
        return titles["idle"]
    if confirmed - first >= quiet:
        return titles["quiet"]
    band = idle_band(confirmed - first, bool(pane.get("idle_onset_observed")))
    named = {
        "Recent": "recentIdle",
        "OneToFiveHours": "idleHours",
        "FiveHoursOrMore": "oldIdle",
        "Unplaced": "idle",
    }[band]
    return titles[named]


def android_state_text(agent: dict) -> str | None:
    """PhoneUi.row's state text: only beside a brand name, and never a prompt."""
    if agent is None:
        return None
    status = agent["agent_status"]
    if status == "blocked":
        return android_blocked_phrase()
    return status[:1].upper() + status[1:] if status else None


def _walk(value: object, where: str):
    if isinstance(value, str):
        yield where, value
    elif isinstance(value, dict):
        for key, item in value.items():
            yield from _walk(item, f"{where}.{key}")
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from _walk(item, f"{where}[{index}]")


def _document_shape(document: dict) -> None:
    if document.get("schema") != SCHEMA:
        raise FixtureError("unsupported-version", str(document.get("schema")))
    for key in ("subject", "projections", "limits", "cases", "desktop_layout"):
        if key not in document:
            raise FixtureError("missing-field", f"document.{key}")
    if document["desktop_layout"] != "configured-flat-single-host":
        raise FixtureError("unsupported-layout", "desktop_layout")
    for name, reference in document["projections"].items():
        if not (isinstance(reference, list) and len(reference) == 2):
            raise FixtureError("missing-field", f"projections.{name}")
        path, marker = reference
        if not (ROOT / path).is_file() or marker not in source(ROOT / path):
            raise FixtureError("missing-field", f"projections.{name}: {path} {marker}")
    limits = document["limits"]
    if set(limits) != set(CAPS):
        raise FixtureError("unknown-field", f"limits {sorted(set(limits) ^ set(CAPS))}")
    for name, cap in CAPS.items():
        declared = limits[name]
        if not isinstance(declared, int) or not 0 < declared <= cap:
            raise FixtureError("over-limit", f"limits.{name} {declared} > {cap}")
    if not isinstance(document["cases"], list) or not document["cases"]:
        raise FixtureError("missing-field", "document.cases")
    if len(document["cases"]) > limits["cases"]:
        raise FixtureError("over-limit", f"{len(document['cases'])} cases")


def _synthetic_ids(view: dict, snapshot: dict | None) -> None:
    """Every identifier names the fixture, so no capture of a real daemon leaks in."""
    claimed = [("view.boot_id", view.get("boot_id"))]
    for pane in view.get("panes") or []:
        claimed.append(("view.panes.id", pane.get("id")))
    for workspace in view.get("workspaces") or []:
        claimed.append(("view.workspaces.id", workspace.get("id")))
    for tab in view.get("tabs") or []:
        claimed.append(("view.tabs.id", tab.get("id")))
    if snapshot is not None:
        for pane in snapshot.get("panes") or []:
            claimed.append(("snapshot.panes.pane_id", pane.get("pane_id")))
        for agent in snapshot.get("agents") or []:
            claimed.append(("snapshot.agents.pane_id", agent.get("pane_id")))
    for where, value in claimed:
        if value is not None and not str(value).startswith("fixture-"):
            raise FixtureError("synthetic-ids", f"{where} {value!r}")


def _no_personal_data(view: dict, snapshot: dict | None, where: str) -> None:
    for path, text in _walk({"view": view, "snapshot": snapshot}, where):
        if HOME.search(text):
            raise FixtureError("personal-data", path)
    for pane in (snapshot or {}).get("panes") or []:
        for key in ("cwd", "foreground_cwd"):
            path = pane.get(key)
            if path is not None and not str(path).startswith(SYNTHETIC_ROOT):
                raise FixtureError("personal-data", f"snapshot.panes.{key}")


def _refuse_controls(value: object, where: str) -> None:
    for path, text in _walk(value, where):
        for pattern, code in ((OVERRIDE, "bidi-control"), (CONTROL, "control-char")):
            found = pattern.search(text)
            if found:
                raise FixtureError(code, f"{path} {found.group(0)!r}")


def _bounded(value: object, where: str, limit: int) -> None:
    for path, text in _walk(value, where):
        if len(text) > limit:
            raise FixtureError("over-limit", f"{path} {len(text)} characters")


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


def _view_and_snapshot(case: dict, limits: dict) -> tuple[dict, dict | None]:
    view = case["view"]
    snapshot = case["snapshot"]
    if not isinstance(view, dict):
        raise FixtureError("wrong-type", f"{case['id']}.view")
    _fields_of([view], f"{case['id']}.view", fields(MOBILE, "MobileView"), frozenset())
    _fields_of(view.get("workspaces") or [], f"{case['id']}.view.workspaces",
               fields(MOBILE, "MobileWorkspace"), frozenset({"id", "label", "status"}))
    _fields_of(view.get("tabs") or [], f"{case['id']}.view.tabs",
               fields(MOBILE, "MobileTab"),
               frozenset({"id", "workspace_id", "label", "status"}))
    _fields_of(view.get("panes") or [], f"{case['id']}.view.panes",
               fields(MOBILE, "MobilePane"),
               frozenset({"id", "tab_id", "label", "status"}))
    if snapshot is None:
        return view, None
    if not isinstance(snapshot, dict):
        raise FixtureError("wrong-type", f"{case['id']}.snapshot")
    _fields_of([snapshot], f"{case['id']}.snapshot",
               fields(WIRE, "ClientShellSnapshot"), frozenset())
    _fields_of(snapshot.get("agents") or [], f"{case['id']}.snapshot.agents",
               fields(WIRE, "ClientShellAgent"),
               frozenset({"pane_id", "workspace_id", "tab_id", "agent_status",
                          "state_change_seq"}))
    _fields_of(snapshot.get("panes") or [], f"{case['id']}.snapshot.panes",
               fields(WIRE, "ClientShellPane"),
               frozenset({"pane_id", "workspace_id", "tab_id"}))
    _fields_of(snapshot.get("workspaces") or [], f"{case['id']}.snapshot.workspaces",
               fields(WIRE, "ClientShellWorkspace"),
               frozenset({"workspace_id", "label", "agent_status"}))
    _fields_of(snapshot.get("tabs") or [], f"{case['id']}.snapshot.tabs",
               fields(WIRE, "ClientShellTab"),
               frozenset({"tab_id", "workspace_id", "label", "agent_status"}))
    agents = snapshot.get("agents") or []
    if len(agents) > limits["roster_agents"]:
        raise FixtureError("over-limit", f"{case['id']} roster {len(agents)} agents")
    for agent in agents:
        labels = agent.get("state_labels") or []
        if len(labels) > limits["state_labels_per_agent"]:
            raise FixtureError("over-limit", f"{case['id']} state labels {len(labels)}")
        for pair in labels:
            if not (isinstance(pair, list) and len(pair) == 2):
                raise FixtureError("wrong-type", f"{case['id']} state_labels entry")
    return view, snapshot


def _state_source(case: dict) -> None:
    source_name = case["state_source"]
    words = set(re.split(r"[^a-z]+", source_name.lower()))
    if words & COLOR_SOURCE:
        raise FixtureError("color-source", f"{case['id']}: {source_name}")
    if words & TIMER_SOURCE:
        raise FixtureError("timer-source", f"{case['id']}: {source_name}")
    if source_name not in STATE_SOURCES:
        raise FixtureError("status-source", f"{case['id']}: {source_name}")
    has_status = bool(case["status"])
    if has_status != (source_name == "agents[].agent_status"):
        raise FixtureError("status-source", f"{case['id']}: {source_name}")


def _freshness(case: dict, view: dict, snapshot: dict | None) -> None:
    expect = case["expect"]
    freshness = expect["freshness"]
    if freshness not in FRESHNESS:
        raise FixtureError("freshness-source", f"{case['id']}: {freshness}")
    if expect["freshness_source"] != FRESHNESS[freshness]:
        raise FixtureError(
            "freshness-source",
            f"{case['id']}: {freshness} from {expect['freshness_source']}",
        )
    evaluated = (case.get("observe") or {}).get("evaluated_at_ms")
    if not isinstance(evaluated, int):
        raise FixtureError("missing-field", f"{case['id']}.observe.evaluated_at_ms")
    if freshness == "unobserved":
        if view.get("disconnected") is not True or snapshot is not None:
            raise FixtureError("unobserved-rows", f"{case['id']} shows a roster")
        return
    confirmed = view.get("roster_observed_at_ms")
    if not isinstance(confirmed, int) or confirmed > evaluated:
        raise FixtureError("missing-field", f"{case['id']}.roster_observed_at_ms")


def _interactions(case: dict) -> None:
    expect = case["expect"]
    interactions = expect["allowed_interactions"]
    if expect["approval"]:
        raise FixtureError("approval-claimed", case["id"])
    if expect["terminal_owner"] != "daemon":
        raise FixtureError("terminal-ownership", case["id"])
    unknown = set(interactions) - ALLOWED_INTERACTIONS - ANSWERED
    if unknown:
        raise FixtureError("unknown-interaction", f"{case['id']}: {sorted(unknown)}")
    answered = set(interactions) & ANSWERED
    if answered:
        raise FixtureError("forbidden-interaction", f"{case['id']}: {sorted(answered)}")
    if case["status"] and "focus_pane" not in interactions:
        raise FixtureError("missing-focus", case["id"])
    unblocked = case["status"] == "blocked" and set(interactions) != set(
        working_interactions()
    )
    if unblocked:
        # A blocked row offers what any other row offers, never more.
        raise FixtureError("forbidden-interaction", f"{case['id']}: blocked")


def _accessible_name(
    case: dict, expect: dict, view: dict, agent: dict | None, limits: dict
) -> str:
    parts = expect["desktop_accessible_name"]
    if not isinstance(parts, list) or not all(isinstance(p, str) for p in parts):
        raise FixtureError("wrong-type", f"{case['id']}.desktop_accessible_name")
    rows = expect["agent_rows"]
    if not isinstance(rows, int) or rows < 0:
        raise FixtureError("wrong-type", f"{case['id']}.agent_rows")
    if rows > len(view.get("panes") or []):
        raise FixtureError("rows-mismatch", f"{case['id']}: {rows} rows")
    joined = separator().join(parts)
    if len(joined) > limits["accessible_name_chars"]:
        raise FixtureError("over-limit", f"{case['id']} name {len(joined)} characters")
    word = expect["state_word"]
    if expect["status_shown"] != bool(word):
        raise FixtureError("status-shown-mismatch", case["id"])
    if rows == 0:
        if expect["freshness"] == "unobserved":
            if parts:
                raise FixtureError("unobserved-rows", f"{case['id']} names a row")
        elif parts != [(view.get("workspaces") or [{}])[0].get("label")]:
            raise FixtureError("workspace-part-mismatch", f"{case['id']}: {parts}")
        elif word:
            raise FixtureError("status-shown-mismatch", f"{case['id']}: {word}")
    else:
        if not parts:
            raise FixtureError("no-parts", case["id"])
        if parts[0] != expect["agent_name"]:
            raise FixtureError("name-part-mismatch", f"{case['id']}: {parts[0]!r}")
        if word and parts.count(word) != 1:
            raise FixtureError("state-part-missing", f"{case['id']}: {word}")
        # These single-host cases have no distinct pane title or custom tab label.
        snapshot = case["snapshot"]
        if not snapshot or agent is None:
            raise FixtureError("rows-mismatch", case["id"])
        labels = [
            workspace["label"]
            for workspace in snapshot["workspaces"]
            if workspace["workspace_id"] == agent["workspace_id"]
        ]
        if len(labels) != 1 or parts != [agent_name(agent), word, labels[0]]:
            raise FixtureError("workspace-part-mismatch", case["id"])
    if agent is None:
        if expect["agent_name"] is not None:
            raise FixtureError("name-part-mismatch", f"{case['id']}: no agent")
        return joined
    if expect["agent_name"] != agent_name(agent):
        raise FixtureError(
            "name-part-mismatch", f"{case['id']}: {expect['agent_name']!r}"
        )
    return joined


@cache
def working_interactions() -> tuple[str, ...]:
    """The interactions a live, unblocked agent row offers, as the set records them."""
    for case in load(AGENT_STATUS)["cases"]:
        if case["status"] == "working" and case["expect"]["freshness"] == "live":
            return tuple(case["expect"]["allowed_interactions"])
    raise FixtureError("missing-coverage", "no live working case")


def validate_case(case: dict, limits: dict, counterparts: dict[str, str]) -> str:
    """Refuse a case that its projections do not support; return its row's name."""
    if not isinstance(case, dict):
        raise FixtureError("wrong-type", "case")
    extra = set(case) - CASE_KEYS
    if extra:
        raise FixtureError("unknown-field", f"{sorted(extra)}")
    missing = CASE_KEYS - set(case)
    if missing:
        raise FixtureError("missing-field", f"{sorted(missing)}")
    extra = set(case["expect"]) - EXPECT_KEYS
    if extra:
        raise FixtureError("unknown-field", f"expect {sorted(extra)}")
    missing = EXPECT_KEYS - set(case["expect"])
    if missing:
        raise FixtureError("missing-field", f"expect {sorted(missing)}")
    status = case["status"]
    if status and status not in wire_statuses():
        raise FixtureError("unknown-status", f"{case['id']}: {status}")
    _bounded(
        {key: value for key, value in case.items() if key != "expect"},
        case["id"],
        limits["label_chars"],
    )
    _bounded(
        {key: value for key, value in case["expect"].items() if key != "meaning"},
        f"{case['id']}.expect",
        limits["label_chars"],
    )
    _bounded(
        case["expect"]["meaning"], f"{case['id']}.meaning", limits["meaning_chars"]
    )
    view, snapshot = _view_and_snapshot(case, limits)
    _state_source(case)
    _refuse_controls(case, case["id"])
    _freshness(case, view, snapshot)
    expect = case["expect"]
    if not expect["meaning"].strip():
        raise FixtureError("empty-meaning", case["id"])
    _no_personal_data(view, snapshot, case["id"])
    _synthetic_ids(view, snapshot)
    agent = (snapshot.get("agents") or [None])[0] if snapshot else None
    if agent is not None and agent["agent_status"] != status:
        raise FixtureError("status-mismatch", f"{case['id']}: {agent['agent_status']}")
    if agent is None and status:
        raise FixtureError("status-mismatch", f"{case['id']}: no agent for {status}")
    changed = expect["freshness"] == "stale" and (
        counterparts.get(status) != expect["state_word"]
    )
    if changed:
        raise FixtureError(
            "stale-status-changed",
            f"{case['id']}: {expect['state_word']!r} was {counterparts.get(status)!r}",
        )
    if agent is not None and expect["state_word"] != state_word(agent):
        raise FixtureError(
            "status-word-mismatch", f"{case['id']}: {expect['state_word']!r}"
        )
    _interactions(case)
    name = _accessible_name(case, expect, view, agent, limits)
    if expect["apple_group"] != apple_group(agent, view):
        raise FixtureError(
            "apple-group-mismatch", f"{case['id']}: {expect['apple_group']!r}"
        )
    if expect["android_state_text"] != android_state_text(agent):
        raise FixtureError(
            "android-text-mismatch", f"{case['id']}: {expect['android_state_text']!r}"
        )
    return name


def validate(document: dict) -> list[tuple[str, str, int, str]]:
    """Refuse a whole fixture set that drifts; return one row per case."""
    if not isinstance(document, dict):
        raise FixtureError("wrong-type", "a fixture set is an object")
    _document_shape(document)
    _refuse_controls(document, "document")
    limits = document["limits"]
    cases = document["cases"]
    counterparts = {
        case["status"]: case["expect"]["state_word"]
        for case in cases
        if case["status"] and case["expect"]["freshness"] == "live"
        and case["expect"]["status_shown"]
    }
    ids: set[str] = set()
    rows = []
    for case in cases:
        if case["id"] in ids:
            raise FixtureError("duplicate-id", case["id"])
        ids.add(case["id"])
        rows.append(
            (
                case["id"],
                case["expect"]["freshness"],
                case["expect"]["agent_rows"],
                validate_case(case, limits, counterparts),
            )
        )
    statuses = {case["status"] for case in cases if case["status"]}
    if not wire_statuses() <= statuses:
        raise FixtureError("missing-coverage", f"statuses {sorted(statuses)}")
    if set(FRESHNESS) - {case["expect"]["freshness"] for case in cases}:
        raise FixtureError("missing-coverage", "freshness")
    if not any(not case["status"] for case in cases):
        raise FixtureError("missing-coverage", "no case without a state")
    if not any(RIGHT_TO_LEFT.search(expect_name) for _, _, _, expect_name in rows):
        raise FixtureError("missing-coverage", "no right-to-left name")
    return rows


def edit(case: dict, edits: list[dict]) -> dict:
    """Apply one malformed example's edits to a copy of the case it names."""
    changed = json.loads(json.dumps(case))
    for change in edits:
        target = changed
        walk = change["path"].split(".")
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
    return changed


def refusals() -> list[tuple[str, str]]:
    """Validate every malformed example; return its name with the code it drew."""
    examples = load(MALFORMED)["examples"]
    document = load(AGENT_STATUS)
    counterparts = {
        case["status"]: case["expect"]["state_word"]
        for case in document["cases"]
        if case["status"] and case["expect"]["freshness"] == "live"
        and case["expect"]["status_shown"]
    }
    by_id = {case["id"]: case for case in document["cases"]}
    refused = []
    for example in examples:
        try:
            if "document" in example:
                validate(example["document"])
            else:
                validate_case(
                    edit(by_id[example["from"]], example["edits"]),
                    document["limits"],
                    counterparts,
                )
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
        rows = validate(load(AGENT_STATUS))
        refused = refusals()
    except FixtureError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(f"{SCHEMA}: {len(rows)} cases, {len(refused)} malformed examples refused")
    for name, freshness, agents, spoken in rows:
        print(f"  {name}: {freshness}, {agents} row(s), {spoken!r}")
    return 0


class ContractTests(unittest.TestCase):
    """The fixtures, and the projections they claim, read offline."""

    def cases(self) -> list[dict]:
        return load(AGENT_STATUS)["cases"]

    def case(self, name: str) -> dict:
        return next(case for case in self.cases() if case["id"] == name)

    def test_the_set_is_versioned_and_bounded(self) -> None:
        document = load(AGENT_STATUS)
        self.assertEqual(document["schema"], SCHEMA)
        limits = document["limits"]
        self.assertLessEqual(limits["cases"], CAPS["cases"])
        self.assertLessEqual(len(document["cases"]), limits["cases"])
        self.assertEqual(len(validate(document)), len(document["cases"]))

    def test_default_layout_and_wrong_location_are_not_the_configured_row(self) -> None:
        document = load(AGENT_STATUS)
        document["desktop_layout"] = "default"
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "unsupported-layout")
        for suffix in ([], ["Other"], ["#1", "work", "Fixture Host"]):
            document = load(AGENT_STATUS)
            working = next(c for c in document["cases"] if c["id"] == "working")
            working["expect"]["desktop_accessible_name"][2:] = suffix
            with self.subTest(suffix=suffix), self.assertRaises(FixtureError) as raised:
                validate(document)
            self.assertEqual(raised.exception.code, "workspace-part-mismatch")

    def test_every_projection_it_projects_exists(self) -> None:
        for name, (path, marker) in load(AGENT_STATUS)["projections"].items():
            with self.subTest(projection=name):
                self.assertIn(marker, source(ROOT / path))

    def test_status_words_and_idle_bands_come_from_the_clients(self) -> None:
        self.assertEqual(
            wire_statuses(), {"idle", "working", "blocked", "done", "unknown"}
        )
        self.assertEqual(set(status_words()), wire_statuses())
        self.assertEqual(separator(), ", ")
        self.assertEqual(state_label_limit(), 80)
        self.assertEqual(
            [group for _, group in idle_bands()],
            ["FiveHoursOrMore", "OneToFiveHours"],
        )

    def test_every_malformed_example_is_refused_with_its_code(self) -> None:
        refused = dict(refusals())
        self.assertEqual(len(refused), len(load(MALFORMED)["examples"]))
        self.assertIn("unknown-status", refused.values())
        self.assertIn("approval-claimed", refused.values())
        self.assertIn("bidi-control", refused.values())

    def test_a_malformed_edit_names_a_path_that_exists(self) -> None:
        document = load(AGENT_STATUS)
        by_id = {case["id"]: case for case in document["cases"]}
        for example in load(MALFORMED)["examples"]:
            if "document" in example:
                continue
            with self.subTest(example=example["name"]):
                case = edit(by_id[example["from"]], example["edits"])
                self.assertEqual(set(case), CASE_KEYS)

    def test_a_repeated_case_id_is_refused(self) -> None:
        document = json.loads(json.dumps(load(AGENT_STATUS)))
        document["cases"].append(document["cases"][0])
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        self.assertEqual(raised.exception.code, "duplicate-id")

    def test_unreadable_documents_are_refused(self) -> None:
        for text, code in [
            ('{"schema": "spaceport.vibes-fixtures/1",', "unparseable"),
            ("[]", "wrong-type"),
            ('{"schema": "spaceport.vibes-fixtures/1", "cases": []}', "missing-field"),
        ]:
            with self.subTest(text=text[:24]):
                with self.assertRaises(FixtureError) as raised:
                    validate(loads(text))
                self.assertEqual(raised.exception.code, code)

    def test_a_repeated_key_is_refused(self) -> None:
        with self.assertRaises(FixtureError) as raised:
            loads('{"schema": "spaceport.vibes-fixtures/1", "cases": [], "cases": []}')
        self.assertEqual(raised.exception.code, "duplicate-key")

    def test_a_blocked_agent_is_never_an_approval(self) -> None:
        blocked = self.case("blocked")
        self.assertFalse(blocked["expect"]["approval"])
        self.assertEqual(
            blocked["expect"]["allowed_interactions"],
            self.case("working")["expect"]["allowed_interactions"],
        )
        sections, titles, _ = apple_sections()
        self.assertEqual(blocked["expect"]["apple_group"], titles[sections["blocked"]])
        self.assertEqual(
            blocked["expect"]["android_state_text"], android_blocked_phrase()
        )

    def test_state_never_comes_from_color_or_a_timer(self) -> None:
        for case in self.cases():
            with self.subTest(case=case["id"]):
                self.assertIn(case["state_source"], STATE_SOURCES)
                if case["status"]:
                    self.assertEqual(case["state_source"], "agents[].agent_status")
                self.assertEqual(
                    case["expect"]["freshness_source"],
                    FRESHNESS[case["expect"]["freshness"]],
                )

    def test_a_stale_row_keeps_the_state_word_and_name(self) -> None:
        stale = self.case("stale")
        live = next(
            case
            for case in self.cases()
            if case["status"] == stale["status"]
            and case["expect"]["freshness"] == "live"
        )
        self.assertEqual(stale["expect"]["state_word"], live["expect"]["state_word"])
        self.assertEqual(
            stale["expect"]["desktop_accessible_name"],
            live["expect"]["desktop_accessible_name"],
        )
        self.assertNotEqual(
            stale["view"]["roster_observed_at_ms"],
            live["view"]["roster_observed_at_ms"],
        )

    def test_a_missing_state_draws_no_agent_row(self) -> None:
        case = self.case("missing-state")
        self.assertEqual(case["status"], "")
        self.assertEqual(case["state_source"], "none")
        self.assertEqual(case["snapshot"]["agents"], [])
        self.assertEqual(case["expect"]["state_word"], "")
        self.assertEqual(
            case["expect"]["desktop_accessible_name"],
            [case["view"]["workspaces"][0]["label"]],
        )

    def test_offline_has_no_roster_to_read(self) -> None:
        case = self.case("offline")
        self.assertIsNone(case["snapshot"])
        self.assertTrue(case["view"]["disconnected"])
        self.assertEqual(case["expect"]["freshness"], "unobserved")
        self.assertEqual(case["expect"]["agent_rows"], 0)
        self.assertEqual(case["expect"]["desktop_accessible_name"], [])

    def test_the_right_to_left_name_keeps_logical_order(self) -> None:
        case = self.case("long-right-to-left-name")
        name = case["expect"]["agent_name"]
        self.assertGreaterEqual(len(name), 20)
        self.assertTrue(RIGHT_TO_LEFT.search(name))
        self.assertIsNone(UNSAFE.search(name))
        self.assertEqual(case["expect"]["desktop_accessible_name"][0], name)
        self.assertEqual(name, case["snapshot"]["agents"][0]["display_agent"])

    def test_snapshot_text_cannot_contain_home_paths(self) -> None:
        for snapshot in ({"worktree_directory": "/Users/example/x"},
                         {"config_diagnostic": "error: /home/example"},
                         {"agents": [{"title": "~/example"}]}):
            with self.subTest(snapshot=snapshot), self.assertRaises(FixtureError) as caught:
                _no_personal_data({}, snapshot, "case")
            self.assertNotIn("example", str(caught.exception))

    def test_a_pasted_title_is_not_a_name(self) -> None:
        self.assertEqual(caption("<pasted_contentx>hi"), "<pasted_contentx>hi")
        self.assertEqual(caption("  normal title  "), "  normal title  ")
        prefix = "<pasted_content " + "é" * 247
        self.assertEqual(caption(prefix + "x>hi"), "hi")
        self.assertIsNone(caption(prefix + "xx>hi"))
        self.assertIsNone(caption("</pasted_content>"))
        self.assertIsNone(caption("<pasted_content>"))
        self.assertIsNone(caption("   "))
        self.assertEqual(
            caption('<pasted_content file="a">Fixture</pasted_content>'), "Fixture"
        )
        agent = {"display_agent": None, "name": None, "agent": None, "title": None}
        self.assertEqual(agent_name(agent), "agent")


if __name__ == "__main__":
    sys.exit(main())
