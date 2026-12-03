# Settling `controls/`: what stays, what should cross, what is dead

The last open question of A9 in the [backlog](notes-backlog-2026-11-26.md) —
stage 6 of [`notes-settings-extraction.md`](notes-settings-extraction.md), the
Settings pages and their controls. Issue #317 scoped the stage as "eleven page
modules and `controls/*`". All eleven pages have crossed; `crates/spaceport-gpui/src/settings_window/controls/`
has not.

This note answers one question, for each module under `controls/`: is this
paint the crate's, is it state the app keeps by design, or is it dead? Read at
`42e079ac04`, which is `origin/main` at the time of writing. Every `file:line`
below was read at that revision.

**Verdict.** `controls/` is **not** legitimately app-side, and #317 should not
close as-is. Four of its seven production files hold paint that draws from
`spaceport-settings` values, the theme and the crate's own messages, and
nothing else — ≈755 of its 1,486 production lines. What remains is the saves,
a save-path test double, two delegates and the window's own state, which is the
app's half of the seam. That is three remaining slices, not a reopening of the
stage: §6 sizes them.

## 1. The boundary rule these classifications use

The crate already states the rule in three places, and this note applies those
sentences rather than inventing a fourth.

| Rule | Source | What it says |
| --- | --- | --- |
| **R1 — paint from values is the crate's** | `crates/spaceport-settings-window/src/lib.rs:8-11` | "Each builder takes the theme and the values it draws, and answers through the closures it is given." |
| **R2 — reading the OS or another window is the app's** | `crates/spaceport-settings-window/src/pages/window.rs:4-6`, [`notes-wx50.md`](notes-wx50.md) §5 | "The backdrop tiles own a file chooser and the app's native saves, so the window paints them"; the integration list "builds a `Div` from its source window's state" |
| **R3 — every save is the app's; a control reports a typed intent** | `crates/spaceport-settings-window/src/pages/theme.rs:8-10` | "What a control asks for the page reports through `on_report`; the window owns the theme it drafts … and every save." |

Two corollaries matter for the ruler and the picker, which hold state:

- A value that exists **only while a gesture runs** may live in the crate. The
  number field's slider already keeps its dragged value in a crate-side
  `thread_local!` for exactly this reason (`crates/spaceport-settings-window/src/ui/number.rs:9-13`), because every
  re-render rebuilds the closures that would otherwise hold it.
- A value that **mirrors the app's persistence** — a write in flight, a
  submitted-but-unacknowledged save — arrives as a value. That is `Editing`
  (`crates/spaceport-settings-window/src/ui/number.rs:82`), and it is why the
  ruler's `saving` stays app-side while its `held` need not.

## 2. The counts

| | Lines |
| --- | --- |
| `controls/` production files (7) | 1,486 |
| `controls/` test files (19) | 1,883 |
| `settings_window/controls.rs` (the state struct and router) | 325 |

Production, per module: `backdrop.rs` 389, `backdrop/ruler.rs` 240,
`fonts.rs` 483, `preferences.rs` 171, `chat_env.rs` 130, `indicators.rs` 48,
`forms.rs` 25.

## 3. Module by module

### 3.1 `controls/backdrop.rs` (389) and `controls/backdrop/ruler.rs` (240)

The window backdrop: three mode tiles, each with a thumbnail, then only the
controls that mode has, and the opacity ruler Translucent and Picture share.

