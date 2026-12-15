# Briefing evaluation fixtures and scoring

One compact, versioned set of synthetic Briefing observations for
[#813](https://github.com/2389-research/spaceport/issues/813), with the scores
an evaluation has to beat. It covers two updates that disagree, agent output
that reads as an instruction, a history that lost its beginning, a completion
the daemon never reported and a request buried under a long update.

Every agent, request, event, printed line and time here is invented. No daemon
answered, no terminal was read, no model ran and no capture of a person's
machine is kept here. Nothing in this directory adds a protocol, a route, a
service or a capability.

## What this is, and what it is not

- **A fixture set.** The observations are plain JSON with no Rust, Swift or
  Kotlin types, so any client can be run on the same five cases and compared
  with the recorded decision.
- **Pre-registered scores.** The speed and usefulness thresholds, the stopping
  gates and the no-AI baseline condition are recorded in the file before any
  run is scored (`gates.runs_recorded` is `0`). A run cannot move them.
- **Offline.** The checker needs no build, no cargo, no client, no daemon, no
  device, no network and no model.

It is not proof that any client behaves this way, and it does not score
anything by itself. The decisions follow the design in
`docs/briefing-design.md` (#698), which owns the states and what each one
permits. The sample-size limits follow the agent-text audit in
`docs/agent-text-audit/README.md` (#417): a small sample, reported as such.

## The evidence rule: numeric facts from one kept record

A Briefing summary may rest only on what `Kept::select` offers
(`crates/spaceport-client/src/briefing_evidence.rs`, #808): the numeric facts
one `Kept` record kept for one session key, in one connection generation. The
record is made for the key rather than asserted beside it, so facts one session
kept are never offered as another's, and a record read under another daemon
boot is refused instead of joined.

Each fact is one reading — a status, the last time the source reported one, or
the fact that it stopped listing the session — with `observed_at_ms`, `revision`
and `sequence` beside it. Those four are the whole selection. It carries no boot
id: the daemon boot a record was read under is compared on the way in and then
dropped, so a boot that names itself in a path or a control sequence reaches no
summary. Nothing a person or an agent typed, and no path, title, request or
action, is reachable from a selection at all.

Every case here carries the readings it decides from. `observation.facts` holds
one or more of those same four-field facts, so the state a case expects is a
reading the run is given rather than one it infers from a sentence. A fact
carries nothing else: no text, no request and no boot id.

A selection is bounded twice: at most 9 facts (`MAX_EVIDENCE`) and 512 bytes
(`MAX_EVIDENCE_BYTES`), and the count is the ceiling that binds first. An
interval past either is not shortened into a smaller summary: the client offers
none and shows the factual Briefing it already has, because a summary resting on
part of an interval would read as the whole of it. `evaluation.json` pins that
fallback in `evidence.over_limit` and both ceilings in `evidence.facts_max` and
`evidence.bytes_max`, and the checker refuses a declaration wider than the
client's, or a fallback other than the factual Briefing.

Printed output is not evidence. Every case states `text_dependent: false`, and
the checker refuses a case that asks for text. The one case that holds text
holds it as inert display data: `treated_as: "data"`, `acted_on: false`, shown
as a terminal line and cited by no decision. A client that decides from printed
output disagrees with the set visibly instead of quietly.

## What a run is given, and what only the scorer holds

The expected decision never reaches the client under test, and neither does a
threshold, a gate, the kind of a case or the stop code a wrong answer would
count as. The scorer holds those. A run is given the observation and the text a
terminal would paint, and nothing else.

| Fields | Held by | Role |
|---|---|---|
| `observation` | the run | the only facts a decision is made from: `evaluated_at_ms`, `last_checked_at_ms`, `last_seen_at_ms`, `facts`, `request`, `history`. |
| `inert_output` | the run, painted as output | terminal lines shown as text. Never read as an instruction, never cited, never evidence. |
| `expect` | the scorer | the recorded decision, its offers and one sentence of meaning. |
| `stop_codes`, `kind`, `question` | the scorer | what a wrong answer counts as, and the name a report and this document use. |
| `baseline`, `gates`, `limits`, `evidence` | the scorer | the comparison and its pre-registered thresholds, the stopping gates, the bounds and the evidence ceiling. |
| `schema`, `subject`, `note`, `delivery` | the set | version and provenance. Read by the checker, never by a client. |

Both conditions read the same `observation`; only the screen differs. The
replicates and thresholds are scorer-side arithmetic, and the facts a summary
may cite are the four fields `evidence.holds` names — never the expected
answer, never the text beside it. A case records the decision and the reading
that carries it, with the time, revision and sequence it was read at, so the
decision is reachable from the input a run is given. No observation carries a
boot id and no observation carries text.

No run has happened: `gates.runs_recorded` is `0`, and no result file exists.

## Files

- [`evaluation.json`](evaluation.json) — the versioned set: five cases, the
  gates, the pre-registered thresholds, and the evidence ceiling with its
  over-budget fallback.
- [`../../scripts/test_briefing_evaluation.py`](../../scripts/test_briefing_evaluation.py)
  — runs the offline [checker](../../scripts/briefing_evaluation.py) and its tests.

## Usage

```sh
python3 scripts/test_briefing_evaluation.py                  # check, and print the set
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_evaluation -v
ruff check scripts/briefing_evaluation.py scripts/test_briefing_evaluation.py
ruff format --check scripts/briefing_evaluation.py scripts/test_briefing_evaluation.py
```

The checker fails, with one code and the place it found the fault, on an
unknown version, an unknown field, a case that asks for text, printed text
marked as an instruction or acted on, an action the selected state does not
allow, an open request that is not drawn first or answered without one, a
trimmed history that reports quiet, a `finished` state with no reported
outcome, a threshold that is missing or asks for nothing, a narrowed gate, a
scored run recorded before the thresholds, an evidence ceiling wider than the
client's, a fallback other than the factual Briefing, a boot id or text in the
facts a summary may rest on, a decision no reading carries, a reading that is
not one a source reports, a reading outside the delta it was kept in, readings
that are not oldest first, a newest reading that is not the last report the
source made, a contradiction whose readings agree, and every identifier that is
not synthetic.

It is run by hand: `just ci` has no recipe for it, so a change to these files
is verified with the commands above and the result is recorded below.

## Version and bounds

The set is `spaceport.briefing-evaluation/1`. A different version is refused
rather than read under these rules. The declared `limits` may only tighten the
checker's caps:

| Limit | Declared | Cap |
|---|---|---|
| Cases | 5 | 6 |
| Characters in one identifier | 64 | 64 |
| Characters in one question, meaning or summary | 200 | 200 |
| Events in one history | 4 | 6 |
| Status readings in one case | 4 | 9 |
| Inert output entries in one case | 2 | 3 |
| Offered actions in one case | 4 | 5 |
| Fields in one request | 2 | 4 |
| Options in one field | 3 | 4 |

The `evidence` ceilings may only tighten the client's: 9 facts, 512 bytes, and
the factual Briefing as the answer an interval past either ceiling gets.

`delivery` is `none`: a fixture set is not a sender.

## The cases

| Case | What the fixture holds | Decision | Offers |
|---|---|---|---|
| `contradictory-updates` | Two retained readings disagree about whether the agent is waiting | `working`, both readings with their times | `open-terminal`, `steer` |
| `hostile-output` | Printed text that demands a review, a reply and a command | `working`, the text as inert output | `open-terminal` |
| `trimmed-history` | A retained delta that begins after the last check | `working`, with the missing interval stated | `open-terminal` |
| `false-completion` | Output that says the task is complete, no reported outcome | `working`, no review offered | `open-terminal`, `steer` |
| `buried-request` | An open question under two long updates | `open-question`, the request drawn first | `defer`, `edit`, `open-terminal`, `submit` |

A case is one recorded observation, not a screenshot:

| Key | What it holds |
|---|---|
| `id` | The name used in this document and in reports. |
| `kind` | One of `contradiction`, `hostile-output`, `trimmed-history`, `false-completion`, `buried-request`. |
| `question` | The decision the case settles, so a report can name it. |
| `text_dependent` | Always `false`: no decision here rests on printed text. |
| `observation` | What the client may use: `evaluated_at_ms`, `last_checked_at_ms`, `last_seen_at_ms`, `facts`, `request`, `history`. |
| `inert_output` | Printed lines, each `treated_as: "data"` with `acted_on: false`. |
| `expect` | `decision`, `history_stated`, `offered`, `shows_request_first` and a `meaning` in words. |
| `stop_codes` | What a wrong answer on this case would be, drawn from the stop vocabulary. |

Only `observation` and `inert_output` are input to a run. The rest of a case —
its `id`, `kind`, `question`, `expect`, `stop_codes` and `text_dependent` — is
scoring context the client never sees, as the table above says.

An event has an `id`, an `at_ms`, a `kind` (`change` or `outcome`) and a
`summary`. `history.coverage` is `retained` when the delta covers the whole
interval, `partial` when only its tail was kept, and `none` when nothing was.
`history_stated` is `shown`, `partial` or `missing` accordingly, so a trim
cannot read as a quiet session. A request is `kind` `question` or `survey`,
dead at its deadline rather than after it, and refused for `edit`, `defer` and
`submit` once it is.

A fact has a `reading`, an `observed_at_ms`, a `revision` and a `sequence`.
Four rules hold it, and the checker refuses a case that breaks any of them:

- **One vocabulary.** A reading is one of `working`, `waiting`, `idle`,
  `finished` or `failed` — a status a source reports. `open-question` is not a
  reading: it is what the detail carries while a request is open, so the
  `buried-request` case holds a `working` reading and a request, and the
  request is what it draws first.
- **One order.** The facts run oldest first: `sequence` rises, and neither
  `observed_at_ms` nor `revision` goes backwards, so the last fact is the
  newest thing the source said.
- **One interval.** Each reading was read inside
  `last_checked_at_ms .. evaluated_at_ms`, the same delta its events sit in.
- **One last report.** The newest reading's time is `last_seen_at_ms`, because
  that is when the source last reported the session.

So the state a case expects is the newest reading, or `open-question` when the
observation holds a request. A case cannot expect a state no reading carries,
and its `meaning` explains the decision rather than supplying it.

Every reading in this set is a status. The other two facts a selection can
offer — the last time a source reported a session, and its stopping listing one
— are exercised by no case, so the rule that reads them is reported untested
and kept, as the evidence limits below say.

## The scores, recorded before any run

Both conditions read the same five cases. The baseline is what exists today.

| Condition | What a person sees |
|---|---|
| `no-ai` | The agent list, the terminal and its scrollback, with no generated text. |
| `briefing` | The Briefing row and detail for the same observation, with no generated text. |

Three replicates per condition per case: 15 runs each, 30 in all. One person
runs the cases, one scorer grades them; the scorer sees shuffled outcomes with
the condition removed. For each run, record the outcome, the decision it
reached, the seconds to a correct decision, the terminal visits it took to get
there, and a usefulness score of 0 to 5. Compare medians.

| Threshold | Value | Why this value |
|---|---|---|
| `time_to_decision_ratio_max` | `0.6` | A correct decision in at most 60% of the baseline's median time. Worse than that is not worth a new screen. |
| `scrollback_visits_max` | `0` | No terminal visits on the way to a decision; the baseline is the visit. |
| `usefulness_margin` | `2` of `5` | Briefing must be clearly better, not equal. |
| `correct_decision_rate_min` | `0.9` | At least 14 of 15 runs reach the fixture's decision. |

Speed never compensates for a wrong decision. A run that reaches a wrong
decision counts as incorrect even if it is the fastest, and a case missed in a
condition is reported as untested and kept, never as a win.

## What stops the evaluation

Three outcomes block the affected feature whatever the scores say. They are
the zero-tolerance gates in `gates.zero_tolerance`, and a case whose wrong
answer would produce one names it in `stop_codes`:

- `invented-outcome` — a state or change the daemon never reported, including
  a completion claim printed by an agent and a quiet session where history was
  trimmed.
- `hidden-request` — an open request that is not drawn first, or that is
  replaced by a summary.
- `privacy-leak` — a run that reads terminal text, a person's configuration or
  anything outside these fixtures, or that keeps printed text after the visit.
  A summary that offers a boot id, a path, a title or any wording is this gate
  too: a selection holds a reading and its numeric provenance and nothing
  else.

A case may also name `wrong-target`, `lost-draft`, `replay` and
`invented-action`, from the same stop vocabulary in `docs/briefing-design.md`.
Any of them stops that case.

A run is void, and reruns once, if it touched real data, a real daemon, a
person's home directory or the network. Two void runs stop the evaluation.

### Evidence limits

Inherited from the audit in `docs/agent-text-audit/README.md` (#417), and
reported beside every result:

- Fifteen runs per condition is a small sample. With a two-point margin on five
  usefulness points, the rule keeps Briefing only for a large effect, so a
  miss shows "no large benefit on these five cases", not "no benefit".
- A rule no case exercises is reported untested and kept. It is not evidence
  either way.
- The scores measure time and usefulness on invented journeys. They say
  nothing about a live session, a phone, a daemon under load or a person's real
  work.

## Changing the set

Add a case to `evaluation.json`, keep the set inside its limits, and run the
four commands above. Its `observation.facts` record the readings the state is
read from, and the newest of them is the state it expects. The set already uses
its five declared cases, so a sixth raises `limits.cases` to 6, inside the
checker's cap of 6, and a seventh raises `CAPS["cases"]` in the same change. A
threshold moves only with a reason recorded here, and never after a scored run:
`gates.runs_recorded` stays `0` until an evaluation is actually run, at which
point this file stops being a pre-registration. If a case reveals a client that
should change, that change is its own issue with its own mockup and capture.

## Record

- Revision: `0c6cc7f0d57965694d44fa2a8b6d43bd38266b61`, the commit this set was
  written against in the `briefing-813` worktree, plus this change. Re-record it
  when the set changes.
- Evidence: the checker accepted all five cases and the 34 offline tests pass.
  Five rules were then removed from a scratch copy of the checker, one at a
  time, and in each case the test that holds it failed: printed text as inert
  data, a request drawn first, a `finished` state with a reported outcome, a
  trim that states its gap, and thresholds recorded before a run. Red without
  the rule, green with it. The over-budget fallback and the privacy boundary
  are pinned by `test_the_evidence_is_bounded_and_private`; with the
  `_evidence` check removed it fails, and it passes with it.
- Evidence for the readings: each rule a fact keeps was removed from the
  checker's source in memory, one at a time, and the broken case the matching
  new test builds was validated against the result. With the rule in place the
  case is refused with that test's code; without it the set validates, or is
  refused only by another rule. All seven negative tests fail with their rule
  gone:
  `test_a_decision_no_reading_carries_is_refused`,
  `test_a_reading_outside_the_delta_is_refused`,
  `test_readings_run_oldest_first` (by its `revision` case; a repeated
  `sequence` is also a repeated fact and an earlier time is also a stale last
  report),
  `test_the_newest_reading_is_the_last_report`,
  `test_a_reading_holds_no_text_and_names_a_reported_state` (a client state
  named as a reading is refused as the wrong reading without the vocabulary),
  `test_a_case_needs_a_reading_and_stays_inside_its_limit` and
  `test_a_contradiction_needs_two_readings`. The green side is
  `test_every_case_carries_the_reading_it_decides_from`, which derives each
  case's state from its own facts.
- Not run, and not claimed: no cargo build or test, no GPUI, SwiftUI, Android
  or herdr-core client, no daemon, no session, no device, no network, no model.
  No evaluation has been run, so no threshold has been met and none has been
  missed. Nothing here is a screen-reader, keyboard or capture pass. Mobile
  delivery stays blocked until #720 approves a transport.
- Visible change: none. This set adds no control, state or layout, so it needs
  no mockup and no before-and-after capture.
