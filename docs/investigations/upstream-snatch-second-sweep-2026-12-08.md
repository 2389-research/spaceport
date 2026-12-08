# Upstream snatch — second sweep, 2026-12-08
Range `e43c8fd329b..83f6c7b64b4` on `upstream/main`: 1,386 commits, 563 bug-shaped, 434 with a path in our tree. I rebuilt the list (`git log
--no-merges` + `fix`/`perf` → 563, matching `/tmp/census-fixes.txt`), dropped the 65 the first shortlist ranked, and read 36 patches by cost, not subject. Nothing here re-ranks the 65.
## Cluster map
Fix count = bug-shaped in-scope commits touching that crate; a multi-crate commit counts in each.

| upstream crate | fixes | ours | note |
| --- | ---: | --- | --- |
| `sheprd-gpui` | 370 | yes | dominates upstream churn; not a focus crate |
| `sheprd-acp` | 36 | yes | bridges + session; our closest parity |
| `sheprd-client` | 34 | yes | SSH, transport, endpoints |
| `sheprd-remote` | 21 | yes | cloud deploy, not our surface |
| `sheprd-chat-protocol` | 12 | yes | wire/model |
| `sheprd-core-client` | 8 | yes | Herdr 2 client |
| `sheprd-control-protocol` | 7 | yes | CLI protocol |
| `sheprd-terminal` | 4 | yes | emulator |