| Item | Disposition | Why, and the evidence |
| --- | --- | --- |
| `Mode`, `Mode::of` (`backdrop.rs:25-39`) | **cross** | A pure derivation from `spaceport_settings::backdrop::Backdrop`. Nothing in it names the app (R1). |
| `Mode::name`, `description`, `selector` (`backdrop.rs:41-66`) | **cross** | Messages and debug selectors the tiles themselves draw (R1). The selectors `settings-backdrop-solid`/`-translucent`/`-picture` are asserted by `controls/tests/backdrop.rs:180-184` and must move with them, not be renamed. |
| `Mode::edits` (`backdrop.rs:68-79`) | **stays** | The save *intent* — which `Edit`s switch to this mode. R3, and `Edit` is already `spaceport_settings::backdrop::Edit` (`crates/spaceport-settings/src/backdrop.rs:111`), so the app can answer `Report::Mode(mode)` with it unchanged. |
| `miniature` (`backdrop.rs:83-116`), `behind` (`backdrop.rs:119-133`) | **cross** | Pure `Theme` + alpha paint, no app name in either (R1). |
| `offers_materials` (`backdrop.rs:135-141`) | **stays** | Asks the OS: `crate::caption::windows::system_backdrops()` (`crates/spaceport-gpui/src/caption/windows.rs:23`). R2. It crosses as one `bool` in the page's values. |
| `render_backdrop_controls` (`backdrop.rs:144-213`) | **split** | The catalogued row, the three tiles and the mode's detail column are R1; each `cx.listener` becomes a `Report`. |
| `backdrop_tile` (`backdrop.rs:215-270`) | **cross** | Paint plus one report. Its accent comes from `crate::menu::accent` (`backdrop.rs:236`), which is not in the crate — see §6.1. |
| `backdrop_picture_row` (`backdrop.rs:272-334`) | **cross** | Paint plus reports (`Choose`, `Clear`). The file name it shows is already a `String` the app derives from `config.backdrop.image` (`backdrop.rs:274-285`). |
| `save_backdrop` (`backdrop.rs:336-348`) | **stays** | R3: `Config::save_backdrop` and the serial save path. |
| `choose_backdrop_picture` (`backdrop.rs:350-389`) | **stays** | R2: `cx.prompt_for_paths`, `crate::backdrop::decode` (`crates/spaceport-gpui/src/backdrop.rs:61`), and the opaque→`IMAGE_OPACITY` fix-up. |
| `fraction`, `opacity_at` (`ruler.rs:45-56`), the ruler's constants (`ruler.rs:11-18`) | **cross** | Pure arithmetic, already re-exported for tests only (`backdrop.rs:19-20`). |
| `Ruler`'s `track` and `held` (`ruler.rs:25-35`), `hold_opacity`/`release_opacity` (`ruler.rs:59-74`) | **cross** | Gesture-only state, and the crate's own precedent is the slider's `thread_local!` preview (`crates/spaceport-settings-window/src/ui/number.rs:9-13`). The bounds cell is `Rc<Cell<Bounds<Pixels>>>` over a `canvas`, which the crate already does (`bounds.rs:14-24`). |
| `Ruler`'s `saving` and `settle` (`ruler.rs:34-42`, `controls.rs:198`), `set_opacity` (`ruler.rs:76-84`) | **stays** | R3: `saving` mirrors `persistence.saving()` and is cleared by `sync_controls`. It crosses as `showing: Option<f32>` in the page's values, exactly as `Editing` does for a number field. |
| `backdrop_ruler` (`ruler.rs:86-229`) | **cross** | 144 lines of paint. It uses `theme.text_on` (`ruler.rs:152`) and `corners`, both `spaceport-settings`, and `relative()`, which the crate's kit already uses (`crates/spaceport-settings-window/src/ui/number.rs:249`, `crates/spaceport-settings-window/src/ui/popover.rs:111`). |

**Net:** ≈490 lines cross, ≈140 stay. The `backdrop: AnyElement` parameter of
`pages::window::window` (`crates/spaceport-settings-window/src/pages/window.rs:54`,
placed at `:82`, stand-in drawn by its test at
`crates/spaceport-settings-window/src/pages/window/tests.rs:47-51`) becomes the
crate's own call, and the Theme page's `Supplied.window`
(`crates/spaceport-settings-window/src/pages/theme.rs:147`) keeps carrying the
whole Window page as it does today.

### 3.2 `controls/fonts.rs` (483)

The family picker and the specimen. The Fonts *page* crossed in #394; what is
left of the page's paint is these two pieces.

