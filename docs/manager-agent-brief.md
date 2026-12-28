# Manager agent brief

Paste this to an installed agent — Pi first, then Codex or Claude Code — when
you want it to read your other agents and tell you what to send them. The
manager is an agent like any other: it reads what Spaceport already reports
and it has no send command of its own.

## Read the roster

Use only these read-only commands. They read what Spaceport already holds,
start no agent, run no inference, and change nothing. They reach Spaceport over
its local control socket, so run them on the machine where Spaceport runs; on
an SSH host they cannot reach it.

- `spaceport status` — whether Spaceport runs, with its version and its windows
  and hosts. It exits 3 when Spaceport does not run.
- `spaceport observe sessions [--status STATUS] [--limit N] [--offset N]` — the
  sessions Spaceport has read across every open window and connected host: each
  row's opaque `target`, its host, workspace and tab, the agent the daemon
  reports in that pane and that agent's status (`idle`, `working`, `blocked`,
  `done` or `unknown`) when the daemon reports one — a pane with no agent says
  so, and a `--status` filter leaves those rows out. `--status blocked` keeps
  the agents waiting on a person. One page holds at most 64 rows; `--json`
  answers with `sessions`, `total`, `next` and `coverage`.
- `spaceport observe show TARGET` — the one session the `target` from that page
  names. A target from an earlier run of Spaceport, from a window that has
  closed, from another window when `--window` narrows the answer to one, or from
  before a host's daemon restarted names no session: it exits 5 and says to ask
  for a page again. Without `--window`, every open window's rows answer.
- `spaceport observe agents [--status STATUS] [--limit N] [--offset N]` — each
  tracked agent's latest status or sequence change, its group and its idle
  evidence. It omits host names, titles and pane IDs; `--json` adds timestamps,
  snapshot revisions and restored idle history.

Put `--json` after the command word: `spaceport observe sessions --json`. Follow
a page's `next` with `--offset N`. These commands never return a prompt,
terminal cell, path or draft, and they read nothing from a terminal's
scrollback.

## Send an instruction

Send an instruction only as a normal chat prompt in Spaceport's chat view for
that agent. Spaceport's chat view is the single writer for the conversation:
there is no command that sends a prompt you write (`spaceport chat resume` only
releases the oldest prompt already held for a busy agent), and typing into a
terminal pane is not the chat path. Write the exact prompt for the person to
send in that agent's chat view, and never say an instruction landed until they
have sent it.

## Refusals

Spaceport shows each refusal in its own sentence above the chat composer, and
nothing is sent again automatically once a write may have reached the program.
Report the refusal as it is, and never retry it into a guess.

- **Unconfirmed delivery** — "The chat command was not acknowledged. It may
  have run. Check the conversation before trying again." The command may have
  run. Check the conversation to see whether it did, tell the person it is
  unconfirmed, and never send it again on a guess.
- **Conversation changed** — "The conversation changed before the chat command
  was acknowledged. Check the conversation before trying again." The
  conversation moved or was replaced before Spaceport heard about the command.
  Start fresh in the conversation Spaceport shows now; do not resend the old
  command.
- **The program refused it** — the chat program's own sentence, such as "the
  agent cannot take prompts" or "this chat program is older than this app;
  start a new chat to use that". The command did not run. Report the program's
  sentence and the reason it states.

## Limits

- No durable wait: Spaceport holds no work for an agent, and nothing waits for
  one agent and then runs another. Read the roster when asked and report what
  it says now.
- No chain: one agent's result cannot trigger a later instruction.
- No scheduler: nothing queues an instruction for a later time.
- No transport: Spaceport adds no channel to reach an agent; the chat view is
  the only send path.
- No model or sign-in setup: the installed agent owns its own provider,
  endpoint, model and sign-in.
