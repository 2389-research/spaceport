# Upstream snatch mechanisms — seven fork port targets

Extracted from `/Users/clint/code/spaceport`, remote `upstream` = `https://github.com/sheprd-labs/sheprd.git`.

**Two deviations from the brief, both verified, neither changing a target:**

1. `git rev-parse upstream/main` is **`e43c8fd329bbd88dbd2926dec17aac46e2a59ee2`**, not `9361523a9869`. `9361523a98` exists as a commit ("Merge pull request #1775 … perf/automate-sqlite-wal-concurrency") and is an ancestor; the fetched ref has simply moved on. All seven commits below were read from the current `upstream/main`, and each of the six merge shas named in the brief resolved exactly as titled.
2. **There is no PR #1185.** `git log upstream/main --merges` has no `#1185`; the numbering skips from #1184 to #1186. #1185 landed as a **squash commit, `b58b6b712fb34e0b86b0161ae467803c390d4ee9`**, subject `fix(herdr-2): end a closed tab's terminals and keep panes through a reconnect`, which matches our own triage row (`docs/investigations/upstream-snatch-triage-2026-11-30.md:145`, `:291`). That commit is used below.

Method note: `git show <merge>` prints no diff for these merges, so every diff was taken with `git diff <sha>^1 <sha>`.

---

## PR #1621 — fix(acp): keep a chat open when the agent sends a very long line

