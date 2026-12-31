# Command line

This development branch builds one `spaceport` GUI and CLI executable. The
[Spaceport task graph](spaceport/plan/tasks.json) tracks routes that still
need work.

`spaceport` is also a command line for the running app. Each runtime's own
CLI drives its panes. Herdr 1's `herdr` CLI drives that daemon's workspaces,
terminal tabs, panes, agents, worktrees, and notifications, and herdr-core's
`hc` CLI drives its Core terminals (`hc ls`, `hc read`, `hc send`).
`spaceport COMMAND` covers what only this
app knows or draws: its windows, its own tabs (Devices and Core
terminals), the activity bar's sections, worktree notes, forwarded
ports, and its settings.

Commands reach the app over a socket of its own,
`$XDG_STATE_HOME/spaceport/control.sock` (default `~/.local/state/spaceport/`), which
only your user can open; on Windows, over a named pipe (see
[Windows](#windows)). An agent on an SSH host has no path to this socket.
A few commands work from files alone and
need no running app; they say so below.

On Windows, `spaceport.exe` is a console program, so a shell waits for it and
sees its exit code; the installers put its directory on `PATH`. The Start menu
opens `spaceport-launcher.exe` instead, which starts it without a console
window.

```sh
spaceport --help              # every command, then how to launch the app
spaceport COMMAND --help      # one command
spaceport --build-info        # the executable's build identity
```

A desktop runs one app instance whenever one answers on its socket: launching
Spaceport again with nothing else asked brings the running app's window forward
and exits. An app that cannot answer, because it hung, was replaced, or runs
another version, leaves the launch to start a second one rather than leaving it
with nothing to show.

`spaceport --help` prints the control overview first: every command, the
shared `--json` and `--window` options, and the exit statuses below. The
options that start the app itself follow it.
`spaceport --build-info` prints the executable's build identity without
starting the GUI, and `spaceport --socket CLIENT_SOCKET` starts it attached
only to that existing daemon, discovering and starting no other. CLIENT_SOCKET
is a session's `herdr-client.sock`: the `herdr.sock` that
`herdr status server` prints beside it is Herdr's own socket, which this app
cannot attach to.

## Options and output

Every command accepts, after its command word:

- `--json`: print one JSON document instead of text, the reply as the control
  protocol defines it (`crates/spaceport-control-protocol/src/protocol` holds each
  family's types; an answer the app sends is bounded to the same 256 KiB as
  every response). Errors become
  `{"error": {"code", "message"}}` on standard output. Two commands are
  streams, and write one JSON object per line instead: `events --follow` gives
  each event its `cursor`, and `rex watch` each changed row the same way, so a
  follower can resume after any of them. `--help` and `skill` print text
  whatever the options say.
- `--window ID`: act in that window (IDs come from `window list`). By default
  a command acts in the window showing the caller's workspace
  (`HERDR_WORKSPACE_ID`, which Herdr sets in every pane). When no window shows
  it, as for a session the app does not show, the command exits 5 rather than
  act on another session's window. Outside Herdr, it acts in the frontmost
  window. A command this process answers from files alone, marked "no app
  needed" below, accepts the ID and ignores it, so it never refuses one. A
  command about the whole app rather than one window — `status`, `window
  list`, `tab list`, `rex list`, `rex agents`, `rex watch`, `rex attention`, `events`, `notes list`, `caffeine`, `font`, `language`,
  `app hide`, and `app quit` — likewise changes nothing window by window, but
  the app still refuses an ID no window has.

Both options follow the command word: `spaceport --json status` is an
unknown option, not `status` asked for JSON.

Every command also names its caller: the pane it runs in, from
`HERDR_PANE_ID` in a Herdr pane, else `HC_TERMINAL_ID` in a Herdr 2 (Core)
terminal, whose value is a terminal address (`t7`, or `box/t7` on a machine
the core added). A core terminal's address names no Herdr pane, so with no
`--pane` given, `chat` and `ui agent-idle` fall through to the Core chat
holding the keyboard, or Herdr's focused pane.

| Exit | Meaning |
| --- | --- |
| 0 | Done |
| 1 | Refused or failed |
| 2 | Invalid arguments, or an address or file that cannot be shown |
| 3 | Spaceport is not running, or the control connection closed without an answer |
| 4 | Nothing yet: no notes, no events, no chat panes, no ports, no log, a key not set, or the wait not met |
| 5 | The window, workspace, tab, host, file, or `run` command name is not there |
| 6 | A dialog is open in the window, or the app is busy |
| 7 | The app did not answer in time |
| 8 | Not available on this platform or in this version of the app |

With `--json`, an error the app returns keeps the app's exact code, such as
`workspace_not_found`, `no_window`, `not_found`, `ambiguous`, `invalid_url`,
`invalid_request`, or `failed`; the exit status stays the coarser category
above. Errors the command line finds itself use the category's name: `usage`,
`not_running`, `not_found`, `busy`, `timeout`, `unsupported`, or `refused`.

An answer this command line cannot read, or a `status` from another control
protocol version, exits 8. A read or write timeout on the control connection
exits 7. A lost answer does not prove a change failed: check the app's state
before you retry a change. Commands never retry on their own.

## Commands

Herdr Core runs unless it is turned off in Settings > General.
The saved setting is `spaceport config set herdr_core_enabled false` (or `true`).
Restart Spaceport to apply either an enable or disable change.
`config reload` keeps the current app session's Core mode unchanged.
While disabled, Core-only commands return exit 8 (`Unsupported`) with an explanation.
Saved Core tabs stay stored but do not appear in `tab list`.
Changing this preference never stops Core or its terminals.

### App and windows

| Command | What it does |
| --- | --- |
| `status` | Whether the app runs, its version and control protocol, windows and hosts, plus the observed Core machine catalog's state, epoch and count |
| `app focus\|hide\|quit` | Bring the app forward, hide it, or quit it (Herdr keeps running) |
| `window [list]` | Windows with their IDs, size, selected legacy workspace or exact Core presentation group, and hosts; stale Core group data is marked |
| `window new` | Another window on the exact Core group or legacy launch target of the window selected by `--window`, the caller's host, or the frontmost/default target |
| `window focus ID` | Bring a window forward |
| `window fullscreen [on\|off\|toggle]` | `show` and `hide` work as `on` and `off` |
| `window size [WIDTHxHEIGHT]` | Print or set the window's size, WIDTH 200-16384 and HEIGHT 150-16384; windows cannot be moved |
| `window detach\|reconnect` | Detach from, or reconnect to, the selected host; reconnecting one the user disabled exits 1 saying it is disabled |
| `ui sidebar\|statusbar [on\|off\|toggle]` | For this window and session; `status-bar` is the same verb, and `show`/`hide` are `on`/`off` |
| `ui font-size +\|-\|reset\|POINTS` | The terminal font size for this session; POINTS is 8-48, and `larger`/`smaller` are `+`/`-` |
| `ui workspaces [on\|off\|toggle]` | Expand or collapse the workspace list for this window and session. The Devices layout returns exit 8. |
| `ui panel workspaces\|overview` | Show an activity bar section: Workspaces with the sidebar expanded, or Overview of what needs you on every host. Exits 8 when the activity bar is off (`[sidebar] activity_bar = false`) |
| `ui agent-idle [--pane ID]` | Read this app’s idle estimate for a pane in the targeted workspace. Defaults to the caller’s pane, then the focused pane. JSON includes seconds and a lower-bound flag. Exits 5 when no agent is listed in that pane, and 4 when the app has no usable age. |
| `workspace move up\|down` | Move the selected workspace one row up or down its sidebar list, as dragging its row does, carrying a worktree group with it. Herdr's CLI has no reorder: the daemon owns the order and the sidebar follows it, so a row already at that end stays where it is. `run move_workspace_up` asks the same. With Rex showing it exits 8: Rex lists its own workspaces and this app has verified no request that reorders them |
| `run check-for-updates` | Open Sparkle’s native update check in an installed signed macOS build, preview or production; development, worktree and other-platform builds refuse it |
| `run COMMAND` | Any app command by its `[keybindings]` name, as the palette runs it; an unknown name exits 5. A command that needs the daemon and reaches none exits 1 with the reason, such as no connected host, no focused target for that command in the snapshot, a window still activating a terminal, or an outgoing queue that would not take the request. With Rex showing, `new_workspace` exits 1 with the reason when the device is stale, when a request is already in flight, or when the window's setup pool is full, and answers a dispatched request with what was asked for rather than a workspace that exists. Any other workspace, tab or pane action Rex cannot run exits 8 with the sentence a person would read, which names the command and the need this app has not met; `next_pane`, `previous_pane` and the four `focus_*` directions step the selected pane here and answer that they ran |
| `commands` | The names `run` accepts (no app needed) |

When a Core presentation group is selected, `window list` reports its exact
hub, document, group and optional machine identity. It marks the group stale
when it is unavailable in a fresh observation of the matching hub. The host
rows still describe the legacy host catalog. `window new` joins the
selected Core hub and group when its current observation still confirms that
exact target. It refuses a stale selection before asking for a new window.
Legacy windows keep their existing launch target.

### The app's own tabs

| Command | What it does |
| --- | --- |
| `tab [list]` | Current Devices and Core terminal tabs with IDs; retired page and specialized tabs are omitted |
| `tab focus\|close ID` | |
| `devices [open]` | The Devices overview |

### Worktrees and agents

| Command | What it does |
| --- | --- |
| `notes [list]` | Every worktree note |
| `notes get\|clear`, `notes set TEXT...` | The note on your checkout (its repository and branch): one line of at most 500 characters, refused over 16 KiB. `list` and `get` exit 4 when there is none |
| `worktree [status]`, `worktree mute\|unmute` | Whether your worktree's notifications are muted; silence them or let them through again |
| `chat [status]`, `chat list` | The `sheprd-acp` chat panes of the window's host, this machine or an SSH host: agent, status, model, context window use, and whether the chat view or the terminal shows |
| `chat show\|hide\|toggle [--pane ID]` | Show the native chat view over your pane (or ID, else the focused one), or its terminal |
| `chat new AGENT [--pane ID]` | Open a tab running a `sheprd-acp` chat with a built-in agent (`claude`, `codex`, `copilot`, `gemini`, `opencode`, `pi`) in the workspace and folder of your pane (or ID). On an SSH host the tab runs that host's `sheprd-acp` (see [Chats on SSH hosts](#chats-on-ssh-hosts)). With no Herdr pane to go by, as when called from a Herdr 2 pane, a Herdr 2 tab in the active group splits its pane in use with the chat instead (see [Chats in Herdr 2 panes](rich-chat.md#chats-in-herdr-2-panes)); its pane id in `chat` is `core:` and the terminal's. Waits up to 30 seconds for Herdr or Herdr 2 to create the tab and pane, then prints the pane id and window (see [Chat creation](#chat-creation)). Exits 8 when `sheprd-acp` is missing here or the agent is not installed on it (`sheprd-acp agents` lists those that are), 1 when the host cannot be reached, and 7 or 1 when the outcome is unknown |
| `chat stop\|resume\|clear-queue [--pane ID]` | Act on a chat the window can show (see [A chat's turn and queue](#a-chats-turn-and-queue)): `stop` ends the running turn and holds its queued prompts, `resume` sends the oldest held prompt once the agent is free, and `clear-queue` drops every queued prompt. Each sends the program's own command; a program too old for one refuses it, and no command here stands in for `Cancel`. Exits 5 when the pane runs no chat the window can show |

### Hosts

A focus asked for on a connected host the window is not showing, such as
`herdr --machine Homelab agent focus NAME`, switches the window to that host
when it moves the host to another tab. The daemon reports nothing when the
target is already its focused tab, or when the focus only moves between panes
of one tab, so a script that must end up on the host runs `spaceport host select`
as well. A focus waits until you stop typing or composing, so keys meant for
one host do not reach another, and choosing a host yourself in the meantime
cancels it. It leaves the host restored at the next launch as it was.
It does not take the window while a dialog is open, or from another window
already showing the host. A tab or workspace opening on a background host does
not take it either.

| Command | What it does |
| --- | --- |
| `host [list]`, `host select ID` | The window's hosts, with their tags; show another one |
| `host mute\|unmute [HOST]` | Silence a host's notifications as a whole, or let them through again, by ID or label; absent, your host. Works while it is offline |
| `host tag ID [TAG...]` | Replace the local tags that group a host in the sidebar; with no tags, clear them. At most 8 tags of 24 characters each, as the sidebar keeps them. More than that exits 2 and saves nothing, rather than keep fewer tags or cut their ends |
| `host load` | Each host's CPU and memory load, as its sidebar row shows it, from the sample the app already takes. Memory is a percentage, except on macOS, which reports pressure (`normal`, `warn`, `critical`). A host that has not reported says nothing rather than zero |
| `ports [list]` | Ports your workspace listens on, and forwards |
| `ports forward\|unforward PORT` | Forward a port of the SSH host to this machine |
| `ports open PORT` | Open `localhost:PORT` with the system handler; forwards a remote port before opening. Waits up to 20 seconds for a tunnel or forward before reporting the open result. A connection still pending at the deadline exits 7. A connection that ended or no longer belongs to this port exits 1 |
| `processes [--pane ID]` | The processes under a pane, with CPU and memory (no app needed). It asks the `herdr` CLI, which picks the daemon from this process's environment, so a pane of another session needs `HERDR_SESSION` or a run from inside that pane; a failed query exits 1 naming the daemon it asked and Herdr's own reason |

### Briefing

Briefing reads the sessions a host's daemon lists and what each one asks of you.
Its own commands never start or write a terminal, and `status` marks nothing
reviewed: only `mark` moves a review marker, and only to the boundary you were
shown. `briefing open` is the one that touches a terminal at all, and it only
focuses the exact pane the window's own reading names.

| Command | What it does |
| --- | --- |
| `briefing status PANE` | What this window's Briefing reading says about the session listed for that Herdr pane of the host the window shows: its label, how long ago the reading was taken, how many kept changes arrived after your review marker, and which stretches of the interval are unknown. It carries no prompt, terminal cell, path or draft. Reading it keeps no record and marks nothing reviewed |
| `briefing open PANE` | Open the terminal of the session listed for that same Herdr pane, by focusing that same pane. The host and daemon boot come from the window's reading, so the pane is the whole target. Nothing is spawned, no second terminal or session is created, and no input is sent |
| `briefing mark PANE --through BOUNDARY` | Mark that session reviewed through the boundary a status answer printed, so exactly what that answer counted is read. It sends nothing, focuses nothing and opens no dialog |

`briefing status` and `briefing open` answer for the reading the window already
holds, so neither asks a daemon, and a pane id names a session only inside one
daemon boot on one host, so the window's own reading supplies the host and the
boot. `briefing status` exits 8 (`unsupported`) while Briefing is off
(`spaceport config set agent_entry briefing` turns it on), 5 (`not_found`) when
the window has not read the host it shows yet or its reading lists no such
session, and 1 (`ambiguous`) when the reading lists the pane twice, because two
readings of one session identify no single one of them. `--json` answers with
the pane it asked about, the boundary it was read as of (`through`), and those
four facts: `label`, `unread`, `age_ms` (null when the clock reads earlier than
the reading itself) and `gaps`.

`briefing mark` takes two things and needs both: the pane, and the `through` a
status answer printed. The boundary is a position in the window's own record,
not a time and not a count, so a change that arrives after the answer you read
stays unread, and marking the same boundary twice moves nothing (it answers
`unchanged`). A boundary is `RECORD:POSITION` text handed back exactly as it was
printed. One from another window, another connection or an earlier run of
Spaceport names no place in the record this window keeps, and one later than
anything the window observed names a fact nobody has seen; both exit 1
(`invalid_request`) and move nothing, so ask for a fresh `status` rather than
adjusting the text. The other refusals are `status`'s: 8 `unsupported` while
Briefing is off, 5 `not_found` for a pane or reading the window has not read,
and 1 `ambiguous` for a pane the reading lists twice. `--json` answers with the
pane, the boundary it reached, and `outcome`: `advanced`, `after_gap` (part of
the interval it now covers was never observed) or `unchanged`.

`briefing open` sends no focus request at all when it refuses: exits 5
(`not_found`) when the window has not read the host it shows yet, when it shows
no live reading of that host to check the row against, when its reading lists no
such session, or when the session is no longer where that reading named it (the
daemon may have restarted, so ask again once it has read the new one); and 1
(`ambiguous`) when the reading lists the pane twice. A window with no connected
host for that pane exits 1 (`failed`) saying so. The reply says what was asked,
and the window follows the snapshot that answers; `--json` answers with the
`pane_id` it asked its host to focus. There is no `send`: this command never
types into the terminal it opens.

### Observed sessions

`observe` reads the sessions this app has already read from its hosts and
answers from that reading: it connects nothing, focuses nothing, types nothing
and changes nothing. It says which sessions exist and what their daemons report
about them, never what their terminals contain: for that, `herdr pane read`
still owns the scrollback.

To point an installed agent at this roster and at the chat refusals it must
honour, paste [the manager-agent brief](manager-agent-brief.md) to it.

A session is a pane of a connected host. Each row answers with an opaque
`target`, the window it came from, the host and its label, the daemon boot and
snapshot revision it was read as of, the pane, the workspace and tab labels the
snapshot lists for it, the agent the daemon reports in that pane as the sidebar
names it, and that agent's status in the daemon's own words: `idle`, `working`,
`blocked`, `done` or `unknown`. It carries no prompt, terminal cell, path or
draft.

| Command | What it does |
| --- | --- |
| `observe sessions [--status STATUS] [--limit N] [--offset N]` | One page of the sessions every open window's hosts list, ordered by window, then host, then the snapshot's own pane order. `--status` keeps only rows the daemon reported that status for, so `--status blocked` is the agents waiting on a person. A page holds at most 64 rows; `--json` answers with `sessions`, `total`, `next` and `coverage` |
| `observe show TARGET` | The one session a target from that page names |

`coverage` is one row per host the app looked at, whether or not it offered a
session: its `window`, its `host` (null when the window showed no Herdr 1 host),
how many of its sessions the filter kept, and `unread` saying why it offered
none: `disabled` for a host you turned off, `no_snapshot` for one the app has
not read yet, and `no_host` for a window showing no Herdr 1 host at all, such
as one holding only the app's own Core group. A short page therefore never reads
as "nothing is running"; a host the app could not read is named as such, on the
page and in the text output.

A target is this app run's own word for one row, sixteen hexadecimal characters
digested from the window, the host, the daemon boot and the pane. Nothing else
resolves it, so a target from an earlier run of Spaceport, from another window,
or from before that host's daemon restarted names no session: `observe show`
exits 5 (`not_found`) and says to ask for a page again. A page of no rows, an
offset past one million, and text that is not a target are refused as
`invalid_request` (exit 1), and two rows that share one target as `ambiguous`
(exit 1); none of them walks a window to answer. The command line refuses the
first two as bad arguments (exit 2) before it sends anything. A page that
matches nothing is still an answer (`total` 0) rather than an error, and
`--window ID` narrows the walk to that one window.

### Debugging agent groups

Run `spaceport observe agents --json` when a row changes groups unexpectedly.
Use `--status done` to isolate completions. The command reads each window's
Agents panel in order, before folds and custom row formatting hide rows.
Use `--window ID` to narrow it. The same page limits apply. Follow `next` with `--offset N`.
Each page reads fresh state, so rows can move between reads.

Compare `status` and `sequence` from Herdr with the priority group in `section`.
The command reports that group even when the panel hides headings.
Each row includes the window, snapshot revision and opaque session target.
The output omits host names, pane IDs, titles and terminal content.
To identify a row locally, use `spaceport observe show TARGET`. That
separate command includes session labels. Keep those out of shared diagnostics.

- `change.observed_ms` dates the first sighting or last status or sequence change.
  `change.previous` holds the preceding status and sequence for the same agent.
  A null previous report means this run has no earlier report for that agent.
  If `across_gap` is true, Spaceport missed part of the interval.
  A null `change` means the tracker lacks evidence.
- `agents-done` reflects Herdr's report. An idle-to-done change with the same
  sequence does not establish that the agent did more work.
- Desktop groups idle rows by the time Spaceport has observed them idle.
  The first hour uses `agents-recent`, then `agents-hours` until five hours,
  then `agents-long-idle`. The configured Quiet threshold takes precedence.
  Only missing or invalid times fall back to `agents-idle`.
  Subtract `idle.first_observed_ms` from `confirmed_ms` for the observed duration.
  If `idle.onset_observed` is false, this gives a lower bound, even in the first hour.
  The sidebar marks that estimate with `≥`. The `ui agent-idle` command returns `lower_bound: true`.
  Discard negative durations. Offline rows freeze at their last snapshot.
  `change.idle_restored` marks timing recovered from matching history.

All timestamps use Unix milliseconds. Spaceport keeps one previous report
per tracked agent in memory. This command writes no log.

### Comparing agent reports with Herdr

In a fresh Herdr 1 pane on macOS or Linux, launch a program with
`spaceport osc7501 -- codex` or `spaceport osc7501 -- claude`.
Use the Spaceport executable on the machine running the program.
The launcher gives the program a private terminal and forwards input, output and size changes.
It answers the [OSC 7501 capability query](https://www.superlogical.com/rex/docs/build/program-status) with a fixed reply.
It cannot attach to programs already running.

Compare `osc7501.state` with Herdr's `status` in `spaceport observe agents --json`.
Herdr still controls the sidebar. The launcher can obscure foreground process detection for programs without hooks.
If Herdr lists no agent, run `spaceport osc7501 --pane ID --json` in another pane on the same daemon.
Use the original pane's `HERDR_PANE_ID`. The lookup uses `HERDR_SOCKET_PATH` and needs no GUI.

The launcher publishes only `state`, `kind`, `progress`, `observed_ms` and the previous distinct state
in the temporary `spaceport_osc7501` pane token. Other clients of that daemon can read it.
The timestamp comes from the program's host. Repeated identical reports keep the same timestamp.
The most urgent record wins, including children. Rapid changes can coalesce.
Spaceport does not send program messages, titles or record IDs as metadata.
Closing the launcher clears its token. After an abrupt stop, the token expires within 45 seconds.
A null report means no usable evidence. A program can report any state.

To decode a byte stream locally, pipe it into `spaceport osc7501 --json`.
This writes one JSON line per change and `null` when the last record clears.
It sends no replies and contacts no daemon. These commands run outside the window control socket.

### Peers

`share` lists the Spaceport instances sharing this machine, read-only and by
counts alone: each one's sessions, its agents, and those agents by the status
its daemon reported. It carries no session name, pane, path, command or
terminal cell, and it changes nothing, focuses nothing and types nothing.

A record is a signed presence claim; a file that is not one record, a record
whose signature does not match its own bytes, and one whose window has passed
are counted and left out, so nothing a peer wrote can stand in the list
without proving it wrote it. Silence at expiry is revocation: a record stands
for at most 120 seconds, and the answer says how many had lapsed. Nothing here
opens a socket or starts a process: `share list` reads one directory under
this instance's state (`~/.local/state/spaceport/share`) and needs no running
app.

Sharing is off until the flag is set, and while it is off nothing is read or
written: `spaceport config set share_enabled true`. While sharing is on, the
running Spaceport app leaves its signed record in that directory and renews it
before its 90-second window lapses, so two instances on one machine list each
other. Only one app publishes for a state directory at a time: a second
window running beside the first waits on a lock and takes the record over when
the first quits. Turning sharing off or quitting withdraws the record and
leaves every peer's next list; a record left by an instance that did not
withdraw lapses at the end of its window.

Another machine is reached only by an explicit peer ticket: the JSON address of
its constellation endpoint, naming the endpoint id and the addresses this
instance dials. Add one with `spaceport share peer add TICKET`, stored in the
`share_peers` list in `spaceport/config.local.toml`. There is no discovery
service, no relay lookup and no control socket on that route: a peer exchanges
signed presence records only, and a ticket with no address is refused because
it cannot be dialled. The running app binds its own endpoint while sharing is
on, publishes its record to configured peers, and lists their claims; a peer it
cannot reach is counted as unreachable rather than shown as absent. The
Settings Sharing page draws that same snapshot.

| Command | What it does |
| --- | --- |
| `share list` | Every instance sharing the directory, by its counts: sessions, agents, and those agents by status. Read-only and marked so (no app needed). `--json` answers with `sharing`, `read_only`, `directory`, `peers` (each `instance`, `sessions` and `agents` by status), `refused`, `expired` and `skipped`. Exits 4 with no peer left there and with sharing off, and 1 when the directory cannot be read |
| `share peer list` | The explicit peer tickets in `share_peers`, each with its shortened endpoint id and addresses. Answered from this process's settings file (no app needed). `--json` answers with `peers`, each a `ticket` and its endpoint `id`. Exits 4 when none is configured |
| `share peer add TICKET` | Validate `TICKET` with the constellation transport and add it to `share_peers` in `spaceport/config.local.toml`. A malformed or addressless ticket, or one whose endpoint id is already configured, is refused (exit 1, `invalid_request`) and the file left as it was (no app needed) |
| `share peer remove TICKET` | Remove `TICKET` from `share_peers`, matching its parsed endpoint id when it parses and its exact text otherwise. Exits 4 when it is not configured (no app needed) |

### Rex

On macOS or Linux, turn on **Settings → General → Use Rex** and restart Spaceport.
Open **Devices → Add Device**. If Herdr 2 is also on, choose **Rex**.
Enter the address and choose **Add device**.

- For a direct connection, paste Rex's full Tailscale URL, such as `https://studio.example.ts.net`.
- For the current computer, enter `local`. For a private socket, use `unix:///absolute/path/to/server.sock`.
- For SSH, enter a verified host, alias or `user@host`. A bare hostname always uses SSH.

Use Control-Tab to switch runtimes without losing the target or label.
Spaceport checks only the selected runtime. It never starts or installs Rex.
See the [Linux requirements](../crates/spaceport-rex-client/README.md#connect-to-an-existing-linux-rex-from-macos-or-linux).

Choose a workspace and type in the selected terminal once it connects.
Select another tab or click a split pane to move keyboard focus.
Other clients can type in the same shell. Spaceport fits unowned text grids and leaves server focus alone.
Spaceport keeps up to four recent terminal connections. Only the selected pane accepts keystrokes.
Click an image-only pane to load its graphics. Passive screen exports contain text.
If input fails, select the pane again. If the device goes offline, choose **Reconnect** in the workspace.
Spaceport checks the device identity and restores the selected pane only if its IDs still match.
It never replays keystrokes.

Devices groups hosts under **Herdr 1**, **Herdr 2** and **Rex**. Each row shows its connection method.
**Add Device** stays at the bottom while you scroll. The Herdr 1 selection controls apply only to that group.
Use **Disconnect** to leave the server running. Use **Connect** to return, including after a restart.
Add another Rex host in the same window. Each target keeps its own connection and workspace list.
When another client opens a workspace, tab or split, Spaceport updates that device and keeps your selection.
Choose a Rex workspace, then use **New Workspace** to open a shell on that host.
A Rex workspace runs the commands it can prove. Steps through the sidebar's
workspaces, tabs and agents work as they do on Herdr, and so do the chrome and
the palettes. Pane focus is this window's: `focus_left`, `focus_right`,
`focus_up`, `focus_down`, `next_pane` and `previous_pane` move the selection
inside the tab Rex laid out, by the rectangles Rex reported, and the pane
they land on takes keystrokes as a click does. Rex keeps the layout and the
server's focus, so nothing is asked of it. Every other workspace, tab and
pane action (splitting, renaming, moving, closing, zooming, resizing, and
new tabs) is refused with a sentence saying so, in a flash when a key asks
and as the reason a `run` exits 8 with. `last_pane` is refused too: this
window keeps no pane history for a Rex device. So is anything that belongs to
another backend, such as `detach`, `reconnect` or `new_core_terminal`: a Rex
workspace never falls through to a Herdr host behind it.
For an empty host, select its empty row first. If creation times out, check the list before trying again.
Switching back to Herdr keeps Rex connected. Disconnect all Rex hosts before opening another main window.
Spaceport stores Rex targets separately from Herdr 1. Disabling Rex preserves those records.

`spaceport run new_workspace` asks the window's Rex device for a workspace. It exits 1
with the reason instead of claiming success when the device is stale or unverified,
when another creation is still in flight, or when the window's setup pool is full.
An accepted request names no workspace, because Rex creates it: `rex list` confirms it.
A reply that never arrives is read back from the device, and a read that shows exactly
one workspace the app did not list before is that creation. When the read cannot settle
it, the window warns rather than asking again, so check the list first.

`spaceport rex preset` saves named project workspaces on this machine, in the
private `rex-presets.json` beside the saved device catalog. A preset binds a
saved Rex device by its label or its saved target, an absolute project
directory, an agent, the agent's separate arguments, environment variable
names (never their values), and a single or split pane layout. `add` and
`edit` take the whole record, so an omitted option clears that field; both
check every field before the atomic write, and a refusal leaves the previous
file exactly as it was. `list` prints what is saved. `show NAME` resolves the
binding to the saved device's label and prints each step as supported or not;
it counts agent arguments rather than quoting them. `validate NAME` exits 1
with every reason when this client cannot launch the preset now: a stale or
ambiguous device, an invalid field, a project directory this machine does not
hold as a directory, an agent this machine cannot find on `PATH` or at the
path it names, or a step Rex revision 31 cannot create (a project directory, a
started agent, arguments, environment references or a split layout).
`remove NAME` deletes only that record. Only `launch` needs Spaceport running;
every other preset command reads and writes this machine's file alone, and no
preset is written to the log.

`launch NAME` asks the running app for that preset's one workspace, which is the
one shape Rex revision 31 creates: a single default shell on the saved device
the binding resolves to. Naming `NAME` is the confirmation, as naming a tab is
for `tab close`. The preview decides what is launched: a preset whose preview
marks a step unsupported, or whose binding is stale or ambiguous, is refused
with exit 1 before the app is asked, so nothing smaller than what was saved is
ever started in its place. The request is one `session.create` on
a fresh verified connection, under the same operation ledger as `run
new_workspace` and `rex end`. On Rex 1.0.1 and 1.1.0-preview.4, the app may retry a lost
creation once with the same key. Other builds get one request without a key.
Without a receipt, the app checks the roster and leaves any candidate for review.
A launch while another request is out is refused. The command prints the receipt `rex end` prints.
`created` names the workspace and terminal it made. `partial` names the
workspace that appeared without proof of the request, and `needs_review` says
the request may still be running; neither is a reason to launch again, so
`rex list` comes first. The window shows the same outcome in the words it uses
for New Workspace, and `rex receipt` reports it afterwards.

`spaceport rex devices` reads and changes the saved Rex device catalog in
this machine's private `rex-hosts.json`. Every verb but `propose`, `connect`
and `detach` works without asking the running app. `list`
prints each saved label, its address, whether the device is enabled and whether
it connects by itself, in the order Spaceport opens them. `show DEVICE` adds the
account and server ID the address was verified against and whether the device's
next Connect still has to be confirmed in the app, so the label, the address and
the identity are read apart. A disabled device is listed as `disabled`, and one
that also connects by itself as `automatic on (paused)`: the preference is kept
and does not act until the device is enabled again. `rename DEVICE NAME` writes the label only: the address and the
verified identity stay as they were, so no rename re-verifies anything, and a
name another saved device answers to is refused. `forget DEVICE` removes the
record, its automatic connection and the restore layout a restart would have
opened; the Rex server and the shells running there keep going. `disable
DEVICE` keeps the record and stops Spaceport opening it: the device stays
listed, a launch, a retry and a restart leave it closed until it is enabled
again, its automatic connection is paused rather than turned off, and the
restore layout a restart would have opened leaves with it. `enable DEVICE` opens it to Spaceport again with the
record it had. `automatic DEVICE on|off` saves whether Spaceport connects the
device by itself after a restart, and `move DEVICE up|down` changes one
device's place. `DEVICE` is a
saved label or a saved address; a name that answers to one device's label and
another's address is refused (exit 5) rather than guessed, and so is one the
catalog does not hold. `readdress DEVICE ADDRESS` changes the device's address:
the new address is opened once and must answer as the same Rex server under the
same account, so a different server is refused and the saved record is left as
it was. The label, place and the layout a restart would open follow the device;
its automatic connection does not, because a moved address is a new trust
decision. The move turns that connection off and leaves the record needing one
answer, so the next Connect in the app asks before it dials and `show` reports
it; no command answers that question, and while that answer is pending `automatic
DEVICE on` is refused (exit 1), so the next launch is not the thing that acts on
the move. A question names the move it was drawn from: readdressing the device
again while one is open makes the open one stale, and the app asks again about
the newest move, at the address it names now. The server's shells keep running, and a
running Spaceport applies the address when it next starts rather than changing
a live connection now. A rename whose `NAME` is empty, too long or carries a
control character is refused as bad arguments (exit 2) before any write, and a
name another saved device answers to is refused as a conflict (exit 1). Every
change is one record edit under the catalog's own
lock, and the file is written only after the record validates, so a duplicate
name, an invalid field or an unreadable catalog leaves the previous
configuration exactly as it was. A running Spaceport reads the catalog when it
starts, so a change made here shows up in Devices after a restart; a device
forgotten or disabled here stays connected in a window that already had it
until you disconnect it there or restart. Switching a device off in the app's
own panel ends its connection there, through the same Disconnect path. No device command starts, stops or reconnects
a server, and none stops a shell.

`propose ALIAS --label LABEL --expected-host-id ID --expected-account ACCOUNT`
asks the running app to show its Add Device confirmation for an SSH alias this
Spaceport does not save yet, and needs Spaceport running. The app opens `ALIAS`
itself, verifies it over both SSH channels under the existing host-key policy,
and refuses an address that does not answer as server ID `ID` under account
`ACCOUNT`; the command line never dials. The person sees the verified
destination in the Add Device form and accepts it there or cancels it with
Escape or Close, without retyping it. Nothing is saved unless they accept, and
accepting runs the same verified add path, so a first trust stays in the app.
The answer is one of `pending_confirmation` (the form is still open),
`already_verified` (the catalog already holds this target under this label and
identity, and a disabled or disconnected device stays so), `unavailable` (the
address could not be verified or the catalog could not be read), `conflict`
(another saved device holds the target or label, or the address did not answer
as the expected identity), `cancelled` (the person closed the form) or
`enrolled` (the person accepted and the device was saved). Every outcome exits
0, and `--json` carries `outcome`, `label`, `target`, `host_id`, `account` and
`message` as they stand. A repeated request for the same open proposal focuses
the same form and waits for the same answer; while another dialog is open the
proposal is refused as busy (exit 6). A malformed `ALIAS` or `LABEL` is
refused as `conflict` with `message`, carrying the parsed `target` when the
alias parsed and no unparsed field; conflicts from the catalog name the label
and target. Exits 8 when Rex is disabled. No command answers a first trust, no
connection command is accepted, and no credential is logged.

`connect DEVICE --expected-host-id ID --expected-account ACCOUNT` asks the
running app to open one saved SSH device, and needs Spaceport running. `DEVICE`
is a saved label or its saved address, and must resolve to one saved device
whose record answers as server ID `ID` under account `ACCOUNT`: a name that
answers to two devices or to none is refused as `ambiguous` or `unknown`, and a
record that answers differently as `changed_identity`, with nothing dialled.
Automated return needs the device's prior opt-in (`automatic on`), so a device
without it answers `needs_opt_in`. A disabled device answers `disabled`, one
whose next Connect still waits for a person answers `pending_confirmation`, and
one the person disconnected in this app run answers `manual_disconnect`; none
of them is opened and none of those states changes. A device already connected
and live answers `already_connected` and is left alone, so no second stream,
focus change or replayed key follows, and an attempt lands in the window
drawing the device without taking the keyboard. Otherwise the app runs the same
verified connect a person's Connect row runs, and the answer is `connected`
(the roster is live), `connecting` (the attempt was still opening after 30
seconds), `changed_identity` (the address answered as another server or
account, which needs review) or `unavailable` (the address could not be reached
or the app could not start the attempt). Nothing is saved, enabled or stopped
on the remote. Every outcome exits 0, and `--json` carries `requested`,
`outcome`, `label`, `target`, `host_id`, `account`, the `state` the app
observed afterwards in `rex doctor`'s words (`live`, `connecting`, `stale`,
`denied`, `error`, `disconnected`) and the `failure` that stopped it, when one
did. `rex agents --target TARGET --json` and `rex doctor --device DEVICE` are
the live reads behind that state. Exits 8 when Rex is disabled.

`detach DEVICE --expected-host-id ID --expected-account ACCOUNT` asks the
running app to end one saved device's local connection, and needs Spaceport
running. `DEVICE`, `ID` and `ACCOUNT` must name the connected saved device the
way `connect` does. Pending input is cleared, the device's streams stop and no
automatic retry reopens it in this app run; its remote terminal keeps running,
and its saved record, its automatic preference and its enable flag are left as
they were. The answer is `detached`, `already_detached` (nothing was connected,
and the device still counts as one the person ended), or the `changed_identity`,
`unknown` or `ambiguous` that stopped it before anything was ended. Every
outcome exits 0, and `--json` carries the same fields as `connect`. A manual
disconnect, whether this command's or the person's own Disconnect row, wins
over automation: an automatic retry leaves the device closed until a person
opens it again. A restart is still governed by `automatic`, not by that run.
Exits 8 when Rex is disabled.

`rex list` reads the running app's last Rex observation. It never starts Rex,
joins a session or requests a refresh. Rex is off by default, and a run with
Rex off is the only one that returns `unsupported` (exit 8): a run with Rex on
answers from the catalog it holds even when no device is connected.

`spaceport rex list --json` reports `state` (`disconnected`, `connecting`, `live`, `stale`,
`denied` or `error`), `observed_at` (Unix seconds), `overloaded` and `roster`. The time
and roster may be null. Check for `live` before treating data as current.
`overloaded` is true while a device published more complete rosters than the
window took, past its budget of skipped rosters between two takes: the newest
roster still stands, so this names an intake that is behind and never a stale
cell. The text read says `overloaded` after the observation time when it is
set.
The roster includes sessions, blocks and terminal status records. Detached
blocks have no window or layer ID. Spaceport refuses oversized reports
instead of returning a partial roster.

Connection health and terminal activity are independent. A live monitor can
show a terminal with no reports. Check each block's `status.records` in JSON.
An empty list means **No report** in the sidebar. An unrecognized state
appears as **Unknown**. Neither implies that the terminal is idle.

In the Mac workspace and interactive previews, `rex list --json` also reports `selected`.
It contains the selected pane's `session_id`, `block_id` and connection `state`.
It can be null while the window opens or while a Herdr workspace is visible.
Check for `live` on both the roster and the pane.
When Rex is visible, `window list` reports no selected Herdr host or workspace.
Use `host select ID` to return to a connected Herdr host.

Saved connections and the `--spaces` preview add `read_only`, `window_id`, `panes` and the sampled grid's `columns` and `rows`.
For a saved device, `read_only` turns false when the selected terminal receives its first live frame.
It turns true again while that pane holds a line back until Ctrl-C, and after its stream ends,
which keeps the last screen on view.
After transport loss the desktop retries verified devices independently. Check `rex doctor` for failures and recovery attempts.
If you typed during a connection gap, check the prompt and select the verified pane again before continuing.
With device setup enabled, `devices` lists each saved label, target, transport (`local`, `ssh` or `tailscale`) and connection state, with its session count when known. `tailscale` names the direct HTTPS channel, which never falls back to a local socket or an SSH forward.
The top-level `target` identifies the device that owns the reported roster. The app never reconnects on a list request.
The response excludes terminal contents.

`spaceport rex agents [QUERY] [--state STATE] [--target TARGET]` is the
supervision read: every connected device's agents, the window's own surface
included, so one request covers a Rex fleet rather than one per host. `--json`
reports `{"schema": "rex.fleet.v2", "devices": ...}`, each device with its
`target` (null for the window's own surface), its connection `state`, its last
`observed_at`, its `sessions` and its `agents`. An agent is a terminal whose
creator reports status: `session_id`, `block_id`, the `name` it reports (null
when it names none), the block's `label`, its `session` label, its `state`,
`reported`, `detached`, `updated_at` (Unix seconds of its newest child report,
null when none parses), and its `reports`. Its stable server-scoped ID is the
composite of its device `target`, `session_id` and `block_id`; no separate `id`
field is added, and two hosts that share names and IDs stay apart by `target`.
Each report carries the server's hierarchical `id` (a `/` names a child, so
`build/approve` is `build`'s child), its `kind`, its `state`, its `title`, its
`reason`, its `updated_at`, and, when the server sends them, its `app`, its
`owner` (`name` and `pid`) and its `progress`. Rex reports no task, project or
working directory on revision 31: those stay unknown rather than invented, and
a block's `label` and a report's `title` are what it sends.

The device's connection, the process named by a report, the terminal's
placement and the agent's state are separate answers: a stale device keeps its
last rows, and an owner process never changes an agent's state. A blocked or
error report outranks working, done, idle and unknown; a terminal with no
report is `no report` and unknown is a reported state of its own. Rex composes
a block's state from its reports, so a blocked child arrives beside its idle
parent. Report fields this client does not know are kept under `unknown` as
bounded JSON data, never instructions: at most eight fields, each key at most
64 characters and each value at most 256 serialized bytes, with extra fields
dropped while the known record still decodes. The answer holds no roster and
no terminal contents. It exits 8 only when Rex is off in this run; a run with
Rex on and nothing connected answers the empty fleet.

The text prints the same rows in the same order: a line per device with its
connection state and observation time, then each agent's state,
`session_id/block_id`, its name, label and session, what the terminal says it is
doing when a root report carries it, and how fresh its newest report is. A
report with an `id` of its own follows on an indented line with its state,
kind, title, reason, and, when sent, its app, owner as `name:pid` and progress.
The words are the ones the JSON carries: `blocked` means the agent waits for
you, usually for an approval, `error` is a failure, `done` is finished work,
and `no report` means the terminal reports no status at all. With no device
connected the text says `No Rex device is connected`, and the JSON is still
the empty fleet.

`QUERY` keeps the agents whose host, session, block, name, label, report ID,
kind, title, reason, app, owner, progress or state contains it, and a device
whose target matches keeps all its agents. `--state` keeps one agent state, spelled
`blocked`, `error`, `working`, `done`, `idle`, `unknown` or `no-report` (a
terminal that sent no report); it narrows a query-matched device's agents too
and drops a device left with none. `--target` keeps one saved device by its
exact `target`. Both filters apply to the same read-only answer, so the request
does not change.

`spaceport rex attention [QUERY] [--target TARGET] [--unread] [--history]
[--snoozed]` is the inbox: the events worth finding later, kept in the app's
state directory so a finished, failed or blocked agent is still there after a
restart. The app records one event per report that is `blocked`, `error` or
`done`, with the verified device it happened on, the session and block IDs, the
report's own hierarchical ID, its `kind`, `title` and `reason`, the server's
`observed_at`, and when this app first and last read it. Nothing else is kept:
no transcript, prompt, cell or credential, and no address. `--json` reports
`{"schema": "rex.attention.v1", "now", "unread", "items", "gaps"}`.

A reconnect that reads the same report again names the same event, so it stays
one row and keeps whatever was settled on it. The same agent failing later
carries a later server `updated_at`, so it is a new, unread event even when its
words are identical. Two hosts that share a session, block and report ID stay
two events, because each names its own saved `target`. The inbox keeps 200
events and drops one it has not seen for seven days; over the cap, the oldest
acknowledged events go first.

The inbox also records a `gap` when a verified device's activity could not be
read: a reading whose time jumped past the seven-day retention window since
the last reading that device answered, or a server instance that came back
new with rows all new to the inbox. A same-instance reconnect inside the
window and a clock moved backwards record none. A gap is `{ "target", "from",
"to" }` in Unix seconds: the unreadable span from the last reading the inbox
used (or the newest event it kept for that device) to the reading that found
it. A gap is never an event: it has no ID, cannot be acknowledged or snoozed,
is never counted unread and authorizes nothing. Gaps are kept newest first,
bounded to 32, and dropped with the same seven-day retention as events; they
travel in the file's v1 document as defaulted fields, so an existing file
still loads.

`QUERY` matches a device, session, block, report, kind, title, reason or state,
and `--target` names one saved device. `--unread` lists only what nobody
acknowledged, `--snoozed` adds what a snooze still holds back, and `--history`
lists everything kept, snoozed events included; none of those flags hides a
gap, and `--target` narrows gaps to that device too. A listing names each
event's device, state, `session_id/block_id`, report ID, when the app last saw
it, and whether it is acknowledged or snoozed, and prints a gap on its own
line, never as an event row: `gap 09:12–18:40 (laptop): activity not
recoverable`, with a weekday where an end is not on today's date in the
reader's own time. In the Agents view an unread event's row opens its exact
terminal in one action: clicking the row selects the event's device (its own
surface when the target is empty) and session and block, while acknowledge
and snooze stay separate actions that only settle the event. A gap line sits
above the inbox rows and has no action; a row whose pane is gone says so in
the status bar and sends nothing.

An event names the device, session and block IDs `rex focus` takes, so a
reader jumps to the pane that holds it: `--target` is the event's `target` (an
empty one is the window's own surface). The event is a record of what the app
last read, not proof the pane is there now; a device that is not connected
keeps its rows and its `state` says so, and nothing here recovers the history
of a run the app did not observe.

`spaceport rex acknowledge ID` settles one event as read, and
`spaceport rex snooze ID SECONDS` holds it out of the inbox that long (the app
caps it at 30 days, and zero asks for it back). Both take the ID a listing
printed and answer with the event as it now stands and the unread count.
Neither is authority over the agent: nothing is authorized, resumed or answered
on its behalf, and an event arriving while another is acknowledged stays unread.
A snooze is a deadline rather than a countdown, so a restart keeps it; a reading
earlier than the one it was asked at shows the event again instead of trusting
a clock that moved. Both exit 5 when nothing keeps that ID and 8 when Rex is off.

`spaceport rex doctor [--device DEVICE] [--probe]` explains why a Rex pane is
stale or a device will not connect. It reads the state the running app already
holds, so it never opens a device by itself. `--device` names one device by its
report ID (`d1`), its saved label, or its saved address; without it every saved
device and every connected one is explained. `--probe` adds one bounded read of
the devices that are not connected now: the app opens each in turn, checks the
saved identity, reads one complete roster and closes, all within 25 seconds.
A probe never starts a daemon, joins a session, changes trust or sends input,
and a device that is already connected is not opened again.

The report is one device or the fleet, a verdict, and the next steps:
`healthy` when every device is live and lacks nothing, `degraded` when nothing
failed but a device is not connected, `failed` when at least one device failed
(a mixed fleet is a failure that names the healthy devices too), and `unknown`
when there is nothing to explain. Each device states its `id`, its saved
`label` (null when the saved label is the address itself or reads like one),
its `transport` (`local`, `ssh` or `tailscale`), its `state` and `failure`.

The six failures stay apart: `unreachable` (the transport never reached a
server), `authorization_denied` (the server answered and refused this caller),
`changed_identity` (the saved host, account or login differs, its peer is not
trusted, or the instance changed within a connection), `incompatible_api` (the server cannot serve API 31 or
lacks a required method),
`stale_roster` (the connection ended with an earlier roster standing, so panes
show the last verified state) and `terminal_only` (the roster is live and the
screen or input channel failed, so the pane is what is stale). A device also
reports its `api_revision` and `rex_version` (the newest revision that server
speaks, which may be above the 31 this client uses; the text output marks a
version nobody has checked as `untested`), its `capability_gaps` (`roster`,
`screens`, `input`), the `last_verified` roster time and its `age_seconds`, its `latency_ms` (a probe's
whole opening, absent without one), each channel's `state`, and at most eight
`recovery` records, newest last. `next_steps` are the app's own sentences, and
they name a device by report ID only.

A device whose handshake was refused carries `speaks`: the range of api
revisions that server said it speaks, as `{"low": 0, "high": 30}`. Only those
two numbers are read from the refusal — each at most four digits, and never a
range that runs backwards — so no other word of the server's text reaches the
report; a refusal that named none, or one that is not a revision refusal, has
no `speaks`. The text prints it under the failure as `  speaks  api 0 to 30`,
and the next step says which side to update: a server whose newest revision is
below 31 is the older end, `d1: that Rex server speaks api 0 to 30 and
Spaceport needs 31; update Rex there.`, and one whose oldest is above 31 says
the same of Spaceport. A refusal that named nothing keeps the plain step.

The report shows release numbers like `1.2.0` and previews like `1.1.0-preview.4`.
It replaces other version text with `redacted` in both JSON and plain text.
This keeps paths, account names and build metadata out of shared reports.

Each device also carries `abilities`: one entry for every action, in the same
order for every device, and a `refusal` naming the proof that action lacks
now. `observe` reads the roster, `screens` a pane's screen, `input` typing in
a joined terminal, `resize` fitting its grid, `history` scrolling back in it,
and `create` asking Rex for one session. Each action names its own proof:
`no_roster` when no roster was verified, `stale_roster` when an earlier one
stands and its channel ended, `no_sample` when no fresh pane sample arrived,
and `no_attachment` when the shared input attachment is not live. An action
names the first proof it lacks, so a device with no roster at all refuses
every action with `no_roster`: there is nothing to attach to. A live roster is
never evidence that a key reaches a shell, so a device can report `observe`
and `create` and still refuse `input`, `resize` and `history` until a terminal
is attached. The text prints the offered actions on a `can` line
and the refused ones, each with its reason, on a `refused` line; a device with
nothing to offer has no `can` line. Abilities are read when the report is
made, so a reconnect or a new server instance recomputes them.

Each device also carries `resume`, when the app holds a read of the selected
workspace's saved resume records: what Rex expects to do with each terminal's
program after a server restart. The text puts it under the device as
`resume  web · 1 expected to resume  1 will return as a shell  1 unknown` and
one row per terminal, `claude  b-4f2a  expected to resume  — chosen and
trusted`. The three states are `expected to resume` (a saved record is chosen
and trusted), `will return as a shell` (a record exists and Rex would not
restore it, with the reason in plain words) and `unknown` (no record, or the
read failed, including a server with no `program_resume_records` method). The
same report words the pane details page in the app, so the two cannot
disagree. Resume is a hint Rex may ignore: a restart, a changed rule or a busy
program can still change the outcome, so the report adds one next step,
`resume is a hint — check the panes after a restart`.

`resume` names the selected workspace and each terminal's own label, which is
what a reader asked for, and never the saved `command`, the `reported_command`
or a path: the client keeps the program name, the trust result and the reason
and drops the rest as it parses the reply, so nothing of it reaches the model,
a log, this output or an error. A device the app read no workspace for carries
no `resume` field at all.

Nothing else in a report quotes the device: no address, path, account, host or
instance ID, session label or terminal cell appears, only kinds, counts and
durations. `--json` carries the same report with `"schema": 3`, which changes
only when a field's shape or meaning does; schema 3 adds the optional `resume`
report. Exit 0 answers a healthy or degraded
read (including a single device that is merely disconnected), 1 means at least
one device failed, so a mixed or partial answer is a failure a script must
handle, 4 means there is nothing to explain, 5 means `--device` matched no
saved device, 7 means a probe could not be answered in time, and 8 means Rex
is off. A probe that runs out of its bound answers with what it read.

`spaceport rex watch [--after INSTANCE:REVISION] [--wait SECONDS]` follows
those rows as they change, which is what a supervisor outside the app reads.
The first wake prints every row the app holds, so a reader starts from a fleet
and not from a blank page, and one that resumes prints them again: the cursor
says which fleet its lines continue, and the rows are what a reader diffs
against its own copy. After that, one line names each row that appeared,
changed or went. A row is named by its device before its session and block
IDs, so two hosts that share both stay apart;
`agent`, `agent_gone`, `device`, `device_gone` and `resnapshot` are the five
changes a line reports.

Every line starts with the cursor to resume after it, written
`INSTANCE:REVISION`: the watch run, and the fleet revision it printed. The
`--json` line is `{"schema": "rex.change.v3", "cursor", "change", ...}`; an
agent line carries the row an `agents` answer would, and a device line its
`target` (null for the window's own surface), `state`, `sessions` and
`observed_at`, and, when a diagnosis stopped the device, `failure` — the same
word `rex doctor` reports. `--jsonl` is another spelling of `--json` here.

`--after CURSOR` resumes from a cursor an earlier line carried. A cursor this
watch run cannot continue, because another watch printed it or because this
run never handed that revision out, does not print a difference against rows
the reader cannot have: the stream starts with a `resnapshot` line and then
every row again. Nothing else is dropped. Each wake carries the whole fleet,
so a reader that printed slowly, or was between wakes while the app restarted,
still sees every row that differs.

The app's fleet is not all `rex watch` reads. A saved device the app does not
hold, that the user opted into connecting automatically and whose address is
not waiting for the app's confirmation, is opened by the watch itself, so a
windowless run recovers it on the same curve: a lost connection is waited out
and opened again, and a device that answered before keeps its last roster
while it does. A device whose identity changed, refused this client or cannot
serve API 31 stops on review: its line carries the `failure`, and it is
never opened again in this run. Nothing is replayed, no transport is changed
and no saved record is rewritten. The watch hands a device back the moment the
app holds it, and the app's row is the one printed then. A recovered device is
never attached, typed into or resized.

`--wait` is how long one request waits for a change: up to 600 seconds, 300 by
default. The app answers sooner when the fleet changes, and parks at most
sixteen waiting requests at once, answering the rest `busy` (exit 6). While a
device is recovering, the request parks at most one second at a time, so the
recovered device's rows print as they change. A wake the socket could not
deliver ends the stream; a reader that starts it again with the last cursor it
printed gets a resnapshot and then every row. The stream exits 8 only when Rex
is off in this run, 3 when the app stops, and 7 when a wake does not arrive in
time. A fleet with nothing connected is still a
fleet: a reader with no cursor is answered by the first wake, which carries
the empty device list and its cursor.

`spaceport rex focus SESSION_ID BLOCK_ID` selects a workspace, tab and pane in the target window.
Pass both exact IDs from the same entry in the roster. The command never attaches, sends text or retries.
If two devices share both IDs, name one with `--target TARGET`, using the `target`
the fleet reported; without it the command refuses rather than guess.
For saved connections and `--spaces`, selection stays local. It never changes focus on the server or enables input.
The metadata-only preview refuses focus. If the pane disconnects, choose another live pane explicitly.

`spaceport rex end SESSION_ID [--target TARGET]` asks the app to end one Rex
workspace on its device. It writes `session.destroy` once on a fresh verified
connection; a lost, cut or not-found reply is read back from a fresh roster and
never sent again. If two devices share `SESSION_ID`, name one with `--target
TARGET`; without it the command refuses rather than guess. A named target or
session the app does not hold exits 5. The answer is the in-flight receipt
naming the operation, its effect and target and the session as `subject`;
`rex receipt` reports what became of it. A printed receipt exits 0, and reading
it never contacts a device. A refusal before dispatch exits 1 (failed) or 6
(busy, a dialog is open). The CLI dispatches the named request directly,
without the sidebar dialog: as `spaceport tab close` and `spaceport chat
clear-queue` do, the command names its target and its answer reports the
operation it recorded, while the sidebar's End Workspace… action always asks
first.

`spaceport rex move-tab SESSION_ID WINDOW_ID TO_SESSION_ID [--target TARGET]`
asks the app to move one Rex tab to another workspace on the same device. It
writes `session.transfer_window` once on a fresh verified connection, naming
the workspace the tab is in, the tab's own Rex window ID from that workspace,
and the workspace asked to take it; a lost, cut or not-found reply is read back
from a fresh roster and never sent again, because a second request would move a
tab that has already moved. A tab can only move between workspaces of one
device. Its panes keep their block IDs, the workspace it leaves stays listed
even when it is left empty, and a program running there keeps the workspace ID
it started with. If two devices share those IDs, name one with `--target
TARGET`; without it the command refuses rather than guess. A named target,
workspace, tab or destination the app does not hold exits 5, and a refusal
before dispatch exits 1 (failed) or 6 (busy, a dialog is open). The answer is
the in-flight receipt naming the operation, its effect (`transfer_window`) and
target, with the workspace the tab left as `subject`; `rex receipt` reports
what became of it. Like `rex end`, the command names its target, so it
dispatches without the sidebar's menu.

`spaceport rex receipt` reports what became of the last Rex mutation this app
asked a device for, and the step that follows it. The outcome is one of
`created`, `applied`, `partial`, `rejected`, `refused`, `undispatched`,
`needs_review`, `in_flight` or `none`, and `--json` reports `{"schema": 3,
"outcome": ..., "session_id": ..., "block_id": ..., "subject": ...,
"next": ..., "operation": {"id": ..., "target": ..., "effect": ...}}`.
`operation` names the request the receipt answers, recorded before dispatch: a
run-local ID, the effect it asked for (`create_workspace`, `end_workspace` or
`transfer_window`)
and an opaque fingerprint of the verified target, never the address, account or
label. It is absent when this app run asked for nothing or refused before
recording a request. Only a confirmed creation or a workspace that appeared
without proof of the request carries `session_id`; only a creation carries
`block_id`. An end names the session it targeted as `subject`, and `applied`
means that session left a fresh roster; a move names the workspace the tab left,
and `applied` means a fresh roster lists that tab in the destination workspace
by the same window ID. `partial` names a workspace the app did
not list before the request, which nothing proves came from it, and
`needs_review` says a lost reply may still be running: read `rex list` before
asking again. Every outcome exits 0, because the receipt is what the app
recorded and not a verdict on the caller. It reads the app's own record, so it
never opens a device, and a run that has asked no device answers `none`.

### Settings and services

| Command | What it does |
| --- | --- |
| `config [path]` | The Spaceport settings files, including the private `view.toml` path (no app needed) |
| `config get\|set\|unset KEY [VALUE]` | Read a key's effective value (your override, else the default), or change `spaceport/config.local.toml`, keeping its comments. With `--json`, `get` also reports the source as `local` or `default`; a key neither file sets exits 4, and its `--json` answer has a null `value` and `source`. A value that would not load, or an unknown key, is refused and nothing is written; most changes apply at once; `herdr_core_enabled` requires restart (no app needed) |
| `config check` | Report settings that do not load and unknown keys, and, when the app runs, configured fonts that are not installed; exits 1 if there are any. Without a running app it says the fonts were not checked |
| `config reload` | Reread Spaceport's settings files |
| `theme [list]`, `theme set NAME...` | The app theme, or `light:NAME,dark:NAME` to follow the system appearance. A device's terminal theme is `config set devices.ID.theme NAME`, with the ID from `host list` minus its `ssh:` prefix. `list` needs no app; `set` saves the setting whether or not the app runs |
| `font [list]`, `font set NAME...`, `font reset` | The terminal font of every face, or back to the default. Needs the running app, which knows the installed fonts |
| `language [status]`, `language list`, `language set system\|TAG` | The language set and the locale Spaceport shows, the languages there are, each with its name in itself as Settings > General lists it, or save the `language` setting (a BCP 47 tag; `en-XA` and `en-XB` are pseudo-locales). Only `status` asks the app, and without it reports what it would show |
| `keybinds [list]`, `keybinds check` | This window's shortcuts, and Herdr's custom commands other than a plugin's, each with whether its keys reach this window; `check` says which do not and exits 1 if any |
| `caffeine [status]`, `caffeine on\|off\|toggle [--for 30m]` | Keep the machine awake. `status` reports `off`, `pending`, `on`, or `until_agents_finish` (the status bar cup's agents mode, which no command sets); `--for` takes `90s`, `30m`, or `2h`, from 1 second to 24 hours, and turns it off then |
| `sound [list]`, `sound play [done\|request]`, `bell` | Sounds play at `sound.volume` percent (`config set sound.volume 30`) |
| `integrations [list]` | What Herdr offers the selected host |
| `integrations install-skill` | Install the skill in existing `.claude` and `.agents` directories under your home and save that choice. Skip unmanaged copies with the same name. Exit 1 if neither directory exists or both destinations are skipped (no app needed) |
| `skill` | Print the agent skill `integrations install-skill` installs (no app needed) |
| `logs [--lines N] [--path]` | The app's log, or the path of its file: 100 records by default, at most 5000. Exits 4 when there is no log yet (no app needed) |
| `diagnostics bundle PATH` | A redacted report for a bug, with the newest crash reports (no app needed) |
| `deck preview\|install [--config PATH] [--app PATH] [--window ID]` | The opt-in Stream Deck+ starter profile for Decker (no app needed). `preview` prints the profile and the files it would write and writes nothing; `install` keeps an existing Decker config byte-for-byte as `<config>.spaceport-backup`, writes a one-button profile whose Overview button runs the Spaceport executable at its absolute path with explicit argv (`window focus ID`, then `ui panel overview --window ID`), and records the installed digest in `<config>.spaceport-installed.json`. `--config` defaults to Decker's own path (`~/Library/Application Support/decker/config.toml` on macOS, `$XDG_CONFIG_HOME/decker/config.toml` or `~/.config/decker/config.toml` elsewhere), `--app` to this executable, and `--window` to the active window `spaceport window list --json` reports or the only one. Refuses (exit 1) when a profile is already recorded there, when `--app` is missing or its `ui --help` has no panel command, and when several windows are open and none active |
| `deck uninstall [--config PATH]` | Restore the backup byte-for-byte, or remove the installed config when there was none before, only while the live config still matches the digest install recorded. A config edited or deleted since install is kept as it is, and the conflict is reported (exit 1) with the backup's path. Nothing else changes: Decker, terminals and agents keep running, and no Spaceport setting is touched (no app needed) |

Spaceport does not prompt you to install the skill at startup. After you install it and save that choice, a production release
keeps each installed copy current on its own, so the skill names the
executable that runs. A development or preview build never refreshes it automatically, and
`config set agent_skill.install off` stops even a production release. Only
files carrying the app's managed-skill marker are rewritten or removed: a copy
you deleted is not put back, and a copy you saved under another name stays
yours.

Focus-on-hover between split terminal panes is on by default. Disable it with
`spaceport config set focus_follows_mouse false`.
The change applies live; `config get focus_follows_mouse` reads it back.

Set the idle threshold for the Priority sidebar with `spaceport config set quiet_after 48h`.
Choose `24h` (the default), `48h`, or `7d`. Quiet starts folded.

An unnamed tab shows its number. To show its agent's terminal title instead,
run `spaceport config set tab_labels.agent_title true`.

The sidebar's ambient scene is a setting too:
`spaceport config set sidebar.ambient beacon` picks one, `off` (the default)
paints the plain sidebar, and `config get sidebar.ambient` reads the spelling
in force — the default when nothing is set. `docs/ambient-styles.md` has the
styles and what each draws.

A scene draws its figure and, around it, the edge cues, backlight and readouts
the study was drawn with. To keep the figure alone, run
`spaceport config set sidebar.ambient_ornaments none`; `all` (the default)
draws every part.

### Default shortcuts

`keybinds list` prints each command's shortcuts as this build binds them, and
the catalog in `crates/spaceport-commands` is their one declaration. macOS takes
Cmd; Linux and Windows take Ctrl, Ctrl+Shift for the primary actions and
Ctrl+Alt+Shift for their partners, so plain Ctrl still reaches the terminal
program. A few platform facts decide the rest:

- A shifted digit or punctuation key arrives as the symbol it types, so Linux
  and Windows bind both spellings of each: `ctrl-shift-1` and `ctrl-!`,
  `ctrl-shift-[` and `ctrl-{`.
- Windows reports AltGr as Ctrl+Alt, so no Windows default pairs Ctrl+Alt with
  a letter alone. New window is Ctrl+Shift+N there, zen mode Ctrl+Shift+Z, and
  the status bar Ctrl+Alt+Shift+B. A window closes with Alt+F4 itself.
- Bare F6, F11, Ctrl+PageUp, and Ctrl+PageDown belong to the programs a pane
  runs, so region focus, full screen, and tab cycling carry the app's Ctrl
  prefix: Ctrl+F6 and Ctrl+Shift+F6, Ctrl+Shift+F11, Ctrl+Shift+PageDown, and
  Ctrl+Shift+PageUp.

### Events

`events` prints what happened in the app: windows opening, closing, and
gaining focus; the app's tabs opening and closing; a worktree note changing;
and a host's connection status changing. Each event has a sequence
number; pass back the `INSTANCE:SEQ` cursor a call prints with `--after` to
get only newer events. A cursor from an earlier run of the app gets every
event the new run has kept, so a restart never hides events. `--wait SECONDS`
holds the call until an event arrives or the wait runs out (at most 600), so
a poll can ask for the next event rather than ask again in a loop; an empty
answer then exits 4, as it does without `--wait`.

| Command | What it does |
| --- | --- |
| `wait window\|online\|tab-closed ID [--timeout SECONDS]` | Block until the app has a window, the selected host comes online, or app tab `ID` closes: 60 seconds unless `--timeout` says otherwise, and at most 600. A timeout exits 4 and reports `{"met": false}` with `--json`. A tab `ID` the app never gave out counts as already closed, so that wait is met at once. This includes `wait window` when no app starts in time: while nothing listens at the socket, or a stale socket outlived its app, it looks again rather than report exit 3. A socket it cannot open for another reason, such as a permission denial, is an error and keeps its own exit. `wait online` needs the running app, so it exits 3 at once when none runs, and 5 at once when no window shows the caller's workspace. The host counts as online once the window's connection reports it connected, which a window still awaiting its first snapshot does not |

```sh
spaceport events --follow --kind tab_closed
spaceport wait tab-closed 12 --timeout 600
spaceport wait window            # also waits for the app to start
```

## What stays in the app

Commands never bypass a confirmation. Spaceport no longer offers repository
worktree scripts in the workspace menu or control CLI.

The development build still has an inherited Herdr 1 startup path; removing it
is an open Spaceport task. The Core path may start only a separately installed,
trusted Core when needed. Spaceport packages do not bundle or upgrade Core.
The removed `update` command is rejected before app startup.

Adding an SSH or local network device has no command: the Add Device dialog
runs it.

Herdr 1 scrollback search is not repeated here: `herdr pane read` covers it. Moving a
window and capturing a whole window have no command because the app cannot
do them.

The other way round, a few commands do what no window, menu, or palette entry
does, and exist for a shell: `window size WIDTHxHEIGHT` gives a window an
exact size no drag produces, `bell` rings the bell on demand, `config path`
and `config get` read the settings files rather than a settings page, and
`status`, `events`, and `wait` report or wait on the app itself.

## Links

`spaceport URL`, with a `spaceport://` link as the only argument, hands the
link to the running app, or starts the app and follows it once it is
connected. The development build does not register an OS-wide handler; its
Windows jump-list entries launch the executable with the link directly.
Protocol-activated notification clicks require a handler command pointing
exactly at the running executable and have not been verified on Windows.

| Link | What the app does |
| --- | --- |
| `spaceport://device?id=ID` | Show the device `host list` names `ID` |
| `spaceport://notification?tag=TAG` | Open the pane of a notification this app posted |

A link is untrusted input, checked by the command and again by the app: only
those shapes, each parameter once, bounded lengths, and no control characters.
A link only ever shows something; it never runs a command. A refused link
exits 2, and the app's answer names it `invalid_url`. An unknown device or
notification exits 5, as for commands.
The request is `{"method": "link", "caller", "op": {"url"}}`.

## The protocol

One JSON request line, one JSON response line, then the socket closes. Every
request but `status` is `{"method", "caller", "op"}`, where `caller` carries
the pane, workspace, daemon socket, and window, and `op` is tagged with
`"op"`. `status` carries those caller fields beside `"method": "status"`
instead, with no `op`. It reports the protocol version, currently 58.
Requests and responses are bounded to 256 KiB. A request that waits says for
how long (at most 600 seconds), and the app answers at most a few requests at
a time.

### Chat creation

`chat new` waits up to 30 seconds for the runtime to create the chat's tab.
For Herdr 2, the wait also covers placing the new pane in its tab. Success
replies `created` with `agent`, `window_id`, `tab`, and `pane_id`. The agent
may still be starting, and the chat view attaches once it reports.

The `tab` field names its runtime, because each runtime owns its own tab IDs.
Herdr uses `{"runtime":"herdr","tab_id":"w1:t9"}`. Herdr 2 uses
`{"runtime":"core","tab_id":9,"terminal_id":"t9"}`, with a tab ID that
Spaceport owns. Use each ID only with its own runtime's commands. Pass the
`pane_id` to `chat show --pane ID --window WINDOW_ID`.

If the wait expires, the answer is lost, or the window closes, the reply is
an error saying the outcome is unknown. The chat may exist anyway. Inspect
the window with `spaceport chat` before you retry. Spaceport never sends the
request again on its own. The wait takes one of the bounded waiting slots.

### Windows

On Windows the same lines travel over a named pipe,
`\\.\pipe\spaceport-control-SID`, where `SID` is your Windows user's
security identifier. When `XDG_STATE_HOME` is set, a hash of the state
directory is appended, so a test or side-by-side install gets a pipe of its
own; without it, every shell of yours reaches the same app whatever `HOME` it
has. Pipe names are shared by all users of the machine, so:

- The app creates the pipe owned by you, with a DACL that grants only your
  SID and inherits nothing, so no other user can connect or add an instance.
- It creates it as the first instance and rejects remote clients
  (`PIPE_REJECT_REMOTE_CLIENTS`), so it never joins a pipe someone else made
  and nothing off this machine can reach it. If another user made the name
  first, the app does not listen, and logs why.
- `spaceport COMMAND` opens the pipe at identification level, so the server
  can learn who called but cannot act as you, and checks that the pipe's
  owner is you before it sends anything. A pipe someone else owns is refused
  with exit 1.

A pipe has no receive or send timeout. Reads poll with `PeekNamedPipe`, as
the daemon client does; writes have no deadline, so the app's out buffer
holds a whole answer and the connection bound limits what a stalled caller
can hold.

## Adding a command

Add a command when a feature gives agents or scripts something to ask the
running app for: opening or focusing a view, reading state the app holds,
changing a setting, or waiting for an event. One change carries all of it:

- the request in `spaceport-control-protocol`'s `protocol`;
- its handler in `control/server` and its parsing and output in `control/client`;
- its `--help` text, and tests for each part;
- its entry in this file, and in `skills/spaceport/SKILL.md` when agents
  should reach for it unprompted. Keep that skill's `name`: installed copies
  are found by it.

Every command takes `--json` and `--window`, uses the exit codes above, keeps
requests and responses bounded, and refuses rather than acting in another
session's window. Don't repeat the `herdr` CLI. A destructive or outward
action opens the app's own dialog, and the user confirms there.

A family this process answers from its own files, as `share` and `processes`
do, is the exception: it has no protocol request and no `control/server`
handler, so `--window` is accepted and ignored, the doc marks it "no app
needed", and its tests drive the parsing and the answer directly.

## A chat's turn and queue

Stop ends the running turn and holds the prompts queued behind it, so the
draft in the composer and the queue are both still there. Resume lets the
oldest held prompt go out once the agent is free. Clearing drops every queued
prompt at once, so the held-queue bar asks once more before it clears, naming
how many it would drop; a single prompt's own `×` withdraws that one and is
not an interruption.

None of the three is `Cancel`, which also ends the turn but drops the queue.
The app asks the program for its own stop, resume, or clear and shows the
program's refusal when it is too old to know one, so an old `sheprd-acp` never
ends a stopped chat's queue in its place.

`spaceport chat stop`, `chat resume`, and `chat clear-queue` ask for the same
three things from outside the window (see [Worktrees and agents](#worktrees-and-agents)).
Their reply says what was asked; the program answers later, and `chat status`
shows the queue it holds. A command line naming `chat clear-queue` has
already asked in full, so it clears without a second question.

## Chats on SSH hosts

Native chat views are on by default: turn off **ACP chats** in Settings >
General (`acp_chats = false` under `[features]`) to go without them. While it
is off, chat panes show their terminal and `chat new` exits 8.

Set the reading width with `spaceport config set chat.max_width 1200`, or use
`0` for the full available width. Bounded widths range from 320 to 4000 logical
pixels; the default is 800. Settings > General offers the same width slider and
**Full-width chat** switch.

The inherited SSH chat route remains in this development build, but it does
not prove Spaceport's required Core-owned remote native chat. That route
runs `sheprd-acp connect ID` on the host over the legacy SSH connection;
[G-CHAT](spaceport/plan/gaps.json) records the missing Core adapter contract.
Starting a chat there (`chat new`, or the workspace menu) runs the host's own
`sheprd-acp`, looked for in `~/.herdr/bin`, `~/.cargo/bin`, `~/.local/bin`, and
then the remote `PATH`. Install it on the host with:

```sh
cargo install --locked --git https://github.com/2389-research/spaceport spaceport-acp --bin sheprd-acp --root ~/.herdr
```

The workspace menu offers only the agents whose own ACP command is installed
on the host, as `sheprd-acp agents` lists them; an agent `npx` would have to
download first is left out.

Files dropped on a remote chat are copied to the host first, into private
temporary files under its `${TMPDIR:-/tmp}`, and the copies are attached.

### Existing agent rendering

Set `chat.render_existing = true`, with `features.acp_chats` left on, to
render existing Linux Codex/Claude conversations automatically. The original
terminal input remains interactive in the same pane. `chat status --json`
reports `input_mode` (`chat`, `terminal`, or `read_only`) and `session_id`;
`blocked` status means the running agent needs the user's answer, and
`stopping` means the user ended the turn and the program has not finished
doing so. `chat show/hide/toggle`
still switches the pane presentation, without starting or stopping its agent.
