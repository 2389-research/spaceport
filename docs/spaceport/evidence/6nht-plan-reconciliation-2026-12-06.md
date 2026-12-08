# Plan reconciliation pass — #328 (6nht), 2026-12-06

> **Superseded in part.** The [2026-12-08 pass](6nht-plan-reconciliation-2026-12-08.md)
> re-checked every status below. Two things changed: wx17 (#322) has since closed, which
> retires the "gates T02's re-proof" statements in the T02 row and in *What actually
> remains* item 2, and T11 has moved to `in_progress` with records to show for it. The rest
> of this table held on re-check.

The fork-vs-spec reconciliation demanded by issue #328: every `plan/tasks.json` status
cross-checked against landed PRs, the decision register, and today's issue-graph truthing.
Read at `af365b6c02` (main, 2026-12-06). `python3 tools/spec.py check` passes before and
after this pass (schema validation passed, 383 local file links checked).

## Registry state before reconciliation

14 tasks: 1 done (T00), 8 in_progress, 4 blocked, 1 not_started (T11). 59 acceptance
scenarios: 55 `herdr1:not_run`, 4 passed (all T00), 1 `core:blocked` (A04). 11 gaps, all
`open`.

## Per-task verdicts

| Task | Status | Verdict | Rationale |
| --- | --- | --- | --- |
| T00 | done | accurate | 4 scenarios passed; baseline pinned. |
| T01 | in_progress | accurate | Remaining work is production identity ownership (G-RELEASE) — blocked on owner ASC credentials, tracked as #325. A42 not run. |
| T02 | in_progress | accurate | G-MACHINE open (#352); the wx17 Core 0.1.20 schema re-audit (#322) gates the boundary re-proof. Core default flip ruled strictly after wx17 (owner, 2026-12-06). |
| T03 | in_progress | accurate | The workspace-document projection is built and extracted; the remaining work is recording scenario runs (A06–A09, A24 all `not_run`), which belongs with T11's matrix work. |
| T04 | blocked | **stale** | Its only `must_close_gaps` entry is G-LINK, and G-LINK's substance is resolved: PR #142 (merged 2026-11-20, recorded as D72) removed the client's last live plugin-execution path with a release-script guard, and measured against a real Herdr 1 instance that no read-only link-target route exists — making the client-side read-only open the complete read-only story available today. The "or equivalent proven terminal surface semantics" clause of G-LINK's required evidence is satisfied. What remains for T04 is recording scenario runs (A28–A34, all `not_run`), not gap closure. Status left `blocked` pending those runs; see G-LINK note below. |
| T05 | in_progress | accurate | Lifecycle rule (close/detach keeps daemons running) is tested and held through the lifecycle cluster (#364 family, closed 2026-12-06); parity scenario runs not yet recorded. |
| T06 | in_progress | accurate | G-CHAT open by D71 and gates the Core default flip; sheprd-acp kept as-is (owner option A, 2026-12-06). |
| T07 | in_progress | accurate | G-PORT (#353) and G-FILE open; G-MACHINE shared with T02. |
| T08 | blocked | accurate | G-OBS open and correctly so: D73 (landed) deleted the unfed usage/automation views rather than faking feeds; the gap stays open until a supported source contract exists. Issue #323 closed 2026-12-06 as superseded by D73. |
| T09 | in_progress | near-done | The command catalog and CLI are unified (`docs/cli.md`, the managed skill, control protocol); no open gaps. Remaining: scenario evidence for its acceptance rows. |
| T10 | in_progress | accurate, with a scope note | The excluded phone-control service remains deleted (D57); the mobile workstream under `mobile/` is a separate, out-of-spec-scope workstream kept outside the desktop release pipeline (AGENTS.md), and D76's optional private push is publication-gated (T13). No conflict with the spec's deletion mandate. |
| T11 | not_started | accurate | This is the qualification matrix (#319 macOS, #320 Windows, #321 Linux, #324 staged XL set) — the acceptance registry's 55 `not_run` rows are its work list. Needs real desktops; the windows-native CI job covers part of #320. |
| T12 | blocked | accurate | Depends on T11; D74/D75 shipped the Sparkle stable channel and naming, #325 holds the remaining production-signing credential work. |
| T13 | blocked | accurate | G-PUSH-* gaps; publication-gated by design (D76). |

## Gap record corrections

- **G-LINK** — issue text updated with #142's measured findings (previously it recorded an
  unmeasured probe: "not itself measured against a Herdr 1 instance"). Status stays `open`
  only because its required evidence names scenario runs A30/A33 that the acceptance
  registry has not recorded; the plugin-activation negative is test-enforced (links suite:
  154 tests pass at `af365b6c02`) and guarded in the release scripts. When T11's matrix
  records A30/A33, G-LINK resolves and T04 unblocks.

## What actually remains (the fork's honest critical path)

1. **T11's qualification matrices** — the single largest remaining body of work, and the
   gate for T12 and the acceptance registry's 55 open rows. macOS (#319) can start on this
   machine; Windows (#320) is partially CI-covered; Linux (#321) needs a desktop.
2. **wx17** (#322) — externally gated on Core 0.1.20 shipping; gates T02's re-proof and the
   Core default flip (#327, ruled 2026-12-06).
3. **G-MACHINE/G-PORT/G-FILE** (#352, #353) — core-mediated machine actions and forwarding,
   gated on Core capability, not fork effort.
4. **G-RELEASE credentials** (#325) — owner action.
5. **G-OBS / G-PUSH-*** — deferred by design until supported feeds/transport exist.

## Method note

Statuses were checked against: merged-PR records (#142, #317/#318 closures, #364 family,
D72–D76), the decision register, today's issue-graph truthing (comments on #317, #323,
#329, #364, #369), and direct test runs (`cargo test -p spaceport-gpui links` → 154
passed). No status was flipped without its acceptance evidence, per the package's
"never mark an unavailable test as passed" rule.
