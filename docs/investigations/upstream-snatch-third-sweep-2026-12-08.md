# Upstream snatch — third sweep, 2026-12-08

## Coverage

Range `e43c8fd329bbd88dbd2926dec17aac46e2a59ee2..83f6c7b64b4c41ab9a4d647d7269c236129d4b86` (`upstream/main`). I read 55 patches left by the second-sweep cut, in ownership order: `sheprd-acp` 24, `sheprd-chat-protocol` 3, `sheprd-client` 17, `sheprd-core-client` 4, `sheprd-terminal` 2, `sheprd-control-protocol` 5. Mixed patches were judged from those crates' hunks first; a `sheprd-gpui` hunk counted only when its exact renamed file survives here. Exact commits already represented by issues #449–#469 were excluded, not re-triaged. No additional crash/panic-subject GPUI patch remained (the only one is `c75192049a`, already #459).

Sampling rule: every remaining focus-crate patch with more than four changed paths, plus smaller patches whose exact focus-crate implementation survives here. This deliberately spends the third sweep on ownership and reachable mechanisms, not subject words or nominal port size.

## Findings

### 1. Herdr 2 input waits behind a 10 ms socket read (`be25b9900c`)

Outbound frames only enter a channel; the connection worker has no descriptor wake and blocks in `read` until `POLL`, so typed keys and control frames can wait a full 10 ms (and framed bytes read past hello wait for that first timeout). Ours: `crates/spaceport-core-client/src/connection.rs:32`, `:715`; `crates/spaceport-core-client/src/stream.rs:187`, `:192`. Size **L**, **ABSENT**.
```
$ rg -n 'waker|wake::|as_fd|IDLE_WAIT' crates/spaceport-core-client/src/{connection,stream}.rs crates/spaceport-core-client/src/backend/terminal.rs
(no matches)
$ rg -n 'POLL|fn serve\(|struct Link|fn send\(' crates/spaceport-core-client/src/{connection,stream}.rs
crates/spaceport-core-client/src/connection.rs:32:pub(crate) const POLL: Duration = Duration::from_millis(10);
crates/spaceport-core-client/src/connection.rs:715:    fn serve(&mut self) -> Result<()> {
crates/spaceport-core-client/src/stream.rs:187:pub(crate) struct Link {
crates/spaceport-core-client/src/stream.rs:192:    pub(crate) fn send(&self, channel: u32, kind: Kind, payload: &[u8]) -> Result<()> {
```

### 2. Provider sign-out is reported as an ordinary failed turn (`79cfc0a709`)

Claude, Codex, and Pi turn their provider-specific authentication refusals into generic failures, so the session's existing `auth_required` path never explains how to sign in. Ours: `crates/spaceport-acp/src/claude/bridge.rs:312`, `codex/bridge.rs:484`, `pi/bridge.rs:331`, `session/agent.rs:127`. Size **M**, **ABSENT**.
```
$ rg -n 'authentication_failed|401 Unauthorized|No API key found|prompt_refused|signed_out_reason' crates/spaceport-acp/src
(no matches)
$ rg -n 'Err\(message\).*failure|out::failure\(error\)|Codex.s turn failed' crates/spaceport-acp/src/{claude,codex,pi}/bridge.rs
crates/spaceport-acp/src/claude/bridge.rs:312:            (Err(message), _) => Err(failure(message)),
crates/spaceport-acp/src/codex/bridge.rs:484:                .unwrap_or("Codex's turn failed.")
crates/spaceport-acp/src/pi/bridge.rs:331:                    turn::Effect::Completed(id) => vec![out::reply(id, Err(out::failure(error)))],
```

### 3. A user-named numeric tab is overwritten by the next prompt (`73e45aaff7`)

Every all-digit label is assumed to be Herdr's generated tab number; upstream now verifies the tab's actual index before replacing it. Ours: `crates/spaceport-acp/src/herdr/naming.rs:26`, `herdr.rs:334`. Size **S**, **ABSENT**.
```
$ rg -n 'number_like|numbered_label' crates/spaceport-acp/src/herdr.rs crates/spaceport-acp/src/herdr/naming.rs
(no matches)
$ rg -n 'ascii_digit|replaceable' crates/spaceport-acp/src/herdr/naming.rs
26:pub(super) fn replaceable(current: &str, agent: &str, given: Option<&str>) -> bool {
29:        || (!current.is_empty() && current.bytes().all(|byte| byte.is_ascii_digit()))
```

### 4. Tilde-fenced code is parsed as terminal-view directives (`0a02dbb024`)

The terminal chat view recognizes only triple backticks; inside `~~~` fences, directive-looking lines still reach `directive_fallback` and can disappear instead of showing as code. Ours: `crates/spaceport-acp/src/tui/lines.rs:176`, `:178`. Size **S**, **ABSENT**.
```
$ rg -n 'struct Fence|number_like|marker.*~' crates/spaceport-acp/src/tui/lines.rs
(no matches)
$ rg -n 'starts_with\("```"\)' crates/spaceport-acp/src/tui/lines.rs
178:        if raw.trim_start().starts_with("```") {
```

## Checked and clean

- `174572b7dc` **HAVE (diverged)** — our client already fences every correlated request and lets only the pipelined activation pass (`spaceport-client/src/session.rs:463-466`); endpoint activation is renewed rather than reconnecting around the in-flight request (`endpoint/polling.rs:279-313`).
- `bc1a94e234` **HAVE (diverged)** — local agent discovery runs every tick and starts only once `Program::Found` exists (`chat/harnesses.rs:146-166`); unknown agent lines are skipped with `filter_map` (`:29-34`).
- `59aa470d3a`, `64c9987025` **HAVE by stricter flow** — our HTML fence is inert until the explicit `.on_click` at `chat/view/embeds.rs:88`, is capped at 4 MiB (`chat/page.rs:97`, `:115-116`), and our widgets are bounded declarative data, not executable Luau.
- `318b2c76d7`, `bf5e0d2d45`, `e2278df5c1` **DIVERGED clean** — the upstream lock and `steer_hook` subsystems do not exist here; `find crates/spaceport-acp/src -name 'locks.rs' -o -name 'steer_hook*'` prints nothing.
- `23a9c177ce`, `7457f3365f` **DIVERGED clean** — no shared-draft or rail wire surface: `rg -n 'DraftSync|SetDraft|RailAction' crates/spaceport-{acp,chat-protocol,gpui}/src` prints no matches.
- `90d0ee332f`, `f01ff96968` **DIVERGED clean** — this fork has no terminal graphics module to answer kitty image queries; `spaceport-terminal/src/cells.rs:78` deliberately emits `graphics: Vec::new()`.
- `180a597b1d`, `835ef4c27a`, `a1c7dc1a63`, `e69d6b76b9` **DIVERGED clean** — the upstream Spaces/closed-space/chat-switch/remote-brief CLI operations are not in this control protocol; porting them would add removed product surface, not repair ours.

## Verdict

The queue is searched to defensible depth for the six named ownership crates: all 55 patches left by the second sweep's cost cut that could still hide a focus-crate mechanism were read, and the four reachable misses above are independent of issues #449–#469. A fourth sweep would no longer be a focus-crate sweep: it should group non-crash `sheprd-gpui` fixes by exact surviving file (chat rendering, endpoint polling, window/input, settings persistence), then read those groups by file ownership. It should not reopen absent `deliver`, migration, locks, steer-hook, rail, draft, graphics, Spaces, notification-service, relay-control, or tmux product surfaces unless that product decision changes.
