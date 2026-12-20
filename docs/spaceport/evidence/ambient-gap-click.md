# Ambient: click the sidebar's empty space to open the gallery (g1251)

Switching slice 4 (optional) of the ambient picker work: issue
[#1251](https://github.com/2389-research/spaceport/issues/1251), board card
`g1251`.

Base `e689a82961`, branch `feat/1251-ambient-gap-click` (worktree
`.worktrees/1251-ambient-gap-click`).

## Mockup

Interactive HTML mockup, before/after with the inert states (row click, off,
rows fill the panel, rail/collapsed, hidden) and the garden coexistence:

- slug: `spaceport-ambient-gap-click`
- page: <https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-gap-click/>

Published with `artifact put spaceport-ambient-gap-click --file … --content-type
text/html` after reading `artifact get`; the page was read back with `curl -fsS`
(51,465 bytes) to confirm the published HTML matches.

## What changed

- `crates/spaceport-sidebar/src/ambient/gap.rs` (new): `GapTarget`, the gap box
  as the ambient gallery's click target. Window capture-phase mouse listeners
  over the gap box (the garden playfield's precedent) record the pointer's
  presence, and a press and release within 6 px, both inside the gap and — for
  the garden — neither on a creature, call the open callback. It never claims a
  hitbox, never stops an event and adds no accessibility node. `offer` sets
  `CursorStyle::PointingHand` on the window while the pointer is inside the box
  and no overlay covers the panel.
- `crates/spaceport-sidebar/src/ambient.rs`: `layer` takes an optional
  `GapTarget`, passes it (and the garden's playfield) to the gap box's canvas
  paint, and documents the target. A dated `too_many_lines` allow keeps the
  109-line `layer` explicit; the next change to it should split the frame
  closure out.
- `crates/spaceport-gpui/src/sidebar/view/ambient.rs`: `AmbientView` builds one
  `GapTarget` per view and hands it to the layer; its open callback calls
  `open_ambient_picker`, and its covered callback reads `menu.page.is_some()` so
  an open menu or gallery keeps the press for itself (a click on the gap while
  the gallery is open dismisses it instead of reopening it). Adds a `cfg(test)`
  `gap_cursor` probe.
- `crates/spaceport-gpui/src/sidebar/tests/ambient_gap.rs` (new): 9 headless
  GPUI tests for the new contract.
- `crates/spaceport-gpui/src/sidebar/tests/ambient_garden.rs`: the garden's
  empty-gap click now opens the gallery and still ripples; drags and creature
  clicks still open nothing, and the new expectations were added alongside the
  existing ones.
- `docs/ambient-styles.md`: pointer note and "Opening the gallery from the gap"
  section with the mockup link.

### Garden coexistence

With the fleet garden on, an empty-gap click **ripples and opens the gallery**:
the playfield's touch and the gap target's open do not exclude each other. A
click on a creature opens only its row and never the gallery. A drag that
starts in the gap neither ripples nor opens.

### Inert cases

- Scene `off`: no layer mounted; no listener, no pointer, no gallery.
- Rail, collapsed and hidden sidebar: the rows panel is not drawn, so the
  ambient view is not mounted; inert.
- Rows fill the panel (or a frame draws nothing above its floor): the layer
  boxes no gap, so no target is registered; inert.
- Pointer on a workspace or agent row: the capture listeners see a position
  outside the gap and ignore it; the row selects itself as before.
- Any open menu or gallery: the press belongs to the overlay; the gap does not
  reopen the gallery.

## Checks that ran

All on macOS arm64, in `.worktrees/1251-ambient-gap-click`, with `cargo` at
rustc/clippy 1.100.0.

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::` | `test result: ok. 409 passed; 0 failed; 0 ignored; 0 measured; 5032 filtered out; finished in 19.10s` |
| `cargo test --locked -p spaceport-sidebar --lib -- ambient::` | `test result: ok. 577 passed; 0 failed; 27 ignored; 0 measured; 93 filtered out; finished in 11.13s` |
| `just check-file-size && just check-conventions && just check-sorted && just format-check` | all clean (file-size, conventions tests 12/12, sorted tests 10/10, `cargo fmt --all -- --check` silent) |
| `cargo clippy --locked -p spaceport-sidebar -p spaceport-gpui --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 38.27s` (clean) |

`the_ambient_scene_adds_no_accessibility_nodes` (all `Ambient::ALL` styles) ran
as part of the sidebar suite and passed; the new
`the_gap_target_adds_no_accessibility_nodes` also compares node counts across
all styles with the pointer resting on the gap.

## Not run, deferred to CI

- Windows platform jobs.
- `just ci` (the full workspace gates) and `just test` / `just nextest`.
- `live_gui` integration tests and native before/after captures: no GUI session
  here, so the screenshots in the PR are the interactive HTML mockup only.
- Native `probe-rex-macos.sh` checks (unchanged surfaces).

## Limits

The target is the gap box the ambient layer boxes, which only exists where the
frame draws something above its floor. A fleet scene with an empty fleet (the
garden or weather with no agents, or the beacon with nothing blocked) draws the
floor alone and therefore offers no click target, although
`ambient_layer_shown()` is true. This follows the card's "gap box or no box"
rule and the same box the garden's playfield already uses.

## Review follow-up (P2 fixes)

- `GapTarget::idle` clears the recorded pointer, press and offered cursor. The
  layer calls it on every frame it boxes no gap (the floor canvas paints
  unconditionally), and `prepare_groups` clears it when the scene is not
  mounted (off, rail, collapsed, hidden). `GapTarget::offer` also checks that
  the recorded place is still inside the box the frame draws, so a moved or
  returned box offers no hand without a new mouse move.
- `crates/spaceport-gpui/src/sidebar/tests/ambient_gap.rs` adds
  `a_stale_gap_hover_is_cleared_when_the_gap_box_leaves` (rows fill, box
  returns, scene off and back) and
  `a_gap_click_while_the_gallery_is_open_dismisses_it` (the `covered` branch).
- Re-run on the fix commit: `sidebar::` 411 passed; `spaceport-sidebar --lib
  ambient::` 577 passed, 27 ignored; clippy, file-size, conventions, sorted
  and format checks clean.
