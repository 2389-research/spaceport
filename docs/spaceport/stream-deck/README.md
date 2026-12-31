# Stream Deck Mission Control — programmer entrypoint

Current authorized state (2026-12-31 operator promotion): **SD01 / #1862** and **SD02 / #1863** are complete and closed (studies). **SD03 / #1864**, **SD04 / #1865** and **SD07 / #1868** are **Ready** (product-owner promotion, 2026-12-31). The other 23 children remain **Icebox**; epic #1860 is a **Backlog container**. SD07 also depends on SD05 / #1866, which is still Icebox.

## Read first

- [Planning PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [local PRD.md](PRD.md)
- [Interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) · [local mockup.html](mockup.html)
- [Sequence and phase gates](SEQUENCE.md) · [Review and evidence receipt](REVIEW.md) · [Local task metadata](tasks.json)
- [Epic #1860](https://github.com/2389-research/spaceport/issues/1860) · [SD01 #1862](https://github.com/2389-research/spaceport/issues/1862) · [SD02 #1863](https://github.com/2389-research/spaceport/issues/1863) · [SD03 #1864](https://github.com/2389-research/spaceport/issues/1864)

## First tasks

1. **SD01 / #1862 — done (study).** Capability matrix closed; evidence in `docs/spaceport/evidence/stream-deck-capability-matrix.{md,json}` (PR #1911).
2. **SD02 / #1863 — done (study).** Operator-assisted physical trial on Clint's Mac indigo closed 2026-12-30 (connected Stream Deck+, mapping approved as designed, config restored); evidence in `docs/spaceport/evidence/stream-deck-sd02-physical-trial.md` (PR #1908).
3. **SD03 / #1864 — Ready** (SD01 satisfied). Specify the Decker capabilities needed for a live attention desk and record acceptance or a no-go. The contract is written: [`decker-contract.md`](decker-contract.md) and its checklist [`decker-capabilities.json`](decker-capabilities.json), pinned to Decker `main` `a563fe5d01` (no release tag exists); no maintainer has answered D1–D3 yet, so the acceptance record is still open.
4. **SD04 / #1865 — Ready** (SD01 and SD02 satisfied). Open Spaceport from a simple opt-in deck profile.
5. **SD07 / #1868 — Ready** (SD02 satisfied; SD05 / #1866 is still Icebox). Browse agents without the deck moving targets under your fingers.

The other children stay Icebox. Each child needs its own explicit promotion.

## SD04 installer

`spaceport deck preview|install|uninstall` (no app needed; see `docs/cli.md`) writes the
opt-in starter profile: one Decker page whose Overview button runs the Spaceport
executable at its absolute path with explicit argv (`window focus ID`, then
`ui panel overview --window ID`). `preview` prints the profile and the files it would
touch and writes nothing; `install` keeps an existing Decker config byte-for-byte as
`<config>.spaceport-backup` and records the installed digest in
`<config>.spaceport-installed.json`; `uninstall` restores the backup (or removes the
installed config when there was none) only while the live config still matches that
digest, and reports an edited or deleted config as a conflict instead of overwriting
it. Decker stays the sole HID owner: the installer touches no device, no daemon and
no login item, and the profile is launched by hand with `decker run --config PATH`.
The button's command is POSIX shell quoting (single quotes), matching Decker's
`sh -c` shell action on macOS and Linux; a Windows Decker runner would need its own
quoting.

## Dependency contracts

- Phase 0: SD01 and SD02 studies are done; SD03 is Ready (SD01 satisfied). SD04 and SD07 are Ready too (SD02 satisfied; SD07 still needs SD05, which is Icebox).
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

The stdlib validator checks unique task IDs and issues, dependency existence and cycles, dependency arrays versus the task body prose, the Ready set SD03/SD04/SD07 with SD01/SD02 done and the rest Icebox, SD11/SD23 including SD26, and absence of blanket Icebox wording in current instructions. It derives counts from `tasks.json` rather than asserting a fixed total.

## Source state and stable links

Repository sources in this directory are canonical; see Git history for the handoff commit. Earlier uncommitted planning notes are historical. Artifact pages are review copies, with a [source archive](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/@files/stream-deck-handoff.zip) attached for programmers. The handoff is pushed for review as PR #1896 (docs only); no integration PR is open. Remote GitHub/board metadata records the completed studies and the promoted Ready set.

Stable review links: [PRD](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) · [Epic #1860](https://github.com/2389-research/spaceport/issues/1860).
