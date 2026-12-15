# Choices, groups and keys

Catalog notes for [#622](https://github.com/2389-research/spaceport/issues/622): what "pick one of these" already does in each caller, and what is worth sharing.

## The callers compared

| | Settings segmented | In-window menu | Chat card choice | ACP answer history and permissions |
|---|---|---|---|---|
| Source | [ui.rs:242](../spaceport-settings-window/src/ui.rs#L242), strip at [ui.rs:296](../spaceport-settings-window/src/ui.rs#L296) | [bar.rs:375](../spaceport-menu/src/bar.rs#L375), [rows.rs:57](../spaceport-menu/src/rows.rs#L57) | [components.rs:71](../spaceport-gpui/src/chat/view/widgets/components.rs#L71) | [panels.rs:18](../spaceport-gpui/src/chat/view/panels.rs#L18), [questions.rs:7](../spaceport-gpui/src/chat/view/entries/questions.rs#L7) |
| Selection rule and mark | one of N; `selected: Option<T>`, reports `on_pick(value)`; chosen = `bg(theme.active)` plus `aria_toggled` ([ui.rs:324](../spaceport-settings-window/src/ui.rs#L324)) | one row's cursor, `selected: Option<usize>`, picked on Enter; chosen = row fill plus `aria_active_descendant` ([bar.rs:382](../spaceport-menu/src/bar.rs#L382)) | one of N; the pick becomes this card's edit; chosen = button fill swaps to `theme.primary()` ([widgets.rs:50](../spaceport-gpui/src/chat/view/widgets.rs#L50)) | permission: one option, sent as `Command::Answer`, coloured by `PermissionKind`; history: several answers, no control |
| Focus movement | none: no `FocusHandle`, no key handler | cursor is model state; `step()` wraps over selectable rows ([bar.rs:93](../spaceport-menu/src/bar.rs#L93)) | none: card buttons are not tab stops | none |
| Labels | row title names the row ([ui.rs:105](../spaceport-settings-window/src/ui.rs#L105)); segment text names the segment, `aria_label` only for element segments ([ui.rs:323](../spaceport-settings-window/src/ui.rs#L323)) | `aria_label` joins name and shortcut, "Rename, ⌘R" ([bar.rs:379](../spaceport-menu/src/bar.rs#L379)) | `field` draws a text label with no role or name ([widgets.rs:89](../spaceport-gpui/src/chat/view/widgets.rs#L89)); option text names the option | the request title; answer rows as text |
| Group roles | `Role::RadioButton` per segment ([ui.rs:322](../spaceport-settings-window/src/ui.rs#L322)); no group role or name | `Role::MenuItem`, and `Role::MenuItemCheckBox` only while checked ([bar.rs:375](../spaceport-menu/src/bar.rs#L375)) | `Role::Button` per option, no toggled state ([widgets.rs:66](../spaceport-gpui/src/chat/view/widgets.rs#L66)) | none published |
| Read-only | built disabled: `enabled` and per-segment `live`, `accessibility::disabled` ([ui.rs:325](../spaceport-settings-window/src/ui.rs#L325)), no `.on_click` | `accessibility::disabled` and no pointer cursor; the app gates the press | local choices remain editable, sending is disabled; `request.live` rejects stale cards ([widgets.rs:274](../spaceport-gpui/src/chat/view/widgets.rs#L274)) | the option row is gone once answered |

## Single choice is not multi-answer

- The [live question form](../../docs/vibes-question-forms.md) is separate from the history above.
  It names each group. Arrow keys select a radio option and Space toggles a checkbox.
  Submit sends the whole form, not an individual choice.
- A card `Choice` holds one value, `Component::Choice { value: String }`
  ([widgets.rs:79](../spaceport-chat-core/src/widgets.rs#L79)), replaced while the
  request is live and pickable again. An ACP question set returns several answers
  at once, `Vec<QuestionAnswer>`
  ([model.rs:264](../spaceport-chat-protocol/src/model.rs#L264)), as read-only
  history. A permission request lists several options. Picking one sends `Command::Answer`
  ([model.rs:439](../spaceport-chat-protocol/src/model.rs#L439)).
- Many *options* is the other control: a checkbox row
  ([tags.rs:152](../spaceport-gpui/src/menu/devices/host_menu/tags.rs#L152),
  [close_modal.rs:423](../spaceport-gpui/src/close_modal.rs#L423)); never radio a
  multi-select or tick a second value in one group.

## Decisions

**Marks.** One mark per state. A strip or card option already draws its chosen
state as a fill, so do not nest `toggles::radio` inside it. `toggles::radio`
([toggles.rs:54](src/toggles.rs#L54)) stays for a row whose mark column carries
the state ([wsl.rs:179](../spaceport-menu/src/devices/wsl.rs#L179));
`toggles::checkbox` ([toggles.rs:31](src/toggles.rs#L31)) is for independent
options; `toggles::switch` ([toggles.rs:75](src/toggles.rs#L75)) is no choice mark.

**Groups.** A strip publishes one radio per option and says which is selected; a
menu publishes menu items; neither borrows the other's role. The gap is the
group: no caller publishes a group role or name, so segment radios arrive as five
ungrouped radios under an unrelated text label, and card options as five plain
buttons with colour-only selection. Name that group from the caller's label, in
the shared implementation.

**Keyboard.** The Settings and card choices lack their own focus stops. Tab skips a
settings strip, arrows do nothing, and a card's keyboard path is the composer.
The host owns the keys and the model returns intent — `stepped(selected, count,
up)` already holds the wrapping arithmetic
([picker.rs:91](../spaceport-menu/src/picker.rs#L91)) and the tag, theme and device pickers use it —
not a `FocusHandle` on a paint-only control. In a menu Enter picks the cursor's
row; in a multi-select the cursor stays, so Enter again clears the tick
([tags.rs:74](../spaceport-menu/src/host/tags.rs#L74)).

## What to share, and what not to

Settings and chat cards let a person pick one value and show which one they
picked. Settings saves the preference. The card keeps a local edit until sent.

- Proposed API: `spaceport_widgets::choices::strip(theme, id, group_name,
  options, selected_index, on_pick_index) -> Div`. Each option supplies its
  label and availability. The caller maps an index to a Settings value or a
  card string. The group has a name and each `Role::RadioButton` reports its
  selection through `aria_toggled`. Disabled options have no click handler.
- [#681](https://github.com/2389-research/spaceport/issues/681) covers both
  callers. Keep `ui::segmented` as the Settings adapter and migrate
  `widget_choice` without changing how a card sends. See [OWNERSHIP.md](OWNERSHIP.md).
- Not for sharing: the menu's cursor, stepping or dismissal, the ACP answer and
  permission paths, and the card form's edit.

## Limitations

- Read from source only, with no app, daemon or native run: the accessibility
  statements follow the GPUI/`accesskit` calls above, not a screen reader, and the
  catalog check covers declarations, links and rows, not behaviour.
- In a read-only mirror, selecting another value changes the local draft.
  The [send button](../spaceport-gpui/src/chat/view/widgets/components.rs#L359)
  stays disabled. That is different from a stale card, which rejects edits.
- [#617](https://github.com/2389-research/spaceport/issues/617) covers `widget_toggle`, not the choice path.

## Checks

```sh
python3 -m unittest scripts.test_widget_catalog
python3 scripts/widget-catalog.py > /tmp/spaceport-widgets.html
```

Both catalog commands passed. No Rust tests ran for this documentation change. Source comparison: `a088640c11`.
