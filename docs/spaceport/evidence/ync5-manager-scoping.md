# Manager agent — scoping note (ync5, #326)

Scoping note for [spaceport#326](https://github.com/2389-research/spaceport/issues/326)
(card `ync5`), the manager agent: an agent that sits on top of the others and can
manage a Herdr fleet. It **decides nothing**. It writes out the two shapes the
2026-12-06 ruling left standing, the file map checked against `main`, and the four
owner questions with the consequence of each answer, so the decision recorded later
is a reading, not a search.

Paths and line numbers were checked on `main` at `4bec82d86`
(`git rev-parse 4bec82d86`), 2026-12-19. The 2026-12-06 ruling itself is session-only
and mirrored on the acp board as `g4kav9yj`; this file is the durable record.

## Where the question stands

- **The deferral, 2026-12-06:** manager-agent scoping is *deferred, not decided* —
  no spec amendment drafted, the option shapes kept as the starting point
  (comment on #326, 2026-12-05; mirrored to the acp board as `g4kav9yj`).
- **What the deferral waited on has landed.** It was parked "pending #327, which
  changes the surface a manager agent would sit on". [#327](https://github.com/2389-research/spaceport/issues/327)
  shipped as **D79** — Herdr Core on by default
  ([`plan/decisions.json:552`](../plan/decisions.json)) — and **D81** qualified Rex
  as a separate opt-in backend ([`plan/decisions.json:566`](../plan/decisions.json)).
  The park's stated reason is gone; the deferral itself is the owner's to lift.
- **The read half already exists in practice.** Ask Spaceport
  ([#974](https://github.com/2389-research/spaceport/issues/974)) is deliberately
  read-only across connected workspaces and devices, and the CLI exposes bounded
  read facts without starting inference: `spaceport status` (`crates/spaceport-gpui/src/cli/control.rs:155`)
  and `spaceport observe` (`crates/spaceport-gpui/src/cli/control.rs:215`).
- **One bookkeeping correction found while checking the map:** #974's body cites
  "`docs/spaceport/plan/decisions.json` D70: approved scope". **D70 in that file is
  not about Ask Spaceport** — it is "Offer a link to install Herdr when Local has no
  Herdr" ([`plan/decisions.json:489`](../plan/decisions.json)), and no entry in
  `decisions.json` names Ask Spaceport. Whoever records the manager-agent decision
  should also fix or drop that citation on #974.

## The two shapes

### Shape (a) — a Spaceport-owned coordinator

Spaceport (or a daemon it owns) schedules agents and coordinates teams: it knows
which agent is busy, waits for one to finish, and starts the next.

- **What it needs:** an **SP-003 amendment**. SP-003 says Spaceport "may display
  state and invoke supported operations, **not** schedule agents, coordinate teams,
  migrate execution, configure providers or infer runtime state from screen text"
  ([`READING_COPY.md:146`](../READING_COPY.md), and the contract copy
  [`docs/01-herdr-contract.md:5`](../docs/01-herdr-contract.md) implementing SP-003–SP-010).
  A coordinator contradicts the sentence by name, so it cannot ship under the
  contract as written.
- **Ownership, against D56:** "Use Core for remote runtime connectivity; no new
  Spaceport transport/federation service" ([`plan/decisions.json:391`](../plan/decisions.json)).
  An **app-owned** scheduler in Spaceport would be a new owner by name and would
  need to reach remote runtimes over that same decision's no-new-transport rule;
  a **daemon-owned** one puts scheduling inside a runtime Spaceport must not
  configure or extend (SP-003, and the SP-005 rule that neither runtime is bundled,
  installed or upgraded by Spaceport — [`READING_COPY.md`](../READING_COPY.md) SP-005).
  This is the question the amendment has to answer, not merely the scheduler's name.
- **The gap it leaves open:** **G-CHAT** — Core-only native chat, especially remote
  ([`plan/gaps.json:5`](../plan/gaps.json)): no supported authenticated duplex route
  from a Core machine to the installed adapter connector. A coordinator that steers
  remote agents would want exactly that route, and D56 keeps a new Spaceport
  transport out — so even an amended SP-003 leaves G-CHAT open with its
  `forbidden_workaround` intact ("A new Spaceport SSH relay, mobile server,
  automatic agent conversion/resume or claiming terminal fallback equals native
  chat").

### Shape (b) — the manager is just another agent

A person opens a manager agent — an installed agent like any other (Pi, Codex,
Claude Code) — and points it at other agents. No scheduler, no amendment.

- **What it needs:** nothing in the contract. Spaceport still only displays state
  and invokes supported operations.
- **The route it would use.** The manager reads through the bounded read-only
  surface that exists — `spaceport status`, `spaceport observe` (above) — and sends
  only through the single-writer chat path in
  `crates/spaceport-chat-core/src/session.rs`: one command stream per conversation,
  with delivery uncertainty made explicit rather than guessed —
  [`Refusal::DeliveryUnconfirmed`](../../../crates/spaceport-chat-core/src/session.rs:82)
  ("The chat command was not acknowledged. It may have run. Check the conversation
  before trying again."),
  [`Refusal::SessionChanged`](../../../crates/spaceport-chat-core/src/session.rs:88),
  and [`Refusal::Remote`](../../../crates/spaceport-chat-core/src/session.rs:84)
  wrapping the program's own rejection. A manager built this way must surface that
  refusal to the person, never retry into a guess.
- **What it cannot do:** schedule. A "wait for agent X, then run Y" in durable form
  is shape (a) again — the manager agent can only act while it is running.

## The file map (checked on `4bec82d86`)

| What | Where | Checked |
| --- | --- | --- |
| SP-003, runtime ownership | `docs/spaceport/READING_COPY.md:146` | the sentence quoted above is at this line |
| Contract copy of SP-003–SP-010 | `docs/spaceport/docs/01-herdr-contract.md:5` | line names the implemented range |
| The single-writer chat seam | `crates/spaceport-chat-core/src/session.rs:1–18` (module docs), `Refusal` at :78–89 | one command stream per conversation; pending delivery is replayed only as `Replay` says, so a confirmed answer never runs twice |
| Delivery refusals | `session.rs:82` `DeliveryUnconfirmed`, `:84` `Remote`, `:88` `SessionChanged` | variant names and messages as quoted |
| Read-only facts | `crates/spaceport-gpui/src/cli/control.rs:155` `status`, `:215` `observe` | the two commands exist |
| D56 — no new transport | `docs/spaceport/plan/decisions.json:391` | "Use Core for remote runtime connectivity; no new Spaceport transport/federation service." |
| D58 — allow Herdr 1 | `docs/spaceport/plan/decisions.json:405` | |
| D79 — Core default | `docs/spaceport/plan/decisions.json:552` | records that #327's three conditions were met |
| D81 — Rex opt-in | `docs/spaceport/plan/decisions.json:566` | |
| G-CHAT gap | `docs/spaceport/plan/gaps.json:5` | open; required evidence and forbidden workaround as quoted |
| Ask Spaceport (read half) | `docs/spaceport/plan/decisions.json:489` is **D70 = a Herdr install link, not Ask Spaceport** | see the correction above |

## The four owner questions, and what each answer costs

1. **Which shape — (a) coordinator or (b) just another agent?**
   - (a) means an SP-003 amendment (below) and a new owner for scheduling.
   - (b) means no amendment and a small follow-on ticket: a manager agent that
     reads via `status`/`observe` and sends via the single-writer chat seam.
2. **If (a): daemon-owned or app-owned?**
   - App-owned: a new owner by name, against D56's no-new-transport rule for
     anything remote.
   - Daemon-owned: scheduling inside a runtime Spaceport may neither configure
     (SP-003) nor upgrade (SP-005) — the amendment would have to say who schedules,
     and the runtime's own answer is not in hand.
3. **How much coordination may a manager express?**
   - *Durable* "wait for agent X, then run Y" is shape (a) — it needs a scheduler
     and outlives the manager.
   - *Fire-and-forget* is shape (b), and still faces
     `Refusal::DeliveryUnconfirmed`: the manager cannot know a command landed, so
     it must say so rather than retry.
4. **Does the 2026-12-06 deferral lift?** #327/D79 and D81 shipped, so the park's
   stated reason is gone; lifting it is an owner act, recorded as a new D-number in
   `docs/spaceport/plan/decisions.json`.

## What this note does not do

- It chooses nothing: shape, ownership and depth are the owner's answers, recorded
  later as a new D-number by the decision ticket.
- It applies no amendment: the wording a shape-(a) answer would need lives in the
  sibling note `docs/spaceport/evidence/ync5-sp003-amendment.md`.
- It files no implementation ticket: the drafted follow-on for shape (b) lives in
  `docs/spaceport/evidence/ync5-agent-manager-ticket.md`.
- It changes no code: `docs/` only.
