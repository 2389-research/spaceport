# Mission Control planning — review and publication receipt

Date: 2026-12-30. Scope of the initial receipt below: PRD, design mockup and task decomposition. No product code or device configuration changed during this planning task. Current authorized status is recorded first; older Icebox-only wording below is historical.

## Current authorized status — 2026-12-30 check-in

- **SD01 / #1862** and **SD02 / #1863** studies are complete and closed; **SD03 / #1864**, **SD04 / #1865** and **SD07 / #1868** are **Ready** (product-owner promotion 2026-12-31); the other 23 children remain **Icebox**; epic #1860 stays a **Backlog container**. SD07 also depends on SD05 / #1866, which is Icebox.
- **2026-12-31 promotion receipt:** the product owner promoted SD03 (#1864), SD04 (#1865) and SD07 (#1868) to Ready after the SD01/SD02 studies closed; the issue bodies, crew cards g1864/g1865/g1868 and `tasks.json` mirror the promotion. SD03 and SD04 prerequisites are satisfied; SD07 still waits on SD05 (#1866, Icebox) to finish.
- Physical checks are an **operator-assisted hardware trial** on **Clint's Mac indigo**; the connected Stream Deck+ was verified **2026-12-30**. Access requires indigo and operator participation. SD02 may temporarily display synthetic fixtures through Decker with the operator and restore the prior display/profile; no live-session control or persistent profile changes. This handoff performs no hardware writes.
- Mockup fictional named hosts and projects illustrate the **explicit opt-in display**, not the production default. The default uses privacy aliases and shows no real host, session or project labels; the approved silly names and visual layout remain in the opt-in view.
- SD11 and SD23 dependency prose and SEQUENCE rows now include SD26, matching the dependency arrays (28 children — 7 S, 18 M, 3 L; 38 dependency edges after the product-steward sweep above).
- Sources in this directory are canonical; the operator authorized the handoff commit and SD01/SD02 promotion. See Git history for the commit. The handoff landed as PR #1896 (docs only) and the product-steward sync is PR #1907; no integration PR is open; the artifact source archive makes this handoff available to programmers.

## Product-steward sweep — 2026-12-30

An independent product-steward sweep (report-only) reviewed the 26-child set against the PRD, SEQUENCE, README, `tasks.json`, the GitHub issues, the crew board and the Spaceport repo conventions. The supervisor applied the accepted changes to the issues, the epic, the crew board and these files:

- **Upstream links pinned in every child body.** The placeholder "Upstream issue/version links: unassigned" is replaced with the filed upstream issues ([decker#1](https://github.com/2389-research/decker/issues/1) D1, [decker#2](https://github.com/2389-research/decker/issues/2) D2, [decker#3](https://github.com/2389-research/decker/issues/3) D3, open, not accepted), per ticket: the acceptance gate for SD03/SD08/SD09/SD10/SD11/SD21/SD24/SD23, the static-versus-dynamic distinction for SD19/SD20, and "none in this ticket" for the rest.
- **Repo-convention acceptance lines added** to SD02 (trial result artifact addendum), SD04 and SD05 (docs/cli.md "Adding a command" and i18n where a command is new), SD06 and SD25 (the full command deliverable set), SD11 (local-only/privacy audit per SD-R11 and a recorded product-owner accept/reject of phase 2), SD24 (troubleshooting + user-facing docs link) and SD26 (interactive mockup + before/after native captures before Ready).
- **Epic #1860 governance added:** upstream status, promotion gates (G0/G1, who decides, evidence per gate), pause/stop criteria, scope guardrails (macOS Apple-silicon first, one deck, out-of-scope platforms and gestures), repo conventions and the board-as-source-of-truth status pointer.
- **Two new Icebox children** from the sweep's expansions: [SD27 / #1898](https://github.com/2389-research/spaceport/issues/1898) (S, phase 1, depends SD01) — one shared privacy-safe sample-state fixture set; [SD28 / #1899](https://github.com/2389-research/spaceport/issues/1899) (S, phase 2, depends SD02) — interactive mockups for the six post-pilot deck views. Both have GitHub sub-issue and blocked-by links and crew cards g1898/g1899.
- **Totals:** 28 children — SD03/SD04/SD07 Ready, SD01/SD02 done, 23 Icebox; 7 S / 18 M / 3 L; 38 dependency edges. SD01's capability matrix closed via PR #1911 / issue #1862; SD02's operator-assisted physical trial closed via PR #1908 / issue #1863 (mapping approved as designed, config restored).

## Physical-screen correction — 2026-12-30

The operator clarified that legibility means the literal device screens. Browser enlargement is not an acceptance fix. The mockup now rasterizes native 120×120 keys and 200×100 strip segments; the exported composite strip is 800×100. Key fonts are fixed at 24px label/20px status with large symbols; strip fonts are fixed at 20/28/22px. Long text is abbreviated, never auto-shrunk. Theme changes repaint these same native rasters.

Native PNG fixtures are attached to the design artifact. These images have not been installed on the hardware, and actual device legibility remains unverified. SD02, SD11 and SD26 now explicitly require desk-distance checks on the real deck; web screenshots cannot pass that gate. The current device profile is unchanged.

## Readability and inherited appearance follow-up — 2026-12-30

- Deck preview is full-width with 22–26px key labels, larger graphics and 44px-or-larger knob arrow targets. Narrow screens scroll the hardware preview rather than shrinking its labels.
- Added illustrative dark, light and warm app palettes, a plain/orbital style preview, and a visible neutral fallback for unavailable appearance. These are not live application sync.
- Browser checks pass at 320, 390, 740, 800 and 1440px: no body overflow, no clipped key contents, keyboard and stale guards retained. Four palette/fallback cases meet 4.5:1 for tested key/strip text. Physical device qualification is still pending.
- Independent review found no P0/P1; follow-up notes addressed clipping, theme-safe danger ink, scroll discoverability, stale-appearance preview and mobile hit-area checks.
- PRD SD-R14 requires the selected target's resolved app theme and already-enabled style, with readability overriding exact color matching.
- Added [SD25 / #1890](https://github.com/2389-research/spaceport/issues/1890) and [SD26 / #1891](https://github.com/2389-research/spaceport/issues/1891), both M/Icebox. Pilot SD11 and optional identity SD23 now depend on SD26. Current total: **28 children — 7 S, 18 M, 3 L**; 38 dependency edges after the product-steward sweep above. The initial 24-ticket receipt below is historical.
- [Light-theme large-control capture](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/light-theme.png).

## Published

- [Epic #1860](https://github.com/2389-research/spaceport/issues/1860)
- [PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/)
- [Interactive mockup](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/)
- [Desktop browser capture](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/desktop.png)
- [390px browser capture](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/phone.png)
- [Stale-state browser capture](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/stale.png)

These are browser captures of synthetic design fixtures, not Spaceport native screenshots or physical Stream Deck evidence. Actual native/hardware capture is still an SD02/SD11 gate. The copies committed under `docs/spaceport/stream-deck/review/` are the canonical record; the artifact links are review copies of the same images.

## Product review (historical — initial 24-ticket publication)

The bullets below record the initial publication before the 2026-12-30 SD01/SD02 studies promotion; current authorized status is above.

- 24 children at initial publication: 5 S, 16 M, 3 L; planning state was Icebox-only.
- Epic is a Backlog container, not Ready or Doing.
- GitHub native sub-issue hierarchy verified at initial publication: 24 open children.
- Native blocked-by links were written for 31 edges. Board parent, outgoing blocks and depends_on fields mirror the DAG.
- Read back the initial 24 board cards: Icebox, expected parent, sizes and dependency fields agree.
- Every child includes outcome, acceptance checks, scope exclusions, access, approval boundary, dependencies and revisit 2027-01-13.
- Independent task reviewer: all initial P1s resolved; publish verdict.
- Independent PRD reviewer: exact-target command gap and explicit window pinning fixed; no remaining P1. Latest-alert source clarified as unavailable in MVP.
- Independent interaction reviewer: final mockup verdict OK after privacy/freshness separation, focus retention, opt-in gates and pending-chat suppression fixes.

## Browser validation

Run with Node, Playwright and Google Chrome available:

```sh
PLAYWRIGHT_MODULE=/path/to/playwright/index.mjs node docs/spaceport/stream-deck/mockup-test.mjs
```

Passed in isolated headless Google Chrome on this Mac (re-run 2026-12-30 after the status and privacy-default clarification):

- Eight keys, four LCD segments, four knobs.
- Default view uses privacy aliases (`host-a`/`project-a`) and no real host, session or project labels; explicit opt-in reveals the fictional silly names; open receipts use aliases by default. Knob selection does not navigate.
- Exact-target open receipts are simulation only.
- Stale, disconnected, unsupported and empty guards; Privacy does not reset freshness.
- Briefing/Rex simulated opt-in gates default off.
- Reviewed uses the displayed boundary; newer changes stay unread.
- Inbox acknowledgement is separate from navigation and permission approval.
- Stop confirmation defaults to Cancel; Escape and generation change refuse action.
- Keyboard focus survives knob rendering.
- All seven page modes fit at 390px without horizontal overflow.
- No browser JavaScript errors.

The mockup makes no network/API calls, writes no local storage and controls no device. Quantitative product targets in the PRD are not measurements.

## Scope and tooling notes

The pack canon check reported no drift. Pack board-lint was clear but applies to the pack board, not Spaceport. The generic `product` CLI hardcodes `pi-pack-kanban`; it was not used to write Spaceport items. Publication used GitHub CLI and the existing artifact-host CLI against `spaceport-crew`.

The repository's `scripts/check-board-sync.py` reported one unrelated existing mismatch: Done card `g1449` points to an open issue. This task did not change or close it. No uncarded issue from this planning set was reported.

Decker D1–D3 are filed upstream as [decker#1](https://github.com/2389-research/decker/issues/1), [decker#2](https://github.com/2389-research/decker/issues/2) and [decker#3](https://github.com/2389-research/decker/issues/3) (2026-12-30); not implemented. Upstream acceptance and pinned version links remain the SD08/SD11/SD24 gate. Runtime coverage, native proof and architectural exceptions remain explicit promotion gates.

Historical note: the initial planning pass left repository sources uncommitted in branch `docs/stream-deck-mission-control`, worktree `.worktrees/stream-deck-prd`; the repository requires explicit permission for commits/pushes/PRs, and none was requested or performed then. The later handoff pass was authorized to commit the planning sources and promote SD01/SD02. Repository sources are canonical; artifact copies and GitHub issues are the shared review and task surfaces.
