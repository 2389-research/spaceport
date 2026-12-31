# Stream Deck Mission Control — sequence

[PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [Interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/)

**SD01 and SD02 studies are complete and closed; SD03, SD04 and SD07 are Ready** (product-owner promotion 2026-12-31). The other 23 children stay **Icebox**. The epic is a **Backlog container**, not permission to start the other children; each needs its own explicit promotion. SD07 also depends on SD05, which is still Icebox. Revisit: **2027-01-13**, or a named dependency/design decision.

S = one bounded known change; M = one thin workflow slice; L = one settled end-to-end outcome, one PR. Unproven approach means a study first, not an optimistic L.

| Issue | Phase | Size | Outcome | Depends on |
|---|---|---|---|---|
| [SD01 / #1862](https://github.com/2389-research/spaceport/issues/1862) | 0 | S | Verify which Spaceport runtimes a deck can safely observe | — |
| [SD02 / #1863](https://github.com/2389-research/spaceport/issues/1863) | 0 | S | Review the physical deck layout with realistic edge states | — |
| [SD03 / #1864](https://github.com/2389-research/spaceport/issues/1864) | 0 | M | Specify the Decker capabilities needed for a live attention desk | [#1862](https://github.com/2389-research/spaceport/issues/1862) |
| [SD04 / #1865](https://github.com/2389-research/spaceport/issues/1865) | 1 | M | Open Spaceport from a simple opt-in deck profile | [#1862](https://github.com/2389-research/spaceport/issues/1862), [#1863](https://github.com/2389-research/spaceport/issues/1863) |
| [SD05 / #1866](https://github.com/2389-research/spaceport/issues/1866) | 1 | M | Read an honest agent roster for the deck | [#1862](https://github.com/2389-research/spaceport/issues/1862) |
| [SD06 / #1867](https://github.com/2389-research/spaceport/issues/1867) | 1 | L | Open the exact observed agent without following accidental focus | [#1866](https://github.com/2389-research/spaceport/issues/1866) |
| [SD07 / #1868](https://github.com/2389-research/spaceport/issues/1868) | 1 | M | Browse agents without the deck moving targets under your fingers | [#1866](https://github.com/2389-research/spaceport/issues/1866), [#1863](https://github.com/2389-research/spaceport/issues/1863) |
| [SD08 / #1869](https://github.com/2389-research/spaceport/issues/1869) | 1 | M | See live agent tiles and the selected identity on the deck | [#1864](https://github.com/2389-research/spaceport/issues/1864), [#1868](https://github.com/2389-research/spaceport/issues/1868) |
| [SD09 / #1870](https://github.com/2389-research/spaceport/issues/1870) | 1 | M | See when the deck is stale and recover without replaying actions | [#1869](https://github.com/2389-research/spaceport/issues/1869), [#1867](https://github.com/2389-research/spaceport/issues/1867) |
| [SD10 / #1871](https://github.com/2389-research/spaceport/issues/1871) | 1 | M | Hide agent details on a shared desk | [#1869](https://github.com/2389-research/spaceport/issues/1869) |
| [SD11 / #1872](https://github.com/2389-research/spaceport/issues/1872) | 1 | S | Qualify the first navigation-only deck pilot | [#1865](https://github.com/2389-research/spaceport/issues/1865), [#1867](https://github.com/2389-research/spaceport/issues/1867), [#1870](https://github.com/2389-research/spaceport/issues/1870), [#1871](https://github.com/2389-research/spaceport/issues/1871), [#1891](https://github.com/2389-research/spaceport/issues/1891) |
| [SD12 / #1873](https://github.com/2389-research/spaceport/issues/1873) | 2 | M | Browse unread Briefing changes from the deck | [#1872](https://github.com/2389-research/spaceport/issues/1872) |
| [SD13 / #1874](https://github.com/2389-research/spaceport/issues/1874) | 2 | M | Mark only the Briefing changes actually displayed as reviewed | [#1873](https://github.com/2389-research/spaceport/issues/1873) |
| [SD14 / #1875](https://github.com/2389-research/spaceport/issues/1875) | 2 | M | Browse the opt-in Rex attention inbox from the deck | [#1872](https://github.com/2389-research/spaceport/issues/1872) |
| [SD15 / #1877](https://github.com/2389-research/spaceport/issues/1877) | 2 | M | Acknowledge or snooze one selected Rex notification | [#1875](https://github.com/2389-research/spaceport/issues/1875) |
| [SD16 / #1878](https://github.com/2389-research/spaceport/issues/1878) | 3 | M | Stop one explicitly selected chat turn from the deck | [#1872](https://github.com/2389-research/spaceport/issues/1872) |
| [SD17 / #1879](https://github.com/2389-research/spaceport/issues/1879) | 3 | M | Resume one held chat prompt deliberately | [#1878](https://github.com/2389-research/spaceport/issues/1878) |
| [SD18 / #1880](https://github.com/2389-research/spaceport/issues/1880) | 3 | M | Read host health and navigate to the chosen machine | [#1872](https://github.com/2389-research/spaceport/issues/1872) |
| [SD19 / #1881](https://github.com/2389-research/spaceport/issues/1881) | 3 | S | Adjust Spaceport text size with a physical knob | [#1865](https://github.com/2389-research/spaceport/issues/1865) |
| [SD20 / #1882](https://github.com/2389-research/spaceport/issues/1882) | 3 | S | Adjust Spaceport notification volume with a physical knob | [#1865](https://github.com/2389-research/spaceport/issues/1865) |
| [SD21 / #1883](https://github.com/2389-research/spaceport/issues/1883) | 3 | L | Enter and leave a reversible focus preset | [#1872](https://github.com/2389-research/spaceport/issues/1872), [#1880](https://github.com/2389-research/spaceport/issues/1880) |
| [SD22 / #1884](https://github.com/2389-research/spaceport/issues/1884) | 4 | M | Decide whether Orrery can work on the physical LCD strip | [#1872](https://github.com/2389-research/spaceport/issues/1872) |
| [SD23 / #1885](https://github.com/2389-research/spaceport/issues/1885) | 4 | L | Show an optional session-identity Orrery on the deck | [#1884](https://github.com/2389-research/spaceport/issues/1884), [#1870](https://github.com/2389-research/spaceport/issues/1870), [#1891](https://github.com/2389-research/spaceport/issues/1891) |
| [SD24 / #1886](https://github.com/2389-research/spaceport/issues/1886) | 1 | M | Install and remove the qualified deck integration without disturbing sessions | [#1872](https://github.com/2389-research/spaceport/issues/1872) |

## Appearance follow-up — required for the pilot

| Issue | Phase | Size | Outcome | Depends on |
|---|---|---|---|---|
| [SD25 / #1890](https://github.com/2389-research/spaceport/issues/1890) | 1 | M | Read the selected target's resolved app appearance | [SD01 / #1862](https://github.com/2389-research/spaceport/issues/1862) |
| [SD26 / #1891](https://github.com/2389-research/spaceport/issues/1891) | 1 | M | Carry app themes and styles onto readable deck graphics | [SD08 / #1869](https://github.com/2389-research/spaceport/issues/1869); [SD25 / #1890](https://github.com/2389-research/spaceport/issues/1890) |

SD11 / #1872 and SD23 / #1885 also depend on SD26 / #1891. The original table above is extended by these gates. Total: **28 children — SD03/SD04/SD07 Ready, SD01/SD02 done, 23 Icebox; 7 S / 18 M / 3 L** (SD27 and SD28 added by the 2026-12-30 product-steward sweep, below). App appearance is inherited through the selected target's resolved tokens; readability overrides exact color matching. See PRD SD-R14.

## Product-steward additions — 2026-12-30

| Issue | Phase | Size | Outcome | Depends on |
|---|---|---|---|---|
| [SD27 / #1898](https://github.com/2389-research/spaceport/issues/1898) | 1 | S | Reuse one privacy-safe sample-state fixture set across deck studies and tests | [SD01 / #1862](https://github.com/2389-research/spaceport/issues/1862) |
| [SD28 / #1899](https://github.com/2389-research/spaceport/issues/1899) | 2 | S | Approve interactive design mockups for the Briefing, Rex, host, chat and comfort-control deck views | [SD02 / #1863](https://github.com/2389-research/spaceport/issues/1863) |

SD27 gives deck studies and tests one shared privacy-safe fixture set; SD28 extends the interactive design with the post-pilot deck views before any of them is built.

## Phase gates

0. **Decide:** SD01 and SD02 studies are done; SD03 is Ready (SD01 satisfied), and SD04 and SD07 are Ready (SD02 satisfied; SD07 also needs SD05, which stays Icebox). SD01–03 settle runtime coverage, physical mapping and Decker ownership. Physical checks are an operator-assisted hardware trial on Clint's Mac indigo (connected Stream Deck+ verified 2026-12-30) and require access to that machine and operator participation. SD02 trial record: `docs/spaceport/evidence/stream-deck-sd02-physical-trial.md`. External D1–D3 are filed upstream (decker#1–#3), not bundled Spaceport changes. SD03's contract is written in [`decker-contract.md`](decker-contract.md) with its checklist in [`decker-capabilities.json`](decker-capabilities.json), pinned to Decker `main` `a563fe5d01` — no maintainer answer yet, so the acceptance record stays open.
1. **Navigate:** SD04 plus SD06 CLI proof can proceed without the new upstream interface. SD08/SD11/SD24 cannot promote until Decker D1–D3 are accepted with pinned issue/version links. SD25 (resolved app appearance), SD26 (themes onto deck graphics) and SD27 (shared sample-state fixture set) are phase 1, and SD11 also depends on SD26. SD03 records upstream acceptance or a no-go; no-go blocks live-display work without blocking static controls. SD11 rendering metrics apply only to the qualified build; SD24 extends the SD04 installer for that MVP.
2. **Catch up:** Briefing SD12→13 and opt-in Rex SD14→15 can proceed independently after the pilot. SD28 supplies the approved post-pilot view mockups.
3. **Control deliberately:** SD16→17 (chat), SD18 (hosts), SD19/20 (comfort controls), then SD21 (focus restoration). Each needs separate promotion.
4. **Explore:** SD22 gates SD23. A no-go ends Orrery work without blocking the useful deck.

## Suggested upstream Decker breakdown (not Spaceport implementation tickets)

- **D1 / M** ([decker#1](https://github.com/2389-research/decker/issues/1)): render transient button/strip frames without config writes; expire stale frames and acknowledge displayed generation.
- **D2 / M** ([decker#2](https://github.com/2389-research/decker/issues/2)): deliver bounded knob/button events tagged with frame/connection generation; suppress stale actions and keep the device loop responsive.
- **D3 / M** ([decker#3](https://github.com/2389-research/decker/issues/3)): qualify ownership, reconnect and cleanup on a real Stream Deck+; publish a compatible version and tests.

Upstream maintainer acceptance and exact issue/version links are required before SD08 promotion. No changes to the Decker repository are authorized by this plan.

## Publication

[Epic #1860](https://github.com/2389-research/spaceport/issues/1860). All 28 children have native GitHub sub-issue relationships and blocked-by dependencies. Authorized planning state: SD01/SD02 studies done; SD03/SD04/SD07 Ready; the other 23 children Icebox. Remote GitHub/board metadata is maintained by the product owner/delegate; the planning files in this directory carry the source state. The operator authorized checking in the handoff; see Git history for its commit. The handoff landed as PR #1896 (docs only); the product-steward sync is PR #1907; no integration PR is open. Artifact links are the review copies, with a source archive attached for programmers.
