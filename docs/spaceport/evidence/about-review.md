# About 1.0 · review slice (issue #1408)

The headless half of slice 6: the compact and large layouts checked against the
PRD's viewport set, the 1.0 route compared with the NFO row by row, the migration
switch and its fallback audited, and one fix-up the review uncovered. The
**native measurements are not in this file** — they need a GUI machine and are
`not_run` here, with the run sheet at the end.

Kit: the Dev Kit's PRD (`/tmp/about-kit/PRD.md`, §01, §04 "Migration", §06) and
its viewport set. Branch base: `origin/main` at `d2172aa33`, where slices 1a–5b
are merged and the ordinary route is already the 1.0 document.

Everything below ran on a macOS machine with **no GUI session and no audio
device** (`screencapture -x` fails, so there are no native captures and no
release-window timings). The layout numbers come from the GPUI test executor at
1× device scale, which is a real layout and not a mock, but not a Retina window.

Commands run for this file:

```sh
cargo test --locked -p spaceport-gpui --bin spaceport -- about::
```

371 tests pass, 19 of them added here.

## 1 · Comparison: the 1.0 route read against the existing NFO

The row set is the same on both routes, because both build it from the same
functions in `crates/spaceport-gpui/src/about/nfo.rs`. "In the document?" is
therefore a statement about which builder each route calls, and the test column
is what holds it.

| NFO row (debug selector) | In the 1.0 document? | Where it is built | Test |
|---|---|---|---|
| wordmark `about-icon` | **No — by design** | `nfo.rs:121` only; the PRD replaces the old marquee margin with the framed stage and asks for the name once, so the 1.0 route draws no second oversized wordmark (§04 "Change map") | `tests/classic.rs::every_row_the_classic_nfo_draws_is_in_the_document` |
| name `about-name` | Yes | `nfo.rs:113`, in the reading area at `document.rs:175` | same; `tests/document.rs::the_document_lays_the_stage_above_the_reading_area` |
| version `about-version` | Yes, and it is now a press: copying the version is a control, its result said in the row's own line | `nfo.rs:185` | `tests/copy.rs`, `tests/classic.rs` |
| publisher `about-publisher` | Yes | `nfo.rs:141` | `tests/classic.rs`, `tests/attribution.rs` |
| repository `about-repository` | Yes, same target `https://github.com/2389-research/spaceport` | `nfo.rs:161` | `tests/classic.rs::the_links_open_the_same_addresses_on_both_routes`, `tests/links.rs` |
| summary `about-summary` | Yes | `nfo.rs:166` | `tests/classic.rs` |
| upstream credits `about-upstream-credits` | Yes | `nfo.rs:170` | `tests/classic.rs`, `tests/en_xa.rs` |
| independence `about-unaffiliated` | Yes | `nfo.rs:175` | `tests/classic.rs` |
| development build `about-build`, `about-branch`, `about-pr` | Yes, `render_about_build` is called by both routes (`document.rs:176`) | `nfo.rs:229` | `tests/document.rs::a_worktree_build_says_its_branch_in_the_reading_area` |
| site `about-website` | Yes, `https://herdr.dev/` | `nfo.rs:261` | `tests/classic.rs::the_links_open_the_same_addresses_on_both_routes` |
| site `about-upstream-repository` | Yes, `https://github.com/sheprd-labs/sheprd` | `nfo.rs:270` | same |
| fine print `about-copyright` | Yes, as the wrapper both routes put the three credit rows in | `nfo.rs:281` | `tests/classic.rs` |
| modifications `about-modifications` | Yes | `nfo.rs:291` | `tests/attribution.rs` |
| upstream copyright `about-original-copyright` | Yes | `nfo.rs:298` | `tests/attribution.rs` |
| license `about-license` | Yes, `https://www.apache.org/licenses/LICENSE-2.0` | `nfo.rs:306` | `tests/classic.rs`, `tests/links.rs` |
| notices `about-notices` | Yes, `…/blob/main/NOTICE` | `nfo.rs:311` | same |
| greetz `about-greets` | Yes | `nfo.rs:323`, in the reading area at `document.rs:180` | `tests/classic.rs` |
| marquee band `about-marquee` | **No — by design** | the classic overlay's band (`scene.rs`) rides the demo; the 1.0 route says the same `about-marquee` message once, still, as the footer's greeting `about-greeting` (`document.rs:191-226`) | `tests/classic.rs::the_marquees_message_is_the_footers_greeting` |
| overlay canvas `about-scene` | **No — by design** | the classic overlay only; the 1.0 route has the framed `about-stage` and `about-frame` | `tests/stage.rs` |
| OK `about-close` | Yes, the same localized `about-ok`, drawn by the same builder (`nfo.rs:337`) from the footer at `document.rs:225` | `nfo.rs:337` | `tests/classic.rs`, `tests/transport.rs::closing_the_box_gives_the_keyboard_back` |

