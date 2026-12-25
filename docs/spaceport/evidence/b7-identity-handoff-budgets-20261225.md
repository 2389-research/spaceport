# B7 · session identity handoff, budgets and cache · 2026-12-25

**The corner now travels between the folded tab and the expanded plate instead of
jumping: 195 ms out, 155 ms back, on MT-01's `(0.16, 1, 0.3, 1)`, its words
swapped once at 48 ms so no frame shows two identities or none. What it may
shed under load is MT-02's order, and the artwork cache is bounded at 8 MiB a
window and 32 MiB the process, least recently used out.**
Part of [#1366](https://github.com/2389-research/spaceport/issues/1366) · task
[#1379](https://github.com/2389-research/spaceport/issues/1379) · PRD
[#1365](https://github.com/2389-research/spaceport/issues/1365) (MT-01, MT-02) ·
after [#1374](https://github.com/2389-research/spaceport/issues/1374),
[#1375](https://github.com/2389-research/spaceport/issues/1375),
[#1376](https://github.com/2389-research/spaceport/issues/1376).

The behaviour, the order and the cache ceilings are measured in the test binary.
**Every wall-clock budget MT-02 states is `not_measured` here**: this machine has
no tracing setup for the window, and a headless `cargo test` run cannot time a
GPU frame or an input-to-present path. Each one is listed under
[Not measured](#not-measured) with the target the PRD proposes; none is claimed
met.

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `e11604aa4ce533ebfb580983c6213496cca673c0`, branch `feat/1379-identity-handoff` |
| Date | 2026-12-25 (UTC) |
| Machine | Apple M1, 8 cores, 16 GiB, arm64 |
| OS | macOS 26.6.2 (Darwin 25.6.0) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Profile | default `test` profile; no `--release` build, no native window, no GPU capture |
| Scale / refresh | not read: no window was opened |
| Feature state | `[session_identity] enabled = false` at startup, as every install; the tests switch it on in their fixtures |

## What changed

| Concern | Before | After |
| --- | --- | --- |
| Density change | The painter drew the new plate on the next frame, with no transition | `identity/handoff.rs`: a travel between the plates the ladder measured, `REVEAL` 195 ms toward the expanded plate and `FOLD` 155 ms toward the tab, on `cubic-bezier(0.16, 1, 0.3, 1)`. `identity::handoff::step` is the whole rule: a density change on one owner begins a travel from the plate on screen, a reversed request turns it round from the clip it is at, a different owner and a corner that may not move draw the destination at once |
| The plate's shape | One box from the measure step | The box is cut to the travel's clip; the words keep the plate's own geometry, pinned to the anchor both sizes share, so the shape grows and folds around them. The copy on it is the outgoing identity's until `COPY_SWAP` (48 ms) and the incoming one's after, so exactly one identity is on the plate at every instant |
| Input during a travel | A press compared the plate rectangle exactly, so a shape that moved under the press swallowed the click | `gesture::Press` records the shape the press was made in, the rung the corner measured then and the owner: a release inside the pressed shape over the same rung and owner activates, so repeated toggles reverse mid-travel; a resize that remeasures the rung, a change of owner or a drag still cancels |
| Load | Nothing measured the corner's own frames | `identity/degrade.rs`: the gap between the travel's frames sheds one rung after 3 heavy frames in a row and reclaims one after 30 light ones — the trail at 34 ms, the cadence at 50 ms (60 fps to 20 fps), the travel itself at 100 ms, the session's material at 250 ms |
| Material | Always the session's wash | `Level::Opaque` draws the theme's own plate instead (`Ink::opaque`, the same substitute VS-06 states for a blur the window cannot draw) |
| Artwork cache | 96 paths a thread, cleared wholesale, unmeasured | `identity/cache.rs`: a per-window and per-process budget in bytes over a least-recently-used map, charged per entry with the CPU buffer and the GPU allocation of it. `sign.rs` charges every built path to the window painting it and applies the budget's evictions |
| `window/identity.rs` | 949 lines | 946 lines: the boxes the corner meets moved to `window/identity/geometry.rs`, and the travel's own step to `window/identity/handoff.rs` |

## Measured

All figures are from `cargo test --locked -p spaceport-gpui --bin spaceport`,
`test` profile, on the machine above. Nothing waited on a wall clock: every
instant is handed to the model, so these are assertions, not timings.

| Check | Test | Result |
| --- | --- | --- |
| The curve is `(0.16, 1, 0.3, 1)` | `identity::tests::handoff::the_curve_is_the_one_mt01_states` | 8.9e-8 at the start, 0.2810 / 0.4944 / 0.8256 / 0.9718 / 0.9977 at x = 0.05 / 0.1 / 0.25 / 0.5 / 0.75, monotone over 200 steps; 0.8209 at the 48 ms swap |
| 195 ms out, 155 ms back | `identity::tests::handoff::a_reveal_takes_195ms_out_and_a_fold_155ms_back` | moving one millisecond before each end, at rest on the instant; the clip is the tab's rect at the start and the plate's at the end |
| The anchor holds still | `identity::tests::handoff::the_anchor_holds_still_while_the_shape_reveals_from_the_measured_tab` | every millisecond of the reveal: the clip's right and top edges equal the tab's, the width never shrinks, the height stays between 32 and 78 |
| The opaque tab is held to 48 ms | `identity::tests::handoff::the_opaque_tab_is_held_until_the_expanded_label_appears` | the outgoing copy one millisecond before the swap, the incoming one on it, in both directions |
| No frame shows two identities or none | `identity::tests::handoff::no_frame_shows_two_identities_or_none` | every millisecond of a reveal and a fold: one copy, one of the two densities, its own words, a non-empty plate |
| A repeated toggle turns round | `identity::tests::handoff::a_repeated_toggle_turns_round_from_the_clip_on_screen` | the reversed travel's clip equals the clip at the instant of the toggle, and takes the fold's 155 ms back |
| The trail trails the edge | `identity::tests::handoff::the_trail_follows_the_edge_that_moved` | four samples, nearest first, each inside the plate and behind the edge, none before the travel began |
| 1,000 switches, zero incorrect labels | `identity::tests::handoff::a_thousand_switches_never_draw_the_wrong_label` | 1,000 frames at 7 ms: every fourth switch changes the session, the rest toggle the size. Drawn owner and headline equal the destination's on **all 1,000**, 0 incorrect |
| The fold in a window | `window::tests::identity_handoff::a_click_folds_the_plate_over_the_folds_own_155ms` | one identity on every frame, the anchor fixed, the tab's initials after the swap, the measured tab (32 px high, 112–240 wide) at 155 ms |
| A repeated click in a window | `window::tests::identity_handoff::a_repeated_toggle_turns_the_plate_round_from_where_it_is` | the second click moves the width under 3 px from where the fold had it, and reaches the plate 195 ms later |
| A session switch never waits | `window::tests::identity_handoff::a_session_switch_ends_the_travel_and_binds_at_once` | the new session's words on the frame the switch lands on, the plate unchanged 300 ms later, nothing travelling |
| Still motion never travels | `window::tests::identity_handoff::still_motion_never_travels` | the tab drawn on the frame the click lands on |
| MT-02's order under forced load | `identity::tests::degrade::a_heavy_load_sheds_the_trail_then_the_cadence_then_the_motion_then_the_material` and `a_long_heavy_run_sheds_one_rung_at_a_time` | Full → NoTrail → SlowCadence → Frozen → Opaque, one rung per 3 heavy frames, a gap between two rungs holding the level |
| The order in a window | `window::tests::identity_handoff::a_forced_heavy_load_sheds_the_decoration_and_keeps_the_words_and_the_click` | frames 40 / 60 / 120 ms apart (handed to the motion clock) take the window Full → NoTrail → SlowCadence → Frozen; the host is still drawn and a click still folds the plate |
| Text and input at the last rung | `window::tests::identity_handoff::the_opaque_material_keeps_the_text_and_the_press` | at `Opaque` the plate, the host and the pane code are where they were and the click still folds it |
| One window's 8 MiB | `identity::tests::cache::one_window_may_hold_eight_mib_and_not_a_byte_more` | 5 MiB + 7 MiB in one window holds 7 MiB and drops the older entry; a dropped entry is no longer held |
| The process's 32 MiB | `identity::tests::cache::the_process_ceiling_sheds_the_window_that_has_gone_longest` | four windows at 7 MiB, a fifth charged: the least recently used window gives its entry, then the next; the total stays inside 32 MiB |
| Least recently used out | `identity::tests::cache::the_least_recently_used_entry_of_a_window_goes_first` | the third entry sheds the first; after a use of the second, the next charge sheds the third |
| Both pools counted | `identity::tests::cache::an_entry_past_a_ceiling_on_its_own_is_never_held` | 9 MiB across CPU and GPU is not held by one window; 4 + 4 MiB is held exactly at the ceiling; a single entry past the ceiling empties nothing for itself |
| The budget in a window | `sign.rs` charges every built path through `cache::Budget` on the painting window's token | every painted badge goes through it; no test can see the charge, because the paths are the painter's |
| QA's Slow Animations reaches the travel | by construction: `identity.now` is `motion::now()`, which advances a tenth as fast while the switch is on, and the reduced cadence's wait is `motion::duration(50 ms)` | the shape and the cadence are both stretched; no test drives the process-wide switch |

Commands run, all `--locked`:

```
cargo test -p spaceport-gpui --bin spaceport -- identity:: motion:: window::tests::identity  # 313 passed
cargo test -p spaceport-gpui --bin spaceport -- settings_window::tests::session_identity     # 12 passed
cargo test -p spaceport-gpui --bin spaceport                                               # 5,885 passed, 17 ignored
cargo clippy -p spaceport-gpui --bin spaceport --all-targets -- -D warnings                 # clean
cargo fmt --all --check                                                                    # clean
just check-file-size check-sorted check-conventions                                          # clean
python3 scripts/check-i18n.py                                                              # 2243 messages, no new string
just check-spec                                                                             # passed
```

## Not measured

Each MT-02 budget below is a target the PRD proposes. None is claimed met.

| Budget (PRD) | State | Why |
| --- | --- | --- |
| Added p95 CPU preparation and paint, below 0.5 ms per frame at 60 Hz | `not_measured` | No frame-level timing in the build: nothing instruments preparation or paint, and the numbers need a native window with a profiler attached. What the change adds to a frame is bounded by inspection — one `eased` solve (24 halvings, ~240 flops) per clip position, at most five positions with the trail, four skin quads an element — but that is an argument, not a measurement |
| GPU below 0.8 ms per frame | `not_measured` | No GPU capture on this machine. The plate is drawn with quads and the sign is one path the window bins per frame; the count of primitives per frame is 1 plate + up to 9 trail quads + text, against a frame that already repaints the terminal |
| Added p95 input-to-present below 2 ms | `not_measured` | Needs a native window and an event-to-present trace. The travel adds no input work: it is an elapsed-time function of the motion clock, and the pointer path is the same code with one rectangle comparison more |
| Decorative motion capped at 30 fps, 12–20 fps preferred for pixels and linework | `partly accounted` | The travel asks for the next frame while it moves and stops as soon as it ends, and the reduced cadence is a 50 ms frame on the executor (20 fps). It is not an fps measurement: what the display delivers depends on the platform's vsync |
| Zero overlay-requested frames after settling when hidden, static, inactive, occluded or still, over 60 s | `not_measured` | The code requests a frame only while a travel moves and is not covered, and the delayed frame notifies only while a travel is still held; the 60 s observation needs a native window and a frame trace |
| Zero incorrect labels in a 1,000-switch stress run | **measured** | 0 of 1,000, above |
| 8 MiB per window and 32 MiB across the process, LRU eviction, CPU buffers and GPU allocations | **measured as accounting** | The budget's ceilings and eviction are unit-tested. What the identity actually charges today is CPU only: a cached sign path is charged its own path data (tens to hundreds of bytes), and **nothing on the GPU**, because Callsign keeps no texture. The GPU pool is counted and stays at zero until a treatment caches a raster; no production figure exists to report |

Hardware, scale, refresh, build and trace are recorded above for the parts that
were measured; the wall-clock rows have no trace because none was taken.

## Remaining limits and risks

- **The trail is this slice's own decoration.** MT-02's first rung is "drop trail
  samples", and Callsign's plate had none: the travel draws the moving edge at
  its last four instants, faintly, inside the plate, and that is what the first
  rung drops. It is visible on a reveal and clipped away on a fold, because a
  fold's earlier shapes are larger than the shape on screen. §26 does not
  describe it, so a reviewer may want it drawn differently or not at all; the
  order does not depend on how it looks.
- **Load alone reaches `Frozen`, not `Opaque`.** A frozen corner stops asking
  for frames of its own, so nothing times it afterward. The material rung is
  reached by the material's own condition (the substitute VS-06 states for a
  blur the window cannot draw) and is exercised by posing the level in a test.
- **The GPU pool has no producer yet.** It counts what a treatment with a cached
  raster would spend; today every entry is CPU.
- **Two remote windows can still disagree about a slot** (A5's note): the
  allocator is per window until #1372's session store lands. The cache itself is
  shared per process by window token, so the ceilings hold across windows.
- **The travel is drawn as a clip of the plate, not of the artwork.** A
  treatment whose art is composed per size (VS-02's separate display lists) will
  want its own reveal; the model, the copy swap and the reversal are shared.

## Check map

| Check | Where |
| --- | --- |
| The curve, the two lengths, the swap, reversal, the 1,000-switch stress | `crates/spaceport-gpui/src/identity/tests/handoff.rs` |
| MT-02's order and recovery | `crates/spaceport-gpui/src/identity/tests/degrade.rs` |
| The ceilings and eviction | `crates/spaceport-gpui/src/identity/tests/cache.rs` |
| The travel in a window, a session switch, Still, forced load, the material | `crates/spaceport-gpui/src/window/tests/identity_handoff.rs` |
| The press a travel shrinks around | `crates/spaceport-gpui/src/identity/tests/gesture.rs` |
| The fold at a resize (updated: it now travels) | `crates/spaceport-gpui/src/window/tests/identity.rs` |
