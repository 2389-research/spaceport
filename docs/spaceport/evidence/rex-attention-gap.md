# Rex attention gap marker · #1066 slice 1 · 2026-12-23

**The Rex attention inbox now marks a stretch of a verified device's activity
it could not read: the Agents view draws a gap line above the inbox rows, and
`spaceport rex attention` prints a gap line on its own line. A gap is never an
event. A row whose pane is gone says why in the status bar.**
Part of [#1066](https://github.com/2389-research/spaceport/issues/1066) (card
`g1624`, issue #1624), building on merged #1145, #1163 and #1567.

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `d3851a46f2` (`Merge pull request #1703 from 2389-research/feat/1632-direct-https-probe`) |
| Branch | `feat/g1624-attention-gap` |
| Worktree | `/Users/clint/code/spaceport/.worktrees/g1624-attention-gap` |
| Mockup | <https://artifacts.folk-fujita.ts.net/p/spaceport-g1624/> |
| Rex server | none. Every check is in-process or fixture-driven; no live server, socket or native window was started |
| Platform | macOS only in this run; Linux, Windows and the full `just ci` are deferred to CI |

## What changed

| File | Change |
| --- | --- |
| `crates/spaceport-gpui/src/rex/attention.rs` | `Gap { target, from, to }` and per-verified-target `Reading { target, at, instance }` kept apart from `Item`; `Inbox::observe_instance`/`observe` record the last reading and mark a gap on a >7-day jump or a changed server instance whose attended rows are all new; gaps bounded to 32, newest first, pruned with the same 7-day retention; `Document` carries `gaps`; `Inbox::of` is a test-only helper now that the store restores all three lists |
| `crates/spaceport-gpui/src/rex/attention/when.rs` | A gap end in the reader's timezone (`HH:MM`, weekday when off today), generic over `TimeZone` like `overview::presets::wakes` |
| `crates/spaceport-gpui/src/rex/attention/store.rs` | `Saved` gains `#[serde(default)] gaps` and `readings` in the same `rex.attention.v1` document; `MAX_FILE_BYTES` covers both; parse validates counts, targets, spans and instance IDs |
| `crates/spaceport-gpui/src/rex/attention/global.rs` | `Attention::note(cx, device, instance)` passes the instance to the model; a new gap saves at once and asks for a frame; `seeded` takes an `Inbox` |
| `crates/spaceport-gpui/src/rex.rs` | `Observation::instance_id()` reads the roster's `instance_id` as data |
| `crates/spaceport-gpui/src/rex/worker.rs`, `worker/device.rs` | Both `Attention::note` call sites pass the verified roster's instance ID after `publish` (no global read, so the `install` path before `register` is right) |
| `crates/spaceport-gpui/src/sidebar/render/inbox.rs` | One gap line per kept gap above the inbox heading/rows and above agent sections when nothing is unread; no click handler, no actions, unread count unchanged; pane-missing refusal now says `Action refused: that agent's pane is no longer open on {device} — nothing was sent` (a local variant when the event has no saved target) |
| `crates/spaceport-gpui/src/control/client/rex.rs` | `rex attention` prints a gap line (`gap 09:12–18:40 (laptop): activity not recoverable`) before the event rows and passes the listing JSON through with `gaps` apart from `items` |
| `crates/spaceport-i18n/locales/en-US/sidebar.ftl` | `sidebar-inbox-gap`, `sidebar-inbox-gap-device`, `sidebar-inbox-gap-day`, `sidebar-inbox-open-pane` (now takes `$device`) and `sidebar-inbox-open-pane-local` |
| `crates/spaceport-gpui/src/cli/control/rex.rs`, `control/client/tests/family_help.txt` | `rex attention` usage names the gap line and that a gap cannot be settled |
| `docs/cli.md` | `rex attention` JSON shape, gap rules, listing line, gap placement above the rows and status-bar refusal |
| Tests | New `rex/attention/tests/gap.rs` and `tests/when.rs`; gap assertions in `control/server/tests/rex_attention.rs`; gap print tests in `control/client/tests/rex_attention.rs`; render-level gap lines and the device-named pane refusal in `sidebar/layout_tests/rex_inbox.rs` |

## Decisions

1. **Schema stays `rex.attention.v1`.** `gaps` and `readings` are
   `#[serde(default)]`; an existing file still loads, and an older build keeps
   reading it (dropping the new lists on its next write) instead of refusing it
   whole and starting empty. The JSON listing always carries `gaps`, apart from
   `items`.
2. **A fresh instance is known from the roster.** The model input
   (`fleet::Device`) carries no instance identity and `fleet`/`rex agents` JSON
   is unchanged: the two `Attention::note` call sites pass
   `Observation::instance_id()`. A gap is marked only when the last instance
   was known and differs and every attended row in the reading is new (no
   `(session, block, report)` match among kept events); the same instance
   records none regardless of rows. First sight of a target, a clock moved
   backwards, and an empty target (the window's own surface, not a verified
   saved device) record none. Residual: a fresh instance with no attended rows
   this reading records no gap under the "rows all new" condition.
3. **Never an event.** A gap has no ID, cannot be acknowledged or snoozed, is
   never counted in `unread`, is not matched by `QUERY`, and is not hidden by
   `--unread`/`--snoozed`/`--history`; `--target` narrows gaps to that device.
   The Agents view draws gaps with no click target and no action.
4. **Time wording.** Mockup deviation: `Activity between 09:12 and 18:40 on 18
   Dec was not recoverable` shows a weekday instead of a date
   (`… on laptop` when the gap names a device) because the app has no localized
   month messages; both ends come from one `TimeZone`-generic helper
   (`HH:MM` today, `Mon HH:MM` otherwise) so tests pass a fixed offset and the
   app uses local time. The CLI gap line uses the same helper in local time.
5. **Pane-gone refusal wording.** Changed only the pane-missing message to the
   mockup's wording with the event's saved target; the device-missing and
   general-refusal messages stay as #1567 merged them.

## Checks run (verbatim)

```
$ cargo test --locked -p spaceport-gpui --bin spaceport -- rex::attention:: sidebar::layout_tests::rex rex::tests:: attention:: control::client:: control::server::
test result: ok. 538 passed; 0 failed; 0 ignored; 0 measured; 5217 filtered out; finished in 1.67s

$ cargo test --locked -p spaceport-rex-client --lib
test result: ok. 236 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 1.17s

$ cargo clippy --locked -p spaceport-gpui --bin spaceport -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.36s

$ cargo fmt --all -- --check
(clean)

$ just check-spec check-file-size check-sorted check-conventions check-i18n
spec 54 tests OK / integrity passed; all files within 1000 lines; keep-sorted clean;
conventions 12 tests OK and clean; i18n 24 tests OK, 2170 messages in 84 files are valid and used
```

Not run: `just ci`, live Rex qualification probes, `live_gui` native captures,
Windows and Linux builds — deferred to CI/owners (no disposable Rex server or
native GUI session here).
