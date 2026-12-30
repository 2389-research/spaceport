---
name: spaceport
description: "Use Spaceport client commands for native chat, notes, settings, observed agent idle time, and window state inside Herdr. The browser commands have been removed; share a URL or file path for the user to open."
---
<!-- spaceport-managed-skill v1: Spaceport keeps this file up to date in a production build; `spaceport config set agent_skill.install off` stops that. Edit a copy under another name to keep your changes. -->

# Spaceport client commands

The browser command family has been removed. Share a web URL or
file path with the user for their system handler. Native chat supports Markdown,
Mermaid, and the fixed `herdr-ui` control catalog.

## More of Spaceport from the command line

The same executable drives the rest of Spaceport's own features. Each
runtime's own CLI owns its panes. Herdr's `herdr` CLI runs Herdr 1
workspaces, terminal tabs, panes, agents, and scrollback (`herdr pane read`),
and herdr-core's `hc` CLI runs herdr-core (Core) terminals (`hc ls`,
`hc read`, `hc send`). Use those for a pane's runtime, and the commands below
for what only Spaceport shows or keeps.

| To | Run |
| --- | --- |
| Read the idle age Spaceport observed for this pane | `spaceport ui agent-idle --json` |
| Diagnose unexpected Done or Idle groups without session labels | `spaceport observe agents --json` |
| Compare native agent status with Herdr on a fresh diagnostic pane | Launch `spaceport osc7501 -- codex` or `-- claude` there. Read `spaceport osc7501 --pane ID --json` from another pane on that daemon. |
| List the sessions Spaceport has read across every window and connected host, read-only, and name which agents are waiting on a person | `spaceport observe sessions --status blocked --json` |
| Keep a note on this worktree (repository and branch) | `spaceport notes set waiting on CI` |
| Silence this worktree's notifications | `spaceport worktree mute` |
| Silence a whole host's notifications | `spaceport host mute studio` |
| See how busy each host is before starting heavy work there | `spaceport host load` |
| Inspect the optional Rex roster without joining a session. Check for `state` equal to `live` first | `spaceport rex list --json` |
| Supervise the agents of every connected Rex host: state, what each report says it is doing, session and block IDs, process owner and how fresh each report is, with state and host filters | `spaceport rex agents`, then `spaceport rex agents --state blocked --target lab --json` for the blocked agents on one host |
| Follow those agents as they change, one JSON line per changed row, resuming with the cursor a line carried. A saved device the app does not hold that connects by itself is opened and recovered by the watch, and a device line's `failure` names what stopped a device | `spaceport rex watch --json`, then `spaceport rex watch --json --after 1234:7` with the cursor a line printed |
| Find the Rex agents that finished, failed or need a decision, including ones from before this app run | `spaceport rex attention`, and `spaceport rex attention --unread --json` for only what nobody settled |
| Settle one of those events as read, or hold it out of the inbox for a while. Neither acts on the agent | `spaceport rex acknowledge ID`, or `spaceport rex snooze ID SECONDS` |
| Select a local Rex pane in the Mac workspace or interactive preview using both roster IDs | `spaceport rex focus SESSION_ID BLOCK_ID --target TARGET`, naming the host when two share the IDs |
| Move one Rex tab to another workspace on the same device, keeping its panes and their block IDs | `spaceport rex move-tab SESSION_ID WINDOW_ID TO_SESSION_ID --target TARGET`, and `spaceport rex receipt --json` for the outcome |
| End one Rex workspace on its device and read the tracked receipt | `spaceport rex end SESSION_ID --target TARGET`, and `spaceport rex receipt --json` for the last outcome |
| Launch the one workspace a saved Rex project preset describes, on the device its binding names. It needs the running app, and a preset asking for more than one default shell is refused before anything is sent | `spaceport rex preset launch NAME`, then `spaceport rex receipt --json` for the outcome |
| Explain a stale Rex pane or a device that will not connect, without joining a session or changing trust | `spaceport rex doctor --json`, and `spaceport rex doctor --probe` for one bounded read of a device that is not connected |
| Confirm which Rex devices this machine has saved, without starting Spaceport | `spaceport rex devices --json`, and `spaceport rex devices show DEVICE --json` for one device's address and the identity it was verified against |
| Change a saved Rex device's address, verified against the same server first | `spaceport rex devices readdress DEVICE ADDRESS` |
| Ask the running app to show its Add Device confirmation for an SSH alias you already know the expected server and account of, and learn what the person did there | `spaceport rex devices propose ALIAS --label LABEL --expected-host-id ID --expected-account ACCOUNT`, then `spaceport rex devices propose ALIAS --label LABEL --expected-host-id ID --expected-account ACCOUNT --json` for the outcome |
| Ask the running app to open a saved Rex device it is already opted into connecting by itself, or end one saved device's local connection without stopping its remote terminal, and learn what the app requested and observed | `spaceport rex devices connect DEVICE --expected-host-id ID --expected-account ACCOUNT --json` and `spaceport rex devices detach DEVICE --expected-host-id ID --expected-account ACCOUNT --json` |
| Collapse or expand the sidebar’s workspace list | `spaceport ui workspaces off` or `spaceport ui workspaces on` |
| Move a workspace one row up or down its sidebar list, as dragging its row does | `spaceport workspace move up` or `spaceport workspace move down` |
| Open a dev server in your system browser, forwarding a remote port to this machine first | `spaceport ports open 3000`. It waits up to 20 seconds for the tunnel or forward before it answers |
| See the processes under a pane, with CPU and memory | `spaceport processes` |
| Start a chat with another agent in a new tab, shown as a native chat view | `spaceport chat new claude`, then `spaceport chat` for its status |
| Render existing Linux Codex/Claude conversations in their current panes | `spaceport config set chat.render_existing true` (needs `features.acp_chats`, on by default); `chat status --json` reports the session and input mode |
| List or focus the app's windows and its own tabs | `spaceport window`, `spaceport tab`, `spaceport tab focus ID` |
| Block until something happens in the app | `spaceport wait tab-closed ID --timeout 600`, `spaceport events --wait 30` for the next event, `spaceport events --follow` for a stream. A wait that runs out exits 4, and `wait window` keeps looking while the app starts |
| Read or change a Spaceport setting | `spaceport config get KEY`, `spaceport config set KEY VALUE` |
| Keep the machine awake during a long job | `spaceport caffeine on --for 2h` |
| Check for a Spaceport update (installed signed macOS build only) | `spaceport run check-for-updates` |
| Check whether the app runs, and which windows and hosts it has | `spaceport status` |

Add `--json` after the command word for machine-readable output; errors then
come back as `{"error": {"code", "message"}}`. `spaceport events --follow`
writes one JSON object per line instead of one document. A command acts in
the window that shows your workspace; it exits 5 rather than act in another
session's window.

Exit statuses: 0 done, 1 refused or failed, 2 invalid arguments, 3 Spaceport
is not running or the control connection closed without an answer, 4 nothing
yet, 5 not found, 6 busy, 7 timed out, 8 unavailable on this platform or in
this version of the app, which is also what an answer this command line cannot
read exits. `spaceport COMMAND --help` spells each one out, and `docs/cli.md`
has the full table and what is safe to retry.

Run `spaceport --help` to list every command, and `spaceport COMMAND --help`
for one.