| Item | Disposition | Why, and the evidence |
| --- | --- | --- |
| native probe accessors (`fonts.rs:14-64`) | **stays** | `integration-test` + macOS only, and they read the app's `controls` fields (R2). |
| `FamilyIo` (`fonts.rs:66-73`) | **stays** | Test scaffolding around `save_with`. |
| `face_font` (`fonts.rs:76-78`) | **stays** | Reads `Config`; the crate's page already takes the resolved `Face { family, size }` (`crates/spaceport-settings-window/src/pages/fonts.rs:66`). |
| `family_label`, `FACES`, `face_message` re-exports (`fonts.rs:87-96`) | **already crossed** | The definitions are `crates/spaceport-settings-window/src/pages/fonts.rs:34` (`FACES`), `:241` (`family_label`) and `spaceport_settings::fields::face_message`. |
| `sample_messages` (`fonts.rs:100-115`), `TERMINAL_SAMPLE` (`fonts.rs:12`), `role` (`fonts.rs:117-122`) | **cross** | Message ids per face, one data string, and the picker's role name. All R1. |
| `open_control_font_picker`, `dismiss_control_font_picker`, `commit_control_family`, `control_font_key` (`fonts.rs:125-235`) | **stays** | They own `self.controls.{picker,search,filtered,selected,scroll}` and `window.focus`, and `commit_control_family` is a save (R3). |
| `font_button` (`fonts.rs:237-243`) | **dies** | A 2-line delegate to `spaceport_settings_window::pages::fonts::font_button`, whose three call sites (`fonts.rs:378`, `:418`, `:466`) are all inside the picker it is about to leave with. The crate's page draws its own buttons with the real one (`crates/spaceport-settings-window/src/pages/fonts.rs:212`). |
| `control_specimen_font`, `control_face_size`, `active_font_face` (`fonts.rs:245-259`) | **stays** | They resolve a value from the app's size queue (`Controls::size`, `controls.rs:118`, over `pending_sizes`/`saving_sizes`). The crate receives the result. |
| `render_font_specimen` (`fonts.rs:268-310`) | **cross** | 43 lines. It needs a `FontConfig` value, the face, and `sample_messages`; `StyledFont` is already `spaceport_widgets::fonts::StyledFont` (`crates/spaceport-gpui/src/fonts.rs:4`). R1. |
| `render_control_font_picker` (`fonts.rs:312-479`) | **cross** | 168 lines of overlay: a panel, a title with a close button, the search element, a count note, a `uniform_list` of families and the default row. What stays behind is the *values* it reads — `filtered`, `names`, `selected`, `scroll`, `discovering` — which arrive as a slice plus a `UniformListScrollHandle`, the way `Supplied.search` already arrives in `crates/spaceport-settings-window/src/pages/theme.rs:145`. R1. |

**Net:** ≈235 lines cross, ≈241 stay, 7 die.

### 3.3 `controls/chat_env.rs` (130)

The `[chat.env]` card on the General page.

| Item | Disposition | Why, and the evidence |
| --- | --- | --- |
| `ChatEnvSettings` (`chat_env.rs:11-18`), `open_chat_env_settings`, `sync_chat_env_field` (`:23-48`) | **stays** | Owns the `Entity<SearchInput>`, the shown baseline and the invalid flag (R2). |
| `apply_chat_env` (`:50-85`) | **stays** | Parses and writes `chat.env` through the serial save path (R3). |
| `finish_chat_env_save` (`:87-97`) | **stays** | The acknowledgement rule for a submitted-but-unwritten draft. |
| `render_chat_env_controls` (`:99-129`) | **cross** | 31 lines: `forms::control_card` (`crates/spaceport-settings-window/src/forms.rs:11`), two `control_note`s, the field element and the apply button. Every value it reads is already a `spaceport-settings` value or the app's own `invalid`/`busy`, both of which are values a page takes (R1). It also holds the `features.acp_chats` gate, which the crate already receives as `general::Values.features` (`crates/spaceport-settings-window/src/pages/general.rs:89`). |

**Net:** 31 lines cross, ≈99 stay.

### 3.4 `controls/indicators.rs` (48)

