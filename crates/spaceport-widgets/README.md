# 2389 Vibes · Spaceport desktop controls

[2389 Vibes](https://github.com/2389-research/spaceport/issues/612) is the [cross-platform design system](../../docs/vibes.md). This crate is its desktop GPUI toolkit. Use `spaceport-widgets` in Cargo today. The proposed package name `gpui-2389-vibes` is tracked separately in [#631](https://github.com/2389-research/spaceport/issues/631).

Start here before adding a control. `spaceport-widgets` owns reusable drawing and interaction helpers. Use the specialized crates for editing, menus and settings. Do not import the app into a library to share a control. Pass prepared values down and report actions back to the caller. Labels, target identity, persistence and permission decisions stay with the caller.

Use the [ownership guide](OWNERSHIP.md) to decide what belongs in a shared control and what stays with its caller. It walks through a switch, a dropdown and a chat card. Ask for review of changes to the shared API on the pull request.

[Search the catalog](https://artifacts.folk-fujita.ts.net/p/spaceport-widget-catalog/) or build a local copy from the repository root:

```sh
python3 scripts/widget-catalog.py > /tmp/spaceport-widgets.html
```

Open that file in a browser. It works offline except for GitHub links. The catalog shows Rust source, not simulated native controls. To publish, run the generator from a clean, pushed commit with `--revision` set to its full SHA. The script checks every entry against the source tree. Add a row here when moving a component; do not edit generated HTML.

`just check-widget-catalog` runs the same checks without writing a page: each row names a symbol its file still declares, and each source file in `src/` is either a row or listed under [Modules without a row](#modules-without-a-row) with its reason. It reads the Git tree, so a new module or a renamed symbol fails until this table follows it.

## Choosing a control

- **Shared**: use directly. A painted mark alone does not provide a label, focus or activation. For example, `toggles::checkbox(theme, 16., checked)` belongs inside a named, keyboard-operable control: `controls::checkbox_row` is one, whether the row sits in a menu or a dialog.
- **Specialized**: reuse the owning crate when its model fits. For example, use `cx.new(SearchInput::new)` for a filter, not a second editor. Keep composition in the entity and do not submit while the IME is composing.
- **Local**: inspect for patterns, not a public API. Chat cards edit local state and send through the composer. They cannot answer a pending ACP request. The [question form](../../docs/vibes-question-forms.md) reuses fields and choice marks. It binds answers to a specific request and distinguishes Decline from Cancel.

## Reuse and test gaps

- The [command palette](../spaceport-gpui/src/palette.rs) and the [Settings theme search](../spaceport-gpui/src/settings_window/themes.rs) both create `SearchInput` entities. Use that path for filter fields rather than copying the editing model.
- The [Settings scrollbar](../spaceport-settings-window/src/scrollbar.rs) owns the scroll handle and delegates thumb geometry to `Thumb::of`. Keep pointer capture and drag state with the host.
- [Chat card controls](../spaceport-gpui/src/chat/view/widgets/components.rs) mix general marks with card-specific actions. Share the mark, not the submission path: a card toggle already draws `controls::switch_track` and keeps only the edit of the card's own form. Do not lift chart or table renderers until another surface needs them.
- [Choice notes](CHOICES.md) compare the settings strip, the menu rows, a card choice and an ACP answer. Settings and cards both let you pick one value and share `choices::strip`. Menu actions and ACP answers stay separate.
- [Direction tests](src/direction/tests.rs) cover mirroring. [Toggle tests](src/toggles/tests.rs) exercise contrast, not visual placement. Check switch position and focus with native fixtures before changing geometry. [Accessibility tests](src/accessibility/tests.rs) check expansion. GPUI’s debug output omits the disabled flag. Use a screen reader in a native window to verify that disabled controls are announced as unavailable and cannot be activated. The catalog checks declarations, not behavior.

## Audit

The last column lists what to check at a new call site, not a claim that native QA passed. The source column is relative to `crates/spaceport-<owner>/src/`.

| Control | Scope | Owner | Source | Symbol | Use and verification |
|---|---|---|---|---|---|
| Bordered button | Shared | widgets | controls.rs | button | Use a stable ID and a translated label. A disabled button must do nothing when pressed. Log overrides the default padding and removes the border. |
| Choice strip | Shared | widgets | choices.rs | strip | Pick one of several options. Name the group when nothing else does, keep the selected index in the host and map the picked index to its value. Check that a chosen or disabled option reports nothing and that the options announce which one is chosen. |
| Switch control | Shared | widgets | controls.rs | switch_track | Give the switch a name even when its label sits outside the track. Check that only the track activates it. |
| Switch row | Shared | widgets | controls.rs | switch_row | Pass the label's text size: the widget keeps none of its own. Use one whole-row hit target. Never add a second handler on the mark. |
| Checkbox | Shared | widgets | toggles.rs | checkbox | Draw the mark for an independent choice. The tag picker still builds its own row. Check both states. |
| Checkbox row | Shared | widgets | controls.rs | checkbox_row | Mark one independent choice. Name the row, append its label and click, and say whether it sits in a menu or a dialog. Check both states, the whole-row target and the announced checked value. |
| Radio mark | Shared | widgets | toggles.rs | radio | Draw one choice in a group. The host enforces exclusivity and arrow navigation. |
| Switch track | Shared | widgets | toggles.rs | switch | Paint on or off. Ensure the interactive parent has one switch role, not two. |
| Metric | Shared | widgets | metric.rs | metric | Arrange a label, a number and a detail line. Pass the sizes, inks and whether the detail wraps or is cut short. Check a missing detail, a long number at a narrow width, and that a status dot still draws beside the number. |
| Disabled state | Shared | widgets | accessibility.rs | disabled | Expose a disabled element to AccessKit. Also prevent activation by pointer and keyboard. |
| Expandable item | Shared | widgets | accessibility.rs | expandable | Expose disclosure state. Verify the accessible state changes as the panel opens. |
| Focus ring | Shared | widgets | focus.rs | ring | Show where the keyboard is inside a control that holds Tab focus, by drawing the accent with a band of text color outside it. Apply the two shadows in `focus_visible`; the caller decides when the control is a stop. Check it on a selected tab, whose wash is the accent, on a plain button, and on a light theme. |
| Right-to-left layout | Shared | widgets | direction.rs | Logical | Put padding at the start of a row: on the left in English, on the right in Arabic. Check both directions. |
| Popup anchor | Shared | widgets | direction.rs | anchor | Flip the popup’s attachment point for right-to-left text. Check placement at both window edges. |
| Font selection | Shared | widgets | fonts.rs | font_for | Choose a font without Japanese characters and set a fallback font that includes them. Check that “Tokyo 東京” shows both scripts instead of empty boxes. |
| Entrance motion | Shared | widgets | motion.rs | pop_in | Animate a styled element with a stable ID. Check QA slow animations and dismissal. |
| Slider position | Shared | widgets | slider.rs | pointer_fraction | Drag halfway across the track, then past each end. Settings rounds the value to a whole number. Chat uses the step set by the card. |
| Scroll thumb | Shared | widgets | thumb.rs | Thumb | Grab near either end of the scrollbar in tabs or Settings. The same spot stays under the pointer until you reach the start or end. When everything fits, no scrollbar appears. |
| Icon | Shared | icons | icons.rs | icon | Draw an embedded asset. Supply a name for icon-only actions and check contrast. |
| Agent identity | Shared | icons | icons.rs | AgentIcon | Map a known identity to artwork. Do not infer permissions from an icon. |
| Search field | Specialized | textfield | search_input.rs | SearchInput | Filter a list. Check keyboard focus, composition and clearing the query. |
| Dialog field | Specialized | textfield | dialog_input.rs | DialogInput | Edit a dialog value. Keep validation and confirmation in the dialog. |
| Multiline editor | Specialized | textfield | multiline_input.rs | MultilineInput | Edit longer drafts. Check pasted newlines and Enter during IME composition. |
| Selection and offsets | Specialized | textfield | text_editing.rs | Editing | Share the editing model. Test grapheme boundaries and UTF-16 conversion with emoji. |
| Panel | Specialized | menu | chrome/panel.rs | panel | Build menu chrome from prepared hosts. Check focus return and dismissal. |
| Overlay | Specialized | menu | chrome/overlay.rs | overlay | Place a menu over its host. Check clicks outside the panel. |
| Device picker | Specialized | menu | picker.rs | reveal | Reveal a selected ordinal. Check collapsed groups and keyboard changes while expanding. |
| Rename form | Specialized | menu | form.rs | rename | Prepare a rename dialog. Recheck target identity before mutation. |
| Settings row | Specialized | settings-window | ui/entry.rs | row | Use a settings entry for the row. Check long localized titles and overrides. |
| Numeric field | Specialized | settings-window | ui/number.rs | parse_number | Parse within the supplied range. Test malformed input and both limits. |
| Dropdown | Specialized | settings-window | ui/popover.rs | Dropdown | Keep open state and focus together. Test Escape, commit and restored focus. |
| Color swatches | Specialized | settings-window | ui/swatches.rs | swatch_row | Choose a host color. Check invalid hex and non-color selection cues. |
| Scroll area | Specialized | settings-window | scrollbar.rs | scroll_area | Attach settings scrolling to its handle. Test short panes and dragging after resize. |
| Card choice | Local | gpui | chat/view/widgets/components.rs | widget_choice | Choose a value locally. Keep the card key. A read-only mirror can change its choice but cannot send it. |
| Card toggle | Local | gpui | chat/view/widgets/components.rs | widget_toggle | Draw the shared switch track for a local boolean. Check that the label above it takes no click and that editing sends no message. |
| Card slider | Local | gpui | chat/view/widgets/components.rs | widget_slider | Drag to the far right. The value should reach the maximum even when the last step is shorter than the others. |
| Card input | Local | gpui | chat/view/widgets/components.rs | widget_input | Edit a card field. Check length limits and isolation between cards. |
| Card action | Local | gpui | chat/view/widgets/components.rs | widget_action_button | Require explicit activation. Never treat a card action as an agent approval. |
| Card note | Local | gpui | chat/view/widgets/components.rs | widget_note | Display contextual text. Check long untrusted labels and wrapping. |
| Card metric | Local | gpui | chat/view/widgets/components.rs | widget_metric | Draw the shared metric in a card's own text sizes and inks, with no dot. Enlarge the text and check that both the number and its unit stay visible. |
| Card table | Local | gpui | chat/view/widgets/components.rs | widget_table | Present card rows. Check long cells and column alignment. |
| Card chart | Local | gpui | chat/view/widgets/components.rs | widget_chart | Present card points. Verify empty data and accessible alternatives. |
| Answer history | Local | gpui | chat/view/entries/questions.rs | render_chat_answers | Display completed answers only. Do not mistake history for pending controls. |
| Rich transcript | Local | gpui | chat/view/rich.rs | render_chat_rich | Render prepared rich content. Check link handling, selection and code wrapping. |
| Pinned prompt | Local | gpui | chat/view/pinned.rs | render_chat_pinned | Keep the active prompt visible. Check scroll follow and selection together. |
| Transcript selection | Local | gpui | chat/view/selection.rs | Geometry | Map pointer hits to text. Check multi-line selection after reflow. |

## Modules without a row

Every `.rs` file in `src/` that Git tracks has a row above, unless its path appears here with the reason the catalog skips it. This is the only way to leave a module out, so a new file fails `just check-widget-catalog` until somebody adds the row or the reason.

| Module | Reason |
|---|---|
| lib.rs | The crate root: documentation and `pub mod` declarations, with nothing to draw or call. |
