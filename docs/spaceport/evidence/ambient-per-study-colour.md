# Ambient: mix and match per-study colour (g1253)

Full-colour slice 3 (optional) of the ambient picker work: issue
[#1253](https://github.com/2389-research/spaceport/issues/1253), board card
`g1253`.

Base `d12c887c4e`, branch `feat/1253-per-study-colour` (worktree
`.worktrees/1253-per-study-colour`).

## Mockup

Interactive HTML mockup, the approved design with before/after, the mixed
frame, the disabled-under-`own` state and the narrow popover:

- slug: `spaceport-ambient-per-study-colour`
- page: <https://artifacts.folk-fujita.ts.net/p/spaceport-ambient-per-study-colour/>

Published before this slice and read back here with
`curl -fsS -o /dev/null -w "%{http_code} %{size_download}\n" …` → `200 52320`.
A local copy was read at `/tmp/g1253-mockup.html` (sha256
`f357f172…c483b`, matching the host's v1 file).

**Review-round addendum (v2).** The page was read first with `artifact get
spaceport-ambient-per-study-colour --json` (owner `clint@2389.ai`, v1 file
28,760 bytes), then the addendum was prepended above the reviewed design and
published with `artifact put spaceport-ambient-per-study-colour --file
/tmp/g1253-mockup-addendum.html --content-type text/html` → version 2, 29,842
bytes, sha256 `dc3f13ec…3747de`. Read back with `curl -fsS` → 53,401 bytes
served (the host chrome adds the rest), the addendum present and the v1 design
intact below it. The addendum states the shipped disc is a sibling
`Role::Button` with `aria_toggled`, pointer-clickable and screen-reader
activatable; that it has no keyboard shortcut yet (issue #1563); and that a
failure on the popover's second serial write leaves `ambient_colour_studies`
as the file had it (not "unset").

### Keyboard addendum (issue #1563, 2026-12-21)

The gap that addendum records is closed. The gallery's `Picker::key` now binds
the `space` keystroke on the tile the keys are on to the study's disc when that
tile names a study, reporting `Intent::ToggleColour` to the host it is drawn
in — the Settings page's draft commit and the popover's previewed list run the
same `ambient_colours::toggle` the disc's click and a screen reader's
activation run, and the disc's `aria_toggled` state updates with the key's
toggle. While the global setting is `own`, the key is silent like the disabled
disc it answers. A tile with no study (Off, Beacon, Garden, Weather) reports
nothing, so Space there is handed back to the field, which types it — and so
is a Space typed while the field still holds the keyboard, which keeps the
query typing spaces. The disc still
takes no focus and stays out of the tab order: one cursor per gallery, the
arrows step tiles, Enter picks, Space is the one key the disc answers, on the
tile the keys name. The mockup page carries this correction as its newest
addendum (version 3, 54,374 bytes; read back with `curl -fsS` → the keyboard
addendum first, the review-round one and the v1 design intact below it),
newest first above the review-round one. Tests:
`space_toggles_the_study_the_keys_are_on_and_leaves_other_tiles_to_the_field`
(unit, `Picker::key`), `space_toggles_the_cursor_study_in_the_settings_gallery`
(Settings host, commits the list key and no other),
`space_toggles_the_cursor_study_and_leaves_other_tiles_to_the_field` (popover
host, previews the list, restores it on Escape).

## What changed

- `crates/spaceport-settings/src/ambient_colours.rs` (new) and
  `ambient_colours/error.rs` (new): `AmbientColourStudies` parses and validates
  the list (first-occurrence-wins dedupe, written order, `as_spellings`,
  iteration, `contains`, `into_vec`), `colours_for` is the one
  listed-or-`own` rule, `toggle` lists or unlists a study, and `Error`
  names an unknown spelling
  (`InvalidAmbientColourStudies { study }`), wrapped by the crate root
  `Error::AmbientColours(#[from] …)`.
- `crates/spaceport-settings/src/sidebar_style.rs`: `SidebarStyle` gains
  `ambient_colour_studies: Vec<Ambient>` and `ambient_colours_for(style)`;
  `SidebarSettings` reads the raw list and `style()` parses it; the arm in the
  hand-written `Deserialize` keeps serde_ignored and `config set` aware of the
  key.
- `crates/spaceport-settings/src/preferences.rs`: `Preference::SidebarAmbientColourStudies(Vec<Ambient>)`
  writes a TOML array of `Ambient::as_str()` spellings through
  `toml_edit::Value::Array`; an empty list removes the key (`spelled()` cannot
  write a list).
- `crates/spaceport-settings/src/sidebar_draft.rs`:
  `SidebarKey::AmbientColourStudies` in `FIXED` with copy, preference and whole-list
  differ arms. A window writes the list it has, so the last writer wins.
- `crates/spaceport-gpui/src/sidebar/order.rs`: `ambient_ink()` passes
  `style.ambient_colours_for(style.ambient)`; `Ink::for_scene` and the
  `spaceport-sidebar` crate are unchanged.
- `crates/spaceport-settings-window/src/pages/sidebar/ambient.rs`: `Values`
  gains `colour_studies` and `colours_for(style)`; `Report::ToggleColour`;
  the gallery's disabled note when the global is `own`; the page's row control
  draws the current study in its effective pair.
- `crates/spaceport-settings-window/src/pages/sidebar/ambient/tile.rs` (new):
  the tile's roleless wrapper (group, hover, preview report), the
  `Role::ListBoxOption` option (thumb and name, no interactive child), the
  16 px colour disc at the preview's top-left (`Role::Button`, localized
  `<style> · its own colours` label, `aria_toggled`, `occlude`, stops
  propagation, disabled under `own`), the check badge, and the toggle tooltip.
  `crates/spaceport-settings-window/src/pages/sidebar/ambient.rs` stays under
  1,000 lines.
- `crates/spaceport-settings-window/src/pages/sidebar.rs`: `Values` carries the
  list; `ambient_row` passes the current study's effective colours.
- `crates/spaceport-settings-window/src/pages/sidebar/ambient/tests/colours.rs`
  (new): the per-tile acceptance and accessibility tests, split from
  `ambient/tests.rs` to keep both files under 1,000 lines.
- `crates/spaceport-gpui/src/settings_window/pages/sidebar.rs` and
  `controls/ambient.rs`: the Settings host passes the list and answers
  `Report::ToggleColour` through a committed sidebar draft, so a disc writes
  only the list key.
- `crates/spaceport-gpui/src/ambient_picker.rs`: the popover baseline is a
  `{ ambient, colour_studies }` snapshot; a disc previews the list without
  writing; a dismissal restores both and writes nothing; a pick writes
  `[sidebar] ambient` first and the list second only when a disc changed it.
- `crates/spaceport-i18n/locales/en-US/settings-ambient.ftl` and
  `settings.ftl`: the disc's accessible label, its two tooltips, the disabled
  note, and the added sentence to the Scene colours description.
- `crates/spaceport-settings/config-gpui.example.toml`:
  `ambient_colour_studies` documented in `[sidebar]` as a commented example
  (the `favorite_themes` precedent), so the managed default file parses with an
  empty list and no empty list lands in a file. `config.local.toml` is
  untouched.
- `docs/ambient-styles.md`: the list and union rule, non-study inertness, the
  tile disc and disabled state, the config example and refusal paragraph, the
  per-ink rendering bullet, the mockup link, and the test coverage list.
- `docs/spaceport/notes/ambient-effects-prd.md`: the slice-3 shipped entry and
  the stale style counts corrected to 77 styles / 73 studies.

### Refusals and semantics

- A style draws its own pair iff `style ∈ ambient_colour_studies` or
  `ambient_colours == "own"`; `SidebarStyle::ambient_colours_for` is the one
  decision point and the gallery's `Values::colours_for` calls the same
  `colours_for` helper.
- A config without the list draws exactly what it drew before: absent key with
  `ambient_colours = "theme"` draws theme ink for every style; with `"own"`
  every style is own.
- An unknown spelling fails the file with
  `Error::AmbientColours(Error::InvalidAmbientColourStudies { study })`; a value
  that is not a list of names is refused; duplicates collapse to the first
  write; `[]` parses as empty and a preference write of the empty list removes
  the key.
- `off`, `beacon`, `garden` and `weather` are accepted in the list and inert:
  the settings crate does not mirror the study table, and `Ink::for_scene`
  keeps the theme's inks for any scene with no study even under `own`.
- The Settings "Scene colours" row keeps its two segments; while it is `own`,
  every study's disc is checked and disabled, consumes the click instead of
  picking the style, and the gallery shows the note pointing at the row.

## Checks that ran

All on macOS arm64, in `.worktrees/1253-per-study-colour`, with `cargo` at
rustc/clippy 1.100.0. The review round re-ran the settings/settings-window/i18n
tests, the check chain and clippy after adding one settings test; the sidebar
and gpui suites last ran on the implementation commit, and no production or UI
test code changed in the review round.

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-settings -p spaceport-settings-window -p spaceport-i18n --lib` | i18n `test result: ok. 28 passed; 0 failed`; settings `test result: ok. 377 passed; 0 failed`; settings-window `test result: ok. 243 passed; 0 failed` |
| `cargo test --locked -p spaceport-sidebar --lib` | `test result: ok. 670 passed; 0 failed; 27 ignored; 0 measured; 0 filtered out` |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar:: settings_window::` | `test result: ok. 672 passed; 0 failed; 0 ignored; 0 measured; 4917 filtered out; finished in 57.82s` |
| `just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check` | `All source files are within 1000 lines.`; sorted 10/10 OK; conventions 12/12 OK; `2654 messages in 122 files are valid and used.`; `cargo fmt --all -- --check` silent |
| `cargo clippy --locked -p spaceport-settings -p spaceport-settings-window -p spaceport-sidebar -p spaceport-gpui --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.09s` (clean) |

## Not run, deferred to CI

- Windows platform jobs.
- `just ci` (the full workspace gates) and `just test` / `just nextest`.
- `live_gui` integration tests and native before/after captures: no GUI session
  here, so the visual evidence is the interactive HTML mockup only.
- Native `probe-rex-macos.sh` checks (unchanged surfaces).

## Limits

- A popover pick writes `[sidebar] ambient` first and `ambient_colour_studies`
  second when a disc changed the list. The two preference writes are serial,
  not one transaction: a failure on the second leaves the style applied and the
  list as the file had it.
- `SidebarKey::AmbientColourStudies` compares and writes the whole list, so two
  windows toggling different studies at once follow last-writer-wins.
- The managed defaults document `ambient_colour_studies` as a commented
  example, matching the "an empty list never lands in the file" rule; the key
  is still known to serde_ignored and `config set` through the hand-written
  `Deserialize` arm.

## Review follow-up

All three reviewers returned APPROVE/COMMENT with P2 notes only; no production
logic changed in this round.

- Keyboard reachability gap for the colour disc: it takes no focus and
  `Picker::key` has no binding for it (pointer click and screen-reader
  activation both work). Filed as issue
  [#1563](https://github.com/2389-research/spaceport/issues/1563) / board card
  `g1563`, and recorded in the mockup addendum.
- `one_tile_draws_its_palette_while_another_draws_the_theme` proves the
  resolution rule and that both thumbs render in one frame; it does not
  pixel-compare the painted canvases (sound by construction, since `tile`
  paints with `Values::colours_for`).
- `AmbientColourStudies` is exported from the settings crate as the parse
  helper while the stored type is `Vec<Ambient>`; the list's `as_spellings`,
  iteration, `contains` and `into_vec` are its surface.
- Three doc one-liners fixed in this round: the draft-test citation cites
  `crates/spaceport-settings/src/tests/sidebar_draft.rs`, the status-ink
  rendering bullet no longer claims only the blocked beacon uses the status
  colour, and the PRD's R8 now says the eight sections / 77 styles.
- Added `writing_ambient_colours_keeps_the_study_list_and_its_comment` in
  `crates/spaceport-settings/src/tests/ambient.rs`, pinning that writing
  `ambient_colours` over a file holding `ambient_colour_studies = ["strata"] #
  mine` keeps the array and its comment verbatim.
- Re-ran the settings/settings-window/i18n tests after the test addition and
  the check chain and clippy; results are in the checks table above.
