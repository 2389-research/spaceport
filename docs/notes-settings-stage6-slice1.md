# Settings stage 6, slice 1: the Status bar page

The first slice of A9 in the [backlog](notes-backlog-2026-11-26.md) — stage 6 of
[`notes-settings-extraction.md`](notes-settings-extraction.md), which moves the
Settings pages and their controls into `crates/spaceport-settings-window`. Base
revision `a59d0f14d1`. Branch `pr/settings-stage6-slice1`.

This one page crossed the line. Nothing else in the window changed shape, no
message was added or renamed, and no crate gained a dependency.

## 1. Why the Status bar page first

Stage 6 is eleven pages plus `controls/` (≈3,700 production lines). The pages do
not share one dependency set, so the order is "fewest app-owned reads first".
Counted at `a59d0f14d1`, the smallest page that reads nothing but the values a
page is handed:

| Page | Lines | What it read beyond `PageState` |
| --- | --- | --- |
| `status_bar.rs` | 161 | nothing: `config.status_bar`, `config.show_network_quality`, `theme` |
| `language.rs` | 93 | `persistence.quitting()/closing()`, `self.dropdown`, `open_dropdown`/`pick_dropdown`/`close_dropdown` |
| `window.rs` | 96 | `number_value`, `number_edit_for`, `commit_number`, `begin_number_edit`, `render_backdrop_controls` |
| `configuration.rs` | 151 | `controls.local_path`/`local_file`, `page.gate_shared` |
| the rest | 137-413 | `persistence`, `dropdown`, `number_edit_for`, `hex_edit`, `remote_history`, `shared_gate`, `sidebar::paint` |

`status_bar` is the only page whose entire input is one `spaceport_settings`
value, one `bool`, the theme, and the preference each control saves. Every other
page reads window state that has no crate-side home yet (the persistence
lifecycle, the open dropdown, the number-editing preview, `SearchInput`).

## 2. The seam: a page reports the preference, the window saves it

The window's `preference_toggle` (`controls/preferences.rs`) built one switch and
wired `cx.listener` to `save_preference`. That is the only thing a page did with
the save path, so the page takes one parameter instead:

```rust
pub fn status_bar(
    theme: &Theme,
    items: StatusBar,
    network_quality: bool,
    on_edit: impl Fn(Preference, &mut Window, &mut App) + 'static,
) -> Div
```

`Preference` is `spaceport_settings::preferences::Preference`, already below the
app and already the value this page's controls were constructed with, so the
crate names it rather than inventing a mirror enum to convert through. The app's
`SettingsWindow::render_status_bar` is 25 lines: read the two values, upgrade a
`WeakEntity` in the closure, call `save_preference`. The page keeps `Edit`'s
meaning (`Hide`, `Icon`) and every control's id, so the window's search, its
debug selectors and its native probes all still name the same elements.

`ui::note` was added to the kit for the page's one line of explanation. It is the
app's `control_note` moved, not a second styling: `control_note` now delegates to
it, so the four other pages that draw a note keep one definition.

## 3. What moved, by file

| Was | Now |
| --- | --- |
| `crates/spaceport-gpui/src/settings_window/pages/status_bar.rs`, 161 lines | `crates/spaceport-settings-window/src/pages/status_bar.rs`, 190 lines |
| `SCOPES` and `STYLES`, the `ButtonRow` table, the page's rows | the same, private to the crate page |
| `SettingsWindow::render_status_bar` | a 25-line wrapper in the app |
| `pages/status_bar/tests.rs`'s `choices_name_messages` | the crate's `every_id_the_page_names_is_a_message` |

The crate is 29 lines longer than the app file was, and the difference is the
four helpers that replaced entity methods: `switch`, `pick`, `choices`, and
`ButtonRow::all`. `pages.rs` declares the module and nothing else; the ten pages
after this one land beside it.

`crates/spaceport-gpui/src/settings_window/pages/status_bar.rs` no longer globs
`gpui::*`. An app test module that globs it into scope gets `gpui::test` as its
`#[test]` and the macro expands into itself — the recursion limit error AGENTS.md
warns about. Importing the four names the wrapper needs avoids it, and is why the
crate page keeps its own `use gpui::{prelude::*, *}`.

## 4. Tests

New, in the crate (`src/pages/status_bar/tests.rs`, drawn by a fixture view that
records each reported preference and needs no `SettingsWindow`):

- `every_control_reports_the_preference_it_changes` — the five catalog rows are
  painted, and each of the seven controls reports the `Preference` it changed.
- `a_hidden_button_offers_no_style_to_pick` — a hidden button's style segments
  are drawn disabled and save nothing, while its switch brings it back with its
  name.
- `every_id_the_page_names_is_a_message` — the four ids in `SCOPES`/`STYLES` and
  the page's two consts pass `takes`, so none can leave the catalog.

Kept in the app, unchanged and now driving the crate-drawn rows by the same debug
selectors: `pages::status_bar::tests::status_bar_controls_save_typed_edits`,
`tests/pages_behaviour.rs`'s network-quality row, and `tests/en_xa.rs`'s
pseudo-locale leak check for this page.

## 5. Verification

- `cargo test -p spaceport-settings-window` — 48 passed (three new)
- `cargo test -p spaceport-gpui --bin spaceport settings_window::` — 213 passed
- `cargo clippy -p spaceport-settings-window -p spaceport-gpui --all-targets`
- `cargo fmt --all -- --check`, `just check-file-size`, `just check-sorted`,
  `just check-i18n` (2,075 messages in 112 files, all valid and used)
- Not run here: the native window checks and the `integration-test` probes that
  click real controls, which need a desktop; CI's platform jobs cover them, and
  no selector or layout changed.

## 6. What this does not do

- No other page moved, and `controls/` did not move.
- `AGENTS.md`'s crate table and this note's parent design still say the pages are
  the app's. Stage 7 records the extraction; this note records the slice.
- The next slice's cheapest page is `language.rs`, which needs the dropdown's
  open state and the window's quitting/closing flags passed as values — or
  `window.rs`, which needs the number field's editing preview.
