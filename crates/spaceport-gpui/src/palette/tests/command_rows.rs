//! Checks the palette lists the ambient style's two catalog rows together: the
//! one that opens the gallery, and the one that steps the style without it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

/// The command rows the Commands filter lists, in the order it lists them.
fn command_rows(cx: &mut VisualTestContext, view: &Entity<SpaceportWindow>) -> Vec<Command> {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_palette(Filter::Commands, window, cx)
        })
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        let palette = view.menu.palette.as_ref().expect("the palette is open");
        palette
            .filtered
            .iter()
            .map(|hit| &palette.entries[hit.index])
            .filter_map(|entry| match &entry.action {
                Action::Native(command) => Some(*command),
                _ => None,
            })
            .collect()
    })
}

#[gpui::test]
fn the_cycle_row_is_listed_beside_the_row_that_opens_the_gallery(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let rows = command_rows(cx, &view);
    let picker = rows
        .iter()
        .position(|command| *command == Command::AmbientStyle)
        .expect("the gallery's row is listed");
    assert_eq!(
        rows.get(picker + 1),
        Some(&Command::CycleAmbientStyle),
        "the cycle follows the gallery's row"
    );
}