**Nothing lost.** Every credit row the NFO has ever said is drawn by the 1.0
route, from the same builder, with the same link targets, and the localized OK
still closes the box from the footer. `tests/classic.rs` pins the row set on both
routes by debug selector: a row that went missing from either side fails.

**Nothing duplicated.** The document draws one column: each of its rows stands
clear of the one before it (`tests/classic.rs::the_documents_rows_stand_once_each_in_order`),
and the three pieces the classic route has and the document does not —
`about-icon`, `about-marquee`, `about-scene` — are named in the test and are
exactly the ones the PRD's change map replaces. "Said once" is a property of the
builders (each row is built by one function called once from one place), held by
that row-set comparison rather than by counting text: the accessibility tree does
not carry the non-interactive rows, so a counting test would have proved nothing.

**Still actionable.** All five links open their own address on both routes, and
the box stays open behind the browser; the version row copies on both routes
(`tests/copy.rs`).

## 2 · Layouts: the PRD's viewport set, at both text sizes

`tests/layout.rs` reads every claim at 320 × 580, 360 × 600, 375 × 800,
505 × 627, 800 × 600, 1024 × 768 and 1728 × 1117 (the large Retina window), at the
window's own 12 px text size — the reading area sets 12.5 — and at an enlarged
20 px, which the reading area clamps to 16.

| PRD claim | Test | Result |
|---|---|---|
| "Preserve aspect ratio at every width" (§01 stage) | `the_stage_keeps_the_surfaces_aspect_and_never_enters_the_reading_area` | holds: 16∶9 within 1 % at all 14 combinations; the stage is never wider than the reading area and never reaches into it |
| "Start from a 34 px button height … Never shrink text to fit an artwork preference" (§01 transport) | `the_transport_keeps_the_references_floor_and_no_control_leaves_the_row` | holds: the row is ≥ 34 px everywhere and every control is inside it; it grows (42 px at 320 × 580, 53.5 px at 320 × 580 with enlarged type) where it must wrap |
| Drop BPM first, then the scene's name, keeping the accessible name (§01 transport) | `tests/transport.rs::the_picker_drops_the_tempo_before_the_name`, `a_shortened_picker_keeps_its_accessible_name` | holds (pre-existing) |
| "13 px mono with a 1.35–1.45 line height" (§01 reading area) | `the_reading_area_keeps_the_references_line_height_and_never_shrinks` | holds: 1.35 at every size; the row size is clamped to 11–16 px, so enlarged type stops growing rather than shrinking |
| "At 505 × 627 the standard English release should fit without scrolling" (§01 footer) | `the_standard_release_fits_the_references_viewport_without_scrolling` | holds: all 14 rows and the OK fit, the document is 553 px in 575 px of room, nothing scrolls |
| "For narrower or shorter windows … allow vertical scrolling" (§01 footer) | `a_viewport_that_cannot_hold_the_release_scrolls_the_reading_area_whole` | holds: at 320 × 580, 360 × 600, 375 × 800 and at 505 × 627 with enlarged type the rows are laid out whole and the scroller reaches the greeting |
| "Anchor over the artwork. On a short stage use a scrollable settings pane in place of the art" (§01 options) | `the_display_options_cover_the_artwork_at_every_viewport`, `tests/options.rs::the_options_replace_the_artwork_on_a_short_stage` | holds: the surface is the stage's own box at all 14 combinations, and every offer is laid out inside it |
| "Choose any of ten scenes" (§A2) — the picker lists ten rows | `the_scene_menu_keeps_its_ten_rows_at_every_viewport` | holds: ten rows, in display order, at every viewport and text size; a short stage scrolls the menu |
| "Reduced motion starts at a composed still" (§01 state transitions) | `the_stage_holds_a_composed_still_under_reduced_motion_at_every_viewport` | holds — after the fix-up in §5: the box opens on a still and the still lays out exactly as the moving one does |
| Enlarged type (§06 "the enlarged-type wrap or labelled overflow menu") | `the_reading_area_keeps_the_references_line_height_and_never_shrinks`, `tests/transport.rs::enlarged_type_shortens_the_label_and_not_the_type` | holds: the transport wraps and grows, the picker drops to its slot, the type is never shrunk |

