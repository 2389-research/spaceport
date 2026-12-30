# Stream Deck Mission Control — programmer entrypoint

Current authorized state (2026-12-30 local check-in): **SD01 / #1862** and **SD02 / #1863** are **Ready for studies only**. The other 26 children remain **Icebox**; epic #1860 is a **Backlog container**. **SD03 / #1864 waits on SD01.** **No integration implementation is authorized.**

## Read first

- [Planning PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [local PRD.md](PRD.md)
- [Interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) · [local mockup.html](mockup.html)
- [Sequence and phase gates](SEQUENCE.md) · [Review and evidence receipt](REVIEW.md) · [Local task metadata](tasks.json)
- [Epic #1860](https://github.com/2389-research/spaceport/issues/1860) · [SD01 #1862](https://github.com/2389-research/spaceport/issues/1862) · [SD02 #1863](https://github.com/2389-research/spaceport/issues/1863) · [SD03 #1864](https://github.com/2389-research/spaceport/issues/1864)

## First tasks

1. **SD01 / #1862 — Ready for studies only.** Verify which Spaceport runtimes a deck can safely observe. Produce the versioned capability matrix and evidence; no new APIs, daemon, autostart or integration implementation.
2. **SD02 / #1863 — Ready for studies only** (unowned; needs an owner and one operator session on indigo). Review the physical deck layout with realistic edge states. This is an operator-assisted hardware trial on Clint's Mac indigo; connected Stream Deck+ verified 2026-12-30. Browser checks and native rasters do not pass the physical gate. With the operator, temporarily display synthetic fixtures through Decker and restore the prior display/profile; no live-session control or persistent profile changes.
3. **SD03 / #1864 — Icebox; waits on SD01.** Specify the Decker capabilities needed for a live attention desk and record acceptance or a no-go.

The other children stay Icebox. Do not start integration implementation from this handoff.

## Dependency contracts

- Phase 0: SD01 and SD02 are the only Ready studies; SD03 waits on SD01.
- SD04 needs SD01 and SD02; SD05 and SD25 need SD01; SD06 needs SD05; SD08 needs SD03 and SD07.
- SD09 needs SD08 and SD06; SD11 needs SD04, SD06, SD09, SD10 and SD26; SD23 needs SD22, SD09 and SD26.
- SD25 supplies the resolved-appearance snapshot to SD26; SD26 gates the SD11 pilot and SD23 identity rendering.
- Upstream Decker D1–D3 (transient frames, bounded generation-tagged input, ownership/reconnect) are external prerequisites, not Spaceport tickets. They are filed upstream as [D1 / decker#1](https://github.com/2389-research/decker/issues/1), [D2 / decker#2](https://github.com/2389-research/decker/issues/2) and [D3 / decker#3](https://github.com/2389-research/decker/issues/3) (2026-12-30). SD08/SD11/SD24 cannot promote until D1–D3 are accepted with pinned issue/version links. No Decker changes are authorized.
- SD27 (#1898, sample-state fixture set) needs SD01; SD28 (#1899, post-pilot design mockups) needs SD02. Both were added as Icebox children by the 2026-12-30 product-steward sweep; the repo totals are 28 children / 38 dependency edges.
- Revisit **2027-01-13**, or earlier on a named dependency/design decision. Further promotion is explicit by the product owner/delegate.
- Full arrays and prose: [tasks.json](tasks.json) and [SEQUENCE.md](SEQUENCE.md).

## Physical and Decker gates

- Physical checks are an **operator-assisted hardware trial** on **Clint's Mac indigo**; the connected Stream Deck+ was verified **2026-12-30**.
- Hardware access requires **indigo and operator participation**. Do not assume another worker or machine can reach the deck.
- SD02 may temporarily display synthetic fixtures through Decker with the operator and restore the prior display/profile. No live-session control or persistent profile changes. This handoff itself performs no hardware writes.
- SD02, SD11 and SD26 require desk-distance checks on the real deck at normal room light and preferred brightness. The current device profile is unchanged; browser screenshots, CSS sizes and native raster exports are not physical acceptance evidence.
- Decker remains the sole HID owner. No integration implementation is authorized by this handoff.

## Browser checks (mockup only)

Prerequisites:

- Node.js with ESM support (tested with Node 26).
- Google Chrome installed; `mockup-test.mjs` launches Playwright headless with `channel: 'chrome'`.
- Playwright installed outside the repo and exposed through `PLAYWRIGHT_MODULE`.

Reproduce from the repository root:

```sh
npm install --prefix "$HOME/.cache/spaceport-deck-check" playwright@1.66.1
PLAYWRIGHT_MODULE="$HOME/.cache/spaceport-deck-check/node_modules/playwright/index.mjs" \
  node docs/spaceport/stream-deck/mockup-test.mjs
```

The script reads `mockup.html`, writes review captures and native raster fixtures under `review/`, and makes no network, API or device calls. It checks default privacy aliases versus opt-in fictional labels, layout at narrow widths, stale/empty guards, keyboard focus and native 120×120 / 200×100 raster dimensions. Passing these checks does not qualify hardware legibility or authorize implementation.

## Plan validation

```sh
python3 docs/spaceport/stream-deck/validate_plan.py
```

The stdlib validator checks unique task IDs and issues, dependency existence and cycles, dependency arrays versus the task body prose, only SD01/SD02 Ready with the rest Icebox, SD11/SD23 including SD26, and absence of blanket Icebox wording in current instructions. It derives counts from `tasks.json` rather than asserting a fixed total.

## Source state and stable links

Repository sources in this directory are canonical; see Git history for the handoff commit. Earlier uncommitted planning notes are historical. Artifact pages are review copies, with a [source archive](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/stream-deck-handoff.zip) attached for programmers. The handoff is pushed for review as PR #1896 (docs only); no integration PR is open. Remote GitHub/board metadata records the two approved Ready studies.

Stable review links: [PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) · [Epic #1860](https://github.com/2389-research/spaceport/issues/1860).
