# Ownership guide

Where a desktop control lives, what it may take, and who reviews it. The
[inventory](README.md) lists the controls. The cross-platform charter,
[docs/vibes.md](../../docs/vibes.md), decides what each one means on a phone, a
tablet and a desktop. This guide answers one question for the desktop crates:
may this thing be shared, and if so, by whom?

Shared API review is the repository code owner, `@harperreed`, per
[.github/CODEOWNERS](../../.github/CODEOWNERS). Ask for it on the pull request
that adds, renames or removes a shared symbol, and name the review in that
request. A change that only adds a call site does not need it.

## Dependency direction

App and window crates point down to this one:

```
spaceport-gpui · spaceport-menu · spaceport-textfield
spaceport-settings-window · spaceport-browser
        ↓
spaceport-widgets
        ↓
spaceport-settings · spaceport-i18n · spaceport-motion · spaceport-icons
```

- This crate never depends on an app or window crate. A window, an entity, a
  message, a daemon handle or a settings write never appears in its signatures.
- A specialized kit owns its model and its words. It may depend on this crate;
  this crate may not depend on it.
- Do not import the app into a library to share a control. Pass prepared values
  down and report intent up.
- Direction's rules live in `spaceport-icons::direction`, beside the artwork
  their icon table names, and take the direction in as a `bool`. This crate
  reads them with the shown locale; `spaceport-sidebar` re-exports them at its
  own path. Neither crate depends on the other, so a control and a row mirror
  the same way without a sideways edge. Do not add one.

## What a shared control may take

Take the theme, the values it draws, an id and the caller's words. Nothing else.

- Yes: `&Theme`, a bool, an index, a size, a prepared label, a caller-owned id.
- No: a `Window`, a `FocusHandle` you do not own, an entity, a
  `cx.listener` into another crate, a locale, a save, a socket, a daemon reply,
  an ACP request.
- The crate names no sentences. Localized text arrives as a `SharedString`; this
  crate never calls `fl!`.
- Share the measurement too, not only the paint: `controls::ROW_HEIGHT` keeps
  rows with and without a control on the same baseline. Copying the number is
  how the two drift apart.

## Stable ids

Every interactive element carries a caller-owned id, and tests find it by that
same id.

- `ElementId::Name` from the caller's key, and a `debug_selector` that returns
  the same string. Tests use `cx.debug_bounds("that-id")`.
- Derive child ids with a suffix, never with bare ordinals: `{id}-toggle`,
  `{id}-row`, `{id}-title`, `{id}-list`, `{id}-option-{index}`. A row id must be
  unique in its window, so a list that repeats must feed its own key in
  (`DropdownField::selector()`, `control.id` in a chat card).
- The id is identity, not a label. Renaming a visible word must not rename an
  id, or every test and debug selector breaks with the copy.

## One name, one label

- The caller passes the words; the control publishes them. A switch row sets its
  label as the row's accessible name. When a parent already names the group, the
  parent's title wins: a Settings row does this with `Row::switch`.
- A mark alone is never a control. `toggles::checkbox` paints a box; the caller
  wraps it in something with a role, a name and a keyboard path.
- One element, one role. `switch_row` is the switch and its track only draws it,
  so a screen reader hears one switch, not two. Never put `.on_click` on both.
- Give the name to the element that carries the role, and to nothing else. A
  child that only draws text or a mark carries no name of its own, so a row is
  not announced twice.

## Focus and the keyboard

- A painted mark takes no focus. The host owns the `FocusHandle` and the key
  handling: `Dropdown::open` focuses its handle, `popover_list` tracks it, and
  `Dropdown::key` returns intent instead of moving anything itself.
- One focus target per row: either the whole row (`switch_row`) or the control
  inside it, never both.
- Use `accessibility::disabled` and `accessibility::expandable` for the two
  things GPUI's own setters cannot say. Disabled state must also stop the click
  path, not only the announcement.

## Callback ownership

Controls return paint. The caller adds `.on_click` when the control is enabled,
and the caller decides what a press means.

- State lives in the host entity. Shared code computes geometry and draws; it
  does not remember whether a switch is on.
- Report intent, not writes. A settings dropdown reports
  `DropdownReport::{Open, Pick, Dismiss}`; the window decides what to store and
  when to save.
- Read-only and permission gating belong to the caller, because only it knows
  the target. `widget_action_button` builds the shared button past its enabled
  state and skips `.on_click`; it never asks the caller to remember that.
- Nested surfaces stop the press at the inner handler
  (`cx.stop_propagation()`), so a card action does not also open the card.

## Compatibility shims

Moving a control leaves call sites behind. Bridge them with one re-export, never
with a copy.

| Shim | Now calls |
|---|---|
| `spaceport_settings_window::ui::{button, toggle, ROW_HEIGHT}` | `spaceport_widgets::controls::{button, switch_track, ROW_HEIGHT}` |
| `spaceport_settings_window::forms::control_switch` | `spaceport_widgets::controls::switch_row` |
| `spaceport_gpui::{accessibility, direction, fonts, toggles}` | the same modules here |
| `spaceport_browser::Thumb` | `spaceport_widgets::thumb::Thumb` |

- A shim is a re-export plus a one-line comment saying what it forwards to. It
  adds no behavior and no second name for a new concept.