`choose_status_icons` only. The Indicators page crossed in #396 and the module
is what answers `Report::Set` (the app's `pages/indicators.rs:57`). It computes
the retired-`rail` fix-up (`indicators.rs:21-27`) and saves (R3). **All stays.**

### 3.5 `controls/preferences.rs` (171)

| Item | Disposition | Why, and the evidence |
| --- | --- | --- |
| `PreferenceIo` (`:8-53`) | **stays** | Test scaffolding; 12 call sites across the window's tests. |
| `save_preference` (`:55-70`) | **stays** | R3. Every crossed page reports a `Preference` and lands here. |
| `render_integration_controls` (`:72-96`) | **stays** | R2, and already decided: it draws `self.source`'s integration list (`crates/spaceport-gpui/src/integrations.rs:363`) plus the app's own search field. [`notes-wx50.md`](notes-wx50.md) §5 names this exact method as stage 6's "keep app-side: the page passes painted elements in". |

### 3.6 `controls/forms.rs` (25)

Two 2-line delegates to `spaceport_settings_window::forms`. Its only two
consumers are `chat_env.rs:107` (`control_card`) and `backdrop.rs:163,183`
(`control_switch`) — both of which are the slices above.

| Item | Disposition | Why, and the evidence |
| --- | --- | --- |
| `control_card`, `control_switch` (`:10-24`) | **dies with 3.1 and 3.3** | Not dead yet, but it has no other consumer and no reason to exist: it is 25 lines of delegation, so the crate's functions could be called directly. |
| the crate's `forms` module (`crates/spaceport-settings-window/src/forms.rs`) | **already orphaned** | `grep -rn 'forms::' crates/spaceport-settings-window/src` finds nothing: the module crossed in #224 ahead of its consumers and has never had a caller inside its own crate. When this facade goes it becomes dead code in the crate, so the same commit should delete it. |

### 3.7 `settings_window/controls.rs` (325, the parent)

State and routing, all app-side by R2/R3: the font list and size queue
(`:27-57`, `:127-257`), the two search subscriptions, `control_choice`
(`:266-296`) and the section router (`:306-320`). Two items are not:

- `control_note` (`controls.rs:259-264`) is a byte-for-byte copy of the crate's
  `ui::note` (`crates/spaceport-settings-window/src/ui.rs:81-88`), yet
  [`notes-settings-stage6-slice1.md`](notes-settings-stage6-slice1.md):54-55
  records that "`control_note` now delegates to it". It does not, and no commit
  ever made it (`git log -S 'ui::note(&self.theme'` on that file is empty).
- `control_choice`'s `selected: true` arms (`controls.rs:281-290`) are
  unreachable: its only call site is `chat_env.rs:118`, which passes `false`.

## 4. Tests: which move, which die, which are simply mis-named

`controls/` carries 1,883 test lines in 19 test modules, plus `preferences.rs`'s
73 inline ones, and only two of those modules test paint that has not crossed.

| File | What it actually tests | Disposition |
| --- | --- | --- |
| `tests/backdrop.rs` (203) | The backdrop widget: two pure tests (`Mode::of`/`edits` at `:18-56`, `fraction`/`opacity_at` at `:41-77`) and three `#[gpui::test]`s that read `settings-backdrop-*` bounds (`:59-203`) | **Moves with 3.1.** The two pure tests go to the crate's page tests; the three drag/layout tests go to a crate harness, as `crates/spaceport-settings-window/src/pages/window/tests.rs:34-73` already does for a supplied element. `Mode::edits`' assertions come back to the app as the intent test. |
| `fonts/tests.rs` (391) | Eight tests, in three kinds: four that read picker or specimen selectors (`compact_rows…` `:51-103`, `the_terminal_size_field…` `:104-118`, `picker_search_keyboard…` `:167-222`, `selected_row_specimen…` `:223-258`), one that reads the page's rows through the app's size queue (`plus_clicks_coalesce…` `:119-166`), two that are pure picker state (`chooser_composition…` `:259-288`, `family_commits…` `:289-382`), and one that checks the specimen's message ids (`specimen_lines_name_messages` `:383-391`) | **Split with 3.2.** `compact_rows…`, `the_terminal_size_field…`, `selected_row_specimen…` and `specimen_lines_name_messages` move; `plus_clicks_coalesce…`, `picker_search_keyboard…`, `chooser_composition…` and `family_commits…` stay as the app's picker-state and save tests. |
| `chat_env/tests.rs` (79) | Field text (`:15`), baseline (`:35`), and the card's `acp_chats` gate (`:71`) | **Stays.** The gate moves to the crate with 3.3; the app keeps the two state tests. |
| `tests/indicators.rs` (144) | The crossed Indicators page, plus `choose_status_icons`' single-save rule | **Stays.** It is the save path's test. |
| `tests/{activity_bar, agents_placement, device_icons, quiet_after, repository_icons, sidebar_search}.rs` (284) | The crossed Sidebar page reachable through `PreferenceIo` | **Stays**, and is mis-named: the subject is `pages/sidebar.rs`, not `controls/`. |
| `tests/{features, focus_follows_mouse, chat_width}.rs` (212) | The crossed General page and the chat-width number field | **Stays**, same naming point. |
| `tests/{core_flag, session_restore}.rs` (159) | The crossed Tabs page and the app's remote-history state | **Stays.** |
| `tests/{sound_volume, terminal_padding}.rs` (329) | The crossed Notifications and Window pages, the sound worker and the padding save | **Stays.** |
| `tests/terminal_padding.rs`'s `the_appearance_cards_are_evenly_spaced` (`:110`) | Theme page geometry | **Stays.** |
| `tests/font_aliases.rs` (28) | `filter_fonts` — the app's search over the installed families | **Stays.** |
| `tests.rs` (523) | Geometry of the crossed Notifications and Sidebar pages (`:30`, `:130`, `:190`), the browser-skill rows, the font filter, the size queue and the number field | **Stays.** Its three geometry tests are `pages/` tests that live here because the directory predates the pages' crossing. |
| `preferences.rs`'s inline `mod tests` (73) | Four typed switches through `PreferenceIo` | **Stays.** |

Nothing here should die except the assertions a slice replaces. Two of the
moved `fonts` tests also assert app state (`view.controls.selected`,
`view.controls.picker`) — those halves stay with the app's picker tests and only
their selector half moves, which is the same split #394 made for the page.

## 5. Dead, orphaned, and duplicated

| Item | Evidence |
| --- | --- |
| `control_choice`'s `selected: true` paint | `controls.rs:281-290`; one call site, `chat_env.rs:118`, passes `false`. |
| `control_note`'s body | Duplicate of `crates/spaceport-settings-window/src/ui.rs:81-88`; the delegating version the slice-1 note describes (`notes-settings-stage6-slice1.md:54-55`) does not exist. |
| `controls/forms.rs` | Two delegates with two consumers, both in the slices of §6. |
| `crates/spaceport-settings-window/src/forms.rs` | No caller anywhere in its own crate (`grep -rn 'forms::' crates/spaceport-settings-window/src` → no matches). |
| `fonts.rs`'s `font_button` | A delegate whose three call sites leave with 3.2. |

No function in `controls/` is unreachable: every `fn` in the seven modules has
at least one call site outside its own definition. The dead code here is a
branch, a duplicate and two modules kept alive only by the other side.

## 6. Recommendation

**Do not close #317 as-is.** The pages are done, but three pieces of paint that
answer only to R1 remain in the app, and closing the ticket would leave them
there with no ticket naming them. File three slices; they are ordinary stage-6
slices, not a reopening.

| # | Slice | Size | Why it is clean |
| --- | --- | --- | --- |
| 1 | **The window backdrop** — `controls/backdrop.rs` + `controls/backdrop/ruler.rs` → `crates/spaceport-settings-window/src/pages/backdrop.rs`, which `pages::window::window` calls instead of taking `backdrop: AnyElement` (`crates/spaceport-settings-window/src/pages/window.rs:54`) | ≈490 lines cross, ≈140 stay | Every value it draws is `spaceport_settings::backdrop::{Backdrop, Edit, Material, IMAGE_OPACITY}`. `Report::{Mode, Blur, Material, Opacity, Choose, Clear}` carries everything back. The precedent for the drag cell is the crate's own slider (`crates/spaceport-settings-window/src/ui/number.rs:9-13`). |
| 2 | **The font picker and specimen** — `controls/fonts.rs`'s two renderers → `pages::fonts::specimen` and `pages/fonts/picker.rs` | ≈235 cross, ≈241 stay, 7 die | `#394` left the page in the crate and two of its helpers (`font_button`, `family_label`) already there. The picker's shape is the Theme page's `Supplied.search` (`crates/spaceport-settings-window/src/pages/theme.rs:145`) plus a `Report`. |
| 3 | **The chat-env card** — `controls/chat_env.rs:99-129` → drawn by `pages::general` around the field element it is handed | 31 cross, ≈99 stay | `Supplied.chat_env: Option<AnyElement>` (`crates/spaceport-settings-window/src/pages/general.rs:138`) becomes `Option<Div>`; the `acp_chats` gate is already in that page's `Values`. |

Order: **1, then 3, then 2.** Slice 1 is the largest and the most
self-contained, and it is the one that retires a parameters-shaped seam
(`pages/window.rs`'s `AnyElement`). Slice 3 is a 31-line rider on any commit
touching General, and it retires `controls/forms.rs`. Slice 2 needs a report
shape for a list widget (selection, scroll, dismissal), so it is worth doing
last when the other two have established the pattern in `pages/`.

Fold into those slices, in the commit that touches them last:

- delete `controls/forms.rs` and `crates/spaceport-settings-window/src/forms.rs`
  (§3.6);
- make `control_note` delegate to `ui::note`, or delete it once 1, 2 and 3 have
  taken its six call sites (`controls.rs:259-264`);
- drop `control_choice`'s unreachable `selected` parameter, or the whole
  function, once `chat_env.rs:118` is the crate's (`controls.rs:266-296`);
- rename `controls/tests/` (`settings_window/tests/pages_behaviour.rs` already
  exists for the same subject) — 17 of its 19 files test `pages/`, not
  `controls/`.

### 6.1 The one dependency slice 1 needs

`crate::menu::accent` (`crates/spaceport-gpui/src/menu/colors.rs:22`) is used by
both backdrop modules (`controls/backdrop.rs:236`, `controls/backdrop/ruler.rs:88`)
and is not in the crate. It is
`rgb(theme.ink(mix(theme.foreground, theme.palette[4], 44)))`, and both
`Theme::ink` (`crates/spaceport-settings/src/theme.rs:550`) and `mix`
(`crates/spaceport-settings/src/theme.rs:376`) are already `spaceport-settings`.
Two routes, both small: pass `accent: Rgba` in the page's values (one field, no
crate change), or move the 2-line function down beside `mix`. Default: pass the
value, so slice 1 stays a one-crate change.

### 6.2 What stays afterwards

≈700 production lines in `controls/` plus `controls.rs`'s 325: the picker's
selection and keyboard state, the size queue, the chat-env entity and its
acknowledgement rule, the preference save path, the icon-set save path, the
integration list, the file chooser and every native save. That is a module that
is *about saving*, which is the app's job — and it is a coherent module at that
size. The name `controls/` is then wrong for it; `settings_window/saves.rs` and
`settings_window/font_picker.rs` would say what it does.

## 7. What this note does not do

No code changed. No slice was written, sized in a build, or tested: the line
counts are file lengths and the cross/stay split is an accounting of the anchors
above, not a diff. No message was added, renamed or moved, and no selector
changed — the ones a slice must preserve are named in §3.1, §3.2 and §4. The
native probe (`native/fonts.rs:108,220`) finds the picker by debug selector, so
slice 2 must keep `settings-font-picker` and `settings-font-result-{n}` exactly,
and `tests/en_xa.rs`'s pseudo-locale check still has to pass over whatever
crosses.
