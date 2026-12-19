# Manager agent — SP-003 amendment draft for a Spaceport-owned coordinator (shape a)

Draft for [spaceport#326](https://github.com/2389-research/spaceport/issues/326) (card
`ync5`), sibling of
[`ync5-manager-scoping.md`](ync5-manager-scoping.md). It writes the amendment a
**shape-(a) coordinator** would need, so the owner can accept or reject it with the
scoping note. **Nothing is applied here** — no document is edited, no decision is
recorded, no code changes.

Checked on `main` at `4bec82d86`, 2026-12-19.

## The text today

SP-003 — Runtime ownership stands in two places, word for word:

- [`READING_COPY.md:146`](../READING_COPY.md) — heading at 146, the paragraph at **148**.
- [`SPEC.md:19`](../SPEC.md) — heading at 19, the paragraph at **21**.

> The selected runtime owns terminal processes and execution lifecycle. Core owns
> machine connections for Core routes; existing Herdr 1 connection infrastructure may
> serve Herdr 1 routes. Host-side agents/adapters own their conversation execution.
> **Spaceport may display state and invoke supported operations, not schedule agents,
> coordinate teams, migrate execution, configure providers or infer runtime state from
> screen text.** User-requested launches go through the selected runtime. Do not add
> another transport manager. [D11, D13, D23, D27, D32, D48, D56, D58]

The contract copy (`docs/spaceport/docs/01-herdr-contract.md:5`) only declares that it
implements SP-003–SP-010; it does not repeat the sentence, so an amendment touches the
two files above and no contract text directly.

## The amendment, as it would read

Replace the bolded sentence with:

> Spaceport may display state and invoke supported operations. It may also ask the
> selected runtime to schedule agents or coordinate teams **where that runtime
> offers a scheduling or coordination facility of its own**: Spaceport hands the
> runtime a requested plan and the runtime executes it, owns the resulting work and
> reports its state back the way it reports any other. Where the selected runtime
> offers no such facility, Spaceport provides none and queues nothing in its place.
> Spaceport does not migrate execution, configure providers or infer runtime state
> from screen text. Do not add another transport manager. [D11, D13, D23, D27, D32,
> D48, D56, D58]

What this wording does and does not do:

- It adds exactly one permission — **asking the runtime to schedule or coordinate** —
  and makes the permission conditional on the runtime having the facility. It does
  not create a Spaceport scheduler.
- It keeps every existing prohibition except the two words "schedule agents" and
  "coordinate teams", which move from prohibited to runtime-mediated.
- It keeps "Do not add another transport manager" and the trailing decision list
  unchanged; a decision that adopts this text would add its own D-number to that list.

### Why this shape and not a plainer sentence

A plainer "Spaceport may schedule agents and coordinate teams" would contradict D56
("Use Core for remote runtime connectivity; no new Spaceport transport/federation
service", [`plan/decisions.json:391`](../plan/decisions.json)) the moment a
coordinator reached a remote machine, and SP-005 (Spaceport neither bundles,
downloads, installs nor upgrades either runtime —
[`READING_COPY.md`](../READING_COPY.md) SP-005) the moment it started one. Making the
permission *ask the runtime* is the only wording that leaves both decisions standing.

## Ownership: daemon or app (owner question 2)

| Owner | What it means | Against the ledger |
| --- | --- | --- |
| **Daemon-owned** (Herdr Core or Herdr 1 schedules) | The runtime owns the plan, its queue, its retry and its cancellation; Spaceport submits a plan and displays state. | Fits SP-003 as amended and D56 untouched. Needs the runtime to *have* such a facility — none is in hand: the inspected Core method table has no scheduling method (see G-CHAT, below, for the same class of absence). |
| **App-owned** (Spaceport schedules) | Spaceport keeps a scheduler, its queue and its timers. | A new owner by name. For local-only work it does not touch D56; for anything remote it needs the transport D56 forbids. It also has to decide what happens when the app quits mid-plan — a scheduler that dies with the window is not durable, and one that outlives the window is a daemon inside the GUI. |

The draft above is written for the **daemon-owned** reading; an app-owned answer would
need a different amendment (one that names Spaceport as a scheduler and says what
owns a running plan when the window closes) and is **not** drafted here.

## Coordination depth (owner question 3)

- **Durable "wait for agent X, then run Y"** — a plan the runtime holds and advances.
  This is the only form that survives the window closing, and the only form the
  daemon-owned amendment can express. It needs the runtime facility first.
- **Fire-and-forget messages only** — no plan, no waiting. This needs **no
  amendment at all**: it is shape (b), the manager as just another agent, whose draft
  lives in [`ync5-agent-manager-ticket.md`](ync5-agent-manager-ticket.md). It still
  faces the refusal the current writer makes when it cannot know a command landed —
  `Refusal::DeliveryUnconfirmed` (`crates/spaceport-chat-core/src/session.rs:82`:
  "The chat command was not acknowledged. It may have run. Check the conversation
  before trying again."), beside `Refusal::SessionChanged` (`:88`) and
  `Refusal::Remote` (`:84`) — so a manager may never retry into a guess.

The two depths meet only if a person wants both: fire-and-forget for one-off
instructions and a plan for chains. That is still shape (a) with a wider amendment
paragraph, and it is the owner's call, not this draft's.

## The gap the amendment leaves open

- **G-CHAT** — Core-only native chat, especially remote
  ([`plan/gaps.json:5`](../plan/gaps.json)): "Herdr-owned endpoint discovery and
  stable machine/terminal identity with an authenticated non-PTY lossless duplex
  route to the installed adapter connector". A coordinator would want that same route
  to reach and steer a remote agent, and the gap's `forbidden_workaround` says what
  may not be built instead: "A new Spaceport SSH relay, mobile server, automatic
  agent conversion/resume or claiming terminal fallback equals native chat."
- **D56** keeps it open: no new Spaceport transport or federation service. An amended
  SP-003 does not open it, and this draft does not try to.
- **Practical reading:** a shape-(a) coordinator is, today, a **local-only or
  runtime-mediated** coordinator until G-CHAT closes on the runtime's own terms.

## Where the amendment would be applied, when the owner says yes

1. `docs/spaceport/READING_COPY.md` — SP-003, the paragraph at line 148.
2. `docs/spaceport/SPEC.md` — SP-003, the paragraph at line 21.
3. `docs/spaceport/plan/decisions.json` — a new D-number recording the shape, the
   ownership and the depth; add its id to SP-003's bracketed list, and regenerate the
   ledger view that `check-spec` derives from the JSON (edit the JSON, not the view).
4. `just check-spec` — the package validator, which also checks every local link.

## What this note is not

- Not applied: no SP-003 text, decision or contract document is changed here.
- Not the decision: shape, ownership and depth remain the owner's answers
  ([`ync5-manager-scoping.md`](ync5-manager-scoping.md)).
- Not the shape-(b) draft:
  [`ync5-agent-manager-ticket.md`](ync5-agent-manager-ticket.md).
- Not code: `docs/` only.
