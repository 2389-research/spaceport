# Manager agent — the shape-(b) follow-on ticket draft

Draft for [spaceport#326](https://github.com/2389-research/spaceport/issues/326) (card
`ync5`), sibling of [`ync5-manager-scoping.md`](ync5-manager-scoping.md) and
[`ync5-sp003-amendment.md`](ync5-sp003-amendment.md). It is the ticket the
**shape-(b)** answer needs — a manager that is just another agent a person points at
other agents — written so that choosing (b) files it as-is. **Nothing is filed here**;
it is not a GitHub issue yet.

Checked on `main` at `3722bf414`, 2026-12-19.

## The shape in one paragraph

No SP-003 amendment, no scheduler, no new owner. The person opens a manager agent —
an installed agent like any other (Pi first, then Codex or Claude Code) — in a chat
or terminal Spaceport already shows, and tells it which other agents to look at. The
manager reads what the bounded read-only surface reports, and sends only through the
single-writer chat path Spaceport already owns. What it cannot do is wait: a durable
"wait for agent X, then run Y" is shape (a) and stays out of this ticket.

## The exact attach route

- **Read:** the bounded read-only facts the CLI already exposes without starting
  inference — `spaceport status` (`crates/spaceport-gpui/src/cli/control.rs:155`) and
  `spaceport observe` (`crates/spaceport-gpui/src/cli/control.rs:215`). Ask Spaceport
  ([#974](https://github.com/2389-research/spaceport/issues/974)) is the chat-shaped
  read half; the manager does not need a second one.
- **Send:** `crates/spaceport-chat-core/src/session.rs` — one command stream per
  conversation, applied from the link's messages (module docs, lines 1–18). The
  manager honours the refusals that seam already makes rather than inventing its own:
  `Refusal::DeliveryUnconfirmed` (`session.rs:82` — "The chat command was not
  acknowledged. It may have run. Check the conversation before trying again."),
  `Refusal::SessionChanged` (`:88`) and `Refusal::Remote` (`:84`, the program's own
  rejection). Each one is surfaced to the person; none is retried into a guess.
- **Why this is not a second owner:** the manager is a conversation like any other.
  It owns no state Spaceport does not already own, it writes through the one writer,
  and it reads through the read-only surface — so SP-003 as written ("Spaceport may
  display state and invoke supported operations, not schedule agents, coordinate
  teams…", [`READING_COPY.md:148`](../READING_COPY.md)) stands unamended.

## The follow-on ticket, as it would be filed

**Title:** Manager agent — an installed manager that reads agents and instructs them
through the existing chat seam

**Body:**

> Part of #326 (shape (b): the manager is just another agent; see
> `docs/spaceport/evidence/ync5-agent-manager-ticket.md`).
>
> **Outcome.** A person can start a manager agent in Spaceport and point it at the
> other agents they run: it reads which agents exist and what state they report
> through the bounded read-only surface, and sends instructions to one of them
> through the single-writer chat path, never retrying into an unknown delivery.
>
> - **Read** through `spaceport status` / `spaceport observe` (bounded, read-only,
>   no inference started). No new read API.
> - **Send** through `crates/spaceport-chat-core/src/session.rs`: `Refusal::DeliveryUnconfirmed`,
>   `Refusal::SessionChanged` and `Refusal::Remote` are shown to the person as they
>   are; nothing is retried automatically.
> - A short brief the person can paste to an installed manager agent (Pi first)
>   describing those tools and the refusal rules.
> - **Acceptance.** The manager reads the roster and reports it; an instruction to
>   one agent lands through the single writer; an unconfirmed delivery is reported
>   as unconfirmed, not retried; no SP-003 amendment, no scheduler, no new transport
>   exists in the diff; `just ci` green.
> - **Non-goals.** Any durable wait or chain (shape (a)), any new scheduler,
>   transport or federation service, any provider/endpoint configuration, any model
>   routing or sign-in (the installed agent owns those).
> - **Depends on.** Nothing in the tree; it cites this note as its rationale.
> - **Size.** S–M.

## What this note is not

- Not a filed issue: no GitHub issue or board card is created by this note.
- Not a decision: shape, ownership and depth remain the owner's answers in the
  scoping note; this draft is the one a "(b)" answer uses.
- Not the amendment draft: [`ync5-sp003-amendment.md`](ync5-sp003-amendment.md).
- Not code: `docs/` only.
