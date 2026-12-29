# Choices, groups and keys

Catalog notes for [#622](https://github.com/2389-research/spaceport/issues/622): what "pick one of these" already does in each caller, and what is worth sharing.

## The callers compared

| | Settings segmented | In-window menu | Chat card choice | ACP answer history and permissions |
|---|---|---|---|---|
| Source | [ui.rs:46](../spaceport-settings-window/src/ui.rs#L46), strip at [choices.rs:36](src/choices.rs#L36) | [bar.rs:375](../spaceport-menu/src/bar.rs#L375), [rows.rs:62](../spaceport-menu/src/rows.rs#L62) | [widget_choice](../spaceport-gpui/src/chat/view/widgets/components.rs#L80) | [panels.rs:28](../spaceport-gpui/src/chat/view/panels.rs#L28), [questions.rs:7](../spaceport-gpui/src/chat/view/entries/questions.rs#L7) |
| Selection rule and mark | one of N; `selected: Option<T>`, reports `on_pick(value)`; chosen = `bg(theme.active)` plus `aria_toggled` ([choices.rs:104](src/choices.rs#L104)) | one row's cursor, `selected: Option<usize>`, picked on Enter; chosen = row fill plus `aria_active_descendant` ([bar.rs:382](../spaceport-menu/src/bar.rs#L382)) | one of N; the pick becomes this card's edit; chosen = button fill swaps to `theme.primary()` ([choices.rs:137](src/choices.rs#L137)) | permission: one option, sent as `Command::Answer`, coloured by `PermissionKind`; history: several answers, no control |
| Focus movement | none: no `FocusHandle`, no key handler | cursor is model state; `step()` wraps over selectable rows ([bar.rs:93](../spaceport-menu/src/bar.rs#L93)) | none: card buttons are not tab stops | none |
| Labels | [Text options](../spaceport-settings-window/src/ui.rs#L46) map into `Choice.label`, which names each option's `aria_label` ([choices.rs:36](src/choices.rs#L36)) | `aria_label` joins name and shortcut, "Rename, ⌘R" ([bar.rs:379](../spaceport-menu/src/bar.rs#L379)) | `field` draws a text label with no role or name ([widgets.rs:89](../spaceport-gpui/src/chat/view/widgets.rs#L89)); option text names the option | the request title; answer rows as text |
| Group roles | `Role::RadioButton` per segment ([choices.rs:102](src/choices.rs#L102)); the [surrounding row](../spaceport-settings-window/src/ui/layout.rs#L112) is a named `Role::Group`, not a radio group; the strip gets no group name | `Role::MenuItem`, and `Role::MenuItemCheckBox` only while checked ([bar.rs:375](../spaceport-menu/src/bar.rs#L375)) | `Role::RadioButton` per option with `aria_toggled`, under a named `Role::Group` from the card label ([choices.rs:151](src/choices.rs#L151)) | none published |
| Read-only | built disabled: options get `Choice.enabled = false` and the frame dims, `accessibility::disabled` ([choices.rs:109](src/choices.rs#L109)), no `.on_click` | `accessibility::disabled` and no pointer cursor; the app gates the press | local choices remain editable, sending is disabled; `request.live` rejects stale cards ([widgets.rs:274](../spaceport-gpui/src/chat/view/widgets.rs#L274)) | the option row is gone once answered |

## Single choice is not multi-answer

- The [live question form](../../docs/vibes-question-forms.md) is separate from the history above.
  It names each group. Arrow keys select a radio option and Space toggles a checkbox.
  Submit sends the whole form, not an individual choice.
- A card `Choice` holds one value, `Component::Choice { value: String }`
  ([widgets.rs:79](../spaceport-chat-core/src/widgets.rs#L79)), replaced while the
  request is live and pickable again. An ACP question set returns several answers
  at once, `Vec<QuestionAnswer>`
  ([model.rs:264](../spaceport-chat-protocol/src/model.rs#L264)), as read-only
  history. A permission request lists several options. Picking one
  [sends `Command::Answer`](../spaceport-gpui/src/chat/view/panels.rs#L41-L61).
- A radio group allows at most one selected option. Checkboxes let people
  choose independently. For example, they can check both `lint` and `test`
  in a [multi-select field](../../docs/vibes-question-forms.md#try-two-questions-on-one-form)
  unless the field sets a lower limit. The [tag picker](../spaceport-gpui/src/menu/devices/host_menu/tags.rs#L152)
  allows several tags. The [close dialog](../spaceport-gpui/src/close_modal.rs#L417)
  uses one checkbox for a yes-or-no preference.

## Decisions

**Marks.** One mark per state. A strip or card option already draws its chosen
state as a fill, so do not nest `toggles::radio` inside it. `toggles::radio`
([toggles.rs:54](src/toggles.rs#L54)) stays for a row whose mark column carries
the state ([wsl.rs:179](../spaceport-menu/src/devices/wsl.rs#L179));
`toggles::checkbox` ([toggles.rs:31](src/toggles.rs#L31)) is for independent
options; `toggles::switch` ([toggles.rs:75](src/toggles.rs#L75)) is no choice mark.

**Groups.** Settings names the surrounding row with its title. Each option in
that row is a radio button with a checked state. The strip has no separate
radio group. `choices::strip` names a group when the caller passes one and each
option is a `Role::RadioButton` with `aria_toggled`; a chat card names its
group from the card field label. The card options used `Role::Button` and now
report the same state as the Settings strip: accessibility semantics only,
with no pixel change. Menu items keep their menu roles.

**Keyboard.** The Settings and card choices lack their own focus stops. Tab skips a
settings strip, arrows do nothing, and a card's keyboard path is the composer.
Keep focus and key handling in the host. The tag and device-theme pickers and the
[device picker](../spaceport-gpui/src/menu/devices/picker.rs#L650) use
[`stepped`](../spaceport-menu/src/picker.rs#L91) to wrap from the last row to the first.
In the [tag picker](../spaceport-menu/src/host/tags.rs#L74), pressing Enter on a tag
leaves the cursor on that row. Pressing Enter again clears the tick.

## What to share, and what not to

Settings and chat cards let a person pick one value and show which one they
picked. Settings saves the preference. The card keeps a local edit until sent.

- Shipped API: `spaceport_widgets::choices::strip(theme, id, group, look,
  enabled, options, selected, on_pick) -> Stateful<Div>` with `Choice { label,
  enabled }` and `StripLook::{Framed, Inline}`. Each option supplies its label
  and availability. The caller maps a picked index to a Settings value or a
  card string. A named group wraps the strip in a `Role::Group`; each option is
  a `Role::RadioButton` reporting its selection through `aria_toggled`. Chosen
  and disabled options have no click handler, and the strip stops the press so
  the card body never sees it. A strip-level disabled frame dims in both looks,
  while an option dims only when the strip is enabled and that option is
  disabled, so no option dims twice.
- [#681](https://github.com/2389-research/spaceport/issues/681) covers both
  callers. `ui::segmented` is the Settings adapter: framed look, no group name,
  and `Choice.enabled` follows the strip. `widget_choice` uses the inline look,
  names the group from the card label, and keeps how a card sends the same. See
  [OWNERSHIP.md](OWNERSHIP.md).
- Not for sharing: the menu's cursor, stepping or dismissal, the ACP answer and
  permission paths, and the card form's edit.

## Limitations

- Read from source only, with no app, daemon or native run: the accessibility
  statements follow the GPUI/`accesskit` calls above, not a screen reader, and the
  catalog check covers declarations, links and rows, not behaviour.
- In a read-only mirror, selecting another value changes the local draft.
  The [send button](../spaceport-gpui/src/chat/view/widgets/components.rs#L392)
  stays disabled. That is different from a stale card, which rejects edits.
- [#617](https://github.com/2389-research/spaceport/issues/617) covers `widget_toggle`, not the choice path.

## Checks

```sh
python3 -m unittest scripts.test_widget_catalog
python3 scripts/widget-catalog.py > /tmp/spaceport-widgets.html
```

Both commands passed. They check the catalog, not this guide’s source links;
those links were read against this change. The shared strip and both adapters
also ran:

```sh
cargo test --locked -p spaceport-widgets
cargo test --locked -p spaceport-settings-window --lib
cargo test --locked -p spaceport-gpui --bin spaceport -- chat::tests::widgets:: ui::
```
