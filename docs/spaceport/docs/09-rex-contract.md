# Rex qualification under D81

[Scope and stages](https://github.com/2389-research/spaceport/issues/546) · [R0 findings](../evidence/rex-r0.md) · [Runtime interfaces](11-rex-runtime-interfaces.md) · [Tasks](IMPLEMENTATION_TASKS.md#r0--verify-rex-control-identity-and-terminal-contracts)

Keep Rex off by default. The [Mac sidebar preview](../evidence/rex-r0.md#mac-sidebar-preview) supports private qualification.
No client currently qualifies for release. Preserve D58 and D71 for Herdr.
The standalone mobile clients keep their own build, trust and release requirements. D76 push stays separate.

## Client boundary

| Concern | Contract |
| --- | --- |
| Endpoint | Require an explicit Rex endpoint and authenticated account. Refuse unverified SSH hosts, socket activation and implicit startup. Never fall back. |
| Catalog | Map sessions to workspaces, windows to tabs and terminal blocks to panes. Preserve layer IDs and detached blocks. Show unsupported creators explicitly. |
| Target | Bind the backend, endpoint, verified account, host, server instance, native session and block IDs, and observation epoch. Never route by name or PID. |
| Surface | Qualify first paint, history, modes, deltas and recovery before choosing emulation or cells. Assign one owner for encoding and terminal replies. |
| Layout | Rex owns layout and focus. Retain native revisions. Local selection, geometry, favorites, snooze and review stay local. Show running unplaced work. |
| Commands | Start with passive roster inspection. Add equivalent typed desktop UI and CLI actions together. Require a capability, target and observable outcome. Never proxy arbitrary requests. |

Keep observation independent of the Core hub. Share pure types and reducers below GPUI and mobile I/O.
Use bounded workers with one request in flight, correlated replies and partial frame retention.
Return typed failures for missing methods, incompatible builds, denied access, lost connections and malformed replies.
Keep event handling off UI threads. Bound frames, handoff buffers and write batches.
On loss or overflow, invalidate the epoch and input immediately. Then follow the [recovery rule](11-rex-runtime-interfaces.md#8-recovery-and-reconnect):
the app retries a previously verified device after transport loss, including after a compatible upgrade.
Verify the saved identity, authorization and API 31 handshake again.
A different build or higher advertised maximum alone does not require manual reconnect.
Leave the standalone probes and explicit watches under caller control.
Stop on changed trust, denied access, incompatible replies or ambiguous SSH login failure.
For a restarted instance, verify the saved host and account again. Require a fresh selection before typing.
Only restore typing on the same instance, session, window and block after a fresh frame.
Keep newer focus. If typing or paste crosses a gap, prevent Return from submitting an incomplete line.
Recover a passive export independently. Never let it authorize terminal input.
Reverify identity and capabilities before replacing the entire projection. Never replay input or unkeyed mutations.

## Observation

The [native diagnostic](../evidence/rex-r0.md#native-control) uses one WebSocket over a verified fixture stream.
The probes also use a separate CLI connection, locally or via a [test SSH forward](../evidence/rex-r0.md#macos-to-linux-over-ssh).
Before collection, verify the [fixture identity and method list](../evidence/rex-r0.md#local-identity-and-discovery).
Bind each placed block to its window and layer. Keep detached blocks visible without either ID.
The Lua reader [confirms status twice](../evidence/rex-r0.md#changes-during-a-read) before publishing each sample.
Matching reads can miss intermediate reports. Keep them outside the application and notification paths.
On revision 31, Lua event handlers joined sessions during the fixture. See the [watch findings](../evidence/rex-r0.md#sampled-watch).

One [startup capture](../evidence/rex-r0.md#status-event-replay) lacked both initial status reports.
The controlled replay starts with an empty terminal on one disposable server.
It tests changes and explicit removals in capture order. It cannot detect dropped events or establish a snapshot boundary.

Use the installed server's revision 31 control contract from `/llms.txt`.
Subscribe with `session.attach_all` and scope `all` for block events.
Buffer early events. Apply the snapshot, then apply events above its response sequence in order.
Keep each session's view revision separate from the connection sequence. Refetch newer views and list detached blocks separately.
Retry a layout that moves under every read with bounded backoff; end the epoch only on loss, gap or overflow.
Use each terminal's own status response sequence. End the epoch on gaps, overflow or `event_dropped`.
Never merge two unrelated CLI streams by arrival time.

Keep the latest complete record per target and hierarchical ID. Apply explicit removals. Retain children under idle parents.
Rank blocked and error above working, unreviewed done, idle and unknown. Preserve the reason and distinguish errors from requests.
Keep the report's app, process owner and progress beside its state; never derive agent state from process state.
Carry unknown record fields bounded as data, never as instructions.
An agent's stable server-scoped ID is the composite of device target, session ID and block ID; a report ID's path names its parent.
Missing reports remain unknown. Keep last observation time separate from process state and reachability.
Reopen reviewed or snoozed items on new working, blocked or error reports.
Deduplicate by target and observation. Rate-limit notifications and suppress historical notifications on reconnect.

## Interaction

Use the Herdr 1 workspace list, Agents, tab strip and terminal painter for Rex.
Each session occupies one workspace. Each window occupies a tab. Preserve block rectangles within their layers.
Keep local selection separate from server focus. Use session and block IDs when restoring a selection.
The explicit Mac `--spaces` preview samples only the selected tab through a second verified control channel.
An optional Herdr client socket opens both backends in one window. Start on Herdr and keep its connection alive.
Select by backend and native ID. Keep Herdr commands and input away from a visible Rex workspace.
If Rex goes stale, require an explicit choice before showing Herdr. Never switch because a session disappeared.
Check the view revision and grid size across the export. Discard late or incomplete samples.
Each sample starts with a blank emulator. Discard its replies and never combine it with streaming output.
This preview has no input, resize or ownership rights. The `--app` probe first captures metadata alone.
Its second launch checks passive screens and external changes to tabs, splits and workspaces.

On macOS or Linux, enable **Use Rex** and restart. Use **Add Device** for all Rex connections.
Keep existing SSH aliases. Treat `local` in the form as the current account's default Rex socket.
For local sockets, check the file, running listener and kernel peer before trusting the endpoint.
For direct connections, require the built-in Rex Tailscale HTTPS URL, a tailnet address and a valid certificate.
Verify the published server URL and Tailscale user ID. Never try another transport after a failure.
Subscribe to all session events on each device. Reconcile layout changes without adopting another client's focus.
Refresh after idle timeouts and periodically on busy connections for changes that do not emit events.
Keep each connected target's observer and terminal streams separate. Include the target when resolving session and block IDs.
Adding a host preserves the current selection. Disconnecting the selected host never transfers keyboard input to another host.
On a selected Rex device, **New Workspace** requests one session with a default shell.
On a selected Rex workspace, the sidebar row's **End Workspace…** action asks separately before `session.destroy`.
Check the instance and principal on a separate connection before sending the request.
Only Rex 1.0.1 and 1.1.0-preview.4 have passed the creation retry tests.
On those builds, send a fresh `idempotency_key` with each creation.
If the receipt is lost, repeat once on the same verified instance within 15 seconds, using the same key.
On other builds, omit the key and send once. Never retry an end.
Without a receipt, read the roster. Name a single new workspace for review only. Never select it automatically.
Rex ends a session only for a client attached to it. Join that session on the same verified connection first.
If joining fails, send no `session.destroy`. If the request is cancelled or refused after joining, leave the session.
Follow the receipt only while the original device and selection remain active. Wait for a matching placed terminal.
Ending records one operation receipt and never resends a lost request; every other layout, tab and pane command stays refused until its partial outcomes are proven.
Connecting reads the roster. Selecting a workspace, tab or pane attaches its selected terminal for shared input. An attention-inbox row is a selection like any other: opening one attaches its terminal and enables shared input too (D83-adjacent evidence: `evidence/rex-fleet-supervision.md`, card `bkic0r`).
Verify the account and server instance again. Wait for a live frame before accepting keystrokes.
Group only adjacent plain text already in the queue. Keep special keys, control characters and pastes separate.
Keep the roster subscription off the shared terminal connection. Join only the selected session.
Verify the placed block before requesting its stream. Never use `session.attach_all` on a shared input connection.
It would let the connection issue actions after leaving the session.
Send each shared write through `client.action` with explicit session and block IDs.
Rex checks membership as it runs the action. Check the byte receipt and poll output between writes.
Process up to eight ready data frames in order before painting. Never wait to fill a batch.
Reuse live streams for the active pane and its visible siblings. Resume sampling if a stream stops.
Use a separate export for a passive CLI selection, even when the pane has a parked stream.
Show a matching read-only sample while connecting. Keep it separate from the first live frame.
Use the configured text size. Follow the cursor locally when the shared grid exceeds the pane.
Align splits to whole cells. Draw the shared Herdr pane colors and show only the selected live cursor.
Use the same pixel scrollbar and drag geometry for local Rex history. Never forward a drag to the shell.
Fit the selected stream and visible siblings that already have streams. A sibling never accepts keys.
Keep passive exports and hidden tabs out of resize requests.
On a live text pane, check size through `client.action`. Request a fit only when Rex reports an explicit null owner.
Never claim the block or change server focus. Wait for the ordered data stream to apply the size.
Keep images proportional. Other Rex clients can stay attached and send input.
Stop input on selection change or loss. Keep up to four recent streams while the device remains live.
Release a stream with pending input or resize on departure. Detach before closing a healthy connection.
Consume events in order on each channel. Only complete roster projections can replace an earlier pending display update.
If a passive export fails, clear its cells and keep healthy terminal streams available.
If identity changes, authorization fails or the API is incompatible, require **Reconnect**.
Recheck the host and native IDs. Never switch to another terminal on failure.
A transport loss on an unchanged device follows the [recovery rule](11-rex-runtime-interfaces.md#8-recovery-and-reconnect) instead.

Allow 4 MiB for text and 32 MiB for graphics records per snapshot.
Keep the newest history pages that fit, and name the dropped lines in one marker row above the oldest kept line.
Restore the visible alternate grid and direct RGBA pixels. Never follow a path or open shared memory.
Discard the canvas on grid change or exit. Never display a partial transfer.
Apply synchronized cursor moves before placing direct tiles. Present completed images at frame boundaries.
For mode 1016, map the pointer into the remote image. Ignore new presses outside it.
Keep cell positions for text mouse protocols, including ordinary SGR.
Keep one deadline across each connection setup, including lookup and the first terminal frame.
Treat a lost creation receipt as unknown. Distinguish it from a refusal or a failed connection.
Coalesce only adjacent unsent pointer moves. Keep button presses, releases and keys in order.
For busy streams, yield once for paint before a second bounded read. Never replay an input.
Retry a mismatched visible grid at most once every three seconds while local bounds stay unchanged.
Wait for outstanding writes before retrying. Stop retrying when the observed grid fits.
Keep the saved device's CLI focus action passive. See [shared input evidence](../evidence/rex-r0.md#saved-device-keyboard-input).

The [native Mac test](../evidence/rex-r0.md#native-mac-terminal) uses Spaceport's existing backend worker and terminal painter.
It runs a local shell, verifies terminal dimensions and enters and leaves Vim. Keep exclusive attachment fixture-only.
The separate Mac preview uses the same attachment without the test driver. Require an explicit launch for each attachment.
Isolate the app's executable, home and control socket from the disposable shell.
The [interactive SSH launcher](../evidence/rex-r0.md#interactive-ssh-window) opens two disposable Linux shells.
Allow the sidebar and `rex focus` to select only live session and block pairs from that launch.
If a shell exits, refuse input to it. Never redirect input to the survivor.
Check both original processes again before reopening. Skip exited shells.

The [isolated stream test](../evidence/rex-r0.md#terminal-stream) restores one synthetic primary screen into the desktop emulator.
Rex answered both cursor queries. Keep the client silent. Never graft a separate text export onto live bytes.
Qualify all required screen states, query types, recovery and native rendering before enabling any client.

Observers never join, claim ownership, resize, answer queries, clear completion, send input or change focus.
Require an explicit interactive attachment before requesting a fresh ticket. Bind its destination to the authenticated server.
Discard each attempted ticket even on failure. Request size ownership explicitly. Ownership grants no input authority.
Reject input or drafts when selection, observed process, surface or connection changes. Reconfirm the exact destination.
Local checks offer no atomic server precondition. Require an indivisible paste and submit operation when sending both.
Detach on close, disable or quit. Confirm termination separately. Only Rex may resume work after a restart.
Treat metadata and terminal output as untrusted. Never execute a reported command or log tickets, transcripts or resume arguments.

## Capability and platform gates

Keep Rex disabled by default. The opt-in macOS and Linux builds support shared keyboard input on a saved device.
Reserve the separate `rex-terminal-preview` launcher and size ownership for disposable fixtures.
[Acceptance](../plan/acceptance.json) records independent results. Qualify macOS against remote Linux first.
Preserve the separate Herdr regression matrix. Do not infer a pass from another backend or device.

| Retained actions | Evidence needed before enabling |
| --- | --- |
| Discover, inspect, search and monitor | R1–R2. Prove passive initial state, freshness, event recovery, trust and no startup. |
| Attach, input, resize, focus, copy and history | R3. Prove terminal fidelity, exact targeting, concurrent clients and measured overload recovery. |
| Create, rename, split, move, close and terminate | R4. Verify partial outcomes and explicit confirmation. Separate view closure from destruction. |
| Mobile operations | R5. Prove Ghostty and Android rendering separately. Verify foreground recovery, saved hosts, drafts and rollback. |
| Attachments, uploads, downloads and loopback access | R6. Qualify each route separately. Test binary integrity, paths, overwrite policy, cancellation and staging lifetime. |
| Native chat, browser and plugin blocks | No qualified route. Keep chat tied to a verified host adapter. Exclude browser and plugin rendering. |
| Release | R7. Require rollback, budgets, native results and two weeks of opt-in dogfood evidence. Leave defaults unchanged. |

Rollback note: a catalog saved by a build newer than the one you go back to is refused whole — `Host` carries `serde(deny_unknown_fields)`, so a `rex-hosts.json` holding a field that older build does not know (`unconfirmed`, saved since 2026-12-19; `automatic`, saved since 2026-12-17) makes it reject every saved device and list none until it is upgraded again or they are re-added, and its quit can then record an empty layout over the saved one, so quit it only after re-upgrading or expect the saved layout to be rebuilt.