- Move the callers in the same or the next pull request, then delete the shim.
  A shim with one caller is a rename that has not finished.
- If a call site needs different behavior, that is a change in the owning crate,
  not a wrapper around the shared one.
- Never wrap to fix a parameter. Passing `shared_prefix: false` beats a second
  function that hides it.

## Decision tree

1. Does the caller only need paint, geometry or an accessible setter?
   - Yes, and at least two production surfaces use it: **Shared**, in this crate.
   - One surface only: leave it with that surface until the second caller
     arrives.
2. No? Then the caller needs state, words or a policy decision. Does an owning
   kit's model already fit?
   - Yes: **Specialized**. Use that crate and send it prepared values.
   - No: is the missing piece the thing being shared, or the surrounding model?
     Share the missing piece here and keep the model there.
3. Still no? Is the behavior tied to a feature, a pending request, a daemon
   observation or a session?
   - Yes: **Local**. Record why in the inventory row. That is a valid answer.
4. Would sharing it need a new dependency edge, a new public package, or a
   renderer this crate cannot test? Then it is not shared yet. Write the reason
   down.

## Worked examples

### A switch

The guide asks: paint and semantics only, used by more than one surface. Both
Settings and chat forms draw a switch labelled by a row, so it is **Shared**:
`controls::switch_row`, or `controls::switch_track` when the caller's row
already exists. Settings reaches it through
`spaceport_settings_window::forms::control_switch`. Chat card forms still
assemble their own row from `toggles::switch`, which
[#617](https://github.com/2389-research/spaceport/issues/617) moves onto the
shared switch semantics; do not copy that row into a third surface.

Stays with the caller: the label text, which setting the row edits, its
`ElementId`, the enabled rule, the write, and whether the write is immediate or
saved on close. The switch never learns the setting's name. Reusable mark:
`toggles::switch`; the row adds the name, the hit target and the disabled state.

### A dropdown

Opening a list needs a focus handle, open state, dismissal and a keyboard
cursor. None of that fits a paint-only crate, and the model is the settings
catalog's, so it is **Specialized**: `spaceport_settings_window::ui::dropdown`,
with `override_dropdown` for a setting that can follow Herdr.

Stays with the caller: the field identity, the override scope, the label that
follows Herdr's value, and the save path. The kit reports
`DropdownReport::{Open, Pick, Dismiss}` and holds the open list; the page and the
window decide what the pick means. Keep open state and focus together, as the
kit does, rather than reading the open flag from two places.

### A card action

A card action submits or drafts against a specific pending request, from one
surface. That is feature state, so it is **Local**: the chat card's
`widget_action_button` in
[`chat/view/widgets/components.rs`](../spaceport-gpui/src/chat/view/widgets/components.rs),
which is private to that surface.

Stays with the caller: the request identity, the draft-versus-send mode, the
read-only refusal, the caption that explains it, and the submission path. Only
the button paint is shared, and the classification stays local even though it
calls into this crate. A card action is never an approval: it cannot answer a
pending request by itself.

## Three pairs that look shareable

- **Mark versus control.** `toggles::checkbox` is a mark: a 16px box. A named,
  keyboard-operable row around it is a control, and it belongs to whoever owns
  the choice. Share the mark, not the meaning of the choice.
- **Field versus settings binding.** `spaceport-textfield`'s
  `DialogInput`/`SearchInput` own an editing model and a query. A Settings field
  also knows its catalog entry, its override and its save. Editing can be
  shared; the binding cannot. A filter field is an entity from that kit, not a
  second editor.
- **Chart versus card.** Chat and Devices share the metric layout. Chat still
  decides how to format the number. `widget_chart` and `widget_table` serve
  only the chat card. Share a chart only when a second
  surface needs the same prepared data, and keep the scale, the empty state and
  the accessible alternative with it.

## Checks before you ask for review

### Can a reader tell what to expect?

Open the rendered catalog. For each changed entry, hide the source declaration
and read just the title and description. Ask a reviewer to answer two questions:

1. What does this control do for the person using it?
2. What would you see or hear if it worked correctly?

If either answer requires reading the code, rewrite the entry. Use the API name
in the source link, not as a substitute for an explanation. For example:

- **Too vague:** “Logical sides. Check RTL.”
- **Checkable:** “Right-to-left layout. Put padding at the start of a row. It
  should appear on the left in English and on the right in Arabic.”

Include a before-and-after example in the PR if a term needed explanation.
The automated checks can find a broken link, not a confusing sentence.

### Check the source and tests

Run these from the repository root:

```sh
python3 -m unittest scripts/test_widget_catalog.py     # table, sources and links agree
python3 scripts/widget-catalog.py > /tmp/spaceport-widgets.html
cargo test --locked -p spaceport-widgets               # the crate's own tests
```

The first check is not wired into `just ci` yet;
[#627](https://github.com/2389-research/spaceport/issues/627) owns that drift
check, so run it by hand. Add a row to the [inventory](README.md) when a
component moves, changes scope or changes symbol; the generator resolves every
row against this tree and fails on a stale one. A real native gallery is still
[#624](https://github.com/2389-research/spaceport/issues/624); until it lands,
the catalog shows declarations and this tree, not a running control.
