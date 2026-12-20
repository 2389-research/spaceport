# Rex P1 · long-session reliability · 2026-12-20

**The headless reliability slice of [#1052](https://github.com/2389-research/spaceport/issues/1052)
now pins the stream pools, queue bounds and image-memory bounds while six panes
switch under an output flood, adds the missing attachment input matrix and
resize-ownership refusal tests, and walks the four pane-state labels through a
recovery cycle.**
No product behavior changed; the bounds and the history-gap indication already
existed and were missing deterministic tests.
Part of [#1037](https://github.com/2389-research/spaceport/issues/1037) stream C
(RX06, RX09–RX11, RX14, RX20).

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `e689a82961` (`Merge pull request #1483 from 2389-research/feat/1473-rex-operations`) |
| Branch | `feat/1052-rex-long-sessions` |
| Date | 2026-12-20 (UTC) |
| Machine | Darwin 24.6.0, arm64 (Apple Silicon) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profile | default `test` profile |
| Rex server | none. No server, socket, tunnel or native window was started; every check is in-process |
| Platform | macOS only in this run; the Linux, Windows and `just ci` jobs are deferred to CI |

## What changed

| File | Change |
| --- | --- |
| `crates/spaceport-gpui/src/core_terminals/worker.rs` | test-only `Mailbox::publish_for_test` helper, so GPUI tests can feed screens without a worker thread |
| `crates/spaceport-gpui/src/core_terminals/worker/tests/mod.rs` | screen flood coalescing, one bounded image per screen and 32 MiB image rejection; queue-flood bound and order |
| `crates/spaceport-gpui/src/rex/input/tests/bounds.rs` | six-pane switching under an output flood across two devices, shared parked pool and worker-pool refusal; input worker pool bound |
| `crates/spaceport-gpui/src/rex/input/tests/state.rs` | interactive, read-only, reconnecting and stale labels across a recovery cycle |
| `crates/spaceport-rex-client/src/control/attachment/tests/input.rs` | Pi Backspace, wide/combining/zero-width text, bracketed-paste boundaries and shared-byte writes |
| `crates/spaceport-rex-client/src/control/attachment/tests/ownership.rs` | exclusive owner refusal at resize and shared-host refusal that keeps the pane typing |

Code diff: 8 files, 642 insertions, 0 deletions; including this note, 9 files, 768 insertions.

## Bounds and image memory

The pools already had one spelling in
`crates/spaceport-rex-runtime/src/budget.rs` (`PARKED_STREAMS = 4`,
`PARKED_PER_DEVICE = 2`, `INPUT_WORKERS = 6`) and in `core_terminals`:

- `MAX_COMMANDS` bounds one stream's command queue at 256.
- `Graphics::new` drops any image over 32 MiB and keeps at most one image per
  `Screen`; `surface` snapshot parsing separately bounds records at 4 MiB and
  pixels at 32 MiB with at most 128 images per side 4096.
- The painter's `ImageCache` bounds textures at 256 MiB and 128 entries per
  window.

No bound was missing, so no production enforcement was added. The new tests
pin them:

| Test | What it pins |
| --- | --- |
| `rex::input::tests::bounds::switching_six_panes_under_a_flood_keeps_every_pool_bounded` | six panes across two devices, a flooded unpolled mailbox on every switch, per-device parked `<= 2`, shared parked `<= 4`, live workers `<= 6`, older streams stopped, one latest screen per flooded stream |
| `rex::input::tests::bounds::the_input_worker_pool_refuses_a_stream_past_its_bound` | the sixth input worker fills the pool, the next `request_rex_input` fails with `Input::Failed` and no view, and the pool stays at `INPUT_WORKERS` |
| `core_terminals::worker::tests::an_output_flood_keeps_one_screen_and_one_bounded_image` | 1 000 updates collapse to the newest screen, an image needs a grid, one image is kept per screen and an image over 32 MiB is dropped |
| `core_terminals::worker::tests::a_key_flood_stops_at_the_queue_bound_and_keeps_order` | the command queue accepts its capacity, refuses the next key and keeps FIFO order |
| existing `core_terminals::worker::tests::a_busy_mailbox_defers_the_screen_without_blocking_the_window` | a slow renderer holds the mailbox lock while the window's `take` returns immediately without blocking |
| existing `core_terminals::worker::tests::rex_hover_flood_leaves_room_for_clicks_and_tracks_only_unsent_writes` | hover floods coalesce and leave room for clicks |

## Input matrix and resize ownership

No defect surfaced while adding these tests.

| Test | What it pins |
| --- | --- |
| `control::attachment::tests::input::editing_keys_and_unicode_text_encode_their_bytes` | Backspace press/repeat `\x7f`, Ctrl-Backspace `\x08`, Alt-Backspace `\x1b\x7f`; wide CJK, combining `e\u{301}`, zero-width `\u{200b}` and emoji ZWJ sequences encode UTF-8 unchanged |
| `control::attachment::tests::input::bracketed_paste_boundaries_cannot_be_closed_early` | plain paste converts newlines to CR; bracketed paste wraps content and strips embedded ESC so `\x1b[201~`/`\x1b[200~` cannot end or nest the paste; empty paste keeps both markers |
| `control::attachment::tests::input::shared_unicode_edits_and_paste_reach_the_host_in_byte_order` | shared writes carry the UTF-8 byte receipt for wide/combining/zero-width text, Backspace and bracketed paste in order |
| `control::attachment::tests::ownership::exclusive_resize_refuses_another_owners_grid_without_writing` | when another client owns the grid, exclusive resize returns denied, maps to `Refusal::Denied` and sends no resize method |
| `control::attachment::tests::ownership::a_shared_resize_the_host_denies_keeps_the_pane_typing` | a shared size action denied by the host leaves the attachment alive and typing |
| existing `control::attachment::tests::shared::resize_only_unowned_shared_terminals` | shared resize only asks when the owner is null and sizes differ |

## Explicit states and history gaps

The four labels were already reachable and correct; no product text changed:

- Interactive: `sidebar-rex-input-live` (`Rex · Shared input active`).
- Read-only: `sidebar-rex-input-failed` (`Rex · Read only · Input stopped…`).
- Reconnecting: `sidebar-rex-input-start` and `sidebar-rex-connecting`.
- Stale: `sidebar-rex-stale` and the `Rex · read only · Stale` pane status.

`rex::input::tests::state::interactive_read_only_reconnecting_and_stale_labels_cover_a_recovery_cycle`
walks a live frame through clean read loss, device loss and a new verified
roster, checking `input_status`, `describe` (`state` and `read_only`), `status`,
`stale_device` and `pane_status` at each step, and ends with
`can_resume_input` true after the replacement paints.

The history-gap indication already existed and is covered by:

- `core_terminals::worker::tests::a_scroll_past_the_history_says_those_rows_are_gone`
  (a restore past history flags `history_expired`; a later scroll clears it),
- `core_terminals::view::tests::history_expired::a_pane_that_lost_its_history_says_so`
  (the pane shows `core-terminals-history-expired`, behind ended/failure copy),
- `rex::input::tests::restore::an_attached_pane_saves_the_history_offset_it_was_scrolled_to`
  (the offset survives to the replacement attachment).

No additional gap indication was needed in this slice.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-rex-client --all-features` | passed: lib 194 passed, 6 ignored; `rex_fixture` 11 passed, 1 ignored; `ssh` 0 passed, 1 ignored; doc-tests 0 |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- core_terminals::` | passed: 342 passed, 9 ignored |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex::` | passed: 328 passed, 0 ignored |
| `just check-file-size && just check-conventions && just check-sorted && just format-check` | passed |
| `cargo clippy --locked -p spaceport-rex-client -p spaceport-gpui --all-targets -- -D warnings` | passed |

No new test uses `thread::sleep` or a wall-clock wait; ordering uses channels,
mailboxes and GPUI's test context.

## Not run, and remaining slices

| #1052 acceptance | Status | Reason / owner |
| --- | --- | --- |
| Latency vs Herdr 1 and native Rex on the same network (macOS, Linux, direct HTTPS) | `not_run` | Needs a native window and live disposable fixtures on each transport; this slice is headless only. The decoder baselines remain in [rex-p1-perf-baselines.md](rex-p1-perf-baselines.md). |
| Live Rex server checks: Pixel links both ways, concurrent client resize/focus, observation under flood, redacted evidence for #546 | `not_run` | No Rex binary or disposable server was started. `probe-rex-macos.sh --terminal/--graphics/--app` and the `live_gui` Rex tests remain the live legs. |
| Full input matrix live: IME, clipboard, mouse, hyperlinks, scrollbar under a remote resize | `partly` | Headless coverage exists for mouse, paste, IME cursor placement, scrollbar history dragging and terminal hyperlinks; the specific scrollbar-under-remote-resize case and native input matrix checks are left to the live legs. |
| Windows, Linux CI and `just ci` | `not_run` | Deferred to CI; only the macOS test and clippy commands above ran locally. |
| 72-hour soak / multi-device fleet | `not_run` | Owned by [#1054](https://github.com/2389-research/spaceport/issues/1054); no fleet automation was added. |

No private data was read, so nothing is redacted here.
