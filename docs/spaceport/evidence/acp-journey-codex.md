# ACP C7a-2: the Codex desktop journey

Records the Codex journey for [#1165](https://github.com/2389-research/spaceport/issues/1165),
slice C7a of [#564](https://github.com/2389-research/spaceport/issues/564), part of
[#556](https://github.com/2389-research/spaceport/issues/556). The rules are the
contract in [`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md).

What ran: the real chat program `sheprd-acp` with the real `codex` agent named on
`PATH`, in the program's own chat view, in a real terminal on this Mac, against a
private fixture. What did not run: the Spaceport desktop window, and any agent
turn. The Codex CLI on this Mac cannot start: the installed npm package's native
binary for this machine is absent, so the chat reported `Codex exited with status
1` and never became ready. Every cell that needs a started agent is therefore
`blocked`, with the exact prerequisite named, and the cells that do not need one
are recorded from what the program actually showed. No cell is guessed, no status
is inherited, and the one Codex sign-in on this machine (the operator's own home
directory) was never read.

This issue supplies this file and its outcome table. `plan/acceptance.json` is
not edited here: #564 owns the registry edit, as the issue says, so three
concurrent journey records cannot collide on one file.

## Pinned inputs

| Input | Value |
| --- | --- |
| Spaceport commit | `57c8c21967` (`origin/main` when the run started; this directory and `acp-journey-codex.md` are the only additions) |
| Date | 2026-12-17, steps between 19:40:20Z and 19:43:29Z |
| Machine | Apple M4 Max, 16 cores, 128 GiB, arm64 |
| OS | macOS 15.7.1 (build 24G231) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Chat program | `sheprd-acp 0.1.0`, `cargo build --locked -p spaceport-acp --bin sheprd-acp`, dev profile, `/Users/clint/code/spaceport/target/debug/sheprd-acp` (sha256 `638ddd1438b70652…`, built from the pinned commit) |
| Adapter program and arguments | `sheprd-acp codex` → `codex app-server` (Codex's native app server, no ACP adapter: contract §11) |
| Agent | `@openai/codex` `0.76.0`, Homebrew's npm package: `/opt/homebrew/bin/codex` → `bin/codex.js`, a Node program run by node `v26.15.0`. It cannot start on this host; see below |
| Herdr | none started. The chat ran in a plain terminal, so no daemon, sandbox or pane metadata took part |
| Fixture | `/tmp/codex-journey/run1`, one 44-byte text file, described below |

## Why `codex` cannot start on this Mac

The npm package is a launcher: it spawns the native binary vendored for the host
triple, `vendor/<triple>/codex/codex`. Here the arm64 slice holds only
`path/rg`, and `codex --version` answers, before any Codex code runs:

```
$ /opt/homebrew/bin/codex --version; echo $?
Error: spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex ENOENT
      at ChildProcess._handle.onexit (node:internal/child_process:285:19)
    errno: -2,
    code: 'ENOENT',
    syscall: 'spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex',
    spawnargs: [ '--version' ]
1
```

`codex app-server` fails the same way, with `spawnargs: [ 'app-server' ]`. The
package does carry an `x86_64-apple-darwin` slice, but macOS killed it under
Rosetta for an invalid code signature (`EXC_CRASH`, `SIGKILL (Code Signature
Invalid)`, `Taskgated Invalid Signature`, recorded at
`/Users/clint/Library/Logs/DiagnosticReports/codex-2026-12-17-133050.ips`), and
that file is no longer inside the package: `~/.Trash/codex` held it at that
minute. So neither macOS slice runs here. No other `codex` is installed: `which -a codex` names only the
Homebrew shim, and the mise Node install, the npm global prefix and `~/.cargo/bin`
hold none.

Installing or repairing an agent CLI is out of scope for this issue, so the run
below records the failure instead of changing the machine. `sheprd-acp agents`
lists `codex` anyway, because discovery matches the name on `PATH`; the listing
is not a check that the program runs, which is why this record rests on the chat
screen and not on that list.
[`acp-c0c-baseline.md`](acp-c0c-baseline.md) records the same absent binary for
its own Codex cells, measured earlier on this same machine.

## Fixture

The driver makes one directory and uses nothing outside it:

| Path | Role |
| --- | --- |
| `run1/home` | `HOME` for the chat, on `PATH` only through the explicit entry below |
| `run1/codex-home` | `CODEX_HOME`, Codex's own config directory. Codex never ran, so it stayed empty |
| `run1/tmp` | `TMPDIR`. Stayed empty |
| `run1/work` | Working directory. Holds `journey-note.txt`, 44 bytes, the one attachment |

`PATH` was `/opt/homebrew/bin` (the directory holding `codex` and `node`), then
`/usr/bin:/bin:/usr/sbin:/sbin`. `HOME` and `CODEX_HOME` are the fixture, so the
operator's own `~/.codex` sign-in cannot be reached. The chat program created one
directory of its own, `run1/home/.local/state/herdr/acp`, and wrote nothing in it.

## Commands

```sh
# The chat program, built from the pinned commit.
CARGO_TARGET_DIR=/Users/clint/code/spaceport/target \
  cargo build --locked -p spaceport-acp --bin sheprd-acp

# The journey. Needs pyte (acp-journey-codex/requirements.txt) to render screens.
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --codex-dir /opt/homebrew/bin \
  --sandbox /tmp/codex-journey/run1 \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/primary

# The queue rules the table cites, pinned without a clock or a socket.
cargo test --locked -p spaceport-acp --bins queue_hold
cargo test --locked -p spaceport-acp --bins signed_out

# The two continuation attempts, each its own record.
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --codex-dir /opt/homebrew/bin \
  --sandbox /tmp/codex-journey/load-unknown \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/load-unknown \
  --load 00000000-0000-0000-0000-000000000000
python3 docs/spaceport/evidence/acp-journey-codex/run-codex-journey.py \
  --sheprd-acp /Users/clint/code/spaceport/target/debug/sheprd-acp \
  --codex-dir /opt/homebrew/bin \
  --sandbox /tmp/codex-journey/resume-unknown \
  --logs docs/spaceport/evidence/acp-journey-codex/logs/resume-unknown \
  --resume 00000000-0000-0000-0000-000000000000
```

Each step waits for the screen to show its expected line, with a deadline. It
never sleeps past a step. A step keeps the raw terminal bytes it read and the
screen rendered from them, which is what the excerpts below quote. The driver
printed `{"exit_status": 0, "failed": ["01-launch"]}` for every run: the launch
did not reach `Codex ready`, which is exactly the blocked launch recorded in the
first row. A step that does not pass records what the screen showed instead of
the line it waited for, so a failed launch cannot be filed as a ready chat. The
launch step waited its full 60 s deadline because the ready line never appeared;
each later step finished inside its own 30 s deadline.

The deterministic suites passed at the pinned commit: `queue_hold` 8 passed, 0
failed; `signed_out` over all agents 13 passed, 0 failed (including
`codex::bridge::tests::signed_out::a_signed_out_codex_ends_the_turn_needing_auth`).

## Outcome cells

| Journey cell | Status | What the run showed | Capture |
| --- | --- | --- | --- |
| Launch a new Codex chat | blocked | never ready: `Codex exited` then `! Codex exited with status 1.` with the launcher's `spawn …/aarch64-apple-darwin/codex/codex ENOENT`, and the composer replaced by `The agent is not running. Ctrl+D quits.` The program's own state reports were `working` then `done` | [01-launch.screen.txt](acp-journey-codex/logs/primary/01-launch.screen.txt) |
| Resume (`--load`, `--resume`) | blocked | the same failed launch, preceded by `! Earlier messages cannot be shown: Codex transcript lookup without a descriptor requires a UUIDv7 session`, which is the history read declining the id before any agent starts. Nothing was resumed because nothing started | [load-unknown](acp-journey-codex/logs/load-unknown/01-launch.screen.txt), [resume-unknown](acp-journey-codex/logs/resume-unknown/01-launch.screen.txt) |
| Send a prompt with one attachment | passed | The prompt and `📎 journey-note.txt` were accepted as one draft. Enter made the program start the agent again (`! Starting Codex again.`), that start failed the same way, and the prompt stayed on screen as `↳ queued: Answer with the single word READY.` The send path itself held; no turn started | [02-send-with-attachment.screen.txt](acp-journey-codex/logs/primary/02-send-with-attachment.screen.txt) |
| Stream the turn | blocked | no agent, so no turn and no streamed text | same capture |
| Answer a structured question | blocked | needs a turn; Codex's questions are `item/tool/requestUserInput` `questions[]` requests (contract §11) | none |
| Answer an approval | blocked | needs a turn; Codex's approvals are `item/commandExecution`, `item/fileChange` and `item/permissions` requests (contract §11) | none |
| Inspect tool output | blocked | a tool card needs a turn | none |
| Draft and queue a follow-up | passed | A second prompt was accepted and shown as `↳ queued: A second prompt after the refusal.` behind the first, after another failed start attempt. The queue held the drafts rather than sending them; the Esc in the row below then cancelled both | [03-second-prompt.screen.txt](acp-journey-codex/logs/primary/03-second-prompt.screen.txt) |
| Stop and resume a running turn | blocked | there was no running turn to stop; Esc cancelled the queued drafts instead. The program stops drawing both `↳ queued:` lines in this capture, which is `Cancel` emptying the queue (`tui/view.rs::cancel`, `session/commands.rs::cancel`). `spaceport chat stop\|resume` needs the desktop window | [04-escape.screen.txt](acp-journey-codex/logs/primary/04-escape.screen.txt) |
| Disconnect and reconnect mid-turn | blocked | needs a running turn and a second client | none |
| Recover a refusal | blocked | no provider answered, so no refusal was produced; the screen shows a start failure, not a refusal, and the program kept the queue usable | [02-send-with-attachment.screen.txt](acp-journey-codex/logs/primary/02-send-with-attachment.screen.txt) |
| Recover an unknown outcome | not_run | an unknown outcome needs a delivery whose result was lost; nothing in this run produced one | none |
| Complete the turn | blocked | needs a model reply | none |
| Close the UI without killing the runtime | not_run | no Spaceport window was opened in this run, so no window close happened. The program was ended with `Ctrl+D` and exited 0 | [05-quit.screen.txt](acp-journey-codex/logs/primary/05-quit.screen.txt) |

The queue rules behind the two `passed` rows are pinned by tests, not by this
screen alone: a start failure leaves prompts queued rather than replaying them,
and `Cancel` drops a held queue
(`session/tests/queue_hold.rs::a_signed_out_agent_holds_the_queue_instead_of_advancing_it`,
`queue_hold::cancel_still_drops_a_held_queue_and_lets_prompts_through`), and the
refused-turn path the bridge would use is
`codex::bridge::tests::signed_out::a_signed_out_codex_ends_the_turn_needing_auth`.
Those suites pass at the pinned commit.

## What the run showed, in the program's own words

```
 Codex exited
! Codex exited with status 1.
  Error: spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex ENOENT
      at ChildProcess._handle.onexit (node:internal/child_process:316:19)
      at onErrorNT (node:internal/child_process:554:16)
      at process.processTicksAndRejections (node:internal/process/task_queues:90:21) {
    errno: -2,
    code: 'ENOENT',
    syscall: 'spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex',
    path: '/opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex',
    spawnargs: [ 'app-server' ]
  }
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│The agent is not running. Ctrl+D quits.                                                                               │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
Enter send · Alt+Enter newline · Esc cancel · Shift+Tab mode · Ctrl+O settings · Ctrl+D quit
```

```
! Starting Codex again.
! Codex exited with status 1.
  Error: spawn /opt/homebrew/lib/node_modules/@openai/codex/vendor/aarch64-apple-darwin/codex/codex ENOENT
  …
↳ queued: Answer with the single word READY.
```

```
↳ queued: Answer with the single word READY.
↳ queued: A second prompt after the refusal.
```

`logs/primary/04-escape.screen.txt` is the same conversation one Esc later: both
`↳ queued:` lines are gone. Esc is `Cancel`, which empties the queue; no turn was
running, so nothing else on the screen changed. `logs/primary/05-quit.raw` holds
the program's last bytes, `state=clear` then the alternate screen closing, and the
run ended with status 0.

The state reports the program published beside the screen were `working` then
`done` at launch, `working` then `done` for each start attempt, and `clear` on
quit, which is why each `summary.json` lists those for its steps. Those are the
reports Spaceport's status line reads, so the desktop window would have shown the
same activity for this conversation: a chat that never becomes ready.

## What blocks each remaining cell

1. **A runnable Codex CLI on this Mac.** The prerequisite is an `@openai/codex`
   install whose native binary for this host exists and passes code signing:
   reinstall or pin the package (`npm install -g @openai/codex@0.76.0`, or a
   version whose `vendor/aarch64-apple-darwin/codex/codex` is present) and check
   `codex --version` and `codex app-server` answer before rerunning the command
   above. This issue does not install, upgrade or repair it.
2. **A disposable credentialed Codex.** The turn cells need a model reply. A
   person with authority to spend one runs, inside the fixture,
   `HOME=/tmp/codex-journey/<run>/home CODEX_HOME=/tmp/codex-journey/<run>/codex-home codex login`
   (or sets `OPENAI_API_KEY` for the fixture only), then re-runs the command
   above. Every `blocked` turn cell becomes runnable in the same fixture, and
   nothing in the record needs to change but its statuses.
3. **The desktop window.** `Close the UI without killing the runtime` and the
   `spaceport chat stop\|resume` path need the app: build it, point it at an
   isolated Herdr (`HERDR_TEST_BINARY`, `HERDR_TEST_TMPDIR=/tmp`), run
   `spaceport chat new codex`, then quit the app and confirm the pane's `codex`
   process is still its own before and after. No window was opened here, so this
   file claims nothing about it.
4. **Budgets.** [#584](https://github.com/2389-research/spaceport/issues/584) has
   landed and its budgets are recorded in
   [`acp-c0c-baseline.md`](acp-c0c-baseline.md). This journey started no agent
   and measured no turn, so no cell here compares a measurement with a threshold;
   that comparison is `not_run`, reason "no turn ran; see acp-c0c-baseline.md".

## Not claimed

No cell here is for Pi (#1166), Claude (#1164), remote Core (#353), Rex
(#546, #553) or mobile. The Codex capability claims themselves are the
contract's source-observed matrix in §11, not this run.
