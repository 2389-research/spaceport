# Briefing on mobile: conversation access is blocked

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
