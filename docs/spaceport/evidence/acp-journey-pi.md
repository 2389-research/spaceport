# ACP C7a-3: the Pi desktop journey

Records the Pi journey for [#1166](https://github.com/2389-research/spaceport/issues/1166),
slice C7a of [#564](https://github.com/2389-research/spaceport/issues/564), part of
[#556](https://github.com/2389-research/spaceport/issues/556). The rules are the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md).

What ran: the real chat program `sheprd-acp` with the real `pi` agent, in the
program's own chat view, in a real terminal on this Mac, against a private
fixture. What did not run: the Spaceport desktop window, and any agent turn. The
only Pi credentials on this machine belong to the operator's personal
`~/.pi/agent/auth.json`, and the issue excludes a personal config from a check.
Every cell that needs a model reply is therefore `blocked`, with the exact
prerequisite named. No cell is guessed and no status is inherited.

This issue supplies this file and its outcome table. `plan/acceptance.json` is
not edited here: #564 owns the registry edit, as the issue says, so three
concurrent journey records cannot collide on one file.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `16ba241c18` (`origin/main` when the run started; this directory and `acp-journey-pi.md` are the only additions) |
| Date | 2026-12-17, steps between 16:56:09Z and 16:56:20Z |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1 (build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Chat program | `sheprd-acp 0.1.0`, `cargo build --locked -p spaceport-acp --bin sheprd-acp`, dev profile, `/Users/clint/code/spaceport/target/debug/sheprd-acp` |
| Adapter program and arguments | `sheprd-acp pi` → `pi --mode rpc --extension <fixture TMPDIR>/spaceport-pi-extensions/trim-pictures-a06423a3d388efca.js` (Pi's native RPC, no ACP adapter: contract §11) |
| Agent | `pi 1.10.0` at `/Users/clint/.pi/agent/bin/pi`, a Node program run by node `v22.23.2` |
| Herdr | none started. The chat ran in a plain terminal, so no daemon, sandbox or pane metadata took part. Herdr `0.9.5` is installed and was not used |
| Fixture | `/tmp/pi-journey/run8`, 41-byte text file, described below |

## Fixture

The driver makes one directory and uses nothing outside it:

| Path | Role |
| --- | --- |
| `run8/home` | `HOME` for the chat and for `pi` |
| `run8/pi-agent` | `PI_CODING_AGENT_DIR`. Holds only what `pi` writes: `auth.json` (`{}`) and `models-store.json` |
| `run8/pi-sessions` | `PI_CODING_AGENT_SESSION_DIR`. Stayed empty: a signed-out chat creates no session file |
| `run8/tmp` | `TMPDIR`. Holds the program's own Pi extension and node's compile cache |
| `run8/work` | Working directory. Holds `journey-note.txt`, 41 bytes, the one attachment |

`PATH` was `pi`'s directory, then node's, then `/usr/bin:/bin:/usr/sbin:/sbin`.
The program resolves agents from `PATH` plus the home directory's user folders,
and `HOME` is the fixture, so the operator's own `pi` install cannot be reached
except through that explicit `PATH` entry.

The empty `auth.json` is the proof that the run used no credential: `pi` created
the file itself with `{}` in it, and refused every turn because of it.

## Commands

```sh
# The chat program, built from the pinned commit.
CARGO_TARGET_DIR=/Users/clint/code/spaceport/target \
  cargo build --locked -p spaceport-acp --bin sheprd-acp

# The journey. Needs pyte (acp-journey-pi/requirements.txt) to render screens.
python3 docs/spaceport/evidence/acp-journey-pi/run-pi-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --pi-dir /Users/clint/.pi/agent/bin \
  --node /Users/clint/.local/share/mise/installs/node/22.23.2/bin \
  --sandbox /tmp/pi-journey/run8 \
  --logs docs/spaceport/evidence/acp-journey-pi/logs/primary

# The queue rules the table cites, pinned without a clock or a socket.
cargo test --locked -p spaceport-acp --bins queue_hold

# The two continuation attempts, each its own record.
python3 docs/spaceport/evidence/acp-journey-pi/run-pi-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --pi-dir /Users/clint/.pi/agent/bin \
  --node /Users/clint/.local/share/mise/installs/node/22.23.2/bin \
  --sandbox /tmp/pi-journey/load3 \
  --logs docs/spaceport/evidence/acp-journey-pi/logs/load-unknown \
  --load 00000000-0000-0000-0000-000000000000
python3 docs/spaceport/evidence/acp-journey-pi/run-pi-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --pi-dir /Users/clint/.pi/agent/bin \
  --node /Users/clint/.local/share/mise/installs/node/22.23.2/bin \
  --sandbox /tmp/pi-journey/resume3 \
  --logs docs/spaceport/evidence/acp-journey-pi/logs/resume-unknown \
  --resume 00000000-0000-0000-0000-000000000000
```

Each step waits for the screen to show its expected line, with a deadline. It
never sleeps past a step. A step keeps the raw terminal bytes it read and the
screen rendered from them, which is what the excerpts below quote. The driver
printed `{"exit_status": 0, "failed": []}` for the journey and `failed:
["01-launch"]` for each continuation attempt, that expectation being exactly the
refusal recorded below. A step that does not pass records what the screen showed
instead of the line it waited for, so a refusal cannot be filed as a ready chat.

## Outcome cells

| Journey cell | Status | What the run showed | Capture |
| --- | --- | --- | --- |
| Launch a new Pi chat | passed | `Pi ready` within 60 s; the program reported `state=working` then `state=idle` on its own status line | [01-launch.screen.txt](acp-journey-pi/logs/primary/01-launch.screen.txt) |
| Resume (`--load`, `--resume`) | blocked | `pi` refused an unknown id: `Pi exited with status 1. No session found matching '00000000-…'`. A signed-out fixture also writes no session file, so a real resume has nothing to find | [load-unknown](acp-journey-pi/logs/load-unknown/01-launch.screen.txt), [resume-unknown](acp-journey-pi/logs/resume-unknown/01-launch.screen.txt) |
| Send a prompt with one attachment | passed | The prompt and `📎 journey-note.txt` went out as one turn; `pi` answered the turn with its credential error, so the send path itself held | [02-send-with-attachment.screen.txt](acp-journey-pi/logs/primary/02-send-with-attachment.screen.txt) |
| Stream the turn | blocked | no model reply: `pi` needs sign-in before it calls a provider | same capture |
| Answer a structured question | blocked | Pi's only questions are extension `select`/`confirm` dialogs (contract §11), and a dialog needs a turn | none |
| Answer an approval | unsupported | Pi has no approval of its own; only extension questions. Claiming a cell here would fabricate one (contract §11) | none |
| Inspect tool output | blocked | a tool card needs a turn | none |
| Draft and queue a follow-up | passed | A second prompt was accepted and shown as `↳ queued: A second prompt after the refusal.` It was not dispatched: after an auth refusal the queue stays held as `QueueHold::SignIn` (`session/agent.rs::turn_ended`, pinned by `session/tests/queue_hold.rs::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`), which is the behavior the run shows. The Esc in the row below then cancelled it | [03-second-prompt.screen.txt](acp-journey-pi/logs/primary/03-second-prompt.screen.txt) |
| Stop and resume a running turn | blocked | there was no running turn to stop; Esc cancelled the queued follow-up instead. The program stops drawing `↳ queued:` in this capture, which is `Cancel` emptying the queue (`tui/view.rs::cancel`, `session/commands.rs::cancel`). `spaceport chat stop\|resume` needs the desktop window | [04-escape.screen.txt](acp-journey-pi/logs/primary/04-escape.screen.txt) |
| Disconnect and reconnect mid-turn | blocked | needs a running turn and a second client | none |
| Recover a refusal | passed | `pi`'s refusal is shown in the conversation, in Pi's own words: `! Pi needs you to sign in: run \`pi\` and use /login, or set your provider's API key`, closed by `Failed after 1ms`. The conversation shows the prompt once with one failure, and the follow-up waited behind it rather than being sent, until the Esc in the row above cancelled it | [02-send-with-attachment.screen.txt](acp-journey-pi/logs/primary/02-send-with-attachment.screen.txt) |
| Recover an unknown outcome | not_run | an unknown outcome needs a delivery whose result was lost; nothing in this run produced one | none |
| Complete the turn | blocked | needs a model reply | none |
| Close the UI without killing the runtime | not_run | no Spaceport window was opened in this run, so no window close happened. The program was ended with `Ctrl+D` and exited 0 | [05-quit.screen.txt](acp-journey-pi/logs/primary/05-quit.screen.txt) |

## What the run showed, in the program's own words

```
 Pi ready
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│Ask Pi…                                                                                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
Enter send · Alt+Enter newline · Esc cancel · Shift+Tab mode · Ctrl+O settings · Ctrl+D quit
```

```
 Pi ready
› Answer with the single word READY.
  📎 journey-note.txt
! Pi needs you to sign in: run `pi` and use /login, or set your provider's API key
────────────────────────────────────────────────── Failed after 1ms ──────────────────────────────────────────────────
```

```
› Answer with the single word READY.
  📎 journey-note.txt
! Pi needs you to sign in: run `pi` and use /login, or set your provider's API key
────────────────────────────────────────────────── Failed after 1ms ──────────────────────────────────────────────────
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
`idle` at launch, no change during the refused turn, and `clear` on quit, which
is why `logs/primary/summary.json` lists `["working", "idle"]` for the launch
step and `["clear"]` for the quit step. The continuation attempt, where the
agent exited, reported `working` then `done`. Those are the reports Spaceport's
status line reads, so the desktop window would have shown the same activity for
this conversation.

## What blocks each remaining cell

1. **A disposable credentialed Pi.** The journey needs a provider reply. A
   person with authority to spend one runs, inside the fixture,
   `PI_CODING_AGENT_DIR=/tmp/pi-journey/<run>/pi-agent pi auth login <provider>`
   or sets that provider's API key for the fixture only, then re-runs the
   command above. Every `blocked` row for a turn becomes runnable in the same
   fixture, and nothing in the record needs to change but its statuses.
2. **The desktop window.** `Close the UI without killing the runtime` and the
   `spaceport chat stop\|resume` path need the app: build it, point it at an
   isolated Herdr (`HERDR_TEST_BINARY`, `HERDR_TEST_TMPDIR=/tmp`), run
   `spaceport chat new pi`, then quit the app and confirm the pane's `pi`
   process is still its own before and after. No window was opened here, so
   this file claims nothing about it.
3. **Budgets.** [#584](https://github.com/2389-research/spaceport/issues/584)
   (ACP C0c) is open and records no chat budget, so no cell here compares a
   measurement with a threshold. That comparison is `not_run`, reason "no
   recorded budget (#584 open)", as the issue asks.

## Not claimed

No cell here is for Claude (#1164), Codex (#1165), remote Core (#353), Rex
(#546, #553) or mobile. The Pi capability claims themselves are the contract's
source-observed matrix in §11, not this run.
