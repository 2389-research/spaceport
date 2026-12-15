# Agent route briefing: exact live TUI versus ACP conversation (#712)

Source-verified map of the routes each client has today to an agent that is
already running. It adds no capability and decides nothing that #717 or #720
own (§6). Where this document and the code disagree, the code is the bug to
file and this document is the claim to re-derive.

**Terminal** means only this: the agent's normal interactive TUI in the pane it
is already running in, reached by focusing that pane. It never means a preview
(`chat/preview.rs` is `#[cfg(feature = "integration-test")]`), a recap, a
spawned process, a second connection to the daemon, or injected input.

## 1. The two routes

**R1 — exact live TUI.** Navigate to the pane whose agent TUI already runs and
let the daemon own it. No process is started, no connection is added, nothing
is written to the TUI.

- Herdr 1 desktop: one request, `focus_pane(boot_id, pane_id)`, gated on
  `input_ready` and fenced (`SpaceportWindow::dispatch_navigation`,
  `crates/spaceport-gpui/src/window/commands.rs`).
- herdr-core desktop: `core_row_ready` then `show_core_pane(tab, terminal)`;
  the window's `Store` is the authority and no boot is compared
  (`crates/spaceport-gpui/src/palette/go_to.rs`).
- Apple and Android: a walk that focuses workspace, then tab, then pane, one
  fenced request per hop (`mobile/rust/src/projection/go_to.rs`,
  `spaceport_activation::Route`, `ROUTE_BUDGET` = 16s).

**R2 — ACP conversation.** A native chat view drawn over that same pane, from
`spaceport_chat_core`. Two sources, never interchangeable
(`crates/spaceport-gpui/src/chat.rs`, `enum Source`):

- **R2a Program** — the pane runs a `sheprd-acp` the window can dial at
  `Source::Program(EndpointId)`. The endpoint comes from Herdr's `acp` metadata
  token (Herdr 1) or herdr-core's `acp` terminal label (Core), both
  `spaceport_chat_protocol::{TOKEN, ENDPOINT_ENV}`.
- **R2b Observed** — a Codex or Claude CLI the person started, read-only, its
  own editor still owning input (`Source::Observed(Binding)`,
  `crates/spaceport-chat-core/src/existing.rs`).

Not routes: `chat new` (a spawn, `crates/spaceport-gpui/src/chat/start.rs`), a
static `chat.mirrors` sidecar standing in for a live lookup, and the preview
fixture above.

## 2. Matrix

`Y` = available, `—` = unavailable, with the reason in §5. Rows are the four
clients; columns the four agent cases #712 names.

| Client | | Pi | Claude Code | Codex | Pane-only / unknown |
| --- | --- | --- | --- | --- | --- |
| Desktop, Herdr 1 | R1 | Y | Y | Y | Y |
| | R2 | R2a only | R2a or R2b | R2a or R2b | — |
| Desktop, herdr-core | R1 | Y | Y | Y | Y |
| | R2 | R2a only (labelled pane) | R2a only (labelled pane) | R2a only (labelled pane) | — |
| Apple | R1 | Y | Y | Y | Y |
| | R2 | — | — | — | — |
| Android | R1 | Y | Y | Y | Y |
| | R2 | — | — | — | — |