Measured layout, normal text (reading area at 12.5 px), 1× scale, logical pixels:

| Viewport | Stage | Transport | Reading area | Document | Panel room | Reading scrolls | Panel scrolls |
|---|---|---|---|---|---|---|---|
| 320 × 580 | 213.5 × 120.0 | 42.0 | 354.5 | 554.0 | 528.0 | yes | yes, 26.0 |
| 360 × 600 | 220.0 × 123.5 | 42.0 | 354.5 | 557.5 | 548.0 | yes | yes, 9.5 |
| 375 × 800 | 337.0 × 189.5 | 42.0 | 354.5 | 623.5 | 748.0 | yes | no |
| 505 × 627 | 268.0 × 150.5 | 34.0 | 331.0 | 553.0 | 575.0 | no | no |
| 800 × 600 | 220.0 × 123.5 | 34.0 | 331.0 | 526.0 | 548.0 | no | no |
| 1024 × 768 | 466.0 × 262.0 | 34.0 | 331.0 | 664.5 | 716.0 | no | no |
| 1728 × 1117 | 466.0 × 262.0 | 34.0 | 331.0 | 664.5 | 1065.0 | no | no |

Measured layout, enlarged text (reading area at its 16 px clamp):

| Viewport | Stage | Transport | Reading area | Document | Panel room | Reading scrolls | Panel scrolls |
|---|---|---|---|---|---|---|---|
| 320 × 580 | 213.5 × 120.0 | 53.5 | 453.5 | 672.5 | 528.0 | yes | yes, 144.5 |
| 360 × 600 | 213.5 × 120.0 | 53.5 | 453.5 | 672.5 | 548.0 | yes | yes, 124.5 |
| 375 × 800 | 337.0 × 189.5 | 48.0 | 453.5 | 736.5 | 748.0 | yes | no |
| 505 × 627 | 213.5 × 120.0 | 34.0 | 453.5 | 653.0 | 575.0 | yes | yes, 78.0 |
| 800 × 600 | 213.5 × 120.0 | 34.0 | 453.5 | 653.0 | 548.0 | yes | yes, 105.0 |
| 1024 × 768 | 342.0 × 192.5 | 34.0 | 453.5 | 725.5 | 716.0 | yes | yes, 9.5 |
| 1728 × 1117 | 466.0 × 262.0 | 34.0 | 453.5 | 795.0 | 1065.0 | yes | no |

"Panel scrolls" is the box chrome carrying a document taller than the panel's
content box; the reading area is still the surface that folds the rows, and the OK
stays reachable by Tab and by Escape in every case.

### Exceptions to the PRD, with the measurement that produced them

1. **The stage at 505 × 627 is 268 × 151, not the reference's "about 480 × 270"**
   (§01 "What lives in the window"). The panel's content box at that viewport is
   466 wide and 575 tall; the transport (34), the footer (32), the 4 px gap and
   the 354 px the reading area reserves for the 21 lines the standard English
   release sets leave 150.6 px of height, so the 16∶9 stage is 268 wide. The
   reference's frame gives the art more of the box and the words less.
   **Not fixed here:** matching 480 × 270 means retuning the document's own
   proportions, and "retuning the design to hit a number without an addendum to
   #1363" is an explicit non-goal of #1408. Recorded for that addendum.
2. **A compact window scrolls the panel chrome, not only the reading area.** At
   320 × 580 the document is 554 px in 528 px of room (26 px), and with enlarged
   type 672.5 in 528 (144.5 px). The PRD allows vertical scrolling for narrower
   or shorter windows and larger text, so this is within it — but it means the
   reading area is not the only scroller at the very smallest size.
3. **The stage has a 120 px floor.** Below it the document scrolls instead of
   shrinking the picture further, so at 320 × 580 with enlarged type the stage
   holds its 213.5 × 120 (the smallest picture the box draws) while the document
   scrolls. The PRD does not set a floor; this is the document's own rule.
4. **A tall but narrow window (375 × 800) still scrolls the reading area**,
   because 337 px of width wraps more rows than the 21 the room reserves. The PRD
   expects that ("narrower … windows … allow vertical scrolling"); noted because
   375 × 800 reads like a roomy viewport.

## 3 · The switch, and the fallback

