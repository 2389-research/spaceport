# Briefing on mobile: the conversation route (E1)

**Route decision for [#720](https://github.com/2389-research/spaceport/issues/720), 2026-12-30.** Design owner: `gary.b.wexler` (crew card `g720`, under the mobile-first direction of [#1658](https://github.com/2389-research/spaceport/issues/1658)). This records the route E1 approves and the trust boundary it sets. It is a decision, not a build: the transport epic that follows it builds the gate below, and until that gate passes its five checks, native conversation access on Apple and Android stays blocked and [#742](https://github.com/2389-research/spaceport/issues/742) stays blocked with it.

This decision replaces the "no route" verdict of the 2026-12-15 source review at the end of this file. That review's findings about what existed at `f1ad2cc151` still stand as history.

Everything below comes from reading the source at `c3236004a6`. No phone was attached to a chat, no native window was captured, and no synthetic-peer exercise was run; each section says what was read and what was not run.

## The route

**The phone runs Spaceport's own gateway on the host over the SSH channel it already has, and the gateway attaches to that chat's program on the host's private socket.** No new service, no new daemon owner, no shell scraping, no second terminal.

1. **Producer: the `sheprd-acp` program that already owns the chat.** One process per chat, on the host, from this repository (`crates/spaceport-acp`). It already owns the conversation and already accepts attached clients on a private socket under the host user's private directory (`crates/spaceport-acp/src/attach.rs`). Herdr and Herdr 2 stay out of it: a terminal daemon owns terminals, not conversations.
2. **Transport: an SSH exec channel in the operator's account, opened with the phone's own key.** The phone runs one command over it, and that command relays its standard input and output to the chat program's socket. The desktop already crosses a machine boundary exactly this way for a chat on an SSH host: `sheprd-acp connect ID` (`crates/spaceport-acp/src/relay.rs`, `docs/cli.md` § Chats on SSH hosts). Bytes pass through unread, so the attach protocol runs end to end.
3. **Discovery: the chat's endpoint id, from the pane labels the phone already receives.** A chat the daemon starts announces its endpoint id in its pane's labels, and the desktop reads it there (`crates/spaceport-gpui/src/chat/core_pane.rs:56`, `spaceport_chat_protocol::TOKEN`). The phone already holds that snapshot. No registry, no new port, no directory service.

The phone's side of the attach is the existing attach client (`spaceport-chat-protocol`): the same transcript, questions, approvals and commands the desktop speaks.

## The trust boundary

The boundary is the **device**, not the operator's account, and the chat program is the authority.

- **One key per device.** Each phone enrolls its own key into the host's `~/.ssh/authorized_keys` (`mobile/rust/src/ssh/enroll.rs`). No two devices share a key.
- **The key is narrowed.** The enrolled line must carry OpenSSH's `restrict` option and a forced `command=` that runs only the gateway. That key can then open no shell, forward no port and run no other command. Today's enrollment writes the plain key with no options, so this is a change the epic makes.
- **A grant names what the device may do (owed by the epic).** The gateway presents the device id and its grant to the chat program when it attaches. Grants are per operation, not per session: `read` (transcript and status), `prompt`, `answer` (permission requests and structured questions), `steer` (cancel, stop, clear queue, resume queue), `settings` (mode, options, auto-accept). The program will refuse a command the grant does not name, and refuse the whole attach when the grant is absent, expired or revoked. None of this exists today; see the evidence table below.
- **Fail closed against an old program.** The attach greeting carries no credential today (`crates/spaceport-chat-protocol/src/wire.rs`, `ClientMessage::Hello`), and an older program would ignore a field it does not know and treat the phone as an ordinary local client. The gateway therefore refuses to relay to a program that does not declare grant support. A protocol revision alone is not enough, because the program and the app ship separately on a host.

## Expiry and invalidation

Already true of the chat program, by reading:

- **Generation change.** When the conversation changes under a chat — the agent starts over, or another process continues its session — the program withdraws the open questions and approvals, and an answer arriving afterwards is refused rather than reaching the new conversation (`crates/spaceport-acp/src/session/generation.rs`).
- **A replaced or resolved request.** An answer names its permission id, and a permission the chat no longer holds is refused (`Rejection::UnknownPermission`, `crates/spaceport-acp/src/session/commands.rs:242`).
- **No replay.** A command carries its own id, kept across reconnects so a resend is recognised (`crates/spaceport-chat-protocol/src/wire.rs:48`), and a repeated id is answered from the chat's handled set instead of running again (`crates/spaceport-acp/src/session/commands.rs:21`). A cursor from before a generation change is answered with a snapshot, not with the changes before it.

Owed by the epic:

- **Lease expiry.** A grant holds an expiry time, and an expired grant refuses the attach.
- **Revoke on unpair.** Removing the device removes its grant, not only its SSH key.
- **Invalidate on program restart, host reboot and target replacement.** Each needs a device-visible instance identity in the grant check, so a grant issued by a program that is gone opens nothing in the program that replaced it.
- **Connection loss.** Closing the SSH channel ends the attach. The program already drops a subscriber whose queue fails (`crates/spaceport-acp/src/session.rs`, `send_to`); the epic proves that on a real channel drop.

## Provider by operation

Support is recorded per operation and per chat, never per provider name:

- **Read is not write.** The observed route for an existing Codex or Claude conversation (`sheprd-acp observe`) is read-only by construction: it renders a transcript that another process owns.
- **Working is not steerable.** A command a program version does not implement is refused, as `chat stop`, `chat resume` and `chat clear-queue` already are for a program too old for them (`docs/cli.md` § A chat's turn and queue).
- **The gateway reports what the attached program supports**, and the phone offers only those actions. A grant for an action the program cannot do is not an error to hide: the row does not appear.

## How this decision was established

| Piece of evidence | Status |
| --- | --- |
| Authorized producer and discovery, per host and backend | Read: `sheprd-acp` per chat (`crates/spaceport-acp/src/attach.rs`), endpoint id in the daemon's pane labels (`crates/spaceport-gpui/src/chat/core_pane.rs:56`) |
| Revocable, authenticated reader with per-device permissions | **Not available today.** The attach greeting has no credential, and the relay keeps the program's own rule: the host user's private directory is the whole trust boundary (`crates/spaceport-acp/src/relay.rs`) |
| Expiry and invalidation, no replay | Partly read (generation change, replaced request, command id, cursor floor); the lease, revoke and instance identity are owed |
| Provider-by-operation support | Read: `Rejection` variants per command and the program's version refusals |
| Synthetic-peer exercise | **Not run.** Owed: a revoked device refused at attach, and a request replaced during review refused with nothing dispatched |

## The five checks the transport epic must pass

1. A phone key, enrolled with `restrict` and the forced gateway command, reaches the chat and nothing else on the host.
2. A grant names its device and its actions. A command outside the grant is refused by the program, and the phone is told which action it lacks.
3. A grant expires. Unpair, program restart, host reboot and target replacement all invalidate it. A resent command runs once, and a stale cursor replays nothing.
4. Each chat reports which operations it supports, and the phone offers only those.
5. A synthetic peer run shows a revoked device refused at attach and a request replaced during review refused, with nothing dispatched.

Until all five pass, native conversation access stays blocked on Apple and Android, and [#742](https://github.com/2389-research/spaceport/issues/742), [#747](https://github.com/2389-research/spaceport/issues/747), [#756](https://github.com/2389-research/spaceport/issues/756), [#781](https://github.com/2389-research/spaceport/issues/781) and [#786](https://github.com/2389-research/spaceport/issues/786) stay held.

---

# The 2026-12-15 source review: conversation access is blocked

**Decision for [#720](https://github.com/2389-research/spaceport/issues/720): proceed with the roster and the existing interactive terminal. Do not enable native conversation access on Apple or Android** until a mobile conversation route exists. This is a source review at `f1ad2cc151`, not a live device test. It covers Pi, Claude Code, Codex and every other provider. No phone conversation route meets the conditions below.

**Updated 2026-12-22 (#1658):** the operator directed that Briefing is mobile-first ("the idea came from mobile, so it's most important there") and reopened [#720](https://github.com/2389-research/spaceport/issues/720) to decide the mobile conversation transport and trust boundary. The route is undecided, not approved: while it stays open, the roster works as below, native conversation access stays blocked, and [#742](https://github.com/2389-research/spaceport/issues/742) stays blocked until a route meets the five pieces of evidence below. The R2 build order moves ahead of desktop-first; see [#1658](https://github.com/2389-research/spaceport/issues/1658).

A phone can tell you that an agent is waiting. It cannot infer the original question, whether the agent expects an answer, or what that answer would authorize. Use the normal Terminal shortcut. Do not build a second terminal, scrape scrollback or inject generated text.

## What works without a conversation route

- **Release 1:** derive status, age and coverage from observations the client already receives. Mark reviewed locally. A missing interval stays visible. These changes do not need access to private chat history.
- **Terminal:** navigate to the exact existing pane. A deliberate focus request can change shared daemon focus. Reading Briefing must not do so. Keep the existing input checks on connection, boot, pane, popup and input epoch. Terminal scrollback search is not conversation history search.
- **Desktop:** existing desktop routes are unchanged. A program endpoint and an observed provider session are different sources. Neither grants a phone access. See the [route inventory issue](https://github.com/2389-research/spaceport/issues/712) and [design](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-design/).

## What the current clients establish

| Required evidence | Finding at the reviewed revision |
| --- | --- |
| Authorized producer | None for mobile. `mobile/rust/src/projection.rs` (`Projection::view`) projects the reported agent identity and name, not `ClientShellAgent.tokens` from `crates/spaceport-protocol/src/wire.rs`. `mobile/rust/Cargo.toml` has no chat transport dependency. `mobile/README.md` explicitly defers native chat. |
| Authenticated reader | None for mobile conversations. The mobile controller uses the Herdr bridge. Authentication to an SSH account is not a grant to read a conversation. `ClientMessage::Hello` in `crates/spaceport-chat-protocol/src/wire.rs` describes a client and its capabilities, not a device credential. `crates/spaceport-client/src/private_endpoint.rs` protects local endpoints with filesystem permissions or Windows pipe access controls. |
| Expiry and invalidation | No device-bound conversation lease or revocation rule. `Session::answering_clients` in `crates/spaceport-acp/src/session.rs` and `Refusal::NoClient` in `session/question.rs` concern attached clients. Neither connection presence nor a terminal input epoch grants continuing authority to answer. |
| Provider support | No supported mobile conversation operations. Desktop discovery in `crates/spaceport-chat-core/src/discovery.rs` and `existing::observable` in `existing.rs` distinguish explicit endpoints from observation of Claude and Codex. Do not infer phone capabilities from a desktop adapter. |

`mobile/rust/src/controller.rs` and `Projection::coherent_target` protect terminal input, not chat delivery. The desktop SSH route described in `docs/cli.md` is not proof of Core-owned remote chat. D57 in `docs/spaceport/docs/DECISIONS.md` and G-CHAT in `docs/spaceport/plan/gaps.json` rule out substituting a new Spaceport relay or mobile server. The broader [ACP program #556](https://github.com/2389-research/spaceport/issues/556) and [capability contract #557](https://github.com/2389-research/spaceport/issues/557) do not by themselves authorize mobile access.

## Work held at the gate

Keep [#742](https://github.com/2389-research/spaceport/issues/742) blocked even after the decision issue closes. Recording a negative decision does not establish a route. Hold the dependent native bindings (#747), answer delivery (#756), direction delivery (#781), retained excerpts (#786) and their mobile consumers. This includes viewing original forms, approvals, steering, queue changes, chat creation and retained conversation search. Do not substitute a terminal paste for a structured answer.

Reopen only with all five pieces of evidence:

1. Name the authorized producer and discovery mechanism for each supported host and backend.
2. Demonstrate a revocable, authenticated reader with explicit per-device permissions for each action.
3. Define expiry and invalidate on unpair, connection loss, generation change, provider restart, host reboot and target replacement. Reject stale submissions without replay.
4. Record provider-by-operation support. Read access is not write access; a working agent does not imply steering support.
5. Exercise the claims against synthetic peers, including a revoked device and a request replaced during review. A refused action must dispatch nothing.

The all-client R2 decision [#800](https://github.com/2389-research/spaceport/issues/800) stays open unless these checks pass or the owner explicitly reschedules mobile conversation work — the owner did reschedule it mobile-first on 2026-12-22 ([#1658](https://github.com/2389-research/spaceport/issues/1658)): the mobile route decision (#720) comes first. No new service or release-scope change is implied.