Read the R2 cells as *which source can exist*, not which is chosen: a pane with
an `acp` endpoint is R2a even when the CLI beside it is a Claude or Codex that
R2b could also describe — `discovery::with_existing` keeps R2a and only adds R2b
for panes it does not already cover. Pi has no R2b anywhere: observation is
`observable()`-gated to `Agent::Codex | Agent::Claude`, and `sheprd-acp observe`
refuses any other agent (`crates/spaceport-acp/src/cli.rs`, "mirror and observe
support only codex and claude transcripts").

R1 is exact by pane id inside one daemon boot, not by title, and not by agent
identity: `NavigationTarget::exists_in` compares `boot_id` then the workspace,
tab and pane lists. Tab and workspace ids only order the walk.

## 3. Authoritative ids and scopes

| Identifier | Owner | Scope it is valid in | Where |
| --- | --- | --- | --- |
| `boot_id` | Herdr 1 daemon boot | One daemon boot. A destination or discovery answer from another boot is refused | `ClientShellSnapshot.boot_id`, `navigation::Missing::Session`, `existing::Scope.boot` |
| `revision` / `projection_revision` | Herdr 1 daemon | One snapshot and its surface must name each other before input or paint | `Projection::coherent` (mobile), `spaceport_live::projection` |
| `workspace_id`, `tab_id`, `pane_id` | Herdr 1 daemon lists | Navigation targeting and reachability | `NavigationTarget`, `Route::present` |
| `ClientShellAgent.agent` | Herdr 1 daemon | The agent identity reported for a pane; display text is separate (`text::agent_name`) | `crates/spaceport-protocol/src/wire.rs`, `crates/spaceport-client/src/text.rs` |
| `acp` token → `EndpointId` | The client that started the program | One chat program's endpoint, 32 hex digits; the routing key for R2a | `chat::endpoint(tokens)`, `chat_protocol::endpoint` |
| `Route::Local` / `Route::Ssh(host)` | `spaceport_chat_core::discovery` | The trust boundary a chat endpoint may be dialled across | `crates/spaceport-chat-core/src/discovery.rs` |
| `Scope { target, boot, selection, connection }` | The window | One selection of one daemon and one connection generation; a change clears every binding | `crates/spaceport-chat-core/src/existing.rs` |
| `Binding { pane_id, agent, session_id, herdr_session, pid, shell_pid, started_ticks }` | The probe | The exact CLI conversation in a pane | same |
| `Target { pane_id, route, source, surface }` | The window | One chat; `Chats::reconcile` keeps only on exact equality | `crates/spaceport-gpui/src/chat/chats.rs` |
| `TerminalId` (+ `acp` label) | herdr-core | One Core terminal; the chat key is `core:{terminal}` | `chat/core_pane::key`, `spaceport-backend/src/terminal.rs` |
| `Welcome { agent, pane?, questions? }` | The program | After attach only. `pane` is optional and unused for routing; the target was chosen from the token or label before dialling | `chat_protocol::wire`, `Session::receive` |
| `Cursor.epoch` | The chat program | One program session, through every reconnect | `chat_protocol::wire`, `Refusal::SessionChanged` |
| `InputTarget { connection, boot_id, pane_id, popup_id, input_epoch }` | The client | Whether typed bytes may go to that pane — authorization, not identity | `mobile/rust/src/projection.rs` |
| `MobileView.version` / Apple's `generation` token | The client | One presented view; a reply newer than the token is dropped | `projection.rs`, `MobileConnection.swift` |
| `expected_agent` | The caller of a walk | One walk; a display name, not an identity | `activation::Route`, `GoToSheet.swift`, `SessionController.kt` |

Two consequences that are easy to get wrong:

- **Identity is not input authorization.** A route may be stale because the
  boot, workspace, tab or pane is gone; input is a further gate on the
  coherent surface naming the same focused pane, the connection, and the input
  epoch (`coherent_target`, `go_to_waits_for_the_surface_to_identify_the_same_focused_pane`).
  The reported agent name is a staleness hint on a walk and a label in a row;
  it never authorizes a keystroke and never proves which provider session
  answered (`docs/spaceport/docs/10-acp-chat-contract.md` §2).
- **A chat key is a pane, not a session.** Two panes may observe one CLI
  session, so `Binding` names its pane and each pane gets its own `Target` and
  its own read-only transcript. Nothing is shared between them: a changed
  `Binding` makes a different `Target`, and a retained draft returns only to
  the exact target it was made for, never to a replacement in the same pane.

## 4. Boot, generation, invalidation

- **Herdr 1 navigation**: `exists_in` fails `Missing::Session` on an empty or
  different `boot_id`, then `Workspace`, `Tab`, `Pane`. `dispatch_navigation`
  refuses before enqueueing when input is not ready, so a stale row never
  becomes a focus request.
- **herdr-core navigation**: no boot id exists. A row is checked against the
  window's `Store`; a closed tab is refused (`TabRemoved`), and a terminal that
  left the tab is followed to the tab that holds it now (`Store::holder`).
- **Phone walk**: an inactive presentation (`Visibility::Parked` or
  `Checking`) rejects the call (`active(&boot)`); a step is issued only against
  a snapshot that still holds the whole chain, a replay of the last step is
  refused as `Step::Stale`, and the walk expires at `ROUTE_BUDGET`. Parking or
  cancelling cancels the walk; a boot change stops it.
- **R2a**: the address is named by the pane (its token or label), not chosen
  per connection, so a view that reconnects dials the same one. A new program
  session moves `Cursor.epoch`, and a client holding the old one is refused
  with `Refusal::SessionChanged`. A gone adapter leaves the pane its terminal —
  nothing reconnects, replays or restarts.
- **R2b**: a `Scope` change clears every binding at once, and a pane that stops
  being a candidate is dropped without waiting for its probe. Two consecutive
  failed probes (`MAX_FAILURES = 2`) drop the overlays and the pane shows its
  TUI again. Probes run at `REFRESH` (2s) and back off to `SETTLED` (30s) while
  the answer repeats.

## 5. Supported and unavailable states

Unavailable, with the reason the matrix's `—` stands for:

- **Phones, all R2**: native chat is deferred; agent prompts and approvals use
  the original terminal (`mobile/README.md`). Both clients keep only R1.
- **Pi, R2b**: observation is Claude/Codex only, so a Pi TUI the person started
  is a terminal and nothing more. A Pi chat exists only as R2a.
- **herdr-core, R2b and unlabelled R2a**: Core reports a run state, not an
  agent kind, and keeps no pane metadata a program reports itself through. The
  window sets the `acp` label when it starts the chat; a `sheprd-acp` started by
  hand has none and keeps its terminal.
- **Unrouted daemons**: `ConnectTarget::Socket` and `ConnectTarget::Wsl` fall
  through `discovery::route` to `None`, as do the cloud and plain-TCP devices
  the chat entry does not offer at all, so no pane of theirs has R2.
- **Observation's own gates**: a Linux agent host, Herdr's CLI metadata API, a
  UUID `agent_session` that matches the pane's agent, verifiable process and
  start-time identity, and a matching `sheprd-acp`. Anything unverified keeps
  the original terminal.
- **Settings**: with ACP chats off, every chat is released and its pane shows
  its terminal (`poll_chats_with`); with `chat.render_existing` off, only
  explicit `chat.mirrors` sidecars remain.
- **Pane-only / unknown**: a pane with no `acp` token or label and no
  observable agent has R1 only. The CLI says so rather than guessing:
  `chat stop|resume|clear-queue` exits 5 for a pane with no showable chat, and
  `chat show` on one refuses with the same not-found code
  (`docs/cli.md`, `control::client::exit::NOT_FOUND`).

## 6. Boundaries

**#717 (A2)** owns a session key and a separate connection generation, so that
pane ids reused across hosts, after a reboot, or for a recreated conversation
reject stale targets, while a title change never does. This briefing maps only
what exists: `boot_id` is one daemon boot with no host dimension,
`Scope.selection` and `Scope.connection` are window counters no other client
sees, herdr-core identifies a pane by `TerminalId` inside one window's `Store`,
and the phone's `expected_agent` is `text::agent_name` — display text that may
come from `display_agent` or a terminal title. Until #717 lands, "exact" means
exact within one boot of one selected daemon, and a rename can make a walk
stale. Nothing here defines or pre-empts the session key.

**#720 (E1)** owns the phone's conversation transport and trust boundary: the
authoritative producer, an authenticated reader, expiry, and the supported
providers; with no approved route, phone forms stay blocked. This briefing
records the phone column as `—` for every R2 cell and designs no producer,
reader, expiry or provider list. No service, shell scraping, or daemon
ownership is introduced.

## 7. Synthetic acceptance scenarios

Each is checkable from the tables above without a build or a running agent.

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | Herdr 1 pane running a Pi TUI the person started, no `acp` token | `spaceport chat stop --pane ID` exits 5; Go To focuses that exact pane; the pane shows its own TUI |
| 2 | Pane running `sheprd-acp pi` from `chat new` | R2a chat over the pane; `chat hide` returns the program's own TUI; the same program process, with no second spawn |
| 3 | Claude CLI started by hand on a Linux host with a UUID `agent_session` | R2b read-only transcript, header says input stays in the agent's terminal; no prompt is submitted by attaching |
| 4 | Codex running in a labelled Core terminal | R2a chat; the same terminal without the label keeps its terminal view |
| 5 | Pane-only terminal | R1 works; the go-to row shows the terminal kind and no status badge; no chat |
| 6 | Phone taps the agent from scenario 1 | Walk focuses workspace, tab, pane; the daemon's focus is now that pane for every client reading it; no chat view appears |
| 7 | Row listed from boot A chosen after the daemon restarted | Refused as a session change; no focus request is sent |
| 8 | Pane id reused on another host, after reboot, or for a recreated conversation | Today it is still reachable; the check that would reject it is #717's, not this document's |

## 8. Proof

| Claim | Symbol | Test |
| --- | --- | --- |
| A destination is exact inside one boot | `spaceport_client::navigation::exists_in` | `crates/spaceport-client/src/tests/navigation.rs` |
| A walk stops instead of replaying, and goes stale with its agent | `spaceport_activation::route::{step, present}` | `crates/spaceport-activation/src/tests/route.rs` |
| A phone walk fences every step and exposes input only at the end | `Projection::{go_to_step, target}` | `mobile/rust/src/tests/go_to.rs` |
| A bind is only the exact pane, agent and session | `existing::inspect_host` | `crates/spaceport-chat-core/src/existing/tests.rs` |
| A scope change clears bindings; failures drop overlays | `Existing::poll`, `Existing::fail` | same file |
| Only the four routed daemons have a chat route | `spaceport_chat_core::discovery::route` | `crates/spaceport-chat-core/src/discovery/tests.rs` |
| R2a keeps precedence, R2b requires the same agent | `chat/discovery.rs::{targets, with_existing, with_mirrors}` | `crates/spaceport-gpui/src/chat/tests/discovery.rs` |
| A Core chat is keyed by its labelled terminal | `chat/core_pane.rs::{key, targets}` | `crates/spaceport-gpui/src/chat/tests/core_panes.rs`, `core_spawn_identity.rs` |
| Display name is not identity | `MobileView.panes[].agent_name` vs `agent_identity` | `mobile/rust/src/tests/go_to.rs` |

Static verification only: this briefing was written from source and the
existing tests above. No build, client, daemon, agent or phone was run for it,
so no cell here is a live confirmation.