Dropped at the fork, so out of scope: `remote-control`, `tmux`, `demo`, `notify`, `automate`, `orchestrator`, `relay*`, `rex`, `vcs`, `github`
(and `backend`, 1). `spaceport-live` and `spaceport-endpoint`, both named focus crates, take **zero** upstream fixes: upstream keeps that code inside `sheprd-gpui`, where 370 of 434 land.
## Second sweep findings
Worst first; both commands per block, output pasted from this checkout. Size is the port estimate.
### 1. A chat's socket costs 5 descriptors and nothing raises the limit (`fa2e09636b`)
Upstream shares one `Arc<UnixStream>` across Reader/Writer/Closer and raises `RLIMIT_NOFILE` to 10240: 5 FDs per ACP chat exhausts macOS launchd's
256 soft limit at ~50 chats, then relays and lock files fail too. Ours still splits by `try_clone` and clones the closer per link.
`crates/spaceport-client/src/private_endpoint/unix.rs:48`, `:93`, `crates/spaceport-chat-core/src/link.rs:134`, `:215`, `:337`, `crates/spaceport-acp/src/relay.rs:26`, `attach.rs:146`. Size **S**.
```
$ rg -n "try_clone" crates/spaceport-client/src/private_endpoint/unix.rs
50:            Reader(self.0.try_clone()?),
51:            Writer(self.0.try_clone()?),
93:    pub fn try_clone(&self) -> io::Result<Self> {
94:        Ok(Self(self.0.try_clone()?))
$ rg -rn "RLIMIT_NOFILE|setrlimit|rlimit" crates/
(no matches)
```
### 2. A Pi turn ends at `agent_end`, so a provider retry wedges the chat (`ad30e449d3`)
Upstream ends the prompt at `agent_settled`, not each `agent_end`, and sends prompts with `streamingBehavior: "followUp"`. Ours ends it at every
`agent_end`, so after a `413` Pi retries and compacts while the chat says Failed, the pane reads idle and the next prompt is refused
"Agent is already processing" — a lost turn reachable from data. `crates/spaceport-acp/src/pi/bridge.rs:434`, `.../bridge/turn.rs:66`. Size **M**.
```
$ rg -n "agent_settled|streamingBehavior|streaming_behavior" crates/spaceport-acp/src/
(no matches)
$ rg -n '"agent_end" =>' crates/spaceport-acp/src/pi/bridge.rs
434:            "agent_end" => self.finished(message.get("messages")),
```
### 3. An `ssh -G` child that has exited is still waited on forever (`a4372e6496`)
Upstream bounds both pipe readers by deadline and cancellation, with a 50 ms grace after the child exits, because a `Match exec` helper
inherits the pipes and keeps them open. Ours bounds only `wait::exit`, then joins the reader with no deadline: such a host never
resolves, a thread leaks per attempt, and `RESOLVE_TIMEOUT` does not cover it. `crates/spaceport-client/src/ssh.rs:313` (join), `:304`, `:247`. Size **S**.
```
$ rg -n "reader.join" crates/spaceport-client/src/ssh.rs
313:    let output = reader.join().map_err(|_| Error::Closed)??;
$ rg -n "GRACE|ReaderGuard|readers" crates/spaceport-client/src/ssh.rs
(no matches)
```
### 4. Nothing trims pictures out of a Pi request (`770b0dbe71`)
Pi compacts by tokens, but screenshots weigh more in bytes: 83 of them made a 34 MB request at ~842K of 1M tokens and the provider
answered `413 request_too_large`. Upstream ships a Pi extension that leaves the oldest pictures out past 16 MB; we have no extension
and no byte bound, so that failure is our default — and finding 2 is what it then does. `crates/spaceport-acp/src/pi/` holds only these. Size **M/L**.
```
$ ls crates/spaceport-acp/src/pi
bridge
bridge.rs
long
long.rs
tools.rs
$ rg -rn "images.js|--extension|16 MB|8 MB" crates/spaceport-acp/src/
(no matches)
```
### 5. Claude's `conversation_reset` is dropped, so `/clear` lies (`8dfca6c8cc`)
After `/clear` Claude continues under a new session id and says `conversation_reset`. Upstream reports the reset, empties the context
meter, re-sends notes with the next prompt, and moves its id and resume record. Our bridge has no arm for it: the chat shows the old
conversation as live, the meter keeps its old size, and a resume reopens the discarded session. `crates/spaceport-acp/src/claude/bridge.rs:134`. Size **M**.
```
$ rg -rn "conversation_reset" crates/
(no matches)
```
### 6. Every saved host signs in at once (`37317b41b8`, `b19afab0f9`)
Upstream admits four shared SSH logins at a time and starts each one's deadline on its turn, because a security key takes one touch
per login: with ten or more hosts the later logins expired at 30 s and failed together. Our registry starts a master per (target, lane)
with no gate, and a waiting command's deadline runs while it waits. `crates/spaceport-client/src/ssh/mux/shared.rs:301` (`start`), `:76`. Size **M**.
```
$ rg -n "sign_in|signin|SIGN_INS|Gate" crates/spaceport-client/src/ssh/mux/shared.rs
(no matches)
```
### 7. `ssh` is spawned by bare name on a PATH of its own (`82a8c6599c`, `9ed4ad247c`)
With a custom `PATH` and a bare program name, std cannot use `posix_spawn` and forks the whole threaded GUI for every `ssh` and `ssh-keygen`;
upstream resolves the absolute path as `exec` would and stops at a relative `PATH` entry instead of skipping past it. We fork per spawn,
and a relative entry silently changes which `ssh` runs. `crates/spaceport-client/src/environment.rs:36`. Size **S**.
```
$ rg -n "fn absolute|fn find_on" crates/spaceport-client/src/environment.rs
(no matches)
```
### 8. A shared master is keyed by target string, never by identity (`37628b6bb0`, `c5e6435d9b`)
Upstream keeps every `ssh -G` option in the master's identity, byte-exact for path-valued ones, so any difference in credentials, proxy,
or algorithms stays isolated (fail-closed). Our key is the raw target plus lane: a master started under one identity serves later commands
for that target until a host-key toggle or a reconnect retires it, and a config edit is never seen. `ssh/mux/shared.rs:76`. Size **L**, DIVERGED.
```
$ rg -n "^type Key" crates/spaceport-client/src/ssh/mux/shared.rs
76:type Key = (String, Lane);
$ rg -n '"-G"' crates/spaceport-client/src/ssh/mux.rs crates/spaceport-client/src/ssh/mux
(no matches)
```
## What I did not read
91 fixes touch a focus crate and are not in the first shortlist; I read 36 (cheapest first: 1–4 paths before 8+, a module we still have
before one upstream created). The 55 unread are mostly modules we never had — `deliver/`, `config_migration`, `locks`, `steer_hook`,
`inventory`, `draft`, notifications — where a port is a feature, not a fix.
## Verdict
Cost-first ranking does hide severity here, though not by unlucky sampling: path count predicts port cost, not risk, and five of the eight
findings above sit in modules we own behind subjects that never say crash, lost, or panic. The first shortlist was vocabulary-bound rather
than wrong — it found what its words could reach.