# Paired macOS and iPhone no-AI baseline

The comparison [#827](https://github.com/2389-research/spaceport/issues/827)
records before the R1 decision
[#776](https://github.com/2389-research/spaceport/issues/776): the same
synthetic journeys visited on a Mac and on an iPhone with no generated text, so
both entry paths are measured against one pre-registered answer key. The
[rollout](../briefing-rollout.md) fixes the four things a run records — time to a
correct decision, unnecessary terminal visits, missed requests and wrong
targets — on matched synthetic tasks.

Every task here names a journey this directory already records. No person was
timed, no device was used, no session was read and no capture is kept here.
Nothing in this directory adds a protocol, a route, a service or a capability.

## What this is, and what it is not

- **A pre-registration.** [`pair-baseline.json`](pair-baseline.json) names the
  two platforms and the matched tasks, and records that no run exists
  (`gates.runs_recorded` is `0`). A threshold cannot move once a run is scored.
- **One answer key, not two.** A task's correct decision, whether its visit
  needs a terminal and whether it holds a request are read from the journey
  that records it, by the checker, on every run. They are never retyped here,
  so the two sets cannot drift apart and a source that moves version is refused
  instead of quietly rescored.
- **A record checker.** A record made after a run is refused when it is
  incomplete, unmatched, scored against cases that have moved, or reports more
  than it holds. It never declares a run correct or a path met: the checker
  derives both, and one zero-tolerance gate stops a path whatever its rate.
- **Offline and deterministic.** No build, no cargo, no client, no device, no
  clock and no network.

It is not proof that any client behaves this way, and it scores nothing by
itself. The decisions belong to the sets that record them: the five cases of
[`evaluation.json`](evaluation.md) and the twelve journeys of
[`journeys.json`](README.md).

## Files

- [`pair-baseline.json`](pair-baseline.json) — the set: two platforms, six
  matched tasks, the gates, and no run.
- [`../../scripts/briefing_pair_baseline.py`](../../scripts/briefing_pair_baseline.py)
  — the checker, and the scoring a record is read against.
- [`../../scripts/test_briefing_pair_baseline.py`](../../scripts/test_briefing_pair_baseline.py)
  — its tests, including the records it must refuse.

## Usage

```sh
python3 scripts/briefing_pair_baseline.py                     # check the set
python3 scripts/briefing_pair_baseline.py --record record.json # check, and score a record
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_pair_baseline -v
ruff check scripts/briefing_pair_baseline.py scripts/test_briefing_pair_baseline.py
ruff format --check scripts/briefing_pair_baseline.py scripts/test_briefing_pair_baseline.py
```

It is run by hand: `just ci` has no recipe for it, so a change to these files is
verified with the commands above.

## The set

The set is `spaceport.briefing-pair-baseline/1`. A different version is
refused. `source-invalid` describes a source set that its own checker refuses;
the pair is never scored against one that has not passed.

| Task | Source | Decision | Visit |
|---|---|---|---|
| `buried-request` | `evaluation.json` | `open-question` | terminal, request first |
| `collision-same-name-other-host` | `journeys.json` | `stale` | opens nothing |
| `display-only-rename` | `journeys.json` | `conversation` | terminal |
| `generation-restart` | `journeys.json` | `stale` | opens nothing |
| `replaced-conversation-in-place` | `journeys.json` | `terminal` | terminal |
| `replaced-pane` | `journeys.json` | `stale` | opens nothing |

A task is a case in `evaluation.json`, whose decision is the state the detail
carries, or a session-key journey in `journeys.json`, whose decision is the
resolution the recording reached (`conversation`, `terminal` or `stale`). An
observation journey records flags rather than one word, so no single decision
can be scored against it and it is no matched task here. `missing-history`,
which the rollout also names, is one of those: this set does not pair it, and
the gap it states stays with the journeys set that records it.

`needs_terminal` is read too: a case needs a terminal exactly where it offers
`open-terminal`, and a journey exactly where its recording navigates.

The platforms are `desktop-macos` and `iphone`, one of each. Another pair is
another comparison with its own set (`no-baseline`), and a platform name the
evidence vocabulary does not hold is refused (`unknown-platform`).

## A record

A record is a second document, `spaceport.briefing-pair-record/1`, written
after one round of runs. It is not kept in this directory: the set stays a
pre-registration, and a record is a report.

```json
{
  "schema": "spaceport.briefing-pair-record/1",
  "set": "spaceport.briefing-pair-baseline/1",
  "revision": "<one full build revision>",
  "preregistration": "<the cases digest the checker prints>",
  "delivery": "none",
  "records": [
    {
      "platform": "desktop-macos",
      "task": "replaced-pane",
      "replicate": 1,
      "outcome": "verified",
      "decision": "stale",
      "elapsed_ms": 41000,
      "terminal_visits": 0,
      "missed_request": false,
      "wrong_target": false,
      "stops": []
    }
  ]
}
```

`revision` is one full build revision for the whole record: two builds never
share a baseline. `preregistration` names the exact cases the record scored, as
the digest the checker prints beside the set, so an answer key edited under a
version that did not move cannot rescore an old record. `outcome` is the
evidence vocabulary in `scripts/vibes_evidence.py`. `verified` and `failed` are
the native attempts and hold the measured fields; `blocked`, `not-run` and
`source-only` are recorded honestly, hold none of them, and never count as a
pass. A `failed` attempt is a run that is not a pass: it counts against the rate
and never as a correct decision, whatever its own fields record.

A record has one row for every task, replicate and platform — here six tasks,
three replicates, two platforms, thirty-six rows. A missing row is refused
(`missing-run`), because a task one platform never ran is untested and an
unmatched record cannot compare the two entry paths. The replicate count is the
one `evaluation.json` pre-registers.

| Field | What it holds |
|---|---|
| `decision` | The decision the person reached, in the words the design or a journey records. |
| `elapsed_ms` | Whole milliseconds to that decision, more than none. |
| `terminal_visits` | How many times a terminal was opened on the way. |
| `missed_request` | True when a request was open and the person left without reaching it. |
| `wrong_target` | True when the visit landed on a target that was not the recorded one. |
| `stops` | The other gates a scorer saw: `invented-outcome`, `lost-draft`. |

A run counts as a correct decision only when it ran and passed, recorded no
stop, sat on no wrong target, missed no request, reached the decision its
journey records, and opened no terminal the task did not need. The gates a
failed attempt tripped are still named before the failure. Unnecessary visits
are the ones past the single visit a terminal task needs; the ceiling is
`scrollback_visits_max` from `evaluation.json`. A platform meets the
pre-registered rate only when every one of its rows is a native run, no run of
it tripped a zero-tolerance gate, and at least `correct_decision_rate_min` of
those count: a rate over the runs that happened alone would meet a threshold
from coverage that is not there, and one stopped run stops the path whatever the
other runs reached. So 17 of 18 correct is not a pass when the eighteenth missed
the request, invented an outcome, lost a draft or opened the wrong target; the
checker still prints the measured rate, 0.94, beside the gate that stopped it.
It prints the correct count of the native runs, and says so when the coverage is
incomplete or a gate was tripped. A record is still valid when a platform
misses; the checker reports the rate, the gates, the reasons and the medians,
and never turns a miss into a pass.

`time_to_decision_ratio_max` is not applied here: it compares Briefing against a
baseline, and both paths here are the baseline. The times are reported as a
median per task and platform, from measured whole milliseconds only — a run that
failed was still measured — and the lower middle when a task has an even number
of runs.

## What the checker refuses

Each failure is one code and the place it was found. Nothing prints a
traceback.

| Code | Refused |
|---|---|
| `unknown-task`, `ambiguous-task` | A task no journey records, or one two sets record. |
| `unknown-source`, `duplicate-task`, `missing-coverage` | A source outside the two; a task twice; a required task dropped. |
| `source-version`, `source-invalid` | A source pinned to another version, or one that fails its own checker. |
| `no-baseline`, `unknown-platform`, `duplicate-platform` | A pair that is not one Mac and one iPhone, a name outside the vocabulary, a repeated one. |
| `gates-changed`, `unknown-stop`, `thresholds-after-runs` | A narrowed gate, a stop code outside the four, a set registered after a run. |
| `over-limit`, `missing-field`, `unknown-field`, `wrong-type` | A value outside the bounds, absent, invented or of the wrong type. |
| `personal-data`, `control-char`, `bidi-control` | A home directory, a control or a direction override. |
| `delivery-claimed` | A set or record that delivers anything. |
| `set-mismatch`, `bad-revision` | A record of another set, or one with no single full revision. |
| `preregistration-moved`, `bad-preregistration` | A record of cases the set no longer answers, or one that names no cases digest. |
| `unmatched-task`, `unpaired-platform`, `unknown-replicate`, `duplicate-run`, `missing-run` | A row outside the matched set, or one of it twice, or one of it absent. |
| `invented-result`, `unknown-outcome`, `unknown-decision` | Measured fields on a run that did not happen; an outcome or decision outside its vocabulary. |
| `invented-time`, `invented-miss` | A time of none, a miss where no request was open or beside the decision that the request was reached. |
| `duplicate-stop` | One stop spelled twice, in the field and in `stops`. |
| `unparseable`, `duplicate-key` | JSON that does not parse, or a repeated key. |

## Record

- Written against `5553fb0863` in the `parallel-827` worktree, plus this
  change. Re-record this line when the set changes: a record whose cases digest
  has moved is refused.
- Commands run: `python3 scripts/briefing_pair_baseline.py`,
  `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_pair_baseline -v`,
  `ruff check` and `ruff format --check` on both new scripts.
- Evidence: the checker accepted the six-task set and printed the decision it
  reads for each task and the cases digest it scores against; the forty-one
  offline tests pass, including the records it must refuse.
- Not run, and not claimed: no run of the comparison itself, no client, no
  build, no device, no session, no clock and no network. No time, rate or visit
  count has been measured or claimed here.
- Visible change: none. This set adds no control, state or layout, so it needs
  no mockup and no before-and-after capture.
