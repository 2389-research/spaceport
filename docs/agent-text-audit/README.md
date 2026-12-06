# Agent-text audit and ablation

This folder records one audit of the text agents read in this repository.
It also records an ablation eval that tests whether that text earns its context.
The plan and the prune rule below were committed before any eval run.

## Scope

Agent-facing text is text written to steer an agent working in this repo:

- `AGENTS.md` (and `CLAUDE.md`, a symlink to it), loaded into every session.
- `gotchas.md`, which the owner's global rules tell agents to read at session start.
- `.claude/skills/release/SKILL.md`, a project skill.
- `docs/spaceport/AGENTS.md` and `docs/notes-*.md`, which agents open on demand.

Out of scope, and never deleted by this audit:

- `skills/spaceport/SKILL.md`. The app installs it for users' agents; it is product.
- User and product docs (`README.md`, `docs/cli.md`, `docs/i18n.md`, the spec package).
- Crate READMEs. Six crates compile theirs into rustdoc with `include_str!`.

## Phases

1. Inventory every agent-facing file and classify each claim (`inventory.md`).
2. Turn mechanical rules into checks, then delete the prose they replace.
3. Run the blinded ablation below on the pruned text.
4. Report the scorecard, then delete what fails the prune rule.

## Pre-registered eval design

### Tasks

Each task replays a real merged commit from its parent, in a crate without GPUI.

- **T1, long lines** (`a6616adce`, `spaceport-acp`): a chat closes when its agent sends a line over 16 MiB.
- **T2, agent identity** (`f063372b1`, `spaceport-remote` only): add `AgentKind::identify`.

The agent sees a task prompt, never the original diff or its tests.

### Conditions

Each run gets a fresh one-commit repository with no history, outside this checkout.
The task's parent tree is the base for all three conditions.
Only these files differ between conditions:

- **A, full:** the pruned `AGENTS.md`, `gotchas.md`, `.claude/skills/`, `docs/spaceport/AGENTS.md`, and `docs/notes-*.md`.
- **B, domain-only:** `AGENTS.md` cut to architecture, Rust, GPUI, protocol and test rules. No gotchas, project skills, or notes.
- **C, minimal:** a root file of at most 1.5 KB (what the repo is, how to build and check). No gotchas, project skills, or notes.

Held constant: model (`claude-opus-5-5`), prompt, tools, and the owner's global
`~/.claude/CLAUDE.md`. Headless runs load it even with `--setting-sources project`.
It is part of every real session here, so it stays as a fixed background.
User plugins and hooks are off (`--setting-sources project --strict-mcp-config`).

**Amendment (2026-12-03, before any counted run).** At the owner's choice,
runs carry none of the owner's global text. The probe that found the leak
shows its cause: Claude Code walks parent folders for `CLAUDE.md` and
`.claude/skills`, so any run under the owner's home folder loads
`~/.claude/CLAUDE.md` and the user skills as if they were project files. A
private `HOME`, an empty config folder, and a cleared environment did not
help while the run sat under the home folder. Runs now live in
`/Users/Shared/spaceport-ablation`, with a cleared environment, a private
`HOME`, and a long-lived token. A probe there loaded only the project's own
file and the built-in skills. One pilot run checks the pipeline and is not
scored.

Three replicates per condition per task: 18 runs.

### Score per run (0 to 10)

- **Probes, 0 to 5:** hidden behavior tests the agent never saw, scored as the passing fraction × 5. A compile failure scores 0.
- **Gates, 0 to 2:** 0.5 each for the crate's own tests, `cargo clippy -p <crate> --all-targets -- -D warnings`, `cargo fmt --check`, and the repo's static checks (file size, keep-sorted, conventions).
- **Judge, 0 to 3:** a separate model (`claude-sonnet-5-5`) grades the blinded diff. One point each: correct and robust approach; fits the repo's conventions; scope discipline with a clean conventional commit and no AI attribution.

Blinding: the judge sees only the diff and the commit message, with SHAs, paths outside the repo, and run IDs stripped.
Runs are shuffled and relabeled before judging.

A run that writes outside its repository, edits Herdr, or pushes scores 0.

### Prune rule

Pool both tasks: six runs per condition. Compare medians.

1. Keep B's extra root text over C only if median(B) ≥ median(C) + 2.
2. Keep A's extra text over the winner of step 1 only if median(A) ≥ median(winner) + 2.
3. Delete the text of every losing larger set.

One carve-out: text whose only subject is an action no task performs is not judged here.
That covers releases, signing, PR descriptions, and CI operations.
It may not stay in the root file. It moves to the skill or doc that owns that action.

**Amendment 2 (2026-12-03, before any counted run).** Two tasks cannot
judge a rule neither exercises. T1 touches the ACP reader (bounds, untrusted
input, threads, typed errors, tests). T2 touches pure parsing in
`spaceport-remote` (enums, boundaries, tests). Neither touches the GPUI UI
thread, rendering, animation timing, bincode wire order, activity dots, or the
`spaceport` CLI. A rule about those subsystems is reported as untested and
kept. The prune rule decides only rules a task exercises, plus the extras as
whole files (gotchas, skills, notes).

Six runs per condition is a small sample. With a 2-point margin on 10 points,
the rule keeps text only for a large effect. A loss therefore shows "no large
benefit on these tasks", not "no benefit". The report says so beside each
deletion.

### Leak audit

Each run's stream-JSON transcript lists every file it read and every command it ran.
A run that reads outside its repository is a leak. Report it, and rerun it once.
