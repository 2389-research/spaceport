# Reported agent state durability (#1180)

## Status

**Root cause found in Herdr 0.9.5; no Spaceport change.** A state sent with
`herdr pane report-agent` is discarded when the pane's shell is at its prompt
and the report uses an agent label Herdr does not know. Herdr treats such a
report as a self-reported agent and clears it on the next shell-return pass.
The A52 numbers reproduce: 629, 900 and 1036 ms in three trials for
623, 869 and 975 ms when the finding was recorded.

Spaceport is closed out of this defect: it holds no pane lifecycle state of its
own to lose, and it must not keep one (see "Why Spaceport is not the cause").
What is left is a rule for anyone who builds a reported-attention fixture,
recorded in "What a reported-attention fixture must run" below.

## Reproduction

Herdr `0.9.5` (`/opt/homebrew/bin/herdr`, sha256
`1eb937793c3414a15ee1952c4bc1c9dd0cb2bf5601ac594a4e0016ccd50f94e6`), macOS
26.7.1 arm64. One private named session under `/tmp`, every command under
`env -i` with only that fixture's `HOME`, `PATH`, `TMPDIR`,
`HERDR_TEST_TMPDIR` and `XDG_*`. No Spaceport process ran: only the `herdr`
binary and its private server were involved.

The fixture is the A52 shape: workspace `w1`, two `--no-focus` tabs, each pane
at an `-sh` prompt. The report targets `w1:p3`; a poll reads `pane get` every
100 ms. Running the committed A52 harness
(`docs/spaceport/evidence/tng8/logs/A52-report-agent-decay.sh` on branch
`docs/1168-a52-operating-agent-journey` at `b0298f9cce`) produced:

| Trial | State became `unknown` after |
| --- | --- |
| 1 | 629 ms (5 polls) |
| 2 | 900 ms (7 polls) |
| 3 | 1036 ms (8 polls) |

A second probe held the fixture fixed and changed one condition at a time:
`docs/investigations/report-agent-durability-1180.sh`, with its raw output in
`report-agent-durability-1180.log`. It reports `--state blocked`, then runs
`pane get` 40 times with at least 100 ms between calls; each call's own
latency adds to that, so the loop is about 4 s nominally and longer on the
wall clock. The table is one run; the clear time varies with which detection
pass sees the shell.

| Variant | Action | Result (one run) |
| --- | --- | --- |
| A | custom label `reviewer`, shell at prompt | cleared at 630 ms |
| B | known label `claude`, shell at prompt | still `blocked` after 40 polls (about 4 s nominal or longer) |
| C | custom label, `--agent-session-id S1` | cleared at 382 ms |
| D | `report-agent-session` then `report-agent` | cleared at 856 ms |
| E | custom label after `sleep 300` is in front | still `blocked` after 40 polls (about 4 s nominal or longer) |
| F | variant E, then Ctrl-C and the shell back in front | cleared at 507 ms |
| G | custom label, then read after 1.5 s with no poll | `unknown` |

Variant G rules out the poll itself. Variants C and D rule out session
identity. Variant B shows the trigger is the label Herdr can parse, not the
report mechanism. Variants E and F show the trigger is the shell returning to
its prompt, not elapsed time.

## Cause in Herdr 0.9.5

Source read from the `v0.9.5` tag; nothing is vendored or patched in this
repository.

1. `pane.report_agent` stores the report as hook authority. Inside
   `src/terminal/state.rs`, `self_reported_agent_active` returns true only when
   `crate::detect::parse_agent_label(&authority.agent_label)` is `None` — that
   is, when the label is not one of Herdr's built-in agents.
2. The pane monitor calls `report_self_reported_agent_shell_return`
   (`src/pane.rs`) for such a pane at most once per second
   (`SELF_REPORTED_AGENT_SHELL_RECHECK`). It asks `pane_shell_is_idle`
   (`src/detect/mod.rs`), which is true when the foreground process group is
   the shell process itself (`available_pane_shell_from_job`,
   `src/platform/mod.rs`).
3. That sends `AppEvent::ReportedAgentShellReturned`
   (`src/app/actions.rs`), and `clear_self_reported_agent`
   (`src/terminal/state.rs`) clears the agent name, state and resume command.