| What must hold | Where it holds | Test |
|---|---|---|
| The ordinary open is the 1.0 route | `AboutSession::open` (`session.rs`), `about.rs::open_about` | `tests/classic.rs::the_development_switch_still_asks_for_the_classic_overlay`, `tests/session.rs::the_development_switch_picks_the_legacy_route` |
| `SPACEPORT_ABOUT_CLASSIC` still asks for the classic overlay, in a development build only | `scene.rs::classic_for` | `tests/classic.rs::the_development_switch_still_asks_for_the_classic_overlay`, `tests/scene.rs::the_plain_panel_is_asked_for_by_a_variable_in_a_development_build` |
| The legacy five still paint their own stage and say the whole NFO over it | `scene.rs`, `demos.rs` | `tests/classic.rs::the_five_legacy_demos_still_draw_and_close`, `tests/scene.rs::the_scene_covers_the_credits_and_the_marquee_rides_its_top`, `the_mark_stands_in_the_room_the_credits_leave_it` |
| The legacy overlay still closes in one step | `keys.rs` | `tests/scene.rs::the_legacy_overlay_closes_in_one_step` |
| The legacy route's links, rows and build identity still work | `nfo.rs` | `tests/attribution.rs::ownership_rows_and_project_links_fit_the_about_box`, `tests.rs::about_box_shows_build_identity_and_opens_links` |
| The plain credits are a working fallback box: every row, the links, and both ways out, with no stage and no transport | `Route::Plain` → `scene::panel(..., plain)` | `tests/classic.rs::the_plain_route_is_the_credits_alone_and_still_works` |

**The fallback is a seam, not yet a path.** `Route::Plain` draws the NFO with no
stage and it works, but *nothing selects it at run time*: `session.rs` says so
("Slice 1 defines the seam; nothing selects it"), and the handoff cannot fail its
way there — `handoff::draw::frame` is total (`(Frame, Scratch)`, no `Result`), so
a rasterization failure has no route to report. Two follow-ups, both outside this
slice's headless half:

