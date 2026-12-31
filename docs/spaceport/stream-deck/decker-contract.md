# SD03 — the Decker contract for a live attention desk

**Study for epic #1860 · 2026-12-31 · this document authorizes no change to the
Decker repository.** It states what Spaceport asks of Decker for the live
attention desk, what Spaceport promises Decker in return, and what each of those
capabilities is on the build the deck was tried on. Machine-readable copy of the
checklist: [`decker-capabilities.json`](decker-capabilities.json).

The rule from the PRD that this contract exists to keep (**SD-R09**): Decker stays
the **sole owner of the HID device** and the scheduler. Spaceport opens no HID
device, runs no listener, autostarts nothing, and adds no service. The desk is a
bounded caller of `spaceport … --json` commands, and Decker draws the deck and
hands back what a person did on it.

## The pinned build

| | |
| --- | --- |
| Repository | `2389-research/decker` |
| Commit the checklist is pinned to | `a563fe5d01d2d0422fb69651854d9a5df042acb9` (**`main`**, last commit 2026-08-10, "docs: add gotchas.md") |
| How it was tried | `decker run --web` on indigo with a temporary config and the mockup's exported rasters (`docs/spaceport/evidence/stream-deck-sd02-physical-trial.md`) |
| Upstream bites | [D1 / decker#1](https://github.com/2389-research/decker/issues/1), [D2 / decker#2](https://github.com/2389-research/decker/issues/2), [D3 / decker#3](https://github.com/2389-research/decker/issues/3) — all **open** since 2026-12-30, no reply on any of them, and the pinned commit predates them |

There is no Decker release tag to pin: the repository publishes none. Until a
maintainer names a build that carries D1–D3, this commit is the pin.

## What the live desk asks of Decker — six capabilities

Each capability is stated as what Spaceport asks, how it is accepted, and what
the pinned commit does today. The state words are `present`, `partial`,
`missing` or `unknown`, and the pinned build is `missing` on five of the six and `partial` on C5, where the invalidation happens but the loop never recovers.

| | Capability | What Spaceport asks | Accepted when | Pinned commit |
| --- | --- | --- | --- | --- |
| **C1** | Transient frames | Push a complete frame — eight 120 × 120 key images and four 200 × 100 strip images — to a page **without rewriting the config**, and let it expire. A still image per strip segment, not only a video loop. | A frame shows on the deck within one tick and the config file is byte-identical afterwards; a frame with `expires_in_ms` is replaced or cleared when it lapses. | **missing** — every key and strip image is a config entry; `LcdContent` has no image variant, so the trial served a 6 s / 2 fps mp4 per segment and a single PNG over HTTP drew zero frames (SD02 finding 1); a knob turn repainted nothing because config-only Decker cannot redraw a live border (SD02 interaction trial, D1). |
| **C2** | Frame generations and the displayed-frame acknowledgement | Every pushed frame carries a generation; Decker reports which generation it actually put on the glass, so Spaceport knows what a person is looking at before it acts on a press. | A frame tagged `g` is acknowledged only when `g` is what is displayed; a superseded frame is never acknowledged. | **missing** — no frame identity crosses the boundary today (D1). |
| **C3** | Bounded, generation-tagged input | Deliver key presses and dial turns **and dial presses** as events tagged with the frame and connection generation they were shown against; nothing is delivered when that generation is gone. | An event names `{page, key|dial, direction, generation, at}`; a press on an expired or replaced frame is refused or delivered marked stale, never as a fresh action. | **missing** — the SD02 trial's echo log recorded `O1-press` twice and **no `O2-press`**: the log cannot say whether the press was not made or did not register. An event carries no generation (D2). |
| **C4** | Local-only action allowlist | Run only the argv Spaceport names in an allowlist — one absolute executable and fixed arguments — with no shell, no network, no arbitrary interpolation of deck content. | Only allowlisted argv runs; a frame cannot introduce a command; the deck's content never becomes a command word. | **missing** — no allowlist concept exists; the deck acts on config-defined actions (the trial used a harmless append-to-file echo). |
| **C5** | Expiry and invalidation | Make a frame expire on its own, and invalidate every frame and in-flight event on unplug, sleep, Spaceport exit, Decker restart or a page switch away from the live page. | After an invalidation no stale frame is drawn and no event for it is acted on; recovery needs a fresh read, never a replay. | **partial (as a defect)** — the LCD loop **dies on a page switch** away from a page with `stream` segments (`LiveStreamReader::drop` cancels the shared engine shutdown token, `decker/src/video.rs`), and the loop stays dead until Decker restarts (SD02 finding 2). This is the invalidation the desk needs, except it never recovers; reported on [decker#1](https://github.com/2389-research/decker/issues/1#issuecomment-8263703511) 2026-12-31, so that issue now carries it. |
| **C6** | Ownership, reconnect and cleanup | Name the one owner of the device, hand the device back cleanly (config restored, no leftover processes), and publish a build and tests that qualify it on a real Stream Deck+. | Owner, reconnect and cleanup are qualified on hardware with a published version and tests; a second claimant is refused rather than sharing the device. | **missing** — one `decker run --web` instance owned the deck in the trial; nothing qualifies a second claimant or a reconnect (D3). |

## What Spaceport keeps, so Decker can rely on it

These are the limits the adapter holds itself to: the PRD's proposed targets,
which no measurement has settled yet (PRD §8), and one bound of the adapter's
own. They are the budget a Decker-side change can be designed against.

| Promise | Value | Where it comes from |
| --- | --- | --- |
| Sampling cadence | proposed target: one read every 2 s | SD-R03 |
| Read deadline | proposed: 750 ms, shorter than the cadence | SD-R09 |
| Reads in flight | at most one; a late tick is skipped or coalesced | SD-R09 |
| Staleness | an observation older than 10 s is stale, its actions disabled, and it says so | SD-R03 |
| Frames | changed-only, coalesced; at most 2 per second per surface — the adapter's own bound, chosen to match the fps Decker's `stream` already decodes at (SD02 finding 1) | SD08 (changed-only); adapter bound |
| Surface size | 8 keys at 120 × 120 px and a 800 × 100 strip of 4 × 200 × 100 segments | PRD: the physical-screen clarification (verified source dimensions); SD-R12 for the key and strip sizes |
| Mutation rules | bounded dispatch, never retried on timeout; status is a later read; no queued click is replayed | SD-R04, SD-R09, SD-R10 |
| Privacy | aliases and aggregate counts by default; real labels only with the explicit opt-in the Privacy control records; never prompts, terminal content, paths, drafts, secrets or credentials on a frame, in a log or in a counter | PRD §5 Privacy; SD-R11 |
| Processes | no HID, no autostart, no login item, no process manager, no new service; every call exits; no network listener | SD-R09, SD-R11 |

## Fixtures

The frame shape and the six states the desk must draw are the SD02 trial set, and
the privacy-safe sample-state fixture set is SD27 (#1898). Neither is a new
artifact here:

- **States** — dark fresh, light fresh, stale, long names (opt-in), unsupported,
  disconnected (`docs/spaceport/evidence/stream-deck-sd02-physical-trial.md`).
- **Words each state must show** — the capability matrix
  (`docs/spaceport/evidence/stream-deck-capability-matrix.md`): `supported`,
  `disabled`, `no_snapshot`, `no_host`, `unknown`, `stale`, `empty`.
- **What a frame carries** — eight key images, four strip segments, the target
  header (window, runtime, host, daemon boot, pane), the observation age, and the
  generation. A frame with no target is `NO TARGET`, never blank.

## Upstream bites

These are external dependencies, not Spaceport tickets, and no Decker change is
authorized by this document:

| Bite | Size | Issue | State |
| --- | --- | --- | --- |
| **D1** transient button and strip frames without config writes, with expiry and displayed-generation acknowledgement (C1, C2); carries the LCD-loop defect on a page switch (C5) from our 2026-12-31 comment | M | [decker#1](https://github.com/2389-research/decker/issues/1) | open, no reply |
| **D2** bounded, generation-tagged dial and button events to an external controller (C3) | M | [decker#2](https://github.com/2389-research/decker/issues/2) | open, no reply |
| **D3** ownership, reconnect and cleanup qualified on a real Stream Deck+ (C6), with a published compatible version and tests | M | [decker#3](https://github.com/2389-research/decker/issues/3) | open, no reply |

C4 (the local allowlist) and the recovery half of C5 belong to the adapter's own
design and to the bites above; neither is a separate upstream issue today.

## Acceptance record

**No Decker maintainer has answered.** The record is: three bites filed
2026-12-30, open, no reply, and a pinned commit that predates them.

The gate this leaves (SD-R09, SEQUENCE phase 1): **SD08, SD11 and SD24 cannot
promote until D1–D3 are accepted with exact issue and version links.** A no-go
ends the live-display line without blocking the static controls — SD04, SD05,
SD19 and SD20 run on config-only Decker and are not gated by this contract.

To close SD03, one of two things must happen and be recorded here with links:

1. a Decker maintainer accepts D1–D3 and publishes a version this checklist is
   re-pinned to, with each of C1–C6 re-marked against it; or
2. a Decker maintainer refuses, and SD08/SD11/SD24 are closed as no-go.