The first check can run immediately after the report, so the visible lifetime
is anywhere from a few tens of milliseconds to just under a second, matching
both the recorded 623–975 ms range and the earlier 34 ms observation. This is
not an expiry: `pane report-agent` has no timeout and no TTL. `report_metadata`
has `ttl_ms`, but that field belongs to display-only metadata (title, display
name, state labels, tokens; `src/terminal/metadata.rs`) and cannot clear a
state report.

Herdr documents the same rule for agent authors: an agent that exits without
releasing is cleared "once the pane is back at its idle shell prompt", as a
safety net. A manual CLI report on a shell pane looks identical to that case,
so the safety net removes it.

## Why Spaceport is not the cause

The only Spaceport writer of a pane lifecycle state is
`crates/spaceport-acp/src/herdr.rs` (`pane.report_agent`, source `herdr-acp`,
label `acp`). It runs inside the pane as the foreground program, so Herdr's
`pane_shell_is_idle` check is false while the adapter runs; a report stays
until the next activity, and `Reporter::close` releases the agent on exit. Its
tests already pin the report and release sequence
(`crates/spaceport-acp/src/herdr/tests.rs`,
`.../tests/activity.rs`).

The decay reported here needs no Spaceport process; the reproduction used none.
Spaceport also must not keep a client-side attention ledger instead: activity
dots come from the daemon's snapshot, never from a client-local one.

## Proposal

For Herdr, in order of preference:

1. Let `pane.report_agent` opt out of process attribution, for example with a
   `hold` flag or a `ttl_ms` field (both CLI and JSON API). A held report is
   cleared by `pane.release_agent`, by its TTL, or by a newer report from the
   same source. This is the case an operator or monitor needs: mark a pane as
   needing attention when no agent process owns it.
2. If Herdr keeps the current rule, document that `pane.report-agent` cannot
   mark a shell pane and that a caller needs a foreground agent process. A52's
   "reported attention" half would then need a fixture that runs a real agent
   (or `sheprd-acp`) rather than a bare shell. The documenting half of this
   bullet is done here, in the next section; the fixture half is not, since
   that re-runs a recorded journey.

Until one of those lands, A52's finding 4 stays a runtime limitation, not a
Spaceport defect. Keep issue #1180 open with this proposal.

## What a reported-attention fixture must run

Herdr 0.9.5 clears a report from a label it does not parse once the pane's
foreground process group is the shell (see "Cause in Herdr 0.9.5"), so a check
that a pane's reported attention reaches a client has to keep the reporter in
front of the shell:

- **A real agent with its Herdr integration installed.** Herdr's own
  integration posts `pane.report_agent` from the agent's lifecycle hooks under
  a label Herdr parses, which the daemon treats as lifecycle-hook authority
  rather than a self-reported agent (`docs/notes-active-agent-bug.md` records
  the `full_lifecycle_hook_authority` field behind that).
- **`sheprd-acp` itself.** The chat adapter is the pane's foreground program,
  reports source `herdr-acp` label `acp`, and releases the agent in
  `Reporter::close` (`crates/spaceport-acp/src/herdr.rs`).

Neither route needs the `hold` or `ttl_ms` field this Proposal asks Herdr for.
A bare `-sh` pane cannot carry reported attention on Herdr 0.9.5 under a label
Herdr does not parse, whatever source, session identity or sequence number the
report carries; variant B holds only because `claude` is one of its own labels.

What that means for the two recorded scripts, neither of which is rewritten
here:

- A re-run of A52's reported-attention leg starts from
  `docs/spaceport/evidence/tng8/logs/A52-herdr1-fixture.sh` and puts one of the
  two routes above behind `w1:p3` in place of its bare shell, then records a
  fresh transcript and index. The committed run stays as the evidence of what a
  bare shell can and cannot show.
- `docs/spaceport/evidence/tng8/logs/A52-report-agent-decay.sh` stays as it
  is: reproducing the decay is its job, and it is the harness that would show a
  `hold` report outliving the shell once Herdr offers one.

## What this does not prove

One Herdr version, one platform, one fixture. The measurements are a single
idle-machine run and are not a benchmark. Variant B persists only because
`claude` is a built-in label; it is evidence of the trigger, not a workaround,
because it would misname the agent. No Herdr behaviour on other versions, and
no Spaceport change, is claimed.