- give the frame pass an error and have `advance_about`/`FrameView` fall back to
  `Route::Plain` on it (the PRD's "If rendering fails, use the plain document");
- a test that a failed frame leaves the plain document on the panel with OK and
  Escape still working.

**The migration switch does not flip in this change.** The ordinary route was
already the 1.0 one before this branch, and per the PRD it is only *complete* once
the targets in §4 have been measured on a GUI machine. Nothing here removes
classic, and no default changed.

## 4 · Measurements: `not_run` on this machine

No GUI session, no audio device, no release window, no captures. Every cell below
is `not_run`, and the run sheet names what a GUI machine must do to fill it.

| Target (§06) | Method | 1× M1 Max | 2× M1 Max | 1× lower-powered | 2× lower-powered |
|---|---|---|---|---|---|
| First art ≤ 150 ms p95 over 30 opens, NFO shown without awaiting art | release build, 30 opens per device scale | not_run | not_run | not_run | not_run |
| p95 worker ≤ 22 ms | 60 s per style and per scene, 30 fps requested | not_run | not_run | not_run | not_run |
| UI presentation ≤ 4 ms | same run, per frame | not_run | not_run | not_run | not_run |
| < 2 % missed 33.3 ms deadlines | same run | not_run | not_run | not_run | not_run |
| ≤ 48 MiB incremental CPU per visible session | peak resident minus baseline app and GPU driver | not_run | not_run | not_run | not_run |
| No steady climb over 100 switches and 50 open/close cycles | resident memory after each batch | not_run | not_run | not_run | not_run |
| No recurring paint while paused, hidden, reduced or closed | frame counter + GPU present counter, 60 s per state | not_run | not_run | not_run | not_run |
| No sound while hidden or closed | audio device active-stream counter | not_run | not_run | not_run | not_run |
| Terminal input still responsive while About is open | typing latency in a pane behind the box | not_run | not_run | not_run | not_run |
| Each supported graphics backend | repeat every row on Metal, and on Linux on the supported backend | not_run | not_run | not_run | not_run |

### Run sheet for a GUI machine

1. Build a release bundle: `just bundle release` on macOS (`cargo build --locked
   --release -p spaceport-gpui` elsewhere), and run it from the bundle so the OS
   window and GPU path are the shipped ones.
2. Pin one scene at a time: `SPACEPORT_ABOUT_SCENE=<slug>` for each of the ten
   catalog slugs, and `SPACEPORT_ABOUT_DEMO=starfield` etc. for the five legacy
   demos. Both pins are development-build only.
3. Open and close about 30 times (Help → About, Escape) with a screen recorder on
   and time the first presented art from the open to the first frame in the
   window; take the p95 of the 30.
4. With one scene open for 60 s, record worker time and UI present time per frame
   and the missed 33.3 ms deadlines, for Vector and for Pixel, at 1× and 2×
   (`HERDR_UI_SCALE` or the display's own scaling).
5. Take peak resident memory of the app process with About closed, with one
   session visible, and after 100 scene switches and 50 open/close cycles; report
   the difference against the baseline app and the GPU driver.
6. Repeat the six states — running, paused, window hidden, OS reduced motion on,
   box closed, and scrolled so the stage is off screen — for 60 s each, counting
   painted frames and audio streams started.
7. Capture the seven viewports of §2 at 1× and 2×, in the default Full color,
   dark panel, lettering on, plus one Mono and one Tinted still, and attach them
   to the PR beside the kit's own frames.
8. Write the table above with the numbers, and record every exception with the
   measurement that produced it.

## 5 · Fix-ups this review produced

1. **Reduced motion is a composed still on the 1.0 route.** The PRD says "Reduced
   motion starts at a composed still" and "If reduced motion turns on during
   playback, freeze the image … leave music at the user's chosen state" (§01
   state transitions); the ordinary route honoured QA slow animations but not the
   host's reduced-motion setting — `advance_about` advanced the scene clock from
   `motion::now()` whatever the setting said. Now `AboutSession` carries the
   host's `reduced` flag (`still()` = the reader's pause or the host's setting),
   `open` reads it once an open, `advance_about` reads it every frame (so turning
   it on mid-playback needs no second path), the scene clock holds while it is
   set, and `asks_for_picture` is the one rule that decides whether the stage asks
   for a frame — a still asks only when its look or its box moved, so a score
   playing under a still no longer repaints it once a frame. Resuming after the
   setting goes off continues from the frame it held, with no jump, and a song
   keeps running at the reader's level throughout. Tests:
   `tests/session.rs::reduced_motion_opens_on_a_composed_still_and_leaves_the_song_alone`,
   `reduced_motion_freezes_mid_playback_and_resumes_from_the_frame_it_held`,
   `a_still_asks_for_a_picture_only_when_its_look_or_box_moves`, and
   `tests/layout.rs::the_stage_holds_a_composed_still_under_reduced_motion_at_every_viewport`.
   The still is a state of its own (`reduced`) rather than the reader's `paused`
   flag, so the transport's Pause control keeps saying what the reader set and
   turning the host's setting off resumes the picture; a box under reduced motion
   therefore reports `paused == false` while it is a still.
   The window's per-frame read is one line in `window.rs::advance_about` and is
   **not covered by a test**: the test window built by
   `sidebar::layout_tests::fixture_window` does not install the frame loop a
   constructed window installs (`window::poll_on_frame`, registered in
   `window/construct.rs`), so no test frame reaches `advance_about`. What is
   covered is every rule it calls.

## 6 · Degradation order: an exception still to build

The PRD's degradation rule (§06) — "First reduce supersampling on compact
displays, then reduce interior strokes symmetrically", keeping outline, identity,
controls, score timing and content — **is not implemented anywhere in the tree**
as this branch stands.

- There is no load- or size-driven supersampling switch: the Vector raster is
  always drawn at its fixed 1600 × 900 and filtered down to the stage
  (`handoff/draw.rs::raster`, `resample`), and Pixel always at 480 × 270 with
  nearest sampling.
- There is no symmetric interior thinning: `render/liquid.rs` draws every strand
  it is told to (the PRD's "under load thin interior strands symmetrically"
  sentence has no counterpart), and nothing in `render/` or `handoff/` decides
  what to drop under pressure.
- There is also no failure path to fall back from: `draw::frame` is total, so
  "if rendering fails, use the plain document" has nothing to catch yet (§3).

This is a renderer concern that slices 3/4 own, not a review fix-up: it needs a
decided policy (which displays count as compact, what the thinning step is) that
this slice should not invent. Recorded here as an unmet §06 target with no
measurement — there is nothing to measure.

## 7 · What is left for slice 6

- Everything in §4: the measured targets on a GUI machine, at 1× and 2×, on two
  machines and every supported backend, plus the native captures for the PR.
- The stage's size at 505 × 627 (§2 exception 1), which needs an addendum to
  #1363 before the design is retuned.
- The failure-to-plain-document path (§3) and the degradation order (§6), both of
  which need a renderer that can fail or degrade.
- The migration switch flips only after the first of those exists.
