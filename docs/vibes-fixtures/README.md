# Agent status fixtures

One bounded, versioned set of synthetic agents for the Vibes agent-status pilot
([#638](https://github.com/2389-research/spaceport/issues/638), part of
[#633](https://github.com/2389-research/spaceport/issues/633)). It covers
working, blocked, done, idle, unknown, stale, unbranded and offline, plus a long
right-to-left name and a pane with no state at all. Every example is invented:
no daemon answered, no terminal was read, and no capture of a person's machine
is kept here.

This is fixture data and a checker, not a protocol and not a renderer. Each
synthetic view is shaped like the projections the clients already have, so a
fixture cannot describe a field or a state that the clients do not carry.

## Files

- [`agent-status.json`](agent-status.json) — the versioned set: ten cases, their
  bounds, and the source declarations they project.
- [`evidence.json`](evidence.json) — what reviewers checked for each case on each
  platform at the recorded revision. `source-only` means someone read the code,
  not that they ran the app. Explain what you read or what blocked a check in
  `note`. A note describes what the source configures; a layout, clip or
  screen-reader result nobody observed is marked not checked instead of stated
  as seen or heard, because the catalog shows the note as written. Run
  `just check-widget-catalog` before publishing the catalog.
- [`malformed.json`](malformed.json) — fifteen examples the checker must refuse,
  each naming the code it expects.
- [`../../scripts/test_vibes_fixtures.py`](../../scripts/test_vibes_fixtures.py)
  — the offline checker and its tests.

## Usage

```sh
python3 scripts/test_vibes_fixtures.py                  # check, and print the set
python3 -m unittest scripts.test_vibes_fixtures -v      # the checker's own tests
```

The checker reads only files in this repository. It needs no build, no daemon,
no device, no network and no terminal. It fails, with one code and the place it
found the fault, on an unknown version, an unknown field, a state word that
differs from the client's, a status read from a color or a timer, a claimed
approval, an interaction that would answer the agent, a home path or a
direction override, a row with no accessible name, and every other example in
`malformed.json`.

It is run by hand. CI does not run it (`just ci` has no recipe for it), so a
change to these files is verified with the two commands above and the result is
recorded below.

## Version and bounds

The set is `spaceport.vibes-fixtures/1`. A different version is refused rather
than read under these rules. The declared `limits` may only tighten the
checker's caps:

| Limit | Declared | Cap |
|---|---|---|
| Cases | 12 | 16 |
| Characters in a name or label | 160 | 200 |
| Characters in one accessible name | 320 | 400 |
| Characters in one stated meaning | 260 | 300 |
| Agents in one roster | 2 | 4 |
| State labels per agent | 2 | 3 |

## The cases

`State word` is what the row says about the agent. `Desktop name` is the parts a
screen reader hears for the row, in order.

| Case | Status | State word | Desktop name | Freshness | Apple section | Android state text | Agent rows |
|---|---|---|---|---|---|---|---|
| `working` | working | working | Fixture Builder, working, Fixture Workspace | live | Working | Working | 1 |
| `blocked` | blocked | Waiting on a review answer | Fixture Reviewer, Waiting on a review answer, Fixture Workspace | live | Waiting for you | Waiting for you | 1 |
| `done` | done | done | Fixture Packager, done, Fixture Workspace | live | Finished for review | Done | 1 |
| `idle` | idle | idle | Fixture Scribe, idle, Fixture Workspace | live | Idle · under 1 hour | Idle | 1 |
| `unknown` | unknown | unknown | Fixture Muse, unknown, Fixture Workspace | live | Other agents | Unknown | 1 |
| `stale` | working | working | Fixture Builder, working, Fixture Workspace | stale | Working | Working | 1 |
| `unbranded` | working | working | Fixture Handbuilt, working, Fixture Workspace | live | Working | Working | 1 |
| `offline` | — | — | — | unobserved | — | — | 0 |
| `missing-state` | — | — | Fixture Workspace | live | — | — | 0 |
| `long-right-to-left-name` | working | working | the Arabic name, working, Fixture Workspace | live | Working | Working | 1 |

Two cases have no state word on purpose. `offline` has no roster at all: the
connection is what the status bar names, and an absent roster is never read as
idle. `missing-state` is a pane with no agent projection: an empty status, no
agent row, and no invented state.

## One case

Each case is a recorded scenario, not a screenshot:

| Key | What it holds |
|---|---|
| `id` | The name used in this document and in reports. |
| `status` | The state word the projection reports, lowercase; empty when there is no agent. |
| `state_source` | Where that state came from: `agents[].agent_status`, or `none`. |
| `view` | The fields a client view carries (`MobileView` in [`mobile/rust/src/projection.rs`](../../mobile/rust/src/projection.rs)). |
| `snapshot` | The daemon's own excerpt (`ClientShellSnapshot` in [`crates/spaceport-protocol/src/wire.rs`](../../crates/spaceport-protocol/src/wire.rs)), or `null`. |
| `observe.evaluated_at_ms` | When the scenario is read, so freshness is recorded rather than assumed. |
| `expect` | What the person and their assistive technology should get. |

`expect` records `meaning` (the row in words), `agent_name`, `state_word`,
`desktop_accessible_name` (parts, joined by `sidebar-spoken-separator`),
`apple_group`, `android_state_text`, `status_shown`, `agent_rows`, `freshness`,
`freshness_source`, `terminal_owner`, `allowed_interactions` and `approval`.

Every identifier in a fixture starts with `fixture-`, and every working
directory starts with `/tmp/vibes-fixture`, so a real capture cannot pass as a
fixture. The checker asserts both.

## Accessible name

`desktop_layout: configured-flat-single-host` means one host, a flat list and
custom agent lines. **Do not compare these names with the default sidebar.**
For example, the default terminal row with a host named “Fixture Host” says
“Fixture Builder, working, #1, work, Fixture Host”. The configured row below
uses “Fixture Builder, working, Fixture Workspace”. This checks the name built
from snapshot fields, before adding any elapsed idle time.

The configured row is one list item whose name is its parts, most telling first,
joined by `sidebar-spoken-separator` (a comma and a space), as
[`sidebar/accessibility.rs`](../../crates/spaceport-gpui/src/sidebar/accessibility.rs)
does it: the agent's name, its pane's name when the two differ, the state, then
the workspace (and a custom tab label, and the device among several). The
recorded name is the flat agents list's row; nested rows name the place above
them instead of repeating it.

The checker holds each case to the client's own rule:

- The first part is the agent's name as
  [`text.rs`](../../crates/spaceport-client/src/text.rs) picks it: display name,
  then name, then identity, then a captioned title, then the word `agent`.
- The state part is the agent's own `state_labels` entry for its status, trimmed
  and bounded by `STATE_LABEL_LIMIT`, else the app's word from
  [`sidebar.ftl`](../../crates/spaceport-i18n/locales/en-US/sidebar.ftl).
- The parts are unchanged logical order. Nothing is mirrored for a
  right-to-left name, and no fixture carries a direction override.
- A row that is drawn has a name. `offline` draws no row, and `missing-state`
  names only the workspace that owns the pane.

The Apple section is derived from the rail's own switch and titles in
[`HomeAgent.swift`](../../mobile/apple/Sources/HomeAgent.swift), including the
shared idle bands in
[`agent_idle.rs`](../../crates/spaceport-client/src/agent_idle.rs). The Android
state text is derived from
[`PhoneUi.kt`](../../mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt):
none without a name beside it, the agent's own phrase when blocked, otherwise
the capitalized status. Both phrases are read from those sources, so changing
either fails the checker rather than the next reviewer.

## Freshness

`freshness` is `live`, `stale` or `unobserved`, and it always says where it came
from: `roster_observed_at_ms` for live and stale, `disconnected` for unobserved.

Stale is a dated observation, not a different state. The `stale` case repeats
the `working` case with an older `roster_observed_at_ms`, and the checker
refuses it unless its state word and accessible name are identical to the live
row's. No fixture derives a state from a color, an icon or a timer: the state
comes from `agents[].agent_status`, and an age only dates what the daemon last
said. The idle age a client shows beside an idle row is the span from
`idle_first_observed_ms`, and it never changes the state word.

## A blocked agent is not an approval

`blocked` means the agent wants a person. The fixture records the agent's own
words for it, keeps `approval` false, and offers exactly the interactions a
working row offers. The checker refuses any case that claims an approval, offers
an interaction from the answering set (`approve`, `confirm`, `submit`,
`send_input`, `reply`, `dismiss`, `accept`, `run_command`), or gives a blocked
row more than an unblocked one.

The only interactions a status fixture may name are `focus_pane` and
`open_pane_menu`: inspecting the row and going to the terminal the daemon still
owns. `terminal_owner` is `daemon` in every case. Neither a state nor a fixture
may take a terminal's input, replay a command or answer on the agent's behalf.

## Malformed examples

Each entry in `malformed.json` names one valid case and the edits that break it,
or a whole document, and the code the checker must draw. An entry whose edit
misses, whose document is accepted, or whose code differs fails the check.

| Example | Refused as |
|---|---|
| A state the daemon does not name (`waiting`) | `unknown-status` |
| An agent with no `state_change_seq` | `missing-field` |
| A label past the fixture bound | `over-limit` |
| An interaction that answers the agent (`approve`) | `forbidden-interaction` |
| A blocked agent recorded as an approval | `approval-claimed` |
| A stale row whose state word changed | `stale-status-changed` |
| A state word that is not the daemon's (`busy`) | `status-word-mismatch` |
| A state read from color | `color-source` |
| A state read from a timer | `timer-source` |
| A home directory in a working directory | `personal-data` |
| A direction override in a name | `bidi-control` |
| A case with no stated meaning | `empty-meaning` |
| An invented snapshot field | `unknown-field` |
| A row with no accessible name | `no-parts` |
| A schema this checker does not know | `unsupported-version` |

The tests also refuse what cannot be written as a fixture: unparseable JSON, a
repeated key, a list instead of a set, a bare set with no cases, and two cases
with one id (`unparseable`, `duplicate-key`, `wrong-type`, `missing-field`,
`duplicate-id`). The codes the checker can print are those in the table plus
`control-char`, `synthetic-ids`, `status-source`, `status-mismatch`,
`status-shown-mismatch`, `name-part-mismatch`, `state-part-missing`,
`workspace-part-mismatch`, `rows-mismatch`, `unobserved-rows`, `missing-focus`,
`unknown-interaction`, `terminal-ownership`, `freshness-source`,
`apple-group-mismatch`, `android-text-mismatch`, `missing-coverage` and
`expected-error`.

## Changing the set

Add a case to `agent-status.json`, keep the set inside its limits, and run both
commands. If a case reveals a client that should change, that change is its own
issue with its own mockup and capture; this directory records what the clients
do, not what they should.

Change `schema` only when the rules change shape, and record why below. Never
edit a case to match a bug.

## Record

- Revision: `033e1e30af83111dc8ff1b8b3619b68ccc8963dc`, the commit this set was
  written against in the worktree based on #648. Re-record it when the set
  changes; the fixtures project these declarations, and the checker refuses a
  projection that no longer exists.
- Commands: `python3 scripts/test_vibes_fixtures.py` and
  `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_vibes_fixtures -v`.
- Evidence: the checker accepted all ten cases and refused all fifteen malformed
  examples with the codes above. The offline tests also check that a title
  cannot expose a home directory and that a long paste marker is not a name.
- Not run, and not claimed: no desktop, iPhone, iPad or Android build; no
  VoiceOver or TalkBack pass; no device or OS capture; no real daemon traffic.
  The Apple section and Android state text are derived from their sources, which
  is not the same as hearing them. Captures that name a revision, OS, device and
  input method remain to be recorded for [desktop](https://github.com/2389-research/spaceport/issues/639),
  [iPhone and iPad](https://github.com/2389-research/spaceport/issues/640) and
  [Android](https://github.com/2389-research/spaceport/issues/641).
- Visible change: none. This set adds no control, state or layout, so it needs
  no mockup and no before-and-after capture.

## Addenda

Newest first. Keep the original contract above and explain what changed.
