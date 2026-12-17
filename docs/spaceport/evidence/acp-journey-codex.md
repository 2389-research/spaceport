# ACP C7a-2: the Codex desktop journey

Records the Codex journey for [#1165](https://github.com/2389-research/spaceport/issues/1165),
slice C7a of [#564](https://github.com/2389-research/spaceport/issues/564), part of
[#556](https://github.com/2389-research/spaceport/issues/556). The rules are the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md).

What ran: the real chat program `sheprd-acp` with the real `codex` agent, in
the program's own chat view, in a real terminal on this Linux host, against a
private fixture. What did not run: the Spaceport desktop window, and any agent
turn. The only Codex sign-in on this machine is the operator's own home
directory, and the issue excludes a personal config from a check. Every cell
that needs a model reply is therefore `blocked`, with the exact prerequisite
named. No cell is guessed and no status is inherited.

This issue supplies this file and its outcome table. `plan/acceptance.json` is
not edited here: #564 owns the registry edit, as the issue says, so three
concurrent journey records cannot collide on one file.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `fa8c52a6a` (`origin/main` when the record was filed); the chat binary was built from `12f9e1133`, and `crates/spaceport-acp` has no commit between the two (`git log 12f9e1133..fa8c52a6a -- crates/spaceport-acp` is empty) |
| Date | 2026-12-17, steps between 19:19:50Z and 19:22:21Z |
| Machine | x86_64, 8 cores, 15 GiB, host `tinyboi` |
| OS | Fedora Linux 44 (Workstation), kernel `7.3.7-200.fc44.x86_64`, Wayland session (no window was opened) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` (Fedora 1.100.0-1.fc44) |
| Chat program | `sheprd-acp 0.1.0`, `cargo build --locked -p spaceport-acp --bin sheprd-acp`, dev profile, `/home/clint/spaceport/target/debug/sheprd-acp` |
| Adapter program and arguments | `sheprd-acp codex` → `codex app-server` (Codex's native app-server, no ACP adapter: contract §11) |
| Agent | `codex-cli 0.174.0` at `/home/clint/.local/share/mise/installs/node/22/bin/codex` (`@openai/codex`'s `bin/codex.js`, run by node `v22.23.5`) |
| Herdr | none started. The chat ran in a plain terminal, so no daemon, sandbox or pane metadata took part. Herdr `0.9.5` is installed and was not used |
| Fixture | `/tmp/codex-journey/run1`, one 44-byte text file, described below |

## Fixture

The driver makes one directory and uses nothing outside it:

| Path | Role |
| --- | --- |
| `run1/home` | `HOME` for the chat and for `codex` (Codex keeps its own config and logs under it) |
| `run1/tmp` | `TMPDIR`, for the program's own temporary files |
| `run1/work` | Working directory. Holds `journey-note.txt`, 44 bytes, the one attachment |

`PATH` was the directory holding `codex` and `node`, then
`/usr/bin:/bin:/usr/sbin:/sbin`. `HOME` is the fixture, so the operator's own
`codex` sign-in cannot be reached.

The signed-out turn reached the provider with no credential and was refused:
`unexpected status 401 Unauthorized: Missing bearer or basic authentication in
header, url: https://api.openai.com/v1/responses` (after one transport
fallback from WebSockets to HTTPS). The program then reported `Codex needs you
to sign in: run \`codex login\``.

## Commands

```sh
# The chat program, built from the pinned commit.
CARGO_TARGET_DIR=/home/clint/spaceport/target \
  cargo build --locked -p spaceport-acp --bin sheprd-acp

# The journey. Needs pyte (acp-journey-codex/requirements.txt) to render screens.
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --codex-dir /home/clint/.local/share/mise/installs/node/22/bin \
  --sandbox /tmp/codex-journey/run1 \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/primary

# The queue rules the table cites, pinned without a clock or a socket.
cargo test --locked -p spaceport-acp --bins queue_hold
cargo test --locked -p spaceport-acp --bins codex::bridge::tests::signed_out

# The two continuation attempts, each its own record.
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --codex-dir /home/clint/.local/share/mise/installs/node/22/bin \
  --sandbox /tmp/codex-journey/load-unknown \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/load-unknown \
  --load 00000000-0000-0000-0000-000000000000
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --codex-dir /home/clint/.local/share/mise/installs/node/22/bin \
  --sandbox /tmp/codex-journey/resume-unknown \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/resume-unknown \
  --resume 00000000-0000-0000-0000-000000000000
```

Each step waits for the screen to show its expected line, with a deadline. It
never sleeps past a step. A step keeps the raw terminal bytes it read and the
screen rendered from them, which is what the excerpts below quote. The driver
printed `{"exit_status": 0, "failed": []}` for the journey and `failed:
["01-launch"]` for each continuation attempt, that expectation being exactly the
refusal recorded below. A step that does not pass records what the screen showed
instead of the line it waited for, so a refusal cannot be filed as a ready chat.

The deterministic suites passed at the pinned commit: `queue_hold` 8 passed,
0 failed; `codex::bridge::tests::signed_out` 3 passed, 0 failed; the
`signed_out` filter over all agents 13 passed, 0 failed.

## Outcome cells

| Journey cell | Status | What the run showed | Capture |
| --- | --- | --- | --- |
| Launch a new Codex chat | passed | `Codex ready` within 60 s, with the model and mode line `Codex ready · GPT-6.2-Sol · Low · Auto`; the program reported `state=working` then `state=idle` on its own status line | [01-launch.screen.txt](acp-journey-codex/logs/primary/01-launch.screen.txt) |
| Resume (`--load`, `--resume`) | blocked | `codex` refused an unknown id: `Could not start the session: no rollout found for thread id 00000000-…`, prefixed by `Codex transcript lookup without a descriptor requires a UUIDv7 session`; the state reads `Codex failed`. A signed-out fixture also has no rollout to find | [load-unknown](acp-journey-codex/logs/load-unknown/01-launch.screen.txt), [resume-unknown](acp-journey-codex/logs/resume-unknown/01-launch.screen.txt) |
| Send a prompt with one attachment | passed | The prompt and `📎 journey-note.txt` went out as one turn; `codex` answered the turn with the provider's own 401 and the program's `Codex needs you to sign in: run \`codex login\``, so the send path itself held | [02-send-with-attachment.screen.txt](acp-journey-codex/logs/primary/02-send-with-attachment.screen.txt) |
| Stream the turn | blocked | no model reply: Codex needs a sign-in before the provider answers | same capture |
| Answer a structured question | blocked | Codex's questions are `item/tool/requestUserInput` `questions[]` requests during a turn (contract §11); no turn ran | none |
| Answer an approval | blocked | Codex's approvals are `item/commandExecution`, `item/fileChange` and `item/permissions` requests during a turn (contract §11); none was sent. The launch mode line shows `Auto` beside the model and effort | none |
| Inspect tool output | blocked | a tool card needs a turn | none |
| Draft and queue a follow-up | passed | A second prompt was accepted and shown as `↳ queued: A second prompt after the refusal.` It was not dispatched: after a sign-in refusal the queue stays held as `QueueHold::SignIn` (`session/agent.rs::turn_ended`, pinned by `session/tests/queue_hold.rs::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`), which is the behavior the run shows. The Esc in the row below then cancelled it | [03-second-prompt.screen.txt](acp-journey-codex/logs/primary/03-second-prompt.screen.txt) |
| Stop and resume a running turn | blocked | there was no running turn to stop; Esc cancelled the queued follow-up instead. The program stops drawing `↳ queued:` in this capture, which is `Cancel` emptying the queue (`tui/view.rs::cancel`, `session/commands.rs::cancel`). `spaceport chat stop\|resume` needs the desktop window | [04-escape.screen.txt](acp-journey-codex/logs/primary/04-escape.screen.txt) |
| Disconnect and reconnect mid-turn | blocked | needs a running turn and a second client | none |
| Recover a refusal | passed | The refusal is shown in the conversation: the transport note `Falling back from WebSockets to HTTPS transport. unexpected status 401 Unauthorized: Missing bearer or basic authentication in header, url: wss://api.openai.com/v1/responses`, the provider's `unexpected status 401 Unauthorized: … url: https://api.openai.com/v1/responses … request id: req_…`, and the program's `! Codex needs you to sign in: run \`codex login\``, closed by `Failed after 14s`. The conversation shows the prompt once with one failure, and the follow-up waited behind it rather than being sent, until the Esc in the row above cancelled it | [02-send-with-attachment.screen.txt](acp-journey-codex/logs/primary/02-send-with-attachment.screen.txt) |
| Recover an unknown outcome | not_run | an unknown outcome needs a delivery whose result was lost; nothing in this run produced one | none |
| Complete the turn | blocked | needs a model reply | none |
| Close the UI without killing the runtime | not_run | no Spaceport window was opened in this run, so no window close happened. The program was ended with `Ctrl+D` and exited 0 | [05-quit.screen.txt](acp-journey-codex/logs/primary/05-quit.screen.txt) |

## What the run showed, in the program's own words

```
 Codex ready · GPT-6.2-Sol · Low · Auto
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│Ask Codex…                                                                                                            │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
Enter send · Alt+Enter newline · Esc cancel · Shift+Tab mode · Ctrl+O settings · Ctrl+D quit
```

```
 Codex ready · GPT-6.2-Sol · Low · Auto
› Answer with the single word READY.
  📎 journey-note.txt
! Falling back from WebSockets to HTTPS transport. unexpected status 401 Unauthorized: Missing bearer or basic
  authentication in header, url: wss://api.openai.com/v1/responses, cf-ray: a6b8485e781fb8d3-ORD
! unexpected status 401 Unauthorized: Missing bearer or basic authentication in header, url:
  https://api.openai.com/v1/responses, cf-ray: a6b8488e5ec34b21-ORD, request id: req_f366cd8ec56e40ada5c8ace177f8ca3d
! Codex needs you to sign in: run `codex login`
────────────────────────────────────────────────── Failed after 14s ──────────────────────────────────────────────────
```

```
› Answer with the single word READY.
  📎 journey-note.txt
! Falling back from WebSockets to HTTPS transport. unexpected status 401 Unauthorized: Missing bearer or basic
  authentication in header, url: wss://api.openai.com/v1/responses, cf-ray: a6b8485e781fb8d3-ORD
! unexpected status 401 Unauthorized: Missing bearer or basic authentication in header, url:
  https://api.openai.com/v1/responses, cf-ray: a6b8488e5ec34b21-ORD, request id: req_f366cd8ec56e40ada5c8ace177f8ca3d
! Codex needs you to sign in: run `codex login`
────────────────────────────────────────────────── Failed after 14s ──────────────────────────────────────────────────
↳ queued: A second prompt after the refusal.
```

`logs/primary/04-escape.screen.txt` is the same conversation one Esc later: the
`↳ queued:` line is gone. Esc is `Cancel`, which empties the queue and lifts the
hold the refused turn left (`session/commands.rs::cancel`; the screen only shows
the queue line going). No turn was running, so nothing else on the screen
changed. The deterministic suite pins both rules,
`queue_hold::cancel_still_drops_a_held_queue_and_lets_prompts_through` and
`queue_hold::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`, and it
passes at the pinned commit.

The state reports the program published beside the screen were `working` then
`idle` at launch, `working` then `idle` during the refused turn, and `clear` on
quit, which is why `logs/primary/summary.json` lists `["working", "idle"]` for
the launch step and `["clear"]` for the quit step. The continuation attempt,
where the agent exited, reported `working` then `done`. Those are the reports
Spaceport's status line reads, so the desktop window would have shown the same
activity for this conversation.

## What blocks each remaining cell

1. **A disposable credentialed Codex.** The journey needs a model reply. A
   person with authority to spend one runs, inside the fixture,
   `HOME=/tmp/codex-journey/<run>/home codex login` (or sets `OPENAI_API_KEY`
   for the fixture only), then re-runs the command above. Every `blocked` turn
   cell becomes runnable in the same fixture, and nothing in the record needs
   to change but its statuses.
2. **The desktop window.** `Close the UI without killing the runtime` and the
   `spaceport chat stop\|resume` path need the app: build it, point it at an
   isolated Herdr (`HERDR_TEST_BINARY`, `HERDR_TEST_TMPDIR=/tmp`), run
   `spaceport chat new codex`, then quit the app and confirm the pane's
   `codex` process is still its own before and after. No window was opened
   here, so this file claims nothing about it.
3. **Budgets.** [#584](https://github.com/2389-research/spaceport/issues/584)
   has landed ([`acp-c0c-baseline.md`](acp-c0c-baseline.md); thresholds asserted
   by `just test-chat-perf`, a release-build perf suite). This PTY journey is a
   dev-loop run and did not execute that suite, so no cell here compares a
   measurement with a threshold; that comparison is `not_run`, reason "not
   measured by this run; see acp-c0c-baseline.md".

## Not claimed

No cell here is for Pi (#1166), Claude (#1164), remote Core (#353), Rex
(#546, #553) or mobile. The Codex capability claims themselves are the
contract's source-observed matrix in §11, not this run.
