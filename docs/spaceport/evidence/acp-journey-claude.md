# ACP C7a-1: the Claude desktop journey

Records the Claude journey for [#1164](https://github.com/2389-research/spaceport/issues/1164),
slice C7a of [#564](https://github.com/2389-research/spaceport/issues/564), part of
[#556](https://github.com/2389-research/spaceport/issues/556). The rules are the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md).

Two runs are recorded here, one per platform, both from the driver in
[`acp-journey-claude/`](acp-journey-claude/): Run 1 on Fedora 44, Run 2 on
macOS 15.7.1 arm64, the desktop platform this issue's scope names. Each run has
its own pinned inputs, fixture, commands, outcome cells and captures, under
`acp-journey-claude/logs/linux/` and `acp-journey-claude/logs/macos/`. Neither
run inherits a cell from the other, or from the Pi record for #1166.

This issue supplies this file and its outcome table. `plan/acceptance.json` is
not edited here: #564 owns the registry edit, as the issue says, so three
concurrent journey records cannot collide on one file.

## Run 1 — Fedora 44 (Linux, `tinyboi`)

What ran: the real chat program `sheprd-acp` with the real `claude` agent, in
the program's own chat view, in a real terminal on this Linux host, against a
private fixture. What did not run: the Spaceport desktop window, and any agent
turn. The only Claude sign-in on this machine is the operator's own home
directory, and the issue excludes a personal config from a check. Every cell
that needs a model reply is therefore `blocked`, with the exact prerequisite
named. No cell is guessed and no status is inherited.

### Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `12f9e1133` (`origin/main` when the run started; this directory and `acp-journey-claude.md` are the only additions) |
| Date | 2026-12-17, steps between 19:12:18Z and 19:14:35Z |
| Machine | x86_64, 8 cores, 15 GiB, host `tinyboi` |
| OS | Fedora Linux 44 (Workstation), kernel `7.3.7-200.fc44.x86_64`, Wayland session (no window was opened) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` (Fedora 1.100.0-1.fc44) |
| Chat program | `sheprd-acp 0.1.0`, `cargo build --locked -p spaceport-acp --bin sheprd-acp`, dev profile, `/home/clint/spaceport/target/debug/sheprd-acp` |
| Adapter program and arguments | `sheprd-acp claude` → `claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages --permission-prompt-tool stdio --allow-dangerously-skip-permissions --session-id <uuid>` (Claude Code's native stream-json, no ACP adapter: contract §11). A continuation attempt starts it with `--resume <id>` instead |
| Agent | `claude 2.1.337` at `/home/clint/.local/bin/claude` (symlink to `/home/clint/.local/share/claude/versions/2.1.337`, a native binary) |
| Herdr | none started. The chat ran in a plain terminal, so no daemon, sandbox or pane metadata took part. Herdr `0.9.5` is installed and was not used |
| Fixture | `/tmp/claude-journey/run1`, one 45-byte text file, described below |

### Fixture

The driver makes one directory and uses nothing outside it:

| Path | Role |
| --- | --- |
| `run1/home` | `HOME` for the chat and for `claude` (Claude Code keeps its own config under it) |
| `run1/tmp` | `TMPDIR`, for the program's own temporary files |
| `run1/work` | Working directory. Holds `journey-note.txt`, 45 bytes, the one attachment |

`PATH` was the directory holding `claude`, then `/usr/bin:/bin:/usr/sbin:/sbin`.
`HOME` is the fixture, so the operator's own `claude` sign-in cannot be reached.

The empty `run1/home` is the proof that the run used no credential: `claude`
answered the turn with its own `Not logged in · Please run /login` and the
program reported `Claude needs you to sign in: run \`claude\` and use /login`.

### Commands

```sh
# The chat program, built from the pinned commit.
CARGO_TARGET_DIR=/home/clint/spaceport/target \
  cargo build --locked -p spaceport-acp --bin sheprd-acp

# The journey. Needs pyte (acp-journey-claude/requirements.txt) to render screens.
python3 docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --claude-dir /home/clint/.local/bin \
  --sandbox /tmp/claude-journey/run1 \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/linux/primary

# The queue rules the table cites, pinned without a clock or a socket.
cargo test --locked -p spaceport-acp --bins queue_hold
cargo test --locked -p spaceport-acp --bins claude::bridge::tests::signed_out

# The two continuation attempts, each its own record.
python3 docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --claude-dir /home/clint/.local/bin \
  --sandbox /tmp/claude-journey/load-unknown \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/linux/load-unknown \
  --load 00000000-0000-0000-0000-000000000000
python3 docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /home/clint/spaceport/target/debug/sheprd-acp \
  --claude-dir /home/clint/.local/bin \
  --sandbox /tmp/claude-journey/resume-unknown \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/linux/resume-unknown \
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
0 failed; `claude::bridge::tests::signed_out` 2 passed, 0 failed.

### Outcome cells

| Journey cell | Status | What the run showed | Capture |
| --- | --- | --- | --- |
| Launch a new Claude chat | passed | `Claude ready` within 60 s, with the model, mode and permission line `Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First`; the program reported `state=working` then `state=idle` on its own status line | [01-launch.screen.txt](acp-journey-claude/logs/linux/primary/01-launch.screen.txt) |
| Resume (`--load`, `--resume`) | blocked | `claude` refused an unknown id: `Claude exited with status 1.` / `No conversation found with session ID: 00000000-…`. A signed-out fixture also writes no session file, so a real resume has nothing to find | [load-unknown](acp-journey-claude/logs/linux/load-unknown/01-launch.screen.txt), [resume-unknown](acp-journey-claude/logs/linux/resume-unknown/01-launch.screen.txt) |
| Send a prompt with one attachment | passed | The prompt and `📎 journey-note.txt` went out as one turn; `claude` answered the turn with `Not logged in · Please run /login`, so the send path itself held | [02-send-with-attachment.screen.txt](acp-journey-claude/logs/linux/primary/02-send-with-attachment.screen.txt) |
| Stream the turn | blocked | no model reply: Claude Code needs a sign-in before it calls a provider | same capture |
| Answer a structured question | blocked | Claude's questions are a question tool's `questions[]` delivered on the stdio control pipe during a turn (contract §11); no turn ran | none |
| Answer an approval | blocked | Claude's approvals are `can_use_tool` control requests on the same pipe during a turn (contract §11); none was sent. The mode line shows `Ask First` from the launch handshake | none |
| Inspect tool output | blocked | a tool card needs a turn | none |
| Draft and queue a follow-up | passed | A second prompt was accepted and shown as `↳ queued: A second prompt after the refusal.` It was not dispatched: after a sign-in refusal the queue stays held as `QueueHold::SignIn` (`session/agent.rs::turn_ended`, pinned by `session/tests/queue_hold.rs::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`), which is the behavior the run shows. The Esc in the row below then cancelled it | [03-second-prompt.screen.txt](acp-journey-claude/logs/linux/primary/03-second-prompt.screen.txt) |
| Stop and resume a running turn | blocked | there was no running turn to stop; Esc cancelled the queued follow-up instead. The program stops drawing `↳ queued:` in this capture, which is `Cancel` emptying the queue (`tui/view.rs::cancel`, `session/commands.rs::cancel`). `spaceport chat stop\|resume` needs the desktop window | [04-escape.screen.txt](acp-journey-claude/logs/linux/primary/04-escape.screen.txt) |
| Disconnect and reconnect mid-turn | blocked | needs a running turn and a second client | none |
| Recover a refusal | passed | Claude's refusal is shown in the conversation, in Claude's own words: `Not logged in · Please run /login`, then the program's `! Claude needs you to sign in: run \`claude\` and use /login`, closed by `Failed after 453ms`. The conversation shows the prompt once with one failure, and the follow-up waited behind it rather than being sent, until the Esc in the row above cancelled it | [02-send-with-attachment.screen.txt](acp-journey-claude/logs/linux/primary/02-send-with-attachment.screen.txt) |
| Recover an unknown outcome | not_run | an unknown outcome needs a delivery whose result was lost; nothing in this run produced one | none |
| Complete the turn | blocked | needs a model reply | none |
| Close the UI without killing the runtime | not_run | no Spaceport window was opened in this run, so no window close happened. The program was ended with `Ctrl+D` and exited 0 | [05-quit.screen.txt](acp-journey-claude/logs/linux/primary/05-quit.screen.txt) |

### What the run showed, in the program's own words

```
 Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│Ask Claude…                                                                                                           │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
Enter send · Alt+Enter newline · Esc cancel · Shift+Tab mode · Ctrl+O settings · Ctrl+D quit
```

```
 Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First
› Answer with the single word READY.
  📎 journey-note.txt
  Not logged in · Please run /login
! Claude needs you to sign in: run `claude` and use /login
───────────────────────────────────────────────── Failed after 453ms ─────────────────────────────────────────────────
```

```
› Answer with the single word READY.
  📎 journey-note.txt
  Not logged in · Please run /login
! Claude needs you to sign in: run `claude` and use /login
───────────────────────────────────────────────── Failed after 453ms ─────────────────────────────────────────────────
↳ queued: A second prompt after the refusal.
```

`logs/linux/primary/04-escape.screen.txt` is the same conversation one Esc later: the
`↳ queued:` line is gone. Esc is `Cancel`, which empties the queue and lifts the
hold the refused turn left (`session/commands.rs::cancel`; the screen only shows
the queue line going). No turn was running, so nothing else on the screen
changed. The deterministic suite pins both rules,
`queue_hold::cancel_still_drops_a_held_queue_and_lets_prompts_through` and
`queue_hold::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`, and it
passes at the pinned commit.

The state reports the program published beside the screen were `working` then
`idle` at launch, `working` then `idle` during the refused turn, and `clear` on
quit, which is why `logs/linux/primary/summary.json` lists `["working", "idle"]` for
the launch step and `["clear"]` for the quit step. The continuation attempt,
where the agent exited, reported `working` then `done`. Those are the reports
Spaceport's status line reads, so the desktop window would have shown the same
activity for this conversation.

## Run 2 — macOS 15.7.1 arm64

What ran: the same chat program and the same driver as Run 1, on a Mac, in the
program's own chat view, in a real terminal, against a private fixture. What did
not run: the Spaceport desktop window, and any agent turn: the only Claude
sign-in on this machine is the operator's own home directory, which the issue
excludes from a check. Every cell that needs a model reply is therefore
`blocked` here too, and the one thing Run 1 could not record — a real resume —
is `passed` here because a signed-out `claude 2.1.333` on macOS does write its
session log, as the captures below show.

### Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `b994346041` (this branch's tip: parent `fa8c52a6a0` is the code, and only documentation sits on top. `git diff --stat 12f9e1133 fa8c52a6a0 -- crates/spaceport-acp` is empty, so Run 2 used the same adapter code as Run 1) |
| Date | 2026-12-17, steps between 19:31:23Z and 19:36:12Z |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1 (build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Chat program | `sheprd-acp 0.1.0`, `cargo build --locked -p spaceport-acp --bin sheprd-acp`, dev profile, `/Users/clint/code/spaceport/target/debug/sheprd-acp` |
| Adapter program and arguments | `sheprd-acp claude` → the same `claude -p --input-format stream-json … --session-id <uuid>` command line Run 1 records (Claude Code's native stream-json, no ACP adapter: contract §11). A continued chat starts it with `--resume <id>` instead |
| Agent | `claude 2.1.333` at `/Users/clint/.local/bin/claude`, a symlink to `/Users/clint/.local/share/claude/versions/2.1.333`, a native binary |
| Herdr | none started. The chat ran in a plain terminal, so no daemon, sandbox or pane metadata took part. Herdr `0.9.5` (`/opt/homebrew/bin/herdr`) is installed and was not used |
| Fixture | `/tmp/claude-journey/macos-run1`, the same 45-byte text file, described below |

### Fixture

The driver makes one directory and uses nothing outside it:

| Path | Role |
| --- | --- |
| `macos-run1/home` | `HOME` for the chat and for `claude`. `claude` wrote its own config here, `~/.claude.json` and `~/.claude/` (its project log and plugin store); the program wrote its per-chat socket and record under `home/.local/state/herdr/acp/` |
| `macos-run1/tmp` | `TMPDIR`, for the program's own temporary files |
| `macos-run1/work` | Working directory. Holds `journey-note.txt`, 45 bytes, the one attachment |

`PATH` was `/Users/clint/.local/bin`, then `/usr/bin:/bin:/usr/sbin:/sbin`.
`HOME` is the fixture, so the operator's own `claude` sign-in cannot be reached.

`claude`'s own `home/.claude.json` holds no credential: its keys are
`firstStartTime`, `firstStartVersion`, `machineID`, `opusProMigrationComplete`,
`seenNotifications`, `hasResetAutoModeOptInForDefaultOffer`, `migrationVersion`,
`userID` and `pluginUsage`. The one `assistant` record in its session log carries
`isApiErrorMessage` and the text `Not logged in · Please run /login`.

The two continuation attempts use their own short sandbox names,
`/tmp/claude-journey/ld` and `/tmp/claude-journey/rs`, because the program
listens for the desktop client on a UNIX socket under
`$HOME/.local/state/herdr/acp/` and macOS rejects a socket address at or past
`SUN_LEN`: with a longer sandbox name the program reported `could not listen for
Spaceport at …: path must be shorter than SUN_LEN` beside the refusal, and that
attempt was re-run short rather than filed.

### Commands

```sh
# The chat program, built from the pinned commit.
CARGO_TARGET_DIR=/Users/clint/code/spaceport/target \
  cargo build --locked -p spaceport-acp --bin sheprd-acp

# pyte renders the screens; this Mac's python3 has none.
python3 -m venv /tmp/claude-journey-venv
/tmp/claude-journey-venv/bin/pip install -r \
  docs/spaceport/evidence/acp-journey-claude/requirements.txt

# The journey.
/tmp/claude-journey-venv/bin/python \
  docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --claude-dir /Users/clint/.local/bin \
  --sandbox /tmp/claude-journey/macos-run1 \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/macos/primary

# The queue rules the table cites, pinned without a clock or a socket.
cargo test --locked -p spaceport-acp --bins queue_hold
cargo test --locked -p spaceport-acp --bins claude::bridge::tests::signed_out

# Resuming the chat Run 1 could not reach: the session id this run's own
# signed-out turn wrote to the fixture.
/tmp/claude-journey-venv/bin/python \
  docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --claude-dir /Users/clint/.local/bin \
  --sandbox /tmp/claude-journey/macos-run1 \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/macos/resume-session \
  --resume 403429fe-1cdf-4c89-a61e-90ff013f3ae3
```

The unknown-id attempts, each with its own sandbox and log directory:

```sh
/tmp/claude-journey-venv/bin/python \
  docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --claude-dir /Users/clint/.local/bin \
  --sandbox /tmp/claude-journey/ld \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/macos/load-unknown \
  --load 00000000-0000-0000-0000-000000000000
/tmp/claude-journey-venv/bin/python \
  docs/spaceport/evidence/acp-journey-claude/run-claude-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --claude-dir /Users/clint/.local/bin \
  --sandbox /tmp/claude-journey/rs \
  --logs docs/spaceport/evidence/acp-journey-claude/logs/macos/resume-unknown \
  --resume 00000000-0000-0000-0000-000000000000
```

The driver printed `{"exit_status": 0, "failed": []}` for the journey and for
the real-id resume. It printed `{"exit_status": 0, "failed": ["01-launch"]}` for
each unknown-id attempt, that expectation being exactly the refusal recorded
below, and both attempts stopped at the 60 s launch deadline because no ready
line ever came. The deterministic suites passed at the pinned commit: `queue_hold`
8 passed, 0 failed; `claude::bridge::tests::signed_out` 2 passed, 0 failed.

### Outcome cells

| Journey cell | Status | What the run showed | Capture |
| --- | --- | --- | --- |
| Launch a new Claude chat | passed | `Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First` within 60 s; the program reported `state=working` then `state=idle` on its own status line | [01-launch.screen.txt](acp-journey-claude/logs/macos/primary/01-launch.screen.txt) |
| Resume (`--resume` with this run's own session id) | passed | `Claude ready` after `--resume 403429fe-…`, and the earlier turn came back into the transcript: the prompt, its attachment as `<file path="/tmp/claude-journey/macos-run1/work/journey-note.txt">`, and Claude's `Not logged in · Please run /login`. States `working` then `idle` | [01-launch.screen.txt](acp-journey-claude/logs/macos/resume-session/01-launch.screen.txt) |
| Resume (`--load`, `--resume`) with an unknown id | blocked | `claude` refused an unknown id: `Claude exited with status 1.` / `No conversation found with session ID: 00000000-…`, while the chat said `! Earlier messages cannot be shown: no log holds this session` | [load-unknown](acp-journey-claude/logs/macos/load-unknown/01-launch.screen.txt), [resume-unknown](acp-journey-claude/logs/macos/resume-unknown/01-launch.screen.txt) |
| Send a prompt with one attachment | passed | The prompt and `📎 journey-note.txt` went out as one turn; `claude` answered the turn with `Not logged in · Please run /login`, so the send path itself held | [02-send-with-attachment.screen.txt](acp-journey-claude/logs/macos/primary/02-send-with-attachment.screen.txt) |
| Stream the turn | blocked | no model reply: Claude Code needs a sign-in before it calls a provider | same capture |
| Answer a structured question | blocked | Claude's questions are a question tool's `questions[]` delivered on the stdio control pipe during a turn (contract §11); no turn ran | none |
| Answer an approval | blocked | Claude's approvals are `can_use_tool` control requests on the same pipe during a turn (contract §11); none was sent. The mode line shows `Ask First` from the launch handshake | none |
| Inspect tool output | blocked | a tool card needs a turn | none |
| Draft and queue a follow-up | passed | A second prompt was accepted and drawn as `↳ queued: A second prompt after the refusal.` on the last line above the composer. It was not dispatched: after a sign-in refusal the queue stays held as `QueueHold::SignIn` (`session/agent.rs::turn_ended`, pinned by `session/tests/queue_hold.rs::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`). The Esc in the row below then cancelled it | [03-second-prompt.screen.txt](acp-journey-claude/logs/macos/primary/03-second-prompt.screen.txt) |
| Stop and resume a running turn | blocked | there was no running turn to stop; Esc cancelled the queued follow-up instead. The program stops drawing `↳ queued:` in this capture, which is `Cancel` emptying the queue (`tui/view.rs::cancel`, `session/commands.rs::cancel`). `spaceport chat stop\|resume` needs the desktop window | [04-escape.screen.txt](acp-journey-claude/logs/macos/primary/04-escape.screen.txt) |
| Disconnect and reconnect mid-turn | blocked | needs a running turn and a second client | none |
| Recover a refusal | passed | Claude's refusal is shown in the conversation, in Claude's own words: `Not logged in · Please run /login`, then the program's `! Claude needs you to sign in: run \`claude\` and use /login`, closed by `Failed after 45ms`. The conversation shows the prompt once with one failure, and the follow-up waited behind it rather than being sent, until the Esc in the row above cancelled it | [02-send-with-attachment.screen.txt](acp-journey-claude/logs/macos/primary/02-send-with-attachment.screen.txt) |
| Recover an unknown outcome | not_run | an unknown outcome needs a delivery whose result was lost; nothing in this run produced one | none |
| Complete the turn | blocked | needs a model reply | none |
| Close the UI without killing the runtime | not_run | no Spaceport window was opened in this run, so no window close happened. The program was ended with `Ctrl+D` and exited 0 | [05-quit.screen.txt](acp-journey-claude/logs/macos/primary/05-quit.screen.txt) |

### What the run showed, in the program's own words

```
 Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│Ask Claude…                                                                                                           │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
Enter send · Alt+Enter newline · Esc cancel · Shift+Tab mode · Ctrl+O settings · Ctrl+D quit
```

```
 Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First
› Answer with the single word READY.
  📎 journey-note.txt

  Not logged in · Please run /login

! Claude needs you to sign in: run `claude` and use /login

───────────────────────────────────────────────── Failed after 45ms ─────────────────────────────────────────────────
```

The queued follow-up is the last line above the composer, as
`logs/macos/primary/03-second-prompt.screen.txt` has it:

```
↳ queued: A second prompt after the refusal.
```

The real-id resume, `logs/macos/resume-session/01-launch.screen.txt`:

```
 Claude ready · Use the default model (currently Opus 5.5) (recommended) · Auto · Ask First
› Answer with the single word READY.

› <file path="/tmp/claude-journey/macos-run1/work/journey-note.txt">
  The fixture note for the Claude ACP journey.

  </file>

  Not logged in · Please run /login
```

An unknown id, `logs/macos/load-unknown/01-launch.screen.txt` (the `--resume`
attempt draws the same three lines):

```
 Claude exited
! Earlier messages cannot be shown: no log holds this session

! Claude exited with status 1.
  No conversation found with session ID: 00000000-0000-0000-0000-000000000000
```

The state reports beside the screen were `working` then `idle` at launch,
`working` then `idle` during the refused turn, and `clear` on quit, which is why
`logs/macos/primary/summary.json` lists `["working", "idle"]` for the launch
step and `["clear"]` for the quit step. The unknown-id attempts, where the agent
exited, reported `working` then `done`, and the real-id resume reported `working`
then `idle`. Those are the reports Spaceport's status line reads, so the desktop
window would have shown the same activity for these conversations.

## What blocks each remaining cell

1. **A disposable credentialed Claude.** The journey needs a provider reply. A
   person with authority to spend one runs, inside the fixture,
   `HOME=/tmp/claude-journey/<run>/home claude` and `/login` (or sets a
   provider's API key for the fixture only), then re-runs the command for that
   run. Every `blocked` turn cell becomes runnable in the same fixture, and
   nothing in the record needs to change but its statuses.
2. **The desktop window.** `Close the UI without killing the runtime` and the
   `spaceport chat stop\|resume` path need the app: build it, point it at an
   isolated Herdr (`HERDR_TEST_BINARY`, `HERDR_TEST_TMPDIR=/tmp`), run
   `spaceport chat new claude`, then quit the app and confirm the pane's
   `claude` process is still its own before and after. No window was opened
   here, so this file claims nothing about it.
3. **Budgets.** [#584](https://github.com/2389-research/spaceport/issues/584)
   has landed ([`acp-c0c-baseline.md`](acp-c0c-baseline.md); thresholds asserted
   by `just test-chat-perf`, a release-build perf suite). These PTY journeys are
   dev-loop runs and did not execute that suite, so no cell here compares a
   measurement with a threshold; that comparison is `not_run`, reason "not
   measured by this run; see acp-c0c-baseline.md".

## Not claimed

No cell here is for Pi (#1166), Codex (#1165), remote Core (#353), Rex
(#546, #553) or mobile. The Claude capability claims themselves are the
contract's source-observed matrix in §11, not these runs.
