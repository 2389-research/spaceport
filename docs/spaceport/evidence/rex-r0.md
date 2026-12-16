# R0 · Rex 1.0.1 on macOS arm64 and Linux amd64 · 2026-12-13

**A Mac integration build ran a Rex shell and Vim inside Spaceport.** Release qualification remains blocked.
The SSH sidebar preview stays read-only. Full rendering, recovery under load and distribution terms remain open.
No Spaceport acceptance leg ran. Keep [R1](https://github.com/2389-research/spaceport/issues/548) blocked.
[Contract](../docs/09-rex-contract.md) · [R0 issue](https://github.com/2389-research/spaceport/issues/547) · [Sanitized capture](rex-revision-31.json)

## What ran

Spaceport baseline `dafe6084d75d5732bb5e0f40b7242a117449da42`. macOS 27.2.1 arm64. Stable Rex.app 1.0.0 build 2275.
Both the bundled CLI and the running fixture reported 1.0.1, commit `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`.
The binary SHA-256 was `da5c8d4e3fc4ffbe9c0443091fef9e31491ce49dd599da741f3f8d685aa9b2a9`.
The server reported revision 31. Its schema defines an omitted minimum as zero. Only revision 31 ran.

From `docs/spaceport`, use the installed binary, Cargo, jq and ripgrep on macOS.

```sh
bash tools/probe-rex-macos.sh '/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex'
```

The [probe](../tools/probe-rex-macos.sh) explicitly starts two successive test instances on one private Unix socket.
It isolates HOME, config and state, denies IP networking, disables restore and file service, and waits for its own children.
Only the fixture driver sends Enter to its own synthetic shell. The observer sends no keys.
Keep the printed directory private. Inspect only the [filtered](../tools/rex-fixture.jq) fixture for inclusion.
It removes schema prose, examples and process owners, substitutes fixture IDs and excludes credentials, tickets and terminal output.
The events come from the CLI's JSON output. They do not establish native frame encoding.

| Probe | Observed result |
| --- | --- |
| Missing explicit socket, autostart disabled | Exit 4. No socket appeared. |
| `whoami --json`, `server.status`, `server.whoami`, `server.version` | Host, server instance and user matched across local probes. A host ID alone cannot distinguish restarts. |
| `api list --json`, `api describe` | 82 top-level methods with this configuration. Saved selected shapes for version, observation, status and ticket issuance. |
| `events --all --json`, OSC 7501 and OSC 133 A | Idle root and blocked child coexisted. Done replaced blocked without retaining permission. The prompt removed working and blocked siblings. |
| `do --all --fail-fast` with fixed Lua | One then two sessions showed zero attached clients. No join event appeared during those reads. The second terminal had no reports. Lua encoded its empty records array as an object, which fails the method schema. |
| `api call -s` as a positive control | The observer saw joins and departures. Session membership included the caller. A top-level session ID also requests attachment. Do not use that path for passive monitoring. |
| Interrupt observer | Exit 130. The fixture still served the same status. The view matched before and after the controlled status change. Server cleanup removed its socket. |

## Native control

The installed server advertises `http.llms_txt_path` through `rex api list --json`.
On the disposable Mac socket, `GET /llms.txt` returned its revision 31 client guide.
The captured guide's SHA-256 was `302a656f758fb96ed3cd2a15cac3a8d48acfb4c2a5f596eb4a5e89d77d0c9e49`.
The sections on control, events and data document how to write a client. Keep raw captures private.

The Rust reader negotiates `rex.control.v1` at `/api/control` and requires revision 31.
It checks the server, local peer and listener against the fixture identity before requesting `session.attach_all`.
The request uses scope `all`. It never joins a session. The Mac probe checked both watcher PIDs against join events.
Both readers rejected twelve invalid identities and the previous instance's identity after restart.

The reader correlates one request at a time. It caps incoming messages and the aggregate event queue at 1 MiB each.
The queue also stops at 256 events. A gap, duplicate sequence or explicit `event_dropped` ends observation.
Each reply carries the last event sequence queued when Rex began the request.
The reader gathers status for every terminal. A final catalog read lets it drain events through that response's sequence.
It applies later changes once per target using each status reply's own sequence.
An event may repeat a change already visible in the reply. Replacement by record ID makes that harmless.
The test for events preceding a reply uses captured status payloads with constructed envelope order.
The live run exercised the stream without forcing a particular network delivery order.

The first window transfer exposed a race between `session.view` and `session.list_blocks`.
The reader now checks the revision again before binding layers. It discards an inconsistent pass and allows three passes total.
It ignores late view notices at or below the observed revision. It periodically refreshes even during unrelated activity.
The native watch saw the brief error between working and blocked. The Lua watch skipped it.
Both followed the transferred, detached, split and floating terminals. Both marked their old observations stale on disconnect.
Twenty full Mac runs passed in five groups of four independent fixtures. The native reader caught the brief error each time.
The synchronous fixture has no application worker, background cancellation guarantee or durable reconnection state.

## Terminal stream

Append `--terminal` to the Mac command. This mode runs a separate test against one synthetic terminal.
It requires a working report from that terminal before attaching. The test checks the exact session and block.
It attaches explicitly, requests one ticket and negotiates `rex.data.terminal.v1` on `/api/data`.
The ticket and reconnect tokens stay in memory. No terminal output enters the repository.

The server guide describes a Ghostty snapshot followed by program output and Rex control messages.
The Mac fixture returned a binary welcome with a nonzero nonce and a `GHOSTSNP` version 1 snapshot.
The optional decoder checked CRC32C on each record. It consumed the initial stream one byte at a time.
It held the frame until FINISH and a matching resize on that channel.
It translated the rows into printable text and numeric style changes for Spaceport's existing emulator.
No Ghostty runtime or Rex code ships with this test.

The test checked all 96 numbered history lines in order, bold red text and a double-width character.
The cursor started at the bottom left. Application cursor keys and bracketed paste were active.
While the program waited, the test separately drew Rex's untrimmed VT export into a second emulator.
The export used indexed red. Trimming lost the last blank row in a separate trial.
Neither export provides a live handoff. Only the binary stream fed the first emulator.

A private pipe released the program. It disabled both modes and printed a second marker.
The frame preserved history and moved the cursor 15 columns. Both mode flags cleared.
The program asked for the cursor position before and after that output using CSI 6 n.
Rex answered with columns 1 and 16 on the bottom row. Spaceport sent no terminal replies.
An independent passive connection observed working before release. Its completion event followed the status reply's sequence.
The next status reply covered that event and matched the projected record. The attached test client remained the sole session member.

The test dropped its data socket and left the control connection open.
The program printed a suffix and returned to working while disconnected. The observer verified the transition.
RESUME used the last token and the exact byte count since WELCOME, including control sequences.
The next WELCOME rotated the token and retained the nonce. The emulator showed the suffix once.
An earlier trial stopped counting at the visible marker. Rex refused the short count with reason 3.
The fixture now ends each batch with an explicit style reset after the last report.
This gives the test a known boundary. A busy program need not provide one.
After detach, the session still reported working and had zero members.
All 20 consecutive runs with explicit resume passed on fresh Mac fixtures.
The test never sent input, resized the block or took ownership.

**Limits.** The [snapshot format](https://lib.ghostty.org/vt/guide-snapshots.html) can change.
The decoder follows the [published v1 fields](https://github.com/ghostty-org/ghostty/tree/main/src/terminal/snapshot).
It caps text at 4 MiB, records at 4,096 and restored primary history at 10,000 rows.
For longer histories, it keeps the newest complete pages that fit alongside the active grid.
Graphics records have a separate 32 MiB budget. Stream controls have an 8 KiB limit.
The decoder restores [pending wrap](https://github.com/ghostty-org/ghostty/blob/main/src/terminal/snapshot/screen.zig) in the last column.
It restores [soft wraps](https://github.com/ghostty-org/ghostty/blob/main/src/terminal/snapshot/grid.zig) when a full row has a matching continuation.
The primary text decoder supports a saved cursor with default charset and no flags.
It rejects cursor hyperlinks and grapheme suffixes.
It restores selected modes and the current pen. It does not reproduce themes, custom tabs or arbitrary parser state.
The test inspects emulator cells. No native window, mobile renderer or concurrent input ran.
Other query types, slow consumers and recovery during continuous output remain open. Keep this route diagnostic only.

## Rust roster diagnostic

The fixture builds the `spaceport-rex-client` roster example. Its independent Lua check uses one official CLI connection per invocation.
It rechecks terminal records, layout revisions and session order after collecting all blocks.
The Rust decoder caps each input at 1 MiB.
It interprets an empty Lua object only in list positions. A terminal without reports shows unknown.
Missing creator names stay unsupported. The decoder rejects duplicate IDs, incompatible revisions and malformed status objects.

The live probe verified an empty server, a two-session roster and a fresh read after the prompt.
The first terminal ranked blocked above idle, then done above idle. The second remained unknown.
The observer saw no session joins before the fixture's marker. It saw joins from the subsequent positive control.
These sequential reads do not establish a single atomic snapshot or a live subscription.

### Local identity and discovery

The probe captures `whoami --json` for the test server it just launched.
Each Lua read requires one primary Unix listener with peer credential admission.
The Linux fixture also advertised a Unix login listener. The reader never selected it.
It matches the account, peer user and group, endpoint, host, instance, version and API revision before listing sessions.
A changed host initially returned a roster because the watcher trusted its first sample.
With the independent identity check, twelve mismatched or incomplete inputs produced no roster.

Restarting the disposable server preserved its socket address, host ID and peer user but changed its instance ID.
The old identity failed. A fresh identity and discovery read allowed a new empty roster.
This test assumes a trusted, isolated endpoint. It does not establish host authenticity or SSH safety.

The Rust `--check-api` diagnostic reads the official CLI catalog before each instance's first roster.
It checks the advertised routes for eight server calls and the terminal creator's status method.
The [filtered capture](rex-revision-31.json) includes those names and invocation routes.
Only actual calls establish what this peer may read.

### Sampled watch

On this build, a script using [Lua handlers](https://www.superlogical.com/rex/docs/automate/lua-events) joined a newly created session.
The event observer matched the `client_connected` peer PID to the watcher.
The session listed one attached client. A separate `rex.wait` trial also showed one member.
Even a handler for `session_created` alone joined all twelve new sessions, with and without `--all`.
Do not use either path for passive reads.

The diagnostic uses [rex.every](https://www.superlogical.com/rex/docs/reference/lua) to read metadata once per second on one connection.
The independent CLI observer saw the watch process connect to the server and never join a session.
The fixture compares the peer PID on session joins, including during the driver's positive control.
The watch emitted the empty roster, a silent terminal, its permission request and a second silent terminal.
It showed working, then blocked when another child asked for permission.
The prompt left an error and a completion. Clearing the error exposed the completion for review.
The fixture driver moved the second window to the first session and closed its empty source session.
The watcher kept the moved block ID and dropped the closed session.
The completed terminal left its window, moved beside the other block and entered a floating layer.
The watcher retained its status without a window. Its final layer matched the independent session view.
Detaching the final tiled block left an empty tiled layer alongside the completed floating terminal.

A second official CLI held an attachment. Its PID identified the sole session member.
Interrupting the watcher ended the reader with a stale observation error.
The member list, session view and block list stayed identical. Neither block had an owner.
After the second CLI exited, the session had no members. The same terminal still reported completion.

Rust tests cover fragmented, malformed and oversized frames, cancellation, duplicate suppression, source replacement and revision regression.
The watch retains each session's highest revision across disappearance because Rex can restore its ID.
Session metadata can change between samples. A silent stream gives no freshness guarantee.
The test did not establish ordered event delivery, performance at scale or native attachment.

### Changes during a read

Run the Mac probe with `--startup`. The shell reports an idle root and a blocked child immediately.
The watcher checks both records without depending on either event.

The test pauses after Rex answers a status call. It signals the real shell through a private pipe.
Once Rex serves the next state, the test forwards the original reply unchanged.
Before the fix the reader published blocked after Rex had already served done.
The layout revision stayed the same. A view check alone missed the status change.

The reader now checks each terminal's records again after the first pass through all blocks.
If the records, layout revisions or session order differ, it discards that pass.
It allows three passes on the same connection. It never retries a mutation or changes servers.
After one change the reader reported done without the obsolete permission kind.
With continual changes, the one-shot read produced no roster.
The live watch stopped after its last good sample. Rust reported stale state and never published the alternating working state.
The full startup probe passed 20 consecutive runs. Each run checked the event log for session joins and found none.

Matching samples cannot exclude an intervening change or one just after confirmation.
Each settled pass costs one extra status request per terminal. No event history, latency or atomicity guarantee follows.

### Status event replay

One run exposed a startup gap. The CLI observer reported session creation but neither initial status event.
The timer on the separate connection saw the blocked child. The capture alone would have missed it.
In six more trials two independent CLI observers each saw all 288 initial reports from 144 terminals.
Both readers saw each session's creation. The logs do not establish where the original reports went missing.

For the controlled replay, the synthetic shell waits on a private pipe.
The driver releases it after the CLI reports creation and the watcher sees the terminal without status.
This isolates event reduction from the unresolved startup race. The probe filters the capture to that terminal's status events.
The synchronized fixture passed 20 consecutive runs. Each run stopped both server instances and checked socket removal.
The Rust `roster --trace-status` reader processed eight events from the empty state.
It replaced the entire record for each reported ID. It removed only the IDs Rex listed.
The probe compared the projected fields, including update times, with three independent reads of the settled terminal.

| Checkpoint | Matching observations |
| --- | --- |
| Initial permission request | An idle root and blocked child coexisted. |
| Shell prompt | Rex removed `next` and `check/b` together. The error in `check/a` and the completion in `build/test` survived. |
| Program cleared `check` | Rex named `check/a` for removal. The completed child and idle root remained. |

The sampled roster missed the brief error as the highest priority before the second permission request.
These comparisons test the [event payloads](https://www.superlogical.com/rex/docs/reference/events) and [status rules](https://www.superlogical.com/rex/docs/build/program-status).
They cannot prove a lossless subscription. The reader never feeds the sampled roster or the application.

### macOS to Linux over SSH

The [SSH probe](../tools/probe-rex-ssh.sh) used the same Mac CLI against a designated Linux x86_64 test host.
The installed Linux CLI reported version 1.0.1, revision 31 and the same source commit.
Its binary SHA-256 was `302dffb09e4e0eb955bbc43119cf75357cc2955008f6137c1d690d15ebd8a32f`.
Both local and remote SSH connections used the configured login with strict host verification.
The `--trust` probe checked unknown and changed keys with an isolated host alias and a public test key.
OpenSSH refused both without updating the test file. No negative check offered login credentials.
The initial guard accepted an altered account, UID or GID when both Rex replies agreed.
The probe now compares Rex with the authenticated login and rejects conflicting replies in either order.
The Linux check requires an inactive user socket unit and a listener owned by the running Rex executable.
An isolated `systemd-socket-activate` listener failed that check. The probe never switched on a real Rex socket unit.

From `docs/spaceport`, pass the Mac CLI path, trusted test destination and remote login socket.
The first invocation only reads. The second creates a synthetic session and destroys only that session.

```bash
bash tools/probe-rex-ssh.sh "${rex_binary:?}" "${test_host:?}" "${test_socket:?}"
bash tools/probe-rex-ssh.sh "$rex_binary" "$test_host" "$test_socket" --exercise
```

The remote CLI refused a missing Unix socket with exit 4 and left it absent.
The primary socket belonged to a running Rex process. Both system and user `rex.socket` units were inactive.
The Mac CLI used a private OpenSSH socket forward. Direct and forwarded account, peer, host and instance values matched.
The probe disabled agent forwarding and Rex autostart. It did not test Rex's built-in SSH launcher.

The first exercise stopped because the official app joined the test session. A zero-member assumption was wrong.
A later run caught the app joining between membership checks. We verified and removed both test sessions by ID.
The probe now records connected app IDs and waits for those clients before comparing members around each read.
The delayed arrival check passed 20 replays of the two real observations. The complete SSH exercise also passed live.
In a later run the app was absent at 15 seconds but present by 33 seconds.
We checked the original session, block, server and app IDs before continuing that same exercise.
The test now allows 45 seconds for the app to arrive. The identity checks stayed unchanged.
The delayed samples passed 20 replays with the elapsed counter advanced. A fresh full exercise passed.
With one app present, the Mac reader saw a blocked permission request and then completion without a leftover permission kind.
The app membership, session view and block metadata matched before and after both observations.
The starting session and block IDs matched after cleanup. These samples cannot exclude a brief join between reads.

After the first live roster, the probe terminated only its own SSH tunnel.
Rust reported stale data and exited. A fresh SSH-side read confirmed the same running instance.
The forwarded socket test assumes a trusted fixture. It cannot exclude a listener replacement between checks.

## Mac sidebar preview

The native Mac app now reads Rex through a dedicated, preconnected Unix stream.
The [launcher](../tools/probe-rex-ssh.sh) checks the SSH host, account, process and activation state before forwarding.
It passes an independent identity file and the open stream to a private Spaceport process.
The monitor verifies the local peer and remote identity and keeps the stream out of child processes.
It never opens a socket by name, joins a session, sends keys or starts a server.
Four complete observations fit in the handoff queue. A full queue or transport loss ends observation.
The preview caps the display at 512 blocks. Overflow rejects the snapshot.
The sidebar and `rex list` read the same observation. The timestamp records the last published change.
Stale rows preserve their original status. Relaunch explicitly for a fresh observation.
The sidebar puts the reported program and block before the session so narrow rows keep their distinguishing text.
An empty list of status records displays as **No report**. An unfamiliar reported state displays as **Unknown**.

The working tree uses baseline `dafe6084d`. On macOS arm64, run the following from the repository root.

```sh
cargo build --locked -p spaceport-gpui --features integration-test
bash docs/spaceport/tools/probe-rex-macos.sh '/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex' --app
```

The native fixture captured 1280 and 390 px frames with a real working Rex block.
An isolated normal app process observed the same block change from working to done without joining.
After quit the synthetic session had zero members and still reported done.
A separate Mac run used the [SSH launcher](../tools/probe-rex-ssh.sh) with the standard debug binary and `--app`.
The app reported one session with two blocks. Ending the SSH forward preserved both blocks and marked the result stale.
An explicit relaunch observed the same server instance and block IDs. No terminal attachment ran in either UI test.
This preview isolates Herdr. It does not prove coexistence with a live Herdr connection or establish a released client.

## Native Mac terminal

Build the debug binary with `--features integration-test` as above. Replace `--app` with `--desktop`.
The [Mac driver](../tools/probe-rex-macos.sh) starts an isolated server and one Bash process.
The default build and SSH observer expose no interactive Rex action.

The driver supplies the independently observed server identity and the original session and block IDs.
A separate worker subscribes before inspection. Rex refused an unsubscribed `session.view` with status 409.
The worker checks for a matching, unoccupied terminal, attaches and spends one data ticket.
It requests size ownership and applies sizes only when the ordered terminal stream reports them.
Spaceport uses the backend terminal worker, native input handler and existing cell painter.
The worker checks cancellation between queued commands. A blocked write previously let later input through after closure.

The scripted check sets a custom prompt and prints a banner. It saves images from GPUI's renderer.
It drove text and Enter through GPUI. The window behind the terminal received no input.
Bash wrote the architecture to a private file and printed the result.
`stty size` matched the 119 × 33 and 74 × 24 grids after the native window reached each requested size.
Vim opened a read-only copy of the Rust stream decoder, redrew at the wider size and found the requested declaration.
After Vim quit, the shell read the original file. Spaceport closed both terminal channels.
Rex reported the same session, block and running child PID with zero members and no exit before fixture shutdown.

This tests a live transition into an alternate screen. Attaching to an existing alternate screen remains unsupported.
The shell reported idle at its prompt. Vim did not report program activity.
The input acknowledgment covers bytes queued. Membership checks and writes are separate server calls.
Another client could join between them. Keep this path restricted to the isolated fixture.
The experiment does not qualify concurrent writers, reconnect, interrupted paste, SSH input or output floods.

### Interactive Mac window

Build Spaceport with `--features rex-terminal-preview`. Run the [Mac launcher](../tools/probe-rex-macos.sh) with `--interactive`.
The executable rejected `--integration-test`. The launcher started Bash without a profile, startup file or test input.
The shell ran under the private Rex server. The app used a separate bundle, home, settings and control socket.

Mac keyboard events reached the app. Paste inserted text and waited for Enter.
Hiding and restoring the sidebar changed `stty size` from 109 to 129 columns and back at 35 rows.
Closing the window ended the app process. Rex reported no members and the same live child.
An explicit relaunch restored the screen. Bash returned the same PID, tty and unexported variable in the second app process.
Vim displayed a help split and returned to Bash. The sandbox blocked `ps` inside the shell.
The desktop automation captured the window independently of Spaceport's renderer.
This checks one local shell. It does not qualify an arbitrary existing session or an SSH terminal.

### Workspace preview

The Mac `--spaces` launch uses the existing Workspaces and Agents lists.
Rex sessions select workspaces. Window order, active window, focused block and split rectangles come from `session.view`.
The tab strip uses the configured layout. The terminal painter fits each sampled grid without asking the server to resize.
The earlier separate sidebar screenshots below the current preview show the previous experiment.

The isolated Mac probe sampled a terminal before the first interactive attachment.
It checked a wide glyph, colors, cursor position, a stale revision and zero members after the read.
The same terminal then accepted input through the separate interactive attachment.
An independent live Linux check switched between two existing sessions.
One session had two windows. Its second window had two equal horizontal panes.
The app reported a 159 × 50 grid in one tab and a 77 × 50 pane in the split tab.
The other workspace reported a 143 × 54 grid. Local selection did not request a server focus change.
In the running Mac app, clicking a workspace changed the tab list and displayed the selected terminal.
Clicking back and choosing the split tab restored the shell prompt on the left.
The graphics program on the right produced only whitespace in the VT export. Its pane remained blank.
The private gallery holds three original Mac window captures. No terminal contents belong in the repository.

Screen reads use an independent control connection bound to the same verified server.
Each sample checks the session revision and grid before and after the VT export.
The app retains at most one selected tab's frames for display. The CLI reports sizes and IDs without cells.
The worker checks cancellation between panes. It discards partial exports and refuses to combine them with the live stream.
Rex limits individual exports to 960 KiB. A partial export leaves that pane unavailable.
Sampling cannot guarantee every intermediate frame or reproduce image protocols.
The isolated `--spaces` launcher remains passive.

### Saved device keyboard input

On macOS, the native Add Device test connected to an existing Linux Rex server over SSH.
The test selected a dedicated workspace with two Bash panes. The first pane accepted keys on workspace selection.
A click moved input to the second pane. Both shells returned distinct arithmetic results in the app.
The test reopened Spaceport, connected the saved device and repeated both writes with fresh operands.
Independent screen exports confirmed each result in its intended pane. The Herdr keyboard counters stayed unchanged.
After disconnect, Rex listed both original clients and no Spaceport client in that session.

This covers a split Bash session on Rex 1.0.1 at API revision 31. Full R3 qualification remains open.
The selected live pane requests a fit only when no client owns the text grid.
On the Mac, both test shells reported 59 columns and 36 rows after the split returned to 1280 px.
Neither block had an owner after disconnect. Other clients can type concurrently.

#### Typing latency over SSH

The Mac worker used to drain queued keys before polling the screen. Every write required two round trips.
The worker now groups up to 32 plain text events within 4 KiB, without waiting for more keys.
It polls the screen after each write. Herdr keeps individual events.

We sent six bursts per version through the worker to a dedicated remote Bash pane.
Each burst queued 27 or 28 events, including a final return. Both versions used the same SSH host.
The first screen update reached the mailbox in 1,469–1,554 ms before grouping and 63–69 ms after grouping.
The complete reply took 116–128 ms after grouping. A single write took 63–68 ms across both runs.
These timings exclude initial attachment and native painting. They measure queued bursts, not human typing speed.

#### Editing in Pi over SSH

On Rex 1.0.1, the shared worker joined only the selected session.
The roster kept its own connection. With `session.attach_all` on the input connection, Rex still accepted actions after detach.
With only `session.attach`, Rex refused the same detached action.
An attached `client.action` checked the target and returned the queued byte count in one trip.

We typed 22 ASCII characters into an isolated Pi editor and sent 18 Backspaces about 32 ms apart.
On v20261214.2 the last edit reached the worker 464 ms after the last key.
The single-request worker took 32 ms and 29 ms in two runs. All three ended at column four, counting from zero.
These samples exclude native painting. No prompt went to a model.

After Pi exited, Rex kept the inactive alternate screen alongside the shell and its saved cursor.
The Mac app reopened that shell and edited commands in both panes across two launches.

### Switching and reconnecting

The native test checks the same terminal view after switching splits and visiting Herdr.
It verifies that the unfocused shell retains its last result when the other pane receives input.
Reselecting the original workspace must expose a live frame immediately, without another connection.
It interrupts the test device connection and requires an explicit reconnect to the same terminal.
The screen worker served the same grid at startup and after two, five and eight minutes idle.
This run did not reproduce a network outage. A separate test exercises a stream of 300 ordered events and a gap.
The observer hands off complete projections. A paused UI consumes the latest one and still sees the final disconnect.

### Alternate screens and graphics

The native Mac test checks pixels from a real Linux terminal in the active pane and its inactive split.
The tested snapshot contained 36 RGBA layers on one alternate page. Its passive VT export held only spaces.
The decoder validates the [Ghostty image records](https://github.com/ghostty-org/ghostty/blob/main/src/terminal/snapshot/kitty.zig).
It composites at most 128 images onto one grid with a full-size base. Each side is at most 4,096 pixels.
Tests cover [direct Kitty transfers](https://sw.kovidgoyal.net/kitty/graphics-protocol/) in chunks, including zlib and interrupted transfers.
File paths, shared memory, arbitrary placement changes and general browser interaction remain outside this check.

### Herdr 1 and Rex together

The Mac `--mixed` check starts the explicit Herdr test binary in the shared sandbox and a separate private Rex server.
The app showed both workspaces, selected Rex and read its terminal marker.
Keystrokes sent while viewing Rex left the hidden Herdr shell variable intact.
Clicking the Herdr row restored input to the same shell process. Both servers survived the GUI exit.
The layout tests also cover a remote Herdr row, stale Rex selection, denied observation and split editor groups.
An explicit Herdr socket isolates one endpoint under D58. A live saved Herdr SSH catalog remains unverified.

### Interactive SSH window

The [SSH launcher](../tools/probe-rex-ssh.sh) accepts an explicit Spaceport binary, verified host and `--interactive`.
This starts an isolated Linux server with the installed binary and a temporary Unix socket.
It leaves the default server alone. One SSH connection carries observation, terminal control and data on separate forwarded streams.
The launcher verifies peer identity and checks the listener process. The app authenticates against the remote identity.
Closing the first app left zero members with the original Bash PID. Reopening the app restored one member.
The separate `--check-terminal` run sent `uname`, `echo $$` and `stty size` via the GPUI keyboard handler.
Spaceport displayed Linux, the shell PID Rex reported and the grid dimensions after a resize.
The private server logged 24 terminal writes and three resize calls. Its socket was absent after shutdown.

The two-shell run opened separate Build and Review sessions on the same private Linux server.
The Mac test clicked each sidebar row. Each shell printed its own PID.
A variable set in Build stayed unset in Review. Switching back recovered the original value.
After Spaceport quit, Rex reported both original PIDs and zero clients.

The interactive binary also accepted `rex focus` for each exact session and block pair.
It rejected a mixed pair without changing the selection.
Exiting Build marked that selection stale. Review still accepted focus and reopened with its original PID.
Repeat this check with Build exiting while the launcher waits for a reply.
The launcher checks again before reopening. It skips exited shells and starts no replacements.

Keep the launcher alive. SSH loss or launcher exit ends this disposable server. This does not prove durable remote resume.

### Direct and local devices on macOS

On December 15, 2026, the Mac client checked both channels against two running Rex servers.
One used built-in Tailscale HTTPS. The other used the current account's default Mac socket.
Both checks stopped after identity and listener verification. Neither opened a session or requested a roster.

The `--devices` probe used a private Mac socket. Spaceport typed in both panes and reconnected across launches.
It kept a Linux SSH session connected while switching to the Mac and creating a workspace there.
The Mac sandbox denies the default shell's `/usr/bin/login` call.
An independent Rex client opened Bash explicitly in another tab of that workspace.
Spaceport displayed the tab, retained selection and opened the new shell when selected.
This proves live updates and input on local sockets. Direct HTTPS terminal input still needs a disposable server.

The `--app` probe created a tab, a split and a workspace through another client.
The running Mac app reported their native IDs and retained the original pane without joining the sessions.
The GPUI test also applied a background device update without changing the visible device.

### Saved SSH devices on macOS

The desktop preview adds **Use Rex** beside **Use Herdr 2**. The switch defaults to off and takes effect after restart.
The existing SSH form shows the enabled runtimes. Select one before submission to avoid probing unrelated services.
The Mac app uses separate OpenSSH streams for roster and screen reads. It checks the running listener and login on both.
It compares the account, host ID and principal with the local record before sending control requests on reconnect.
The saved record excludes the temporary instance ID. Each connection verifies that both channels reach the same instance.

The native test used a private Spaceport profile and an authorized Linux Rex 1.0.1 server at API revision 31.
It selected Rex in Add Device, checked the live terminal grid and disconnected.
A second app process loaded the saved target and verified another live screen after an explicit reconnect.
Both processes kept the saved target after disconnect. Neither sent input or changed the remote layout.

Check the Linux prerequisites in `crates/spaceport-rex-client/README.md`.
Run the following from the repository root with a verified test host.

```sh
SPACEPORT_REX_TEST_HOST="${test_host:?}" HERDR_TEST_TMPDIR=/tmp cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_device::native_rex_device -- --ignored
```

One main window can observe several Rex devices. Closing that window ends observation even when Settings remains open.
The existing Core submission test stubs the join. This run did not add a live Core machine.

### Device switching and links

The native Mac test added two SSH targets for one approved Linux server.
Both connections reported identical session and block IDs. Switching targets retained both rosters.
New Workspace opened a default shell under the second target. Disconnecting the first preserved the second terminal.
The server reported one block in the created session. This test did not exercise two distinct physical hosts.

Pixel sent a cursor move inside synchronized output before its first tile.
Using the previous cursor placed a valid tile beyond the canvas and closed the stream.
The native test followed a local link and returned through another link in the same terminal.
It checked both rendered page colors and switched to the neighboring shell across two app launches.

### Desktop review fixes

Paired WebSocket tests reproduced two failures under load.
A new synchronized frame could hide completed text indefinitely.
A click could also end the attachment after 32 ready reads.
The tests now verify complete frames, ordered clicks during continuous output and hover reports across mouse modes.
The worker test puts 998 pointer moves around a press, release and key in a five-slot queue.

The Mac integration build followed both links in the disposable Pixel pane over SSH on two runs.
It retained the terminal view and checked each page color.
These tests establish recovery for the fixture. They cannot identify the cause of every earlier disconnect.
The shell input test covers Backspace. It does not measure typing latency in Pi.

The device probe connected local and SSH targets at once.
It created a workspace on the selected local target and observed an external tab there.
The sandbox requires an explicit shell for that tab.
The default local socket and direct Tailscale HTTPS endpoint passed separate identity checks only.

The Mac opening tests cover stalled helpers, delayed lookups and address fallback.
An outstanding system lookup can finish after cancellation. The client caps concurrent lookups at eight.
The full Unix listener backlog test requires Linux.

## What blocks the next stage

1. **Observation.** [Server discovery](https://www.superlogical.com/rex/docs/automate/server-api) describes methods.
   [Subscription rules](https://www.superlogical.com/rex/docs/reference/api) require the response sequence for the snapshot handoff.
   The CLI snapshot gave only sessions. Event records contained type and payload without the control sequence.
   The native route supplies the sequence. Test overload, long-running churn and cancellation in the application worker.
2. **Remote identity.** [SSH](https://www.superlogical.com/rex/docs/linux/remote-access) can start a server unless the remote disables autostart.
   [Socket activation](https://www.superlogical.com/rex/docs/linux/shared-server#starting-on-demand) can also start it.
   Test denied authentication and eliminate the race between checking the listener and opening the socket before product use.
3. **Terminal.** [Data tickets](https://www.superlogical.com/rex/docs/reference/api) require a session attachment.
   Verify full snapshot compatibility, flow control and remaining query types before choosing a renderer.
   The [changelog](https://www.superlogical.com/rex/changelog?platform=server) places atomic submit in 1.0.2-preview.1.
   The tested CLI has separate text and Enter commands. Never combine those commands to claim atomic submission.
4. **Support.** The [adoption page](https://www.superlogical.com/rex/docs/security/adopt-rex-at-work) lists the EULA as in progress.
   Confirm third-party use and distribution terms. [rex-client](https://docs.rs/rex-client/latest/rex_client/) and [Rex Rune](https://github.com/shuv1337/rex-rune) describe unofficial approaches.
   Neither establishes vendor support. The native diagnostic uses Tungstenite 0.30.0 with the handshake feature only.
   Cargo reports MIT or Apache-2.0 for Tungstenite and SHA-1, and MIT for data-encoding. No Rex binary is bundled.
   The optional decoder adds CRC32C 0.6.9 under MIT or Apache-2.0 and uses the workspace Unicode width library.
5. **Status.** The revision 31 output description suggests idle for an unknown state.
   [OSC 7501](https://www.superlogical.com/rex/docs/build/program-status) tells the terminal to ignore unrecognized reports.
   [The epic](https://github.com/2389-research/spaceport/issues/546) requires Spaceport to preserve unknown observations.
   The Rust diagnostic follows the epic and maps unfamiliar state strings to unknown.

## Coverage limits

The Rust diagnostic ran on macOS with local and remote test servers. Both runs used synthetic programs.
Linux and Windows desktop clients, both mobile clients and interactive use with a real agent remain untested.
No native performance baseline, transfer, rollback or dogfood result exists from this probe.
Record each future leg's Spaceport revision, Rex build and channel, API revision, client and server OS, endpoint mode, fixture, command and result.
