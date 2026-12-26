# Read or watch a Rex roster

This diagnostic reads Rex session and program metadata at API revision 31.
Rust can read the control WebSocket directly. A separate mode checks samples from the official CLI.
The opt-in desktop preview uses the control reader. Mobile clients do not use this crate.
A server of another build is negotiated one device at a time; see [Keep working across Rex builds](#keep-working-across-rex-builds).

## Connect directly or locally

Enable **Use Rex**, restart and choose **Devices → Add Device → Rex**.
Paste the server's built-in Tailscale HTTPS URL, such as `https://studio.example.ts.net`.
Spaceport verifies the certificate, published endpoint and signed-in Tailscale user.
Plain HTTP, arbitrary web hosts and tagged machine identities are unsupported.

Enter `local` to use the current account's running Rex server.
Use `unix:///absolute/path/to/server.sock` for a custom socket. Enter spaces literally.
Spaceport verifies the private socket, running listener and peer credentials. It never launches Rex.
Each device streams changes independently, including tabs and splits opened by another client.

## Connect to an existing Linux Rex from macOS or Linux

Use a trusted SSH host or `user@host` with a known host key and a noninteractive login.
The host needs Bash, `/bin/socat`, `/bin/rex`, `ss`, and user systemd.
Rex must already own `/run/user/UID/rex/server.sock` with its socket unit inactive.
Spaceport checks both SSH logins and server identities before opening the control channels.
It opens no local listener and starts no Rex service.

Enable **Use Rex** and restart Spaceport. Open **Devices → Add Device** and choose Rex.
Select a workspace, tab or pane to type in its terminal. Other clients can also type.
Spaceport verifies the saved device again before attaching. It fits unowned text grids to the pane.
Switching panes or returning to Herdr stops keyboard input to the hidden pane.
Spaceport keeps up to four recent, idle terminal connections, including the selected one.
If a write is pending, Spaceport drops the connection on departure. It never replays keys.
Disconnecting releases the attachments and leaves the shells running.
If the transport drops, Spaceport opens an unchanged device again by itself and keeps the last
verified screen until a fresh one arrives. Compatible upgrades follow the same rule.
A changed identity, denied access or incompatible API requires **Reconnect** in the workspace.
After a server restart, select a terminal again before typing. Neither path replays a keystroke.

Passive text exports omit images. Click an image-only pane once to load its terminal stream.
The decoder supports full-screen RGBA snapshots and direct RGBA tile updates on the alternate grid.
It refuses file and shared-memory transfers. Other graphical layouts can still fail to open.

To check both channels on an authorized test host, set `test_host` explicitly and run this command.

```sh
SPACEPORT_REX_TEST_HOST="${test_host:?}" cargo test --locked -p spaceport-rex-client --test ssh -- --ignored
```

This test reads one roster. It never requests terminal contents or sends input.

## Open the isolated Rex workspace preview

Use a trusted, disposable Linux endpoint meeting the [SSH requirements](#check-a-running-linux-fixture-from-macos).
Set `test_host` and `test_socket` explicitly. This mode needs macOS, jq and an existing trusted SSH login.

```sh
cargo build --locked -p spaceport-gpui --features rex-terminal-preview
bash docs/spaceport/tools/probe-rex-ssh.sh "$PWD/target/debug/spaceport" "$test_host" "$test_socket" --spaces
```

The launcher supplies an open Unix stream and a private identity file. Spaceport never opens a Rex listener.
To include Herdr 1, append an absolute path to an existing Herdr client socket after `--spaces`.
The shared preview opens on Herdr. Select a Rex workspace, then return to Herdr in the same list.
The explicit socket stays attach-only. It selects one Herdr endpoint and skips the saved SSH catalog.
For the automated Mac check, set `HERDR_TEST_BINARY` to an absolute Herdr executable path.
Run `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --mixed`.
The check starts private test servers and verifies native clicks, keyboard isolation and the original Herdr shell.

It uses a private profile. Select a session in Workspaces. Each Rex window occupies one tab.
Spaceport paints the tab's terminal blocks in their server rectangles. Reported programs appear in Agents.
The `--spaces` option samples the visible screens through a second authenticated stream.
It never joins the session, takes size ownership, writes input or changes another client's focus.
That same read-only stream reads `program_resume_records` for the selected workspace's
terminals, so pane details and `spaceport rex doctor` can say whether Rex expects to resume
each program. The reply's `command`, `reported_command` and paths are dropped as it is parsed:
Spaceport keeps the program name, the trust result and the reason, and a reason it does not
recognise is still a reason. A server without that method reports Unknown and nothing else changes.
The event that refreshes a read, `terminal.program_resume_changed`, and the reply's own field
names are this client's reading of #1718 and are unverified until the disposable fixture sample
of #1053.
Keep the screen contents private. For metadata alone, use `--app` with the standard debug binary.
Run the printed `rex list --json` command to inspect the roster. The response excludes terminal contents.
If the connection fails, quit that copy and relaunch explicitly. Keep the printed directory private.
The launcher leaves temporary files in place and ends its own SSH forward on quit.
See the [preview evidence and limits](../../docs/spaceport/evidence/rex-r0.md#mac-sidebar-preview).

## Try the disposable fixture

From the repository root on macOS, run the following with the installed CLI, jq and ripgrep.

```sh
bash docs/spaceport/tools/probe-rex-macos.sh '/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex'
```

The probe builds the example and runs an isolated server twice at the same socket.
The reader rejects the old identity after the restart. The probe stops only its own children.
In the printed private directory, compare `empty.json`, `roster.json` and `updated.json`.
Inspect `watch.ndjson` for the changes. A blocked child finishes and a sibling works.
The next prompt clears working and blocked records. An error survives until the program clears its branch.
The second terminal remains unknown when the driver moves it to the first session.
The first terminal stays done when detached, split beside the second terminal and floated.
The probe keeps a separate Rex CLI attached while it stops the watcher.
Keep these files private. They include host and process identity or session metadata.

Compare `native.ndjson` with `watch.ndjson`. The former follows native control events.
The latter records Lua samples. Compare settled states only. Their connections have different event sequences.
Use `--terminal` for a separate explicit attachment to a synthetic terminal.
This test reads the binary snapshot and subsequent output into Spaceport's existing terminal emulator.
It checks the scrollback, styled and wide cells, cursor, two modes and two server replies.
It drops only its data connection. It resumes once at the last consumed byte and checks the missing output.
It sends no keys and opens no window. The control connection remains open throughout the test.

Run `cargo test --locked -p spaceport-rex-client` for offline decoder tests.
The decoder targets revision 31 and Ghostty snapshot v1 on one primary screen.
An error invalidates the stream. A fresh connection needs a fresh decoder.
This diagnostic cannot restore arbitrary programs. See the [limits and results](../../docs/spaceport/evidence/rex-r0.md#terminal-stream).

Append `--startup` to run a separate race test. The shell reports immediately.
The test advances the real terminal between status calls. It checks that the reader replaces a stale permission request.
If every pair of reads disagrees, the single read emits nothing and the watch ends stale.

## Explicit Mac terminal attachment

To type into a disposable Bash shell in Spaceport, run these commands from the repository root on an Apple silicon Mac.

```sh
cargo build --locked -p spaceport-gpui --features rex-terminal-preview
bash docs/spaceport/tools/probe-rex-macos.sh '/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex' --interactive
```

The launcher creates one private Rex server and opens the Mac app on its only terminal.
It never types, changes the prompt or takes screenshots. The shell cannot access personal files or the network.
Keep both printed directories private. The app uses a separate home and control socket.
Type `echo $$` in Spaceport. Close the window and answer `y` in the launching terminal.
Check the same PID with `echo $$` after Spaceport reopens. To end the probe, close the window and answer `n`.
The launcher stops its own Rex server when the probe ends. Use this shell only for disposable work.

For the separate scripted desktop check, use Bash, Vim and jq.

```sh
cargo build --locked -p spaceport-gpui --features integration-test
bash docs/spaceport/tools/probe-rex-macos.sh '/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex' --desktop
```

The check opens an isolated Spaceport window, types into a disposable shell and captures native frames under `shots/`.
It checks two terminal sizes, opens Vim read-only, returns to the shell and confirms the child survives detach.
The probe then stops its test server. Keep the printed directory private.
Both paths require a fresh local fixture. The default build rejects interactive requests.

On macOS and Linux, a worker can call `control::Terminal::attach` on two verified fixture streams.
Supply the independently checked identity and exact session and block IDs.
The worker refuses occupied sessions and requests size ownership without taking another client's claim.
Rex's ordered data channel supplies the initial screen, subsequent output, and resize boundaries.
Only the dedicated control connection writes keys, requests size changes, and reports focus.
The observer and SSH sidebar preview remain read-only.

### Switch between disposable Linux shells over SSH

Use an authorized test box with a verified SSH host key, Bash, jq and the installed Rex server.
Set `test_host` to the SSH destination. Use a direct login without extra forwards or remote commands.

```sh
cargo build --locked -p spaceport-gpui --features rex-terminal-preview
bash docs/spaceport/tools/probe-rex-ssh.sh "$PWD/target/debug/spaceport" "$test_host" --interactive
```

This mode starts a separate Rex server under a private temporary directory on the box.
The two shells have the SSH account's permissions. They do not share an existing Rex session.
Spaceport checks the remote server identity through the SSH forward before it sends terminal input.
Select Build or Review in Workspaces to switch keyboard focus.
Both stay connected. Type `echo $$` and `pwd` in each shell to compare process IDs and directories.
Use the launcher’s printed command to inspect the selected terminal with `rex list --json`.
With that same app and state directory, run `rex focus SESSION_ID BLOCK_ID` to select an open terminal.
Close the window to detach. The launcher checks both process IDs and offers to reopen the shells.
Ending the launcher or losing SSH stops this disposable server. Keep lasting work out of these shells.

For a separate end-to-end check, build with `--features integration-test` and replace `--interactive` with `--check-terminal`.
It clicks the native sidebar rows and checks that a variable in the first shell stays out of the second.
It compares both Linux process IDs and the grid to independent observations.
This check saves no screenshots.

Use a disposable session with one client. The membership check and the write are separate server calls.
Another client could join between them. A write acknowledgment records bytes queued by Rex.
The program may still need to process them.
On any error, drop the attachment on the worker. Never retry a key or reuse a ticket.
Normal shutdown closes both channels and leaves the session running.

## Repeat a read on an existing fixture

To repeat a read against a **disposable, already running, non-activated Unix socket**, set
`rex_binary` and `fixture_socket` to their absolute paths. Use an isolated account and config.
Use a private working directory for the identity file. Set `identity_file` to its absolute path.
Only capture this file from an independently trusted fixture. Never refresh it automatically after a refusal.
Run in Bash from the repository root. Stop if any command fails.

```bash
set -euo pipefail
umask 077
rex_fixture() { "${rex_binary:?}" --autostart=false --server "${fixture_socket:?}" "$@"; }
rex_fixture whoami --json >"${identity_file:?}"
rex_fixture api list --json |
  cargo run --quiet --locked -p spaceport-rex-client --example roster -- --check-api
rex_fixture do --all --fail-fast --json --args "@$identity_file" - \
  <crates/spaceport-rex-client/roster.lua |
  cargo run --quiet --locked -p spaceport-rex-client --example roster
```

Never use a personal server for tests. Never use SSH, a host alias or a socket-activated listener here.
The method check lists only the calls this reader needs. It cannot prove permission to invoke them.
The script requires a single primary Unix listener using peer credentials.
It checks the server version, API revision, socket, host, instance, account, peer user and group on every sample.
These comparisons detect replacement in the fixture. They cannot authenticate a malicious server.

## Read the control stream directly

After the identity and API checks above, use the same verified Unix socket.

```bash
cargo run --quiet --locked -p spaceport-rex-client --example roster -- --native "$fixture_socket" <"$identity_file"
cargo run --quiet --locked -p spaceport-rex-client --example roster -- --follow "$fixture_socket" <"$identity_file"
```

The first command closes after one complete roster. The second follows changes until interruption or failure.
Treat every failure as stale. The example opens the supplied socket directly. Only use an isolated, already verified fixture.
The client checks peer identity, correlates replies and applies status by connection sequence.
It periodically rereads the catalog to recover silent changes. It never reconnects automatically.
See the [ordering rules and bounds](../../docs/spaceport/evidence/rex-r0.md#native-control).

## Replay a recorded control exchange

A capture is one control exchange recorded against a disposable server: every text frame in wire
order, the identity the client verified before it, and the roster that server showed at the time.
`src/replay/` serves those frames to the real control client over an in-memory stream, so a
timing-dependent failure becomes a test that runs in milliseconds, in one thread, against no server.
The module is `#[cfg(test)]`: only this crate's unit tests compile it, and neither the release
library nor the command line carries it.

```bash
cargo test --locked -p spaceport-rex-client --lib replay::
```

Every committed capture replays unbroken: the client publishes the roster the capture expected,
writes each recorded request once, and stops. A plan then breaks one exchange at one named
checkpoint. These seven faults are the failure modes the client has to survive:

- `LossBeforeWrite` — the transport refuses the client's write, so the request never leaves.
- `LossAfterWrite` — the write is accepted and lost; the reply never comes and the request stays fenced.
- `Reorder` — two server frames arrive in the other order, which request correlation refuses.
- `Truncate` — only the first bytes of a frame arrive before the stream ends.
- `HalfOpen` — the stream stays open and silent, so the client ends its own epoch.
- `LateReceipt` — the receipt arrives one turn late and is still unread when the epoch ends.
- `Restart` — the connection ends at the checkpoint, and no reconnect follows.

Nothing here waits for a clock or a thread: a step is either ready or the capture has nothing more
to give. Every report carries the fault, the checkpoint and the seed it ran, so a failure names its
own first divergence. Replaying a capture that carries a credential field, a recognized token prefix
or private key material fails before the stream opens; the test-only `replay::sanitize` helper
redacts the account, host, instance, user, uid, gid and home directory a capture records so it can
be committed at all.

Committed captures live under [`tests/fixtures/replay/`](tests/fixtures/replay/) already sanitized,
and the replay tests check that sanitizing them changes nothing. `spaceport rex` has no `inspect`,
`sanitize`, `replay` or `capture` verb: the harness, its fixtures and helpers such as
`Fixture::decode`, `Fixture::summary` and `replay::sanitize` are reachable from this crate's unit
tests only.

See [`tests/fixtures/replay/README.md`](tests/fixtures/replay/README.md) to add a capture or commit a
minimized regression. A replay is offline evidence about the client. Live, native and
long-running evidence stays with the probes above and the [qualification limits](../../docs/spaceport/evidence/rex-r0.md).

## Measure the decoder's cost

Five tests measure what one restore, one reconnect, one live output batch, one roster read and
one pane projection cost. They are in-process fixtures, so they need no server, socket or window.

```bash
just test-perf-rex
```

Each prints a `PERF rex ...` line and asserts no duration unless `SPACEPORT_REX_PERF_*` names a
budget. The pinned numbers, the runs excluded as noisy and the cells that still need a live server
are in the [baseline note](../../docs/spaceport/evidence/rex-p1-perf-baselines.md).

## Run the failure scenarios

The failures a live session can produce are named once each, with one command apiece. The
whole offline set runs in a second:

```bash
just test-rex-failures
```

It covers a closed control stream, a half-open stream, a truncated frame, a reordered reply, a
sequence gap, a refused request, a changed identity, a fixture restart, a lost receipt on either
side of a write, a cut data channel, a paste without a receipt, a pane another client took, an
event flood and the decoder baselines. The nine scenarios that need a live fixture server, a
native window, a network switch or an overnight sleep are recorded as `not_run`, each with the
command that would run it and the reason it did not. Read the [failure harness
note](../../docs/spaceport/evidence/rex-failure-harness.md) for the isolation contract and the
evidence template, and [`rex-failure-scenarios.json`](../../docs/spaceport/evidence/rex-failure-scenarios.json)
for the machine-readable index.

## Watch changes

Keep the same shell and identity file. Start one official CLI connection and stream complete reads to Rust.

```bash
jq '.watch=true' "$identity_file" >"$identity_file.watch"
rex_fixture do --all --fail-fast --args "@$identity_file.watch" - \
  <crates/spaceport-rex-client/roster.lua |
  cargo run --quiet --locked -p spaceport-rex-client --example roster -- --watch
```

The watcher reads immediately and then once per second. It emits one JSON line per changed roster.
It can miss changes between reads. Silence provides no proof of liveness.
Use Ctrl-C to stop. If the stream ends, treat the last observation as stale.
The reader fails closed on a changed host, instance or user, an older layout revision or incomplete input.
Start a fresh watch explicitly. It never reconnects automatically.

The watcher retains revision numbers for hidden sessions that may return under the same ID.
It stops before exceeding 4,096 distinct session IDs or 1 MiB of ID bytes per connection.

## Check a running Linux fixture from macOS

Use a dedicated test host with a verified SSH host key, a running server and no socket activation.
The remote login needs Bash, `/bin/rex`, `ss`, user systemd and permission to inspect its own listening socket.
The probe requires the user Rex socket unit to be inactive.
Use a direct SSH destination without configured forwards or remote commands.
Set `test_host` and `test_socket` explicitly. The socket must be `/run/user/UID/rex/server.sock` for that login.

```bash
bash docs/spaceport/tools/probe-rex-ssh.sh "${rex_binary:?}" "${test_host:?}" "${test_socket:?}"
```

The default probe reads metadata only. It compares SSH-side identity with the Mac CLI through an OpenSSH Unix socket forward.
It checks the login name and numeric IDs independently and tests both the native and Lua watches on tunnel loss.
Append `--trust` to test unknown and changed host keys, altered identities and an isolated Linux activation listener.
This mode requires an ED25519 host key and `systemd-socket-activate`. It never opens the forward.
It checks the running process, disables autostart and tests a missing sibling socket.
It closes the tunnel during a watch, checks stale state and verifies the same server still responds.
Linux may advertise an additional Unix login listener. The probe uses only the primary peer listener.
Keep the printed fixture directory private. The evidence describes the [scope and limits](../../docs/spaceport/evidence/rex-r0.md#macos-to-linux-over-ssh).

Only on an authorized disposable server, append `--exercise` to create a synthetic session.
If app clients are connected, use a fixture where those clients follow newly created sessions.
The probe waits for their exact IDs before comparing membership and layout.
The driver uses Linux `/bin/timeout` to bound its shell. It sends Enter to that terminal and destroys that session.
The driver checks the session ID, label, sole block, membership and status before each mutation.
These checks cannot make a later write atomic. Keep other writers off the fixture.
If a write fails, inspect the private receipt and server state before cleanup. Never replay an uncertain write.

## Replay one terminal's recorded status

From the repository root, replay the sanitized capture without a running Rex server.

```bash
set -o pipefail
jq -c '.events[]' docs/spaceport/evidence/rex-revision-31.json |
  cargo run --quiet --locked -p spaceport-rex-client --example roster -- \
    --trace-status session:fixture block:fixture
```

Each output line shows the current records and their aggregate attention after a change.
The input must contain only complete status events from one terminal, starting empty on one connection.
The reader rejects different targets, lines over 64 KiB and more than 256 simultaneous records.
End of file ends the trace. It does not prove the capture contains every report.
Never combine the trace with watch samples. Neither CLI stream carries the sequence needed for that handoff.

## Keep working across Rex builds

Servers upgrade on their own, so one Spaceport run can observe a device on this build,
one that was upgraded first, and one still on the older build.
Each device is negotiated on its own and answers for itself.

| What this client needs | Value | On another value |
| --- | --- | --- |
| API revision | `31`, agreed in the handshake. A newer server may keep serving it | the device is refused as `incompatible_api` before any read is trusted. A sample taken through Rex's own CLI has no handshake with this client, so it proves only that the server speaks 31 or later |
| Server version | 1 to 128 bytes, including a non-whitespace character and no control characters | `rex doctor` reports `changed_identity` for invalid text. The version number alone never causes a refusal. `rex doctor` marks a version nobody has checked as `untested` |
| Control protocol | `rex.control.v1` | the connection closes before the handshake completes |
| Methods | the calls in `src/api.rs` and the terminal's `program_status` | `--check-api` names the one a catalog lacks, and a server answering `method_not_found` is `incompatible_api`, not an unreachable device |
| A field this client does not know | any | ignored, so a server that adds one keeps every read it already had |

An advertisement is only a claim. `rex api list --json` says which methods a build offers,
and no read or write is allowed because of it: the identity, the roster and the attachment
are each checked against this client's own rules. An unknown method in a catalog is dropped
rather than guessed at, and one missing method removes the read that needs it,
not the methods beside it.

A device's abilities come from what this app proved here and now, never from what a server
advertises and never from what another channel proved:

| Action | Proof this client needs |
| --- | --- |
| `observe` | a roster verified in this epoch |
| `screens` | a fresh sample from the screen exporter |
| `input` | a live shared attachment |
| `resize` | the same live attachment |
| `history` | the same live attachment |
| `create` | a live roster, plus Rex's own receipt for the session it makes |

An action names the first proof it lacks, so a device with no roster refuses every action
with `no_roster`. A roster is never proof that a key reaches a shell either: `spaceport rex doctor`
reports `input`, `resize` and `history` with `no_attachment` on a device it can only read, and the
whole record is read when the report is made, so a reconnect or a new server instance recomputes it.
A pane that loses its attachment stops taking keys; nothing queued is replayed to the next one.

| Transport | Observe and screens | Input, resize and history | Create |
| --- | --- | --- | --- |
| Local Unix socket | yes | yes, with an attachment | yes |
| Tailscale HTTPS | yes, after the published URL and tailnet user are verified | yes, with an attachment | yes |
| SSH forward | yes, after both logins and the server identity are verified | yes, with an attachment | yes |

The app attaches a terminal only on macOS and Linux; other platforms answer a `rex` command with a refusal.

Fixture versus live coverage: the decoder, roster, control, attachment and replay fixtures
in this crate cover unknown fields, missing methods, another revision and a lost channel with
no server at all. The probes above are the live half, on disposable servers only:
`probe-rex-macos.sh --terminal` covers history and cells,
`--desktop` covers typing and resize across two window sizes,
`--spaces` covers passive screens, and `probe-rex-ssh.sh --exercise` covers creating one session.
No live run of this matrix is recorded yet for Tailscale HTTPS or for a mixed-version fleet;
the evidence lines in [the R0 note](../../docs/spaceport/evidence/rex-r0.md) say which of these
have run and which are still fixture-only.

## Reading the result

Each block retains its session context and native ID. Duplicate labels are fine.
The block's optional host ID describes where it runs. Never infer it from the server.
Placed blocks carry both a window and a layer ID. Detached blocks carry neither.
`attention` reports the most urgent child or root state. Blocked sorts first, then error, working, done, idle and unknown.
The full list preserves simultaneous reports. A silent terminal shows unknown. Other creators have null attention.
The reader accepts an empty Lua table for a list and refuses a nonempty object.
It rejects responses over 1 MiB. This limit applies to Rust input only.

After collecting all blocks, the script rereads terminal records, layout revisions and the ordered session IDs.
If any disagree, it discards the entire read and starts over on the same connection.
After three unsuccessful passes it stops. A bad identity, missing reply or invalid placement still fails immediately.
Matching reads can miss changes between calls. They cannot authorize actions or establish a live event boundary.
See the [qualification limits](../../docs/spaceport/evidence/rex-r0.md).
