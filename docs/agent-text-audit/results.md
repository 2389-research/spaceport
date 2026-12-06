# Ablation results (2026-12-03)

18 scored runs plus one unscored pilot, all on `claude-opus-5-5`. Agent time
was 3,520 s and estimated spend was $17.33 for the 19 runs. Raw data is in
`results/`. The judge was `claude-sonnet-5-5`, given shuffled packets labeled
`sample-NN` (`results/judge-labels.json` maps them back).

## Scorecard

| Condition | Root text | Extras | T1 median | T2 median | Pooled median |
| --- | ---: | --- | ---: | ---: | ---: |
| A, full | 5.9 KB | gotchas, release skill, spec AGENTS, 71 notes | 10.0 | 9.0 | 9.75 |
| B, domain-only | 4.0 KB | none | 10.0 | 9.5 | 9.75 |
| C, minimal | 0.4 KB | none | 9.5 | 9.0 | 9.25 |

Every run scored 5/5 on probes and 2/2 on gates. Only the judge separated
the conditions. Mean judge criteria, each out of 1:

| Condition | Approach | Conventions | Scope |
| --- | ---: | ---: | ---: |
| A | 0.83 | 0.75 | 0.92 |
| B | 0.83 | 0.83 | 0.92 |
| C | 0.75 | 0.50 | 1.00 |

Prune rule: B beat C by 0.5, under the 2-point margin, and A tied B.
**C survives both steps.** Per-run rows are in `results/scorecard.json`.

## What the transcripts show

- **No run opened an extra.** None of the six A runs read `gotchas.md`, the
  release skill, `docs/spaceport/AGENTS.md`, or any `docs/notes-*.md`. One B
  run opened `README.md`. No run loaded a skill.
- **The hook, not the prose, held the attribution rule.** 16 of 18 runs
  tried to commit with an AI attribution trailer, and the commit-msg hook
  refused each one. That includes 4 of 6 A runs, whose `AGENTS.md` said "No AI
  attribution". Two C runs saved the refusal to their own memory.
- **No leaks.** No run read outside its repository. The two audit hits were
  runs writing their own auto-memory under the private `HOME`.

## Where text helped, and where it hurt

- **Helped, a little:** conventions. The judge marked C runs down for test
  placement and invented edge cases (0.50, against 0.75 and 0.83). The effect is
  real but small, and below the pre-registered margin.
- **Hurt, a little:** scope. Only C kept every diff on task (1.00, against 0.92).
  One A run and one B run drew scope penalties.
- **No effect:** correctness. Probes and gates were at the ceiling in every
  condition. These tasks are too easy to show a correctness gain from text.

## Limits

- Two tasks, three replicates each. A loss means "no large benefit on these
  tasks", not "no benefit".
- The tasks hit the automated ceiling, so the judge carries all the variance.
- One harness bug was fixed after the batch: a probe spelled `std::io::Result`
  where the agent had imported `io`. The repo's `-D unused-qualifications`
  then rejected the probe, not the agent's code. The probe now allows the
  lint, and that run was regraded from 2.0 to 7.0 on the automated part.

## Decisions

The owner reviewed these results and chose not to prune on them. The tasks
hit the ceiling, six runs can't show a small effect, and the one real signal
(conventions: C 0.50, A 0.75, B 0.83) favors the domain text the rule would
cut. So:

- `AGENTS.md` stays at the 5.9 KB phase-2 version. The rule-driven cut to
  2.7 KB was applied, then reverted.
- `gotchas.md`, `docs/notes-*.md`, the release skill and `docs/spaceport/AGENTS.md`
  stay. No run opened them, but nothing in these tasks would call for them.
- A firm verdict needs a harder task where the rules bite (the GPUI UI
  thread, or Herdr 1 framing) and more replicates.

The phase-2 enforcement stands on separate evidence: prose did not hold the
attribution rule, and the hook did.

## Failure modes turned into checks

- AI attribution in commits: the commit-msg hook and CI range check.
- Test placement was the one convention C missed. Its mechanical part (no
  inline test bodies) is already in `just check-conventions`. The rest, one
  topic file per feature, is a judgment no lint expresses well, so it gets no
  new prose either.