Merge sha `7fa6ab1a2624b1d884009f3c6a54fc0071da9fdc` (branch `fix/acp-oversized-lines`), merged Tue Nov 24 2026.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-acp/src/error.rs` | **removes** `Error::LineTooLong { limit: usize }` |
| `crates/sheprd-acp/src/rpc.rs` | `MAX_LINE` → `BUFFERED_LINE`; new `Lines::Long`; `spawn_lines` reworked; new `LineRest` reader; `classify` split into `classify` + `classify_value` |
| `crates/sheprd-acp/src/harness.rs` | new default trait method `Translator::read_long`; `Reach::poll` handles `Lines::Long` |
| `crates/sheprd-acp/src/pi.rs` | `mod long;` |
| `crates/sheprd-acp/src/pi/bridge.rs` | `impl Translator::read_long` → `super::long::read` |
| `crates/sheprd-acp/src/pi/long.rs` | **new (125 lines)** — a streaming `serde` deserializer for pi's longest lines |
| tests | `harness/tests.rs`, `pi/bridge/tests.rs`, `pi/long/tests.rs` (new), `rpc/tests.rs` |

### (b) The mechanism

**Trigger.** `spawn_lines` read each line into a `Vec<u8>` behind `.take(MAX_LINE as u64 + 1)`; a line over the cap was not a skipped line but a fatal read error:

```rust
/// The longest line the agent may send.
pub(crate) const MAX_LINE: usize = 16 * 1024 * 1024;
...
Ok(_) if line.len() > MAX_LINE => {
    break Some(Error::LineTooLong { limit: MAX_LINE });
}
```

That ended `Lines` with a `Some(Error)`, which became `Inbound::Closed(Some(..))` — the chat closed. pi makes this reachable in normal operation: `agent_end` repeats every message of the run, screenshots and all, and `message_end`/`turn_end` repeat a message with its tool results.

**The fix has two halves.**

*Half one — no line is too long, it is streamed.* The constant is replaced by a much smaller buffering threshold and a new `Lines` variant:

```rust
/// The longest line read whole before it is parsed. A longer one is parsed as
/// it streams, so a line of any length costs only what is kept of it, never
/// its raw bytes besides.
pub(crate) const BUFFERED_LINE: usize = 1024 * 1024;
```

```rust
pub(crate) enum Lines<'a> {
    Line(&'a [u8]),
    /// A line longer than [`BUFFERED_LINE`], to read as it streams. Whatever
    /// of it is left unread is skipped.
    Long(&'a mut dyn Read),
    /// The output ended, cleanly or with why it could not be read.
    End(Option<Error>),
}
```

`spawn_lines` now distinguishes "over the buffer **and** no newline yet" from "a complete line that happens to be long":

```rust
Ok(_) if line.len() > BUFFERED_LINE && line.last() != Some(&b'\n') => {
    let mut rest = LineRest::new(&mut reader);
    // Buffered again, since a parser reads a stream a byte at a time.
    let handled = handle(Lines::Long(&mut BufReader::new(
        (&line[..]).chain(&mut rest),
    )));
    if let Err(error) = rest.skip() {
        break Some(error.into());
    }
    handled
}
Ok(_) => handle(Lines::Line(&line)),
```

`LineRest` is the load-bearing piece: it yields the remaining bytes up to and including the newline, then `skip()` drains whatever the parser did not read (`std::io::copy(self, &mut std::io::sink())`) so the next line starts clean. A line left half-read is therefore skipped to its end, not parsed as the next message.

*Half two — the parser is asked to keep only what it uses.* The generic path parses JSON straight off the stream, and translators may narrow that:

```rust
// harness.rs
/// A line longer than [`rpc::BUFFERED_LINE`], read as it streams on the
/// reader's thread: as much of the message as [`Self::on_harness`] reads,
/// or `None` to skip it. All of it by default.
fn read_long(line: &mut dyn Read) -> Option<Value>
where
    Self: Sized,
{
    serde_json::from_reader(line).ok()
}
```

pi overrides it to keep only four fields per message and to ignore `toolResults` wholesale (`pi/long.rs`):

```rust
/// The fields of a message the bridge reads, in `Bridge::event` and
/// `Bridge::finished`.
const READ: [&str; 4] = ["role", "stopReason", "errorMessage", "usage"];
```

Its `KeptVisitor::visit_map` inserts those keys and calls `map.next_value::<IgnoredAny>()` for everything else, so a repeated 8 MiB screenshot is skipped token by token and never materialized.

`rpc::spawn_reader` gained the matching arm — `serde_json::from_reader(line).ok().and_then(classify_value)`, achieved by splitting the old `classify` into `classify(&[u8])` and `classify_value(Value)`.

**Constants introduced:** `BUFFERED_LINE = 1024 * 1024` (replacing `MAX_LINE = 16 * 1024 * 1024`); `MAX_ARGS` is *not* this PR (see #1314).

### (c) Tests upstream added

- `crates/sheprd-acp/src/rpc/tests.rs`: `a_line_of_any_length_is_read_and_one_that_is_not_json_skipped`, `a_line_left_half_read_is_skipped_to_its_end`.
- `crates/sheprd-acp/src/harness/tests.rs`: `a_harness_line_too_long_to_buffer_still_reaches_the_translator`.
- `crates/sheprd-acp/src/pi/bridge/tests.rs`: `a_run_too_long_to_buffer_ends_the_turn_as_the_whole_line_would`.
- `crates/sheprd-acp/src/pi/long/tests.rs` (new): `a_run_keeps_how_each_message_stopped_and_drops_its_pictures`, `a_turn_drops_its_tool_results_and_keeps_everything_else`, `a_message_that_is_not_one_of_pis_is_kept_as_it_came`, `a_line_that_is_not_json_is_skipped`.

### (d) Our fork's paths

`sheprd-acp` → **`spaceport-acp`**, same file names: `crates/spaceport-acp/src/{error.rs,rpc.rs,harness.rs}`, `crates/spaceport-acp/src/pi/{bridge.rs}` + a new `pi/long.rs`, tests at `crates/spaceport-acp/src/rpc/tests.rs`, `harness/tests.rs`, `pi/bridge/tests.rs`, `pi/long/tests.rs`.

Absence confirmed in our fork: `crates/spaceport-acp/src/rpc.rs:20` still has `pub(crate) const MAX_LINE: usize = 16 * 1024 * 1024;`, `:105` the `.take(MAX_LINE as u64 + 1)`, `:109-110` the `LineTooLong` break, and `crates/spaceport-acp/src/error.rs:42` the `LineTooLong { limit: usize }` variant. Our `rpc.rs` is 181 lines, so the port fits the file ceiling.

---

## PR #1471 — fix: end a keep-awake hold until agents finish while a host stays offline

Merge sha `f25600e23ae3f1ea2f70d972039ecd39e7d88ba7` (branch `fix/caffeine-offline-host`, author bragboy), merged Fri Nov 20 2026.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-gpui/src/caffeine.rs` | `Caffeine::working` retyped; `observe` signature and body rewritten |
| `crates/sheprd-gpui/src/caffeine/work.rs` | `Work::of` narrowed from an iterator of snapshots to one snapshot |
| `crates/sheprd-gpui/src/window/status_bar.rs` | `observe_agent_work` builds `(endpoint.id, work)` pairs instead of one merged `Work` |
| tests | `caffeine/tests/offline_host.rs` (new, 103 lines), `tests/until_agents.rs`, `tests/work.rs`, `tests/right_click.rs`, `tests.rs` |

### (b) The mechanism

**Trigger.** `Work` was folded across *all* endpoints first, and `Unknown` was sticky:

```rust
pub(crate) fn of<'a>(
    snapshots: impl IntoIterator<Item = Option<&'a ClientShellSnapshot>>,
) -> Self {
    let mut work = Self::Idle;
    for snapshot in snapshots {
        match snapshot {
            Some(snapshot) if ... Working ... => return Self::Working,
            Some(_) => {}
            None => work = Self::Unknown,
        }
    }
    work
}
```

and `observe` then kept the hold on `Unknown` ("A reconnecting endpoint's agents are likely still running"). So one host that is enabled but **never connects** pins `Work::Unknown` for the whole window forever, and an `UntilAgentsFinish` keep-awake never ends. The old state was also per-window only — `working: HashSet<WindowId>` — so the fix can't be made at the fold.

**The fix: track work per (window, endpoint) instead of per window.**

```rust
/// Each window's endpoints whose agents were last seen working. Kept per
/// endpoint so one that cannot be read holds only what it was doing: a
/// host that never connects keeps nothing awake for the others.
working: HashSet<(WindowId, String)>,
```

`Work::of` becomes single-endpoint (`of(snapshot: Option<&ClientShellSnapshot>)`), and `observe` takes the endpoint list and reconciles by retain-then-insert:

```rust
pub(crate) fn observe<'a>(
    window: WindowId,
    endpoints: impl Iterator<Item = (&'a str, Work)> + Clone,
    cx: &mut App,
    report: impl FnOnce(crate::Error, &mut App) + 'static,
) {
    let working = &mut cx.default_global::<Caffeine>().working;
    let before = working.len();
    working.retain(|(id, endpoint)| {
        *id != window
            || endpoints
                .clone()
                .any(|(listed, work)| listed == endpoint && work != Work::Idle)
    });
    let finished = working.len() < before;
    for (endpoint, work) in endpoints {
        // Looked up before inserting, so a busy frame allocates nothing.
        let known = working
            .iter()
            .any(|(id, known)| *id == window && known == endpoint);
        if work == Work::Working && !known {
            working.insert((window, endpoint.to_owned()));
        }
    }
    if finished {
        settle(cx, report);
    }
}
```

Three states now mean three different things, and the predicate `work != Work::Idle` is what ends the hold:

- `Working` — insert (or keep) this endpoint's entry.
- `Idle` — drop this endpoint's entry.
- `Unknown` — **keep what this endpoint last showed**. A host that was working and then drops keeps the hold (`Unknown != Idle`); a host that never connected was never inserted, so it holds nothing. An endpoint no longer listed (disabled or removed) is dropped by `retain`, which is the "a disabled host stops counting" case.

`status_bar.rs` no longer folds; it hands the iterator through:

```rust
let endpoints = self
    .endpoints
    .iter()
    .filter(|endpoint| endpoint.enabled)
    .map(|endpoint| {
        let snapshot = endpoint
            .live
            .snapshot
            .as_deref()
            .filter(|_| endpoint.live.status.is_connected());
        (endpoint.id.as_str(), crate::caffeine::Work::of(snapshot))
    });
let report = Self::caffeine_report(cx);
crate::caffeine::observe(window.window_handle().window_id(), endpoints, cx, report);
```

The `install` cleanup gained the destructuring: `.retain(|(id, _)| open.iter().any(|window| window.window_id() == *id))`.

**Constants/thresholds introduced:** none.

### (c) Tests upstream added

`crates/sheprd-gpui/src/caffeine/tests/offline_host.rs` (new): `a_host_that_never_connects_does_not_keep_the_hold`, `a_host_that_never_connects_is_nothing_to_wait_for`, `a_host_that_drops_while_working_keeps_the_hold`, `a_disabled_host_stops_counting` — all `#[gpui::test]`, with helpers `observe_endpoints` and `until_agents_finish(cx, log, reports)`. Existing `tests/until_agents.rs`, `tests/work.rs` and `tests/right_click.rs` were adjusted to the new `observe`/`Work::of` signatures.

### (d) Our fork's paths

`sheprd-gpui` → **`spaceport-gpui`**: `crates/spaceport-gpui/src/caffeine.rs`, `crates/spaceport-gpui/src/caffeine/work.rs`, `crates/spaceport-gpui/src/window/status_bar.rs`; tests under `crates/spaceport-gpui/src/caffeine/tests/` with a new `offline_host.rs`.

Absence confirmed in our fork: `crates/spaceport-gpui/src/caffeine.rs:91` is still `working: HashSet<WindowId>,`, `:172` still `pub(crate) fn observe(` taking a single `Work`, and `crates/spaceport-gpui/src/caffeine/work.rs:19` still `pub(crate) fn of<'a>(snapshots: impl IntoIterator<...>)`. Our `work.rs` is 39 lines, so the rewrite is cheap.

---

## PR #1448 — fix(badge): leave settled and snoozed rows out of the Dock count

Merge sha `a9e37dc1c33ea96f111628d9f8023fb163accb12` (branch `fix/badge-skips-held-rows`, author l3ocifer), merged Thu Nov 19 2026.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-gpui/src/app_badge.rs` | `Shown.silent` → `Shown.aside`; new `CoreAgent`; `Contribution.core_from`/`core_wakes`/`revisions`/`wakes`; new `needs_user`, `held`, `held_at`; `sync_core` re-signatured |
| `crates/sheprd-gpui/src/core_terminals/attention.rs` | extracted `count_core_agents`, which now supplies `listed` and a key lookup |
| `crates/sheprd-gpui/src/overview.rs` | re-exports `core_agent_key`, `Hold`, `agent_key` under `#[cfg(any(target_os = "macos", windows, test))]` |
| `crates/sheprd-gpui/src/overview/core.rs` | new `core_agent_key(TerminalInfo) -> Option<Key>` + `key_named`; row construction uses it |
| `crates/sheprd-gpui/src/overview/model.rs` | new `agent_key(endpoint, snapshot, agent) -> Key` + `keyed`; `agent_rows` uses it |
| `crates/sheprd-gpui/README.md` | badge section documents the hold rule |
| tests | `app_badge/tests/holds.rs` (new, 313 lines), `tests/core.rs`, `tests/mutes.rs`, `tests.rs` |

### (b) The mechanism

**Trigger.** The badge counted `Done | Blocked` and subtracted only *mutes* (a muted workspace or tab). The Overview's own Settle and Snooze marks — `Marks`, `Hold`, `State` — were invisible to it, so a settled or snoozed agent still sat in the Dock count.

**The fix, Herdr 1 side.** The per-snapshot exclusion set is renamed and widened, and the agent predicate is factored out:

```rust
/// Whether an agent in `status` needs the user: finished, or waiting.
fn needs_user(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Done | AgentStatus::Blocked)
}
```

```rust
let attention = needs_user(agent.agent_status) && !aside.contains(&agent.pane_id);
```

`held_at` is the load-bearing part — it asks the same `Marks`/`Hold`/`State` question the Overview asks, and it *schedules a wake*:

```rust
fn held_at(
    marks: &Marks,
    key: &Key,
    status: AgentStatus,
    now: SystemTime,
    wakes: &mut Option<SystemTime>,
) -> bool {
    let hold = marks
        .get(key)
        .and_then(|mark| mark.hold(State::of(status), now));
    if let Some(Hold::Snoozed { until }) = hold {
        *wakes = Some(wakes.map_or(until, |wakes| wakes.min(until)));
    }
    hold.is_some()
}
```

The cache must then re-run when a snooze expires on its own, with no other change — hence `Contribution.wakes: Option<SystemTime>` and the guard in `update`:

```rust
if self.revisions == revisions
    && self.wakes.is_none_or(|wakes| now < wakes)
    && self.snapshots.iter()... // same Arcs
{
    return false;
}
```

with `revisions = (mutes.map_or(0, Mutes::revision), marks.map_or(0, Marks::revision))`, so lifting a hold is a change too. `held(marks, endpoint, snapshot, now, wakes)` maps snapshot agents through `crate::overview::agent_key(endpoint, snapshot, agent)` and collects `pane_id`s. `Marks` is read via `Marks::of(cx)` and `now` via `SystemTime::now()` (an explicit user-facing wall-clock read: snooze deadlines are wall-clock).

**The fix, herdr-core side.** `CoreAgent` carries whether the row it names exists, because the stand-in shell's agent has no Overview row and so can never be held:

```rust
pub(super) struct CoreAgent {
    pub(super) terminal: TerminalId,
    pub(super) status: AgentStatus,
    /// Whether the Overview lists the agent as a row, so a mark can hold
    /// it. The stand-in shell's agent has none.
    pub(super) listed: bool,
}
```

`sync_core` now takes `(agents, lists, key: impl Fn(&TerminalId) -> Option<Key>)` and short-circuits on a triple plus a wake:

```rust
let from = (agents, lists, marks.map_or(0, Marks::revision));
if contribution.core_from == from && contribution.core_wakes.is_none_or(|wakes| now < wakes)
{
    return;
}
...
let held = agent.listed
    && marks.is_some_and(|marks| {
        key(&agent.terminal)
            .is_some_and(|key| held_at(marks, &key, agent.status, now, &mut wakes))
    });
```

At the call site (`core_terminals/attention.rs:count_core_agents`), `listed` is `self.core_terminals.tab_of(&info.id).is_some()` — "the rows the Overview lists, as `core_overview_rows` finds them" — and the key closure is `infos.get(terminal).and_then(crate::overview::core_agent_key)`.

`overview/core.rs` needed the key extractable for a terminal rather than a row, so `Key::Agent { endpoint, checkout, agent }` construction was hoisted into `core_agent_key`/`key_named` (endpoint hardcoded `ENDPOINT = "herdr-core"`; `checkout` = `cwd.display()` else `info.id.to_string()`) — the same decomposition on the Herdr 1 side in `model.rs::agent_key`/`keyed`.

**Constants/thresholds introduced:** none. (New `Key`/`Hold`/`State` re-exports, no numbers.)

### (c) Tests upstream added

`crates/sheprd-gpui/src/app_badge/tests/holds.rs` (new, 313 lines) — the whole settle/snooze matrix, including snooze expiry counting again and the stand-in shell's unlisted agent. Rewritten/updated: `app_badge/tests.rs` (96 lines changed), `tests/core.rs` (23), `tests/mutes.rs` (13).

### (d) Our fork's paths

`sheprd-gpui` → **`spaceport-gpui`**: `crates/spaceport-gpui/src/app_badge.rs`, `crates/spaceport-gpui/src/core_terminals/attention.rs`, `crates/spaceport-gpui/src/overview/{.rs,core.rs,model.rs}`, tests in `crates/spaceport-gpui/src/app_badge/tests/`.

Absence confirmed in our fork: `crates/spaceport-gpui/src/app_badge.rs:22` still has `silent: HashSet<String>,` and `:29` `mutes: u64`, with `notification_mutes::{Daemon, Mutes, Silenced}` at `:7`. Whether our `overview` module exposes `Marks`/`Hold`/`State`/`agent_key` the way upstream's does is the port's first check — the port needs the same three re-exports. **Note:** a worker is already porting this one, so treat the above as the acceptance reference, not a second implementation.

---

## PR #1394 — fix: keep streamed images and synchronized graphics frames on screen

Merge sha `658b39e2c58f9acb785890a6e4819b057fbaf4b9` (branch `fix/keep-image-during-replacement`, author Battlelamb), merged Tue Nov 17 2026.

Largest of the seven (17 files, +1625/−62), so this is a mechanism summary with the load-bearing hunks only.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-client/src/surface_images.rs` | `SurfaceImage.lineage`; `ImageStore.placed` map; `ImageStore::apply` lineage carry-forward |
| `crates/sheprd-terminal/src/emulator.rs` | `Emulator.tear`; byte/graphics arms of `feed`; `syncs_ended`; `end_sync`; `take_damage`/`take_graphics`; `markers` moved to a free fn |
| `crates/sheprd-terminal/src/emulator/tear.rs` | **new (103 lines)** — `Tear`, `Tear::{open,end,take_damage,take_graphics}`, `merge` |
| `crates/sheprd-core-client/src/backend/terminal.rs` | `sync_since: Option<(Instant, u64)>`; `end_sync` on end-of-stream and on `End::Closed` |
| `crates/sheprd-gpui/src/terminal_painter/images.rs` | `Entry.placed`; `Lookup::Failed`; `ImageCache.{shown,pending,superseded}`; `show`/`advance`/`place`/`for_paint`; `prepare` uses `for_paint` |
| `crates/sheprd-remote-control/src/hub/core/screen.rs` | same `sync_since: Option<(Instant, u64)>` restart rule |
| `crates/sheprd-terminal/README.md` | documents `syncs_ended()` and the ordering rule |
| tests | `client/src/surface_images/tests/lineage.rs` (new, 199), `core-client/src/tests/backend.rs`, `gpui/src/terminal_painter/images/tests/replacement.rs` (new, 495), `terminal_painter/tests/image_replacement.rs` (new, 235), `terminal/src/tests/tear.rs` (new, 136), `terminal/src/tests/graphics.rs`, plus `tests.rs` mod lines |

### (b) The mechanism — three separate bugs

**(1) A dropped frame with nothing behind it.** A chunked replacement image goes blank for as long as its next frame is still decoding, because `prepare` skipped any placement whose texture was not ready. The cache now keeps a per-lineage "last shown" frame and falls back to it:

```rust
/// Newest completed frame for each continuous replacement lineage: shown
/// by a paint, or finished decoding since. Failures guard against stale
/// fallbacks too. ...
shown: HashMap<u64, u64>,
/// Lineage of each decode in flight, at most `MAX_DECODES` of them.
pending: HashMap<u64, u64>,
/// Frames a newer one of their lineage replaced: nothing places them
/// again, so the next paint releases them instead of leaving them to idle
/// for a minute ...
superseded: Vec<u64>,
```

Key rules in `for_paint`: a ready texture calls `place(lineage, serial)`; `Decode`/`Wait` return the lineage's `shown` texture if it is still `Ready`, and `Decode` records `pending[serial] = lineage`; `Failed` shows nothing rather than a stale frame (`Lookup::Wait` was split so failure cannot masquerade as waiting). `advance` decides which frame is superseded using `entry.tick` (last use) and `entry.placed` (last paint that placed it *as itself*), so a stream's per-paint fallback touches never keep an old frame alive: "Fallback use must not count as placing an older frame again." `finish` calls `advance` with the lineage from `pending`, and `serials only grow, so a newer completion replaces an older one and a slow older decode never moves the lineage back`.

**(2) A replacement with no shared identity.** The cache's fallback needs to know two images are frames of one stream. `SurfaceImage` gets a lineage:

```rust
fn new(data: Vec<u8>, lineage: Option<u64>) -> Self {
    let serial = NEXT_SERIAL.fetch_add(1, Ordering::Relaxed);
    Self { serial, lineage: lineage.unwrap_or(serial), data: Arc::from(data) }
}

/// Continuous same-source, same-size replacements share this identity.
/// A missing placement or a new store starts a new lineage.
pub fn lineage(&self) -> u64
```

`ImageStore` remembers what the *previous received scene placed*, keyed by source:

```rust
/// Sources placed by the previous received scene, never retained-only keys.
/// Conflicting sizes or lineages make a source ineligible for handover.
placed: HashMap<SurfaceGraphicsSource, (u32, u32, Option<u64>)>,
```

and hands a lineage to a new asset only when the scene places it now, the previous scene placed the same source, and width/height match:

```rust
let lineage = self
    .placed
    .get(&asset.key.source)
    .filter(|_| placed_now.contains(&asset.key))
    .and_then(|previous| {
        (previous.0 == asset.key.image_width && previous.1 == asset.key.image_height)
            .then_some(previous.2)
            .flatten()
    });
```

A retained-only delivery, a gap, a size change or a new store each start a fresh lineage; the same loop also *breaks* the lineage of an already-held image that is re-placed after a discontinuity (`image.lineage = NEXT_SERIAL.fetch_add(...)`).

**(3) A synchronized update (DECSET 2026) hiding a graphics frame, or never ending.** Two sub-bugs:

- `Emulator::feed` used to `stop_sync` a pending update the moment a graphics command arrived and *not* restart it, so a chunked image's successive frames each landed as separate frames. Now the tear is recorded and the update is reopened:

```rust
let synchronized = processor.sync_timeout().pending_timeout();
if synchronized {
    tear.open(term, damage, graphics);
    processor.stop_sync(term);
}
if let Some(placed) = graphics.command(command) {
    place(term, processor, graphics, placed);
}
if synchronized {
    processor.advance(term, b"\x1b[?2026h");
}
```

Because applying bytes mid-update leaves the screen part old and part new, `Tear` snapshots what it showed first and `take_damage`/`take_graphics` hand *that* out until the update ends: "A torn update shows the screen from before it until it ends." `Tear::end` forces a full frame on the next take (`tracker.full = true`) because the tracker missed the tear's changes.

- A program or connection that dies *inside* an update never sends the closing sequence, so the held content was never shown. The emulator now counts endings and callers can time the *current* update:

```rust
/// How many synchronized updates have ended. A caller timing the
/// pending one starts its clock again when this changes: one feed can
/// end an update and begin the next.
pub fn syncs_ended(&self) -> u64
```

with `sync_since: Option<(Instant, u64)>` in both `core-client/src/backend/terminal.rs` and `remote-control/src/hub/core/screen.rs`:

```rust
let ended = self.emulator.syncs_ended();
let since = match self.sync_since {
    Some((since, seen)) if seen == ended => since,
    _ => self.sync_since.insert((Instant::now(), ended)).0,
};
```

and an unconditional `self.emulator.end_sync()` where no byte can ever end the update — on `chunk.end.is_some()` after a read, and on `Some(End::Closed(_))`:

```rust
Some(End::Closed(_)) => {
    let mut updates = Vec::new();
    // No byte can end a held update now: show what it held.
    self.emulator.end_sync();
    self.push_view(&mut updates);
    return Ok(updates);
}
```

In `feed`, the byte path detects "the update ended even though these bytes began the next" by comparing the sync byte count before and after, which is what triggers `tear.end(damage)`:

```rust
if pending
    && (!processor.sync_timeout().pending_timeout()
        || processor.sync_bytes_count() != held + bytes.len())
{
    tear.end(damage);
}
```

**Constants/thresholds introduced:** none new. Reuses `SYNC_TIMEOUT` (existing) and `MAX_DECODES`/`MAX_ENTRIES`; `tear.rs` mentions the 150 ms comment already in `screen.rs`.

### (c) Tests upstream added

- `client/src/surface_images/tests/lineage.rs`: `replacements_inherit_only_continuously_placed_matching_sources`, `bytes_delivered_while_only_retained_start_a_fresh_lineage`, `collected_images_always_start_fresh_lineages`, `a_retained_replacement_placed_after_an_empty_scene_starts_a_new_lineage`, `a_retained_replacement_placed_after_another_size_starts_a_new_lineage`, `continuously_placed_retained_images_do_not_churn_lineages`.
- `terminal/src/tests/tear.rs`: tear open/end damage and scene-merge cases.
- `core-client/src/tests/backend.rs`: `a_program_that_exits_inside_a_synchronized_update_shows_what_it_held`, `a_connection_lost_inside_a_synchronized_update_shows_what_it_held`.
- `gpui/.../terminal_painter/images/tests/replacement.rs`: `failed_decode_clears_the_fallback_for_subsequent_replacements`, `evicted_textures_cannot_be_used_as_fallbacks`, `fallback_is_used_this_paint_and_late_completion_takes_over`, `a_slow_older_decode_never_moves_the_fallback_back`, `shown_mappings_are_bounded_by_cache_entries`, `a_stream_of_replacements_keeps_the_cache_small_and_moving`, `an_older_frame_placed_again_is_shown_and_not_decoded_forever`, `an_older_frame_placed_again_survives_two_paints_per_frame`, `failure_after_the_scene_moved_on_clears_the_fallback`.
- `gpui/.../terminal_painter/tests/image_replacement.rs`: end-to-end paint cases.

### (d) Our fork's paths

`sheprd-client` → **`spaceport-client`**, `sheprd-terminal` → **`spaceport-terminal`**, `sheprd-core-client` → **`spaceport-core-client`**, `sheprd-gpui` → **`spaceport-gpui`**. `sheprd-remote-control` has **no fork counterpart** (that crate is excluded by the fork spec) — the `screen.rs` `sync_since` change should target our `crates/spaceport-core-client/` and `spaceport-live` equivalents instead, or be dropped if the phone path is not retained.

All target files exist in our fork: `crates/spaceport-client/src/surface_images.rs` (208 lines, `SurfaceImage::serial` at `:51`), `crates/spaceport-terminal/src/emulator.rs` (282), `crates/spaceport-gpui/src/terminal_painter/images.rs` (411). `crates/spaceport-terminal/src/emulator/` has no `tear.rs` yet — it is the one new module. Our `surface_images.rs` is small enough that lineage + `ImageStore.placed` fit; `images.rs` at 411 + ~151 lines of new cache machinery stays under 1,000 but the `Tear` extraction is worth doing as upstream did.

---

## PR #1382 — fix: select a dialog field's whole text on double-click

Merge sha `d4108a60d0e89aaac947608e1d68b9199df7bae8` (branch `fix/dialog-input-double-click-select-all`), merged Tue Nov 17 2026.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-gpui/src/dialog_input.rs` | new `DialogInput::click`; mouse-down handler calls it with `event.click_count` |
| `crates/sheprd-gpui/src/dialog_input/tests.rs` | `mod clicks;` |
| `crates/sheprd-gpui/src/menu/workspace_tests.rs` | `mod rename_double_click;` |
| tests | `dialog_input/tests/clicks.rs` (new, 22), `menu/workspace_tests/rename_double_click.rs` (new, 56) |

### (b) The mechanism

**Trigger.** The dialog field's press handler always placed the caret and never looked at how many clicks it was:

```rust
input.move_to(index, event.modifiers.shift);
```

So double-clicking a workspace name in the Rename dialog put the caret inside the name instead of selecting it, and replacing the name took a select-all first.

**The fix** is a five-line method plus a one-token call-site change:

```rust
/// A press at `offset`: a single click places the caret (extending the
/// selection with shift), and a double or later click selects the whole
/// field, so a name being replaced can be cleared in one keystroke.
pub fn click(&mut self, offset: usize, click_count: usize, extend: bool) {
    if click_count >= 2 {
        self.selection = 0..self.text.len();
        self.reversed = false;
    } else {
        self.move_to(offset, extend);
    }
}
```

```rust
input.click(index, event.click_count, event.modifiers.shift);
```

Note the deliberate shape: `>= 2` (a triple-click also selects all), and `reversed = false` so the selection runs forward from the start; shift is ignored on a double-click. The existing `on_mouse_down` guards (`input.marked.is_none()`, `index_at` succeeding) are untouched — a double-click on a field whose IME composition is active still does nothing.

**Constants/thresholds introduced:** the literal `2` as the double-click count, inline.

### (c) Tests upstream added

- `crates/sheprd-gpui/src/dialog_input/tests/clicks.rs`: `double_click_selects_the_whole_field` (1 click → `3..3`, 2 clicks → `0..8`, 3 clicks → `0..8`), `single_click_with_shift_extends_the_selection` (`5..5` then shift-click 2 → `2..5`, `reversed`).
- `crates/sheprd-gpui/src/menu/workspace_tests/rename_double_click.rs`: `double_click_in_the_rename_field_selects_the_whole_name` — a real `#[gpui::test]` that opens the workspace menu, opens Rename, clicks past the name's end (asserting the caret lands at the end, not a selection), then simulates `MouseDownEvent`/`MouseUpEvent` pairs with `click_count: 1` then `2` and asserts the selection becomes `0..name.len()` with the dialog still open on the same workspace.

### (d) Our fork's paths

Our field model moved out of the app: upstream's `sheprd-gpui/src/dialog_input.rs` model is **`crates/spaceport-textfield/src/dialog_input.rs`** in our fork, and `crates/spaceport-gpui/src/dialog_input.rs` is only the frame + mouse-down handler (78 lines, re-exporting `spaceport_textfield::dialog_input::DialogInput` at `:8`).

The port therefore touches two files:
- `crates/spaceport-textfield/src/dialog_input.rs` — add `pub fn click(&mut self, offset: usize, click_count: usize, extend: bool)`, calling our existing `select_to(offset, extend)` in the single-click arm (our method is named `select_to` where upstream's is `move_to`; our `selection`/`reversed` fields are the same shape upstream asserts on).
- `crates/spaceport-gpui/src/dialog_input.rs:48` — `input.select_to(index, event.modifiers.shift)` becomes `input.click(index, event.click_count, event.modifiers.shift)`.

Tests belong at `crates/spaceport-textfield/src/dialog_input/tests/` (the textfield crate's per-topic test dir, per the repo's test-file rule) plus an app-level `#[gpui::test]` beside our existing workspace-dialog tests. Watermarks for comparison: `crates/spaceport-textfield/src/multiline_input.rs:489` and `search_input.rs:518` already read `event.click_count` — the search field's `>= 2` select-all is the same rule, so check whether one helper can serve both rather than adding a third copy.

**Note:** a worker is already porting this one.

---

## PR #1314 — fix: hide coding agents' own ports from workspace port lists

Merge sha `da46d64f5065effcf783322da5d94c2ac40e3825` (branch `fix/hide-agent-transport-ports`, author moyashin63), merged Thu Nov 12 2026.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-gpui/src/listening_ports/scan.rs` | `MAX_ARGS`; `COMMAND` shell step emits `A <pid> <args>`; `parse` collects `commands` and filters with `AgentKind::identify` |
| `crates/sheprd-gpui/README.md` | port-list paragraph |
| tests | `listening_ports/tests/excluded_processes.rs` (new, 71), `tests.rs` `mod` line |

### (b) The mechanism

**Trigger.** The scan listed every listening socket a user's process held. Coding agents (Claude Code, Codex, opencode) open their own loopback transport sockets, which appeared as workspace port rows with names like `codex` or `2.1.322` — noise that offers nothing to click.

**The fix: ship the command line, then reuse the agent identification the client already has.**

New constant and a new line type. The `COMMAND` shell step used to emit `E <pid> <workspace> <socket>` or `C <pid> <terminal> <socket>`, and now always follows either with an `A` line:

```rust
/// Read from each listener's command line, enough to find an agent's script.
const MAX_ARGS: usize = 16;
```

```sh
if [ -r "/proc/$herdr_pid/cmdline" ]; then
    herdr_args=$(tr '\0\n' '  ' < "/proc/$herdr_pid/cmdline")
else
    herdr_args=$(ps -ww -o args= -p "$herdr_pid" 2>/dev/null | tr '\n' ' ')
fi
printf 'A %s %s\n' "$herdr_pid" "$(printf '%s' "$herdr_args" | cut -c 1-1024)"
```

(`else continue` was added so a pid that matches neither `E` nor `C` gets no `A` line either.) Note the two bounds: **1024 characters** of command line, and **`MAX_ARGS = 16`** words kept in Rust.

`parse` builds `commands: HashMap<u32, Vec<String>>` from the `A` lines (`splitn(3, ' ')`, `split_whitespace().take(MAX_ARGS)`), then filters the *row*, not the pid:

```rust
let args = commands.get(&pid).map_or(&[][..], Vec::as_slice);
// A coding agent's own sockets are its transport, not a page to
// open. The owner is still recorded, so the machine-wide list of
// listeners can name the workspace that started it.
let shown = AgentKind::identify(None, &port.process, args).is_none();
if let Some(owner) = owners.get(&pid) {
    scan.pids.insert(pid, owner.clone());
    if shown {
        add(scan.ports.entry(owner.clone()).or_default(), port);
    }
} else if let Some(terminal) = terminals.get(&pid) {
    scan.terminal_pids.insert(pid, terminal.clone());
    if shown {
        add(scan.terminals.entry(terminal.clone()).or_default(), port);
    }
}
```

The three load-bearing details: `AgentKind::identify` is **the existing Herdr agent detector**, called with `None` for the cwd and the process name plus argv (`identify(None, &port.process, args)`) — no new agent table, no new list of names to keep in sync; `pids`/`terminal_pids` are still recorded so the machine-wide listener list and the "which workspace started this" answer survive; and the filter is per socket, so an agent and a server sharing a port number still show the server (`an_agent_does_not_hide_another_process_on_the_same_port`). Servers an agent *starts* are unaffected because their process names/argv are the server's (`vite` under `node_modules`, `python3.12 -m http.server`).

**Constants introduced:** `MAX_ARGS = 16`; the `1024`-character `cut` bound in the shell step.

### (c) Tests upstream added

`crates/sheprd-gpui/src/listening_ports/tests/excluded_processes.rs`: `agent_listeners_do_not_create_a_workspace_port_row`, `the_workspace_that_started_an_agent_is_still_known`, `agent_listeners_in_a_core_terminal_are_dropped`, `an_agent_is_known_by_its_name_without_a_command_line` (name alone, no `A` line, is enough), `servers_an_agent_starts_remain_visible`, `an_agent_does_not_hide_another_process_on_the_same_port`.

### (d) Our fork's paths

`sheprd-gpui/src/listening_ports` → **`crates/spaceport-gpui/src/listening_ports`** (our fork already renamed upstream's `local_ports` to `listening_ports`). Target file: `crates/spaceport-gpui/src/listening_ports/scan.rs` (302 lines), tests in `crates/spaceport-gpui/src/listening_ports/tests/` with a new `excluded_processes.rs`.

Our `scan.rs` has `MAX_LISTENERS: usize = 1024` at `:16`, `COMMAND` at `:36`, and the `Some("L")` arm at `:225`; the `E`/`C` arms and the `for (pid, port) in listeners` filter loop are the edit sites. `AgentKind` lives in our `spaceport-client`'s `herdr` module (upstream's import was `sheprd_client::herdr::AgentKind`) — verify our fork still retains `AgentKind::identify` with the same `(Option<&Path>, &str, &[String])` shape before porting; if our fork's agent detection narrowed, that signature is the one gap to check first.

---

## PR #1185 — fix(herdr-2): end a closed tab's terminals and keep panes through a reconnect

**Not a merge — there is no PR #1185.** Squash commit `b58b6b712fb34e0b86b0161ae467803c390d4ee9`, 2026-11-07, no PR in the merge log (PR #1185 does not exist upstream; upstream's merge numbering skips it). 20 files, +658/−63. Its own body describes four bugs; the two port targets from our triage are the first and the fourth.

### (a) Files and functions changed upstream

| File | Change |
| --- | --- |
| `crates/sheprd-gpui/src/browser/store.rs` | `Store::ending` queue; `close` queues instead of pushing to closed-tabs; new `take_ending`, `has_ending` |
| `crates/sheprd-gpui/src/browser/location.rs` | `Location::CoreTerminal` gains `active`/`zoomed`; new constructor `Location::core_terminal(panes, observe)` |
| `crates/sheprd-gpui/src/core_terminals/tabs.rs` | new `end_closed_core_terminals`, `relink_stale_core_views`; `sync_core_views` uses `TabPanes::restore`; `save_core_panes` uses `TabPanes::location` |
| `crates/sheprd-gpui/src/core_terminals.rs` | `TabPanes::restore`/`TabPanes::location`; the dropped-connection arm no longer clears views; polls the two new methods |
| `crates/sheprd-gpui/src/core_terminals/view.rs` | `STALE_DIM`; `stale`/`dropped`; `set_stale`, `is_stale`, `relink`, `take_dropped`, `id`; `poll` keeps the last frame; `send`/`resize`/`report_focus` gated |
| `crates/sheprd-gpui/src/core_terminals/commands.rs` | `unsupported` arm for pane/tab commands a core pane cannot run; `unsaved` on focus/zoom |
| `crates/sheprd-gpui/src/core_terminals/sidebar.rs` | `..` in the `Location` pattern; `unsaved` |
| `crates/sheprd-gpui/locales/en-US/core-terminals.ftl` | `core-terminals-reconnecting`, `core-terminals-input-dropped`, `core-terminals-unsupported` |
| tests | `core_terminals/tests/{commands.rs,restore.rs,stale.rs}`, `browser/store/tests/core_terminals.rs`, `tests/saved_tabs.rs` |

### (b) The mechanism — two bugs, quoted

**Bug 1 — closing a tab left its herdr-core terminals running.** `Store::close` pushed *every* closed tab onto the reopen stack, and nothing ever told the core to end a core terminal. A core tab is not a page: its panes are processes.

```rust
/// Closes a tab. A herdr-core tab's terminals end with it, as a Herdr
/// tab's panes do, so it cannot be reopened; a mirror only stops
/// watching.
pub(crate) fn close(&mut self, id: TabId) -> Option<Tab> {
    let tab = self.detach(id)?;
    match &tab.location {
        Some(Location::CoreTerminal { panes, observe, .. }) => {
            if !observe {
                self.ending.extend(panes.terminals().into_iter().cloned());
            }
        }
        _ => self.closed.push_page(tab.clone()),
    }
    Some(tab)
}
```

`observe: true` means the tab only mirrors a terminal another view types into, so closing it must not end anything — and a core tab is never offered for reopening. The queue is drained by the window, which also refuses to end a terminal another tab still holds:

```rust
pub(crate) fn take_ending(&mut self) -> Vec<sheprd_backend::TerminalId> {
    let mut ending = std::mem::take(&mut self.ending);
    ending.retain(|terminal| {
        !self.tabs.iter().any(|tab| {
            matches!(
                &tab.location,
                Some(Location::CoreTerminal { panes, observe: false, .. })
                    if panes.contains(terminal)
            )
        })
    });
    ending
}

 pub(crate) fn has_ending(&self) -> bool { !self.ending.is_empty() }
```

Because the ending must happen even when the window is not currently connected to the core, the window joins first:

```rust
pub(super) fn end_closed_core_terminals(&mut self, cx: &mut Context<Self>) {
    if !cx.try_global::<Store>().is_some_and(|store| store.has_ending()) {
        return;
    }
    match self.core_terminals.hub.state() {
        State::Ready(_) => {}
        // No core answers, so nothing of it runs to end.
        State::Unavailable(_) => {
            Store::update(cx, Store::take_ending);
            return;
        }
        State::Idle | State::Connecting(_) => {
            self.core_terminals.hub.connect(Start::Join);
            return;
        }
    }
    for terminal in Store::update(cx, Store::take_ending) {
        self.end_core_terminal(terminal);
    }
}
```

That is what makes *every* close route work (strip, menu, group, `sheprd tab close`): they all funnel through `Store::close`.

**Bug 2 — a dropped core connection cleared every view.** The old arm destroyed the views so the next sync would re-attach:

```rust
if connected && self.core_terminals.hub.backend().is_none() {
    if let Some((tab, _)) = self.core_terminals.focused_pane(window, cx) {
        self.core_terminals.focus_wanted = Some(tab);
    }
    self.core_terminals.views.clear();
}
```

Now the views stay, dimmed, holding their last frame:

```rust
let views: Vec<_> = self.core_terminals.shown().cloned().collect();
for view in views {
    view.update(cx, |view, cx| view.set_stale(cx));
}
```

The view side (constants `STALE_DIM = 0.63`, "as Herdr 1's reconnecting overlay dims its last picture"):

- `poll` keeps the old frame when the new screen has none: `if screen.frame.is_none() { screen.frame = self.screen.frame.take(); }`.
- `send` drops input and records it, except pointer motion: `if !matches!(input, ClientPaneInputEvent::Mouse { .. }) { self.dropped.set(true); }`.
- `resize` and `report_focus` skip their sends while stale, and `relink` clears `sent_focus`/`sent_size` so both are re-sent on the new link.
- `status()` returns `fl!("core-terminals-reconnecting")` first.
- The paint adds the dim layer: `.when(self.stale, |body| body.child(div().absolute().inset_0().bg(background.opacity(STALE_DIM))))`.

`relink_stale_core_views` then rejoins and re-attaches each stale view with the right role (`Role::Observer` when its tab's `observe` is set, else `Role::Active`), joining the core first if the backend is absent. The user is told about dropped typing with `self.show_flash(Flash::warning(fl!("core-terminals-input-dropped")), cx)` from `take_dropped()`.

**Bonus (third fix, cheap).** Pane and tab commands a core pane cannot run used to fall through to Herdr 1's focused pane; they now say so — `Command::{SwapLeft,SwapRight,SwapUp,SwapDown,NextPane,PreviousPane,LastPane,EqualizeSplits,RenamePane,RenameTab,MovePane}` → `fl!("core-terminals-unsupported")`.

**Fourth fix (saved pane/zoom).** `Location::CoreTerminal` gained `active: Option<TerminalId>` and `zoomed: Option<TerminalId>` (both `#[serde(default)]`), saved through `TabPanes::location()` and restored through `TabPanes::restore`, which ignores a pane the layout no longer holds and calls `shown.zoom.set(true, crate::motion::now(), true)` so a restored zoom does not animate open.

**Constants introduced:** `STALE_DIM: f32 = 0.63`.

### (c) Tests upstream added

`core_terminals/tests/commands.rs`: `a_command_a_core_pane_cannot_run_says_so`, `zoom_and_the_pane_in_use_are_saved_with_the_tab`.
`core_terminals/tests/restore.rs`: `the_pane_in_use_and_the_zoom_save_and_come_back`, `an_unzoomed_tab_saves_no_zoom`, `panes_the_layout_no_longer_holds_are_ignored`, `a_tab_saved_without_them_starts_on_its_first_pane`.
`core_terminals/tests/stale.rs` (new, 111): `typing_while_stale_is_dropped_and_told_then_sent_once_attached_again`, `the_last_frame_stays_until_the_terminal_draws_again`.
`browser/store/tests/core_terminals.rs` (new, 52): `closing_a_terminal_tab_ends_its_terminals_and_cannot_be_reopened`, `closing_a_mirror_only_stops_watching`, `a_terminal_another_tab_types_into_is_not_ended`.

### (d) Our fork's paths

`sheprd-gpui` → **`spaceport-gpui`**, `sheprd_backend` → `spaceport_backend`: `crates/spaceport-gpui/src/browser/{store.rs,location.rs}`, `crates/spaceport-gpui/src/core_terminals.rs`, `crates/spaceport-gpui/src/core_terminals/{tabs.rs,view.rs,commands.rs,sidebar.rs}`, `crates/spaceport-gpui/locales/en-US/core-terminals.ftl`, tests in `crates/spaceport-gpui/src/core_terminals/tests/` and `crates/spaceport-gpui/src/browser/store/tests/`.

Our fork already has `crates/spaceport-gpui/src/core_terminals/tabs.rs` with `sync_core_views` at `:24` and `TabPanes` at `crates/spaceport-gpui/src/core_terminals.rs:253`, so the seams exist. `tabs.rs` is 279 lines and needs roughly +100 — still well under the ceiling, though the two new methods (`end_closed_core_terminals`, `relink_stale_core_views`) are a natural split point if other PRs also land here. Note `Store::close` is in our `spaceport-browser`-adjacent app code, so check whether our `browser/store.rs` still owns close or whether `spaceport-browser` took it — the queue must live wherever close is decided, and the app must still own the ending.

---

## Cross-cutting notes for the porting workers

- **Error variants.** #1621 *deletes* `Error::LineTooLong`; nothing else adds a variant. #1471 changes signatures only. Per the repo's error rule, no new `error.rs` module is needed by any of the seven.
- **`SystemTime` use.** #1448 is the only one that reads the wall clock (`SystemTime::now()` for snooze deadlines), and that is a legitimate user-facing timestamp; #1394's `Instant` reads are elapsed-time only, matching the repo's monotonic rule.
- **Constants to introduce verbatim:** `BUFFERED_LINE = 1024 * 1024` (#1621), `MAX_ARGS = 16` + the 1024-char `cut` (#1314), `STALE_DIM = 0.63` (#1185). No others.
- **Test placement.** Every one of these PRs put new tests in a *new topic file under a `tests/` directory* with one `mod` line added to the parent — exactly the repo's current rule, so the structure can be copied directly.
- **File ceiling.** Largest new files upstream are 495 lines (`images/tests/replacement.rs`) and 313 (`app_badge/tests/holds.rs`); all are under the 1,000-line limit, so no splits are forced.
