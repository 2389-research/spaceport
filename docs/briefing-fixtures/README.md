# Briefing fixtures

One bounded, versioned set of synthetic Briefing journeys for
[#722](https://github.com/2389-research/spaceport/issues/722), part of the
session-identity work A.1 in the
[Briefing plan](https://github.com/2389-research/spaceport/issues/698). It
covers the same display name and pane id on another host, a rebooted daemon, a
replaced pane, a replaced conversation in the same pane, a conversation with no
pane that comes back unchanged, a display-only rename, a connection that
restarted, a pending full survey, a deadline that has passed, a request with no
deadline and a session with no retained history.

Every host, pane, conversation, request, event and time is invented. No daemon
answered, no terminal was read, and no capture of a person's machine is kept
here. Nothing in this directory adds a protocol, a route, a service or a
capability, and no client implements these journeys yet.

## What this is, and what it is not

This is fixture data and a checker:

- **Language-neutral.** The journeys are plain JSON with no Rust, Swift or
  Kotlin types. A GPUI, SwiftUI or Android test can read the same file and
  compare its own answer with the recorded decision.
- **Synthetic expectations.** Each journey states the decision a client should
  reach. The checker validates the schema, the closed vocabularies, the bounds,
  the time windows and the invariants that keep a journey from contradicting
  itself. It is **not** a reimplementation of the router: it never decides
  whether a reading is a conversation, a terminal or stale, and it reads no
  Rust.
- **Offline.** It needs no build, no cargo, no daemon, no client, no device and
  no network.

It is not proof that any client behaves this way. The decisions follow three
sources owned by other work: the session key in
`crates/spaceport-client/src/session_key.rs` (#717), the design in
`docs/briefing-design.md` (#698), and the routes that exist today in
`docs/briefing-routes.md` (#712). None of the three is on `main` yet, the
checker reads none of them, and #717 owns the key while #720 owns any mobile
delivery transport. This set consumes neither and claims neither.

Four rules here are this set's own reading of those sources, so #698 has to
confirm them before a client is tested against them: the generation counter is
compared beside the key (#717 says so; no fixture can prove a client keeps it),
a request is dead at its deadline rather than after it, `defer` closes with
`edit` and `submit` once a request is dead, and the retained events are the
delta since the last check rather than a session's whole history. Each is
recorded so a client implementing another reading disagrees visibly instead of
silently.

## Files

- [`journeys.json`](journeys.json) — the versioned set: twelve journeys and
  their bounds.
- [`malformed.json`](malformed.json) — thirty-eight examples the checker must
  refuse, each naming the code it expects.
- [`../../scripts/test_briefing_fixtures.py`](../../scripts/test_briefing_fixtures.py)
  — the offline checker and its tests.

## Usage

```sh
python3 scripts/test_briefing_fixtures.py                  # check, and print the set
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_fixtures -v
```

The checker fails, with one code and the place it found the fault, on an
unknown version, an unknown field, a pane id that names no fixture, a home
directory, a direction override, a draft carried to a reading that differs in
any identity part, a reading compared across a restart of the connection, a
terminal in a place the recording does not name, an observation of a session
with no place that offers a terminal, an observation with no request that
offers editing, deferral or submission, a stale reading that still opens
something, an expired request that offers editing, deferral or
submission, an empty history that claims coverage, an event outside the delta
it was read in, a journey that sends input, and every other example in
`malformed.json`.

It is run by hand: `just ci` has no recipe for it, so a change to these files
is verified with the two commands above and the result is recorded below.

## Version and bounds

The set is `spaceport.briefing-fixtures/1`. A different version is refused
rather than read under these rules. The declared `limits` may only tighten the
checker's caps:

| Limit | Declared | Cap |
|---|---|---|
| Journeys | 12 | 12 |
| Characters in one identifier | 64 | 64 |
| Characters in one question, meaning, label or note | 200 | 200 |
| Fields in one request | 4 | 6 |
| Options in one field | 4 | 6 |
| Offered actions in one journey | 5 | 6 |
| Events in one retained history | 4 | 6 |

`delivery` is `none` in every valid set: a fixture set is not a sender. The set
uses all twelve journeys its limit allows, so a thirteenth raises the declared
limit and the checker's cap together.

## The journeys

| Journey | Kind | What changes | Decision |
|---|---|---|---|
| `collision-same-name-other-host` | session-key | The host; name, boot, pane and conversation stay | `stale` |
| `reboot-reuses-pane` | session-key | The daemon boot; host, pane and conversation stay | `stale` |
| `replaced-pane` | session-key | The pane; the same conversation is observed in another | `stale` |
| `replaced-conversation-in-place` | session-key | The conversation; host, boot and pane stay | `terminal` |
| `pane-less-replacement` | session-key | The conversation; there is no pane on either side | `stale` |
| `pane-less-return` | session-key | Nothing: a conversation with no pane read again | `conversation`, opens nothing |
| `display-only-rename` | session-key | The display name only | `conversation` |
| `generation-restart` | session-key | The connection generation only | `stale` |
| `pending-full-survey` | observation | — | request shown first, `submit` offered |
| `expired-question` | observation | — | request kept, `edit`, `defer` and `submit` refused |
| `no-expiry-question` | observation | — | request shown, no expiry drawn |
| `missing-history` | observation | — | gap stated, no change invented |

## One session-key journey

Each is a recorded scenario, not a screenshot:

| Key | What it holds |
|---|---|
| `id` | The name used in this document and in reports. |
| `kind` | `session-key`: two readings compared. `observation`: one session read. |
| `question` | The decision the journey settles, so a report can name it. |
| `recorded` | The key a person recorded: `host`, `place`, `conversation`, `display_name`. |
| `live` | The key a fresh reading took, in the same shape. |
| `generation` | `read`: the connection counter the recording was made in. `now`: the counter on the fresh reading. |
| `expect` | `match`, `navigate`, `carry_draft`, `carry_answers` and a `meaning` in words. |

A key is the host, the place in that host's daemon, the conversation the caller
identified there, and the display text that sits beside them:

```json
{
  "host": "fixture-host-laptop",
  "place": { "kind": "herdr", "boot": "fixture-boot-a", "pane": "fixture-pane-1" },
  "conversation": { "provider": "codex", "session": "fixture-session-1" },
  "display_name": "Fixture Builder"
}
```

`place.kind` is `herdr` — a pane id inside one daemon boot — or `none` — a
conversation with no pane of its own, where `boot` and `pane` are `null`. A key
whose place is `none` and whose conversation is `null` names only a host, and is
refused (`no-identity`): an absent id is never guessed. `conversation.provider`
is one of `claude`, `codex` or `pi`, the agents the route briefing names.

This set places Herdr panes only. A herdr-core terminal, whose place is a
store's own terminal identity, is out of scope here and `core` is refused
(`unknown-place`): the twelve journeys above are pane and pane-less journeys.

### The connection generation

A key names a session only inside the connection that read it, so every
session-key journey carries the counter beside the two keys, never inside
them. It counts how many times the link to one host has started.

- `generation.read` and `generation.now` are equal when the recording and the
  fresh reading happened in the same connection.
- A restart moves the counter, and then everything recorded before it is
  `stale` whatever else agrees: the same host, the same pane and the same
  conversation read in another generation is not the recording
  (`generation-changed`).
- The counter counts starts, so it begins at zero and is never negative
  (`generation-order`). It is not identity and is never compared between
  clients.

Because a restart ends every recording, the two readings that would otherwise
be one session are only held to that answer inside one generation: that is
what scopes `same-reading-replaced` and `same-place-stale` below.

### The expectation table

`match` is the only routing word. It fixes what the reading keeps, and whether
the reading opens anything follows the place the reading names:

| `match` | `navigate` | `carry_draft` | `carry_answers` |
|---|---|---|---|
| `conversation` | yes, when the reading has a place | yes | yes |
| `terminal` | yes | no | no |
| `stale` | no | no | no |

- `conversation` — the same place and the same identified conversation:
  prompts, drafts and answers still belong to it. A conversation with no pane
  of its own is still this one (`pane-less-return`): it keeps its draft and its
  answers and opens nothing, because it has no terminal to open. A carried
  draft is evidence of nothing on its own; it does not prove the reading is the
  same session and it never earns a terminal (`match-carries-mismatch`).
- `terminal` — the same place with no proof the conversation is the same:
  opening that terminal is all this allows, and the older conversation's draft
  and answers stay with the conversation that ended. A terminal is only opened
  where the fresh reading still has the host and place the recording named
  (`terminal-elsewhere`): another host, another daemon boot or another pane is
  another terminal, and a conversation with no pane has none at all.
- `stale` — nothing of the older reading may be used.

## One observation journey

Each names the session it reads and one observation of it:

| Key | What it holds |
|---|---|
| `observed_session` | A key, in the shape above. |
| `observation.evaluated_at_ms` | When the journey is read, so freshness is recorded rather than assumed. |
| `observation.last_checked_at_ms` | The earlier time `Since last checked` measures from; events are windowed by it. |
| `observation.last_seen_at_ms` | The last time the daemon reported this session, or `null`. |
| `observation.request` | The open request, or `null` when there is none. |
| `observation.history` | `coverage` (`retained` or `none`) and its `events`. |
| `expect` | `shows_request_first`, `shows_expiry`, `history_stated`, `offered` and a `meaning`. |

A request is `kind` `question` or `survey`, an `expires_at_ms` (or `null`), an
`expired` flag and its `fields`. A field has an `id`, a `label`, whether it is
`required`, and its `options`. An event has an `id`, an `at_ms` and a
`summary`.

- `open_terminal` opens the live terminal through the existing navigation path.
  It is never a preview, a new process or injected input. An observation reads
  one session, so it is offered only where that session has a place: a
  pane-less observation that offers it is refused (`no-place-to-navigate`),
  because there is no terminal to open and nothing identified to open one at.
- `edit`, `review`, `submit` and `defer` are the survey actions the design
  allows. No journey offers `send_input`, `approve`, `confirm`, `reply`, `retry`
  or `replay`: selecting a row never sends, and a fixture may not name an answer
  on the agent's behalf.
- `history_stated` is `shown` when retained events are drawn and `missing` when
  the gap itself is stated. Retained coverage always holds at least one event,
  and an empty history is always a gap (`history-mismatch`). The events are the
  delta for `last_checked_at_ms .. evaluated_at_ms`, not the whole life of a
  session: an event before the last check has already been counted and one read
  after `evaluated_at_ms` has not happened, so either is refused
  (`event-window`). Both ends of that interval sit inside the delta.
- `shows_request_first` is true exactly when a request exists, and `shows_expiry`
  exactly when that request carries an expiry. `expired` is checked against the
  two times rather than trusted (`expiry-mismatch`).

An expired request keeps its original wording and offers no `edit`, `defer` or
`submit` (`expired-offers-action`). A request is dead at its deadline rather
than after it, so `evaluated_at_ms >= expires_at_ms` is expired. A request with
`expires_at_ms: null` never expires on the clock: its journey draws no expiry
and may still edit, defer, review and submit, while every other rule — its kind,
its fields and its offered actions — still applies to it. The pending survey
keeps every field, its options and its expiry; nothing submits a partial form.

When `request` is `null`, the checker rejects `edit`, `defer` and `submit`
(`no-request-offers-action`). It still permits `review`: a person can mark
an observation reviewed even when there is no question to answer.

## Invariants the checker enforces

Beyond the schema, the closed vocabularies and the bounds, a set is refused when

- a draft or an answer is carried where host, place and the identified
  conversation do not all agree (`carried-across-sessions`);
- a reading is compared across a restart of the connection and recorded as
  anything but `stale` (`generation-changed`), or a generation is below zero
  (`generation-order`);
- two readings that agree on all of those inside one generation are recorded as
  anything but `conversation` (`same-reading-replaced`);
- two readings of the same place inside one generation are recorded as `stale`
  (`same-place-stale`) — the place still exists, so the terminal is at least
  reachable;
- a `terminal` names another host, boot or pane than the recording
  (`terminal-elsewhere`);
- a stale reading opens anything (`stale-navigates`), a reading with no place
  navigates (`no-place-to-navigate`), or an observation of a session with no
  place offers `open_terminal` (`no-place-to-navigate`);
- the flags disagree with the expectation table (`match-carries-mismatch`);
- a journey offers an action outside its vocabulary, a forbidden one, or the
  same one twice (`unknown-action`, `forbidden-action`, `duplicate-action`);
- an observation with no request offers `edit`, `defer` or `submit`
  (`no-request-offers-action`);
- an identifier does not start with `fixture-` (`synthetic-ids`), a home
  directory or `~/` appears (`personal-data`), or text carries a control or a
  direction override (`control-char`, `bidi-control`);
- a required text is blank (`missing-field`), a meaning is blank
  (`empty-meaning`), a limit is past its cap (`over-limit`), a field or event id
  repeats (`duplicate-field`, `duplicate-event`), or one of the twelve journeys
  is missing (`missing-coverage`).

## Malformed examples

Each entry in `malformed.json` names one valid journey and the edits that break
it, or a whole document, and the code the checker must draw. An entry whose edit
misses, whose document is accepted, or whose code differs fails the check.

| Example | Refused as |
|---|---|
| A draft carried to another host | `carried-across-sessions` |
| A stale reading that still navigates | `stale-navigates` |
| A pane-less replacement with a terminal to open | `no-place-to-navigate` |
| The same reading recorded as a replacement | `same-reading-replaced` |
| A restarted connection recorded as the same conversation | `generation-changed` |
| A terminal in the boot that reused the pane id | `terminal-elsewhere` |
| A pane-less conversation recorded as a terminal | `terminal-elsewhere` |
| A pane-less conversation that opens a terminal | `no-place-to-navigate` |
| An observation with no place that offers a terminal | `no-place-to-navigate` |
| A request-less observation that still edits | `no-request-offers-action` |
| A request-less observation that still defers and submits | `no-request-offers-action` |
| A pane-less conversation that drops the draft it kept | `match-carries-mismatch` |
| A generation below zero | `generation-order` |
| An expired question that still submits | `expired-offers-action` |
| An expired question that still defers | `expired-offers-action` |
| A request that expires exactly when it is read | `expiry-mismatch` |
| A request with no deadline marked expired | `expiry-mismatch` |
| An expiry flag that disagrees with its own times | `expiry-mismatch` |
| A survey with one field id twice | `duplicate-field` |
| Retained history that holds nothing | `history-mismatch` |
| An event outside the delta it was read in | `event-window` |
| A journey that sends input on selection | `forbidden-action` |
| A pane id that names no fixture | `synthetic-ids` |
| A session key that names nothing | `no-identity` |
| A match this checker does not know | `unknown-match` |
| A place kind this checker does not know | `unknown-place` |
| A journey kind this checker does not know | `unknown-kind` |
| An invented expectation field | `unknown-field` |
| A provider named as a list | `wrong-type` |
| A match named as a list | `wrong-type` |
| A meaning written as a number | `wrong-type` |
| A journey with no question | `missing-field` |
| A meaning in a direction override | `bidi-control` |
| A meaning with nothing in it | `empty-meaning` |
| A host that names a home directory | `personal-data` |
| A journey past the fixture bound | `over-limit` |
| A limit past the cap | `over-limit` |
| A schema this checker does not know | `unsupported-version` |

The tests also refuse what cannot be written as a fixture: unparseable JSON, a
repeated key, a list instead of a set, a bare set with no journeys, and two
journeys with one id (`unparseable`, `duplicate-key`, `wrong-type`,
`missing-field`, `duplicate-id`). Every closed vocabulary and every typed slot is
looked up only once its value is text or a whole number, so a list where a
provider, a place kind, a match, a coverage, a request kind, a journey kind or a
meaning belongs is refused by type (`wrong-type`) rather than reaching the
lookup as an unhashable key or drawing an attribute error. In `malformed.json`
the same holds for an edit whose `path` is not text or is missing: it is reported
as `unknown-path` instead of a bare `AttributeError` or `KeyError`. The codes the
checker can print are those in the table plus `wrong-type`, `unknown-id`,
`unknown-provider`, `unknown-coverage`, `unknown-request`, `unknown-action`,
`duplicate-option`,
`duplicate-action`, `duplicate-event`, `time-order`,
`request-first-mismatch`, `match-carries-mismatch`, `same-place-stale`,
`generation-order`, `terminal-elsewhere`, `delivery-claimed`, `control-char`,
`duplicate-key`, `missing-coverage`, `unknown-path`, `unknown-journey` and
`expected-error`.
`unknown-path` is a malformed example whose edit names no place in the journey
it edits, and `unknown-journey` is one whose `from` names a journey the set does
not hold; both are reported with a code rather than raised as a bare `KeyError`.

## Changing the set

Add a journey to `journeys.json`, keep the set inside its limits, and run both
commands. The set already uses its twelve-journey limit, so a thirteenth raises
`limits.journeys` and `CAPS["journeys"]` in the same change. If a journey
reveals a client that should change, that change is its own issue with its own
mockup and capture; this directory records the decisions the design and the
session key require, not what any client does today.

Change `schema` only when the rules change shape, and record why below. Never
edit a journey to match a bug.

## Record

- Revision: `e73755745a`, the commit the #830 follow-up was written against in
  the `briefing-722` worktree. The set was first recorded at
  `f1ad2cc15113082a94280fe12fbc9c01e710e5c9`; re-record this line when the set
  changes.
- Commands run: `python3 scripts/test_briefing_fixtures.py`,
  `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_fixtures -v`,
  `ruff check scripts/test_briefing_fixtures.py` and
  `ruff format --check scripts/test_briefing_fixtures.py`.
- Evidence: the checker accepted all twelve journeys and refused all
  thirty-three malformed examples with the codes above; the fourteen offline
  tests pass. Each rule the new journeys rest on was then removed from a scratch
  copy of the checker in turn — the generation comparison, the terminal's place,
  the place that drives `navigate`, the expiry boundary, the refusal of `defer`
  — and in each case the malformed example that holds it was accepted: red
  without the rule, green with it. The observation rule was checked without a
  copy: the pane-less `missing-history` edit is refused while it offers
  `open_terminal` and accepted once that offer is dropped, so the place is its
  only objection.
- Evidence, #830 follow-up: the checker now accepts the same twelve journeys and
  refuses all thirty-eight malformed examples, and the seventeen offline tests
  pass. Without the request check, both invalid offers passed. The type guards were seen red
  before they were added: a provider list, a place-kind list, a match list, a
  coverage list, a request-kind list, a history-statement list, a journey-kind
  list and a numeric meaning each raised `TypeError: unhashable type` or
  `AttributeError` out of `validate`, and a numeric or absent edit `path`
  raised `AttributeError` or `KeyError` out of `edit`; each now draws
  `wrong-type` or `unknown-path` and no traceback. A deterministic sweep
  replaced one value at a time in the accepted set with `null`, a bool, a
  negative number, a large number, a float, an empty string, a short string, an
  empty list, an empty object, a one-item list and a one-key object, then
  re-validated: no exception other than `FixtureError` was raised.
- Not run, and not claimed: no cargo build or test, no GPUI, SwiftUI, Android
  or herdr-core client, no daemon, no session, no device, no network, and no
  live route. Nothing here is a screen-reader, keyboard or capture pass.
  The transport review in #720 ruled out mobile submission for now.
- Visible change: none. This set adds no control, state or layout, so it needs
  no mockup and no before-and-after capture.
- Fixed in place after the first fixture review, before acceptance: the
  generation axis a restart needs (rather than forbidding a faithful #717
  client's `stale`), `terminal` tied to the recorded place, expiry at the
  deadline, `defer` refused on a dead request, an unchanged pane-less
  conversation that keeps its draft, a request with no expiry, the history
  window stated as the delta rather than a session's whole life, and
  `open_terminal` refused on an observation whose session has no place.

## Addenda

Newest first. Keep the original contract above and explain what changed.

### #830 follow-up: a request-less answer, and types that are not words

Two gaps survived the merge, both in the checker rather than in the journeys.

1. **An observation with no request could still offer `edit`, `defer` or
   `submit`.** `missing-history` has `request: null` and offers only
   `open_terminal`, and nothing refused a copy of it that added an answering
   action: the offer would tell a client to fill a form and send an answer that
   nothing asked for. The checker now refuses it
   (`no-request-offers-action`). `review` is not in that set: marking a reading
   reviewed is a mark on the reading, not an answer to a question, and the
   refusal names only the actions that would answer. The rule reuses the set of
   answering actions the expiry rule already held (`defer`, `edit`, `submit`),
   so one spelling covers both.
2. **A value of the wrong type crashed instead of being refused.** The closed
   vocabularies were looked up with a membership test against a `frozenset`,
   and JSON can put a list in any slot: a provider list, a place kind, a match, a
   coverage, a request kind, a history statement or a journey kind each raised
   `TypeError: unhashable type: 'list'` out of the checker, and a numeric
   `meaning` raised `AttributeError` from the blank check. A crash is not a
   refusal: it prints a traceback where the README promises a code and a place,
   and a harness reading the exit status cannot tell it from a broken checker.
   Every one of those slots now goes through one helper that refuses a value
   that is not text by type (`wrong-type`) before the vocabulary is consulted,
   and the meaning is checked for text before it is checked for content. The
   same holds for the edits a malformed example carries: a `path` that is not
   text, or is missing, is reported as `unknown-path` rather than raising
   `AttributeError` or `KeyError`.

What did not change: the twelve journeys, the schema, the bounds, the
vocabularies, and every code the set already drew. Five examples were added to
`malformed.json` — the two request-less offers and the three wrong-typed values
— and no valid journey moved.
