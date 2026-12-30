# Session identity C5 — recognition pilot protocol

**The recognition pilot is a directional study: does a session identity badge
help an operator answer “Which session would receive your input?” faster and no
less accurately than today's sidebar alone? This document is the protocol. It
carries PRD §24's gates as gates, with no results yet, and the results report
that follows it records the counts, medians and accuracy it publishes.**

Part of [#1366](https://github.com/2389-research/spaceport/issues/1366) · task
[#1384](https://github.com/2389-research/spaceport/issues/1384) · PRD
[#1365](https://github.com/2389-research/spaceport/issues/1365) (PRD §24
“Does recognition get faster?”, §22 MT-02 beside it) · depends on
[#1380](https://github.com/2389-research/spaceport/issues/1380),
[#1381](https://github.com/2389-research/spaceport/issues/1381),
[#1382](https://github.com/2389-research/spaceport/issues/1382),
[#1383](https://github.com/2389-research/spaceport/issues/1383).

The instrument for this protocol is the repository's
`scripts/session-identity-pilot.py`, with `scripts/test_session_identity_pilot.py`
for its tests and `scripts/session-identity-pilot-runner.html` for the trial
runner's page. Nothing here turns any treatment on, and no issue in this
breakdown promotes one to the default.

## Aim and design

The pilot measures **recognition**, not preference. One trial shows a client
frame whose destination is known, asks “Which session would receive your
input?”, and records how long a participant takes to answer correctly, how
often the answer is wrong, and how often five seconds pass with no answer.
The study is within-person: every participant completes every condition, so
each person is compared against their own sidebar-alone baseline.

Recruit **8–12 people who regularly use several agent terminals**; the
counterbalanced schedule needs a cohort that is a multiple of four, so the
study's sizes are **8 or 12** and `plan` refuses any other. Include
keyboard-first users and participants who prefer reduced motion. Reduced motion
is a property of the participant, not a condition: the treatments are shown
still in every condition, and the session is run so a participant who prefers
reduced motion sees no animation at all.

Use **disposable sessions and harmless sample output**. No real command needs
to run: no daemon, no SSH host and no personal workspace is involved, and the
sample terminal content is invented. Every host alias, project label and pane
code in the schedule is fictional (`tinyboi`, `indigo`, `agent-tubes` and the
like are the PRD's own examples, not a person's machines).

Collect **consent for timing** before the first trial: the participant is told
that response times are measured with the browser's own clock, stored with the
participant's code as `elapsed_ms`, and that the answers are recorded, not the
person.

**The stored fields are the PRD's four response fields plus the design columns
the gates join on.** PRD §24 allows condition, target code, response code and
elapsed time. The reading sheet and the runner's export hold those four
(`condition`, `target_code`, `response_code`, `elapsed_ms`) with the trial
identifiers (`participant` code, `block`, `trial`), the design columns the
analysis joins on (`subset`, `monochrome`) and the `timeout` and `error` flags
— and nothing else. Nothing about a participant's name, voice, machine,
terminal content or prompt is recorded or written to disk; a participant is
referred to only by the code `P01`, `P02`, … handed out at recruitment, kept
apart from any name list.

**Withdrawal is allowed at any time**, including mid-block: the participant
stops, the rows already recorded are dropped at their request, and the run is
not restarted or scored on their behalf.

## Conditions

Four conditions, one per block:

| Condition | What the participant sees |
| --- | --- |
| `sidebar` | The existing sidebar alone: the candidate's sidebar row — headline, host alias and tab number — with no identity badge and no collision code. |
| `expanded` | Expanded Callsign: the sidebar row plus the expanded Callsign plate, which carries the label, host, tab number and, where two candidates collide, the ID-02 suffix. |
| `compact` | Compact Callsign: the folded tab (PRD §26), which carries the two initials, the compact host, the ordinal and the pane's code on one line. |
| `challenger` | One expressive challenger: **Orrery** (PRD §28) at the expanded size, stating the same facts as Callsign in the same order. |

**The challenger may be swapped** for a later treatment (Waybill, Sprite or
Silk, PRD §27–§30) before any participant runs, if review prefers another
expressive design: the question the pilot asks is whether *an* expressive
treatment helps recognition enough to keep, not whether Orrery alone does. If
the challenger is swapped, regenerate the schedule with the same seed
(`plan --challenger waybill`, which records the name in every participant's
JSON), give the treatment's name to `analyse --challenger Waybill` so the
report prints it, and say why in the report. Every participant's condition is
the same across their block, so the two look-alike-heavy comparisons
(`expanded` and `compact`) are never mixed with the challenger in one block.

## Materials

The schedule comes from **one shared item pool per seed**, so every
participant meets the same 54 items:

- **6 practice items**, two from each look-alike subset, half of them
  monochrome, shown before the scored blocks and not scored.
- **48 scored items** in four groups of 12. Each group has 12 trials and is
  partitioned evenly across the three look-alike subsets — **4 same-name-host
  trials, 4 same-host-tab trials and 4 identical-split-label trials** — so
  every scored block has exactly 4 of each. Within each subset's four trials,
  **2 are monochrome and 2 are in full colour**, so every block has **6
  monochrome trials of 12** and each subset is balanced inside itself.
- Every item offers **four candidate rows**, always four, so the search set
  size and the pane geometry do not change between conditions or trials. Each
  candidate carries a host alias, a tab number, a project label and a
  two-character study code drawn from an unambiguous base-32 alphabet.

The three look-alike subsets are the confusions ID-02 exists for:

| Subset | What the four candidates share | What tells them apart |
| --- | --- | --- |
| `same-name-hosts` | One display alias, one project label; two hosts share that alias, each with tabs 1 and 2 | The tab number narrows four rows to two identical ones; only the ID-02 suffix separates the pair |
| `same-host-tabs` | One host alias, four tab numbers, one project label | The tab number alone |
| `identical-splits` | One host alias, one tab number, one project label, four panes | Only the ID-02 suffix |

The study's two-character code stands in for the suffix ID-02 allocates in the
client: it is drawn per option, unique within the trial, and shown by the
three candidate conditions wherever two candidates' visible labels collide
(so all four options in `same-name-hosts` and `identical-splits`, none in
`same-host-tabs`). The baseline shows no code, exactly as the sidebar alone
does not.

The item model has no host identity apart from the display alias: a
`same-name-hosts` item is four rows that all show the same alias and label, so
the two hosts are separated by the study code alone (the stand-in for ID-02's
suffix). PRD §24's randomisation of which host is correct is realised as the
balanced shuffle of which candidate row is the target.

**The correct option is randomized**: each item's correct option index is
drawn from a balanced pool so that each of the four candidate positions is
correct **three times in every block of 12**. **Half the trials are
monochrome**, as a full block half: within each subset's four trials of a
block the first and third are monochrome in odd-numbered blocks and the second
and fourth in even-numbered blocks, so each participant sees 2 monochrome
trials of 4 per subset per block and 24 of 48 overall.

**Keep the visible transcript and pane geometry matched**: the transcript
text, the pane sizes, the font and the theme are matched in every trial of
every condition, and the badge keeps the same anchor in every condition that
draws one. Only the treatment changes.

## Procedure

1. **Consent and warm-up.** The study lead confirms consent for timing, shows
   the participant the question and the response control, and says that the
   answer is the first one committed — a click on a candidate, or a key, and
   nothing after it counts.
2. **Six practice trials.** Two from each look-alike subset, half monochrome,
   covering each of the participant's four conditions at least once. Practice
   trials are recorded with block `0` and dropped by the analysis.
3. **Four counterbalanced blocks of 12 trials.** Each block runs in one
   condition. The four conditions are ordered by a **latin-square rotation**:
   participants take `[sidebar, expanded, compact, challenger]`,
   `[expanded, compact, challenger, sidebar]`,
   `[compact, challenger, sidebar, expanded]` and
   `[challenger, sidebar, expanded, compact]` in turn, so across every four
   participants each condition sits in each ordinal position exactly once, and
   each condition sees each of the four item groups exactly once. The cohort
   size is a multiple of four for that reason; 8 and 12 satisfy it. Within
   each block the 12 trials are presented in a per-participant shuffled order.
4. **One trial.** A frame appears; the participant answers “Which session
   would receive your input?” by choosing one of the four candidate rows, by
   click or by the **1–4** key printed on the row. **Start the clock when the
   matching terminal frame appears** — the frame the condition draws for the
   destination — not when the trial is announced. The first **200 ms** after
   the frame paints are a settle window: a click or key in it does nothing, so
   the second half of a double-click cannot answer the unseen next trial; the
   time still counts from the paint, so the settle is inside the response time.
5. **Stop at the first committed answer.** A second click, a hover, a
   pointer move, or a click or key after the timeout changes nothing. The
   recorded response is the first committed one.
6. **Errors and timeouts are recorded separately.** A wrong-host or wrong-pane
   answer is an **error** (`response_code` differs from `target_code`). No
   answer within **five seconds** is a **timeout** (`timeout` true,
   `response_code` empty). A timeout is not an error and is never back-filled
   with a late answer. Both are counted in the report, and neither is a
   correct trial for the median.
7. **The reading-cost task is separate.** After the recognition blocks the
   participant does a copy task on a covered path (PRD §24, gate 4). It is not
   timed in the same blocks and not measured by this instrument; the report
   records its outcome separately.

## Analysis

- **Within-person medians on correct trials.** For one participant and one
  condition, the median of `elapsed_ms` over that participant's correct trials
  in that condition. Errors and timeouts are excluded from the median and
  counted on their own.
- **Aggregate across participants.** For one condition, the median of the
  participants' within-person medians. Report `n` (participants contributing a
  median), trials, correct, errors and timeouts per condition beside it.
- **Individual deltas.** For each participant and each condition, the
  percentage change against that participant's own sidebar-alone median.
  Publish every delta, not only the average.
- **First-answer accuracy by condition**, as correct trials over all scored
  trials in that condition, per condition and per subset.
- **Duplicate-host subset accuracy**, the same-host-alias trials answered
  correctly, per condition, with the `compact` (tab-mode) figure called out
  against gate 3.
- **The slowest cases.** The slowest correct trials (top 10 by default) with
  their participant, condition and subset, listed so a single pathological
  trial cannot hide in a median.
- **Every wrong answer is investigated.** Each error event is listed with its
  condition, subset, target code and response code; repeatedly confused pairs
  are grouped and counted, and each repeated pair is investigated before any
  promotion is discussed.
- **Baseline as measured.** The sidebar-alone median is reported as it came
  out, never adjusted, and no gate compares against a number from an earlier
  run.

## Gates

Copied from PRD §24 as gates, not as results. The analysis tool evaluates
them as `pass`, `fail` or `insufficient-data`, with the counts behind each.

| Proposed pilot gate | Decision rule |
| --- | --- |
| Recognition | Expanded Callsign reduces median correct response time by at least 20% against sidebar alone. Aim for a median of one second or less. Report baseline as measured. |
| Correctness | At least 98% correct overall for each candidate and no lower accuracy than baseline. Investigate every wrong-host or stale-label event before promotion. |
| Compact usefulness | At least 95% correct on the duplicate-host subset in tab mode. If users need to expand repeatedly, increase the host’s prominence. |
| Reading cost | Add a separate copy task with a covered path. All participants must retrieve it without changing sessions. Any lost input, stale binding or broken selection blocks release. |

A gate is `insufficient-data` only when the responses hold no trial for what
the gate reads: no scored trials for sidebar alone or a candidate, or no
compact trial on the duplicate-host subset. Trials that exist and all came out
wrong answer `fail` — 0% correct is a measured 0%, and a recognition condition
with no correct trial has no median to compare — never `pass` and never
`insufficient-data`. The gates evaluate on whatever responses are in the
directory, so a partial cohort is analysable: the report prints the participant
count `n` beside each median, and recognition compares the medians of the
participants who have at least one correct trial in that condition. One rule
sits outside the numeric gates and still binds: no result here turns the
feature on.

## Caveat

> This is a directional pilot. Publish counts and individual deltas. Do not
> infer statistical certainty from this sample. If results are mixed, keep the
> feature opt-in and rerun with the failure cases.

The published report repeats that caveat and carries the same words; it
publishes counts, medians and individual deltas, and makes no claim of
statistical significance, confidence interval or p-value. A mixed result keeps
the feature opt-in and names the failure cases the next run has to cover.

## What the pilot does not do

- **No telemetry in the app.** Nothing is instrumented, logged or sent by the
  client. The responses live in a CSV file the study lead fills in or exports,
  and nothing else.
- **No promotion to the default.** The default stays Off. A product decision
  and the pilot together are needed before any default changes, and no issue
  in this breakdown makes that change.
- **No new treatment, no change to the shared model.** The pilot compares
  treatments that already exist behind the shared model; it adds none and
  alters none.
- **No performance measurement.** MT-02's traces are the companion deliverable,
  in `docs/spaceport/evidence/session-identity-pilot/traces-20261230/report.md`
  with the runner in `scripts/session-identity-traces.py` (a Linux process-cost
  trace: 4 conditions × sidebar effects on/off × 3 repeats, 10 s warm-up and
  60 s at 1 Hz `/proc` sampling; frame/GPU/input-latency rows and governor
  `Level` telemetry stay owed to a native macOS/Windows runner).
- **No native behaviour claim.** A frame capture shows what the treatment
  draws, not that the handoff, fallback or accessibility contract holds; those
  stay with the native acceptance matrix (PRD §23).

## Instrument and files

`scripts/session-identity-pilot.py` (repository root) is the instrument, standard
library only, with the runner's page in
`scripts/session-identity-pilot-runner.html`:

| Command | What it does |
| --- | --- |
| `plan --participants N --seed S --out dir` | Writes the deterministic schedule: one JSON and one CSV per participant. `N` must be a multiple of four; 8 and 12 are the protocol's cohort sizes. |
| `sheet --plan dir --out file` | Writes the blank recording sheet: one header, then the prefilled trial, condition and target columns with the response fields empty. |
| `analyse --responses dir --out report.md` | Reads the filled response CSVs, drops practice trials, computes the medians, counts, deltas, accuracy and slowest cases (`--top k`, 10 by default), evaluates the four gates and emits the caveat. `--challenger NAME` names the treatment the challenger block ran; it defaults to Orrery and is printed in the report. |
| `render --plan dir --out page.html` | Writes the trial runner: the participant picks their code, runs the practice and four blocks, and exports the filled CSV. |

The runner's frames come from `frames/manifest.json` beside the plan when it is
present. A key is `"<condition>:<color|monochrome>"` for a **backdrop** image of
that treatment, or `"<condition>:<color|monochrome>:<trial>"` for **that trial's
own frame**, where `<trial>` is the trial id the plan carries (`PR01`…`PR06`,
`S01`…`S48`; every participant meets the same ids). Each value is a path
relative to the manifest's own directory. The runner shows the trial's own
frame when the manifest has one; failing that the condition's backdrop with the
trial's destination printed as text beside it; and with neither — or a missing
image file — a clearly labelled placeholder frame that is enough to test the
page but **not for participant runs**. A key outside those forms, or a
per-trial key naming no trial the plan has, is refused.

Because the page reads the captures by relative path, the rendered `run.html`
is self-contained only in placeholder mode: with captures it has to be opened
from the directory that holds `frames/`.

A complete capture set is one image per condition and trial — **4 × 54 = 216
images** — because a trial's colour mode is fixed by the item while its block's
condition rotates, so each item meets each condition once across a
four-participant rotation. Capture each one from the native client on a
disposable session with that condition's treatment and that trial's destination
on screen, and list them in `frames/manifest.json`. A backdrop-only manifest is
a partial set: it shows the treatments, and needs the destination text the
runner prints beside it.

The recorded columns are `participant, block, trial, condition, subset,
monochrome, target_code, response_code, elapsed_ms, timeout, error`; the first
seven are prefilled and the last four are the participant's response. `block`
`0` marks a practice trial, which `analyse` drops.

## Companion MT-02 trace set

`scripts/session-identity-traces.py` runs the MT-02 matrix on a desktop session
that has a display: condition off / Callsign / Orrery / Sprite × sidebar effects
on/off × three repeats, 10 s warm-up and 60 s at 1 Hz whole-process CPU, RSS and
thread counts from `/proc`, with metadata and a corner screenshot per run. The
2026-12-30 run on tinyboi (Xvfb + lavapipe, release build `73e1862c0`) is in
`docs/spaceport/evidence/session-identity-pilot/traces-20261230/` (`report.md`,
`traces.json`, screenshots). It is honestly a **process-cost** trace: the
repository's native `--performance-test` harness is macOS/Windows only and
`Window::render_to_image()` is unimplemented on Linux, so per-frame paint
budgets, GPU cost, input-to-present latency and governor `Level` telemetry are
not measurable there and remain owed to the native runners.
