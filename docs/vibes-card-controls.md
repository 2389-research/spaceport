# Notes, metrics, tables and charts in a chat card: keep them or share them?

An agent can put four display-only blocks in an [interactive card](../crates/spaceport-gpui/src/chat/view/widgets.rs#L120):
a note (title, paragraph), a metric (label, big number, detail line), a table (grid of words)
and a chart (labelled bar per value). [#628](https://github.com/2389-research/spaceport/issues/628)
asks whether any should move into the [shared toolkit](../crates/spaceport-widgets/README.md).
Read at `2fd972509`.

## The rule

Share a drawing when two real screens need it. One screen is not enough, and a gallery example,
a test fixture or a second card does not count as a second screen.

| Drawing | Screens that draw it | Second real screen? | Decision |
| --- | --- | --- | --- |
| Note | Chat card only | No | Stay local |
| Metric | Chat card and [Devices totals](../crates/spaceport-gpui/src/devices_overview/view.rs#L315) | Yes | Share the paint |
| Table | Chat card only | No; two other grids differ too much | Stay local |
| Chart | Chat card only | No; [Devices activity](../crates/spaceport-gpui/src/devices_overview/chart.rs#L53) reads other data | Stay local |

## Note: a title and a paragraph

[`widget_note`](../crates/spaceport-gpui/src/chat/view/widgets/components.rs#L31) draws "Overview"
above "A summary" in a rounded box. Title up to 160 bytes, body up to 8192; the body wraps, and no
control character is allowed beyond a newline or tab. There is no heading role or link. Nothing can
receive focus. None of these four renderers explicitly names its text for a screen reader.
Check the announcements on a device before relying on them.

[The connection card](../crates/spaceport-gpui/src/window/config_diagnostic.rs#L171) and
[the version mismatch](../crates/spaceport-gpui/src/menu/version_mismatch.rs#L128) also show a
title and body, but both fold, dismiss or print an update command, and the connection card must name
its painted text for assistive technology. Sharing those means sharing folding: another control.

## Metric: a label, a number and a detail line

[`widget_metric`](../crates/spaceport-gpui/src/chat/view/widgets/components.rs#L52) draws "Build time"
over "42" over "last run", the number at 1.8 times the chat text size. Label 160 bytes, number 128,
detail 512; an empty detail is left out. All three wrap, so a long number becomes several lines and
the card grows taller. There is no click action. Check that a screen reader connects “42”
with “Build time” and “last run”. The number's contrast is covered by
[the contrast test](../crates/spaceport-gpui/src/chat/view/widgets/tests.rs#L4).

[Devices totals](../crates/spaceport-gpui/src/devices_overview/view.rs#L315) draws the same three
parts, "Working", "3", "2 of 5". Share the arrangement, not the styling. Chat uses 12 px
medium-weight subtext for the label and detail and sets the number’s color explicitly.
Devices uses a different detail color and inherits the number’s color. Each caller also
chooses the number size, whether the detail wraps or is cut short, the status dot and borders.

## Table: a grid of words

[`widget_table`](../crates/spaceport-gpui/src/chat/view/widgets/components.rs#L280) draws
"Model | Score" over "A | 0.98". It takes 1 to 8 columns and up to 32 rows; a heading cell is 160
bytes, a body cell 512. Columns are equal width and nothing scrolls, so eight columns in a narrow
pane can give tall rows. Check for clipped words at the grid's edge. No code connects a cell
to its column heading for a screen reader. No cell can be selected or clicked.

The other two grids would not call this one: the
[markdown table](../crates/spaceport-gpui/src/chat/view/rich.rs#L376) adds alignment, per-column
widths, sideways scrolling and selection over rich text, and the
[device table](../crates/spaceport-gpui/src/devices_overview/table.rs#L40) adds typed rows,
expanding groups and a click that opens a pane. A shared grid would have to pick one answer to
narrow width and one to cell content, so this grid stays local.

## Chart: labelled bars

[`widget_chart`](../crates/spaceport-gpui/src/chat/view/widgets/components.rs#L308) draws "Scores"
over rows of "A 0.98" with a bar under each. It takes 1 to 32 points; a label is 160 bytes and a
number must be finite, from 0 to 1,000,000,000. Each bar’s fraction is its value divided by the larger of 1 and the
highest value. A maximum of 0.5 fills half a track. All-zero charts show numbers and empty tracks. A long label competes with the number for space.
The printed numbers let sighted readers compare values without judging bar length. Check whether
a screen reader announces “A, 0.98”. Nothing can be focused or clicked.

The [activity chart](../crates/spaceport-gpui/src/devices_overview/chart.rs#L53) and its
[sparkline](../crates/spaceport-gpui/src/devices_overview/chart.rs#L216) paint quads on a canvas
over a two-hour axis. The sparkline shows totals. Only the activity chart can show a lane per
device, and only when lanes are enabled. Both read a history of counts, not a list of labels and values. Sharing would invent a model for one caller, so it stays local.

## What is not the drawing's job

- Bounds and validation live in [`spaceport-chat-core`](../crates/spaceport-chat-core/src/widgets.rs#L178):
  32 components, 16 fields, 8 columns, 32 rows, 32 points, with byte limits.
- A person's edits live in [`chat/widgets/state.rs`](../crates/spaceport-gpui/src/chat/widgets/state.rs#L1)
  and are created on the first edit, not on display.
- Only [`widget_action_button`](../crates/spaceport-gpui/src/chat/view/widgets/components.rs#L352)
  can act: a click puts its prompt in the composer or sends it, disabled in a read-only transcript.
  None of the four can approve anything.
- A note can contain a URL or command. The card displays it as plain text. It does not make
  the URL clickable or run the command.

## What was checked

Read each drawing, its dispatcher and the card parser at `2fd972509`; `grep -rn` for the four names
finds no caller outside `chat/view/widgets.rs`, the evidence for the table above. The catalog test
passed (`python3 -m unittest scripts/test_widget_catalog.py`), so its `Local` rows and source links
resolve. Not run: app captures, a screen reader pass, the Cargo tests (no code added).

## What to do next

[#656](https://github.com/2389-research/spaceport/issues/656) will share the metric between chat and Devices, with the
number size and the detail's wrap-or-cut choice as inputs, and the dot, dividers and cell widths kept
at each caller. Note, table and chart need no ticket; no second caller has arrived. The catalog
classification does not change, so no catalog edit is needed.
