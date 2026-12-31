// ABOUTME: The newest treatments' motion arms: when a Cassette or Rose Window plate asks for frames.
// ABOUTME: A GPUI test: the shared window fixtures live in the sibling identity tests.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::identity::{advance, window_with};
use super::*;
use crate::identity::display::Density;
use gpui::{TestAppContext, px};
use spaceport_settings::Treatment;

/// A Cassette plate turns its teeth only while it is expanded and has reels:
/// its folded tab draws one reel at rest, and a covered badge or a plate with
/// no accepted slot asks for no frames (ID-05, MT-02, PRD §40).
#[gpui::test]
fn a_cassette_plate_turns_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let cassette = Treatment::new(15).unwrap();
    let (view, cx) = window_with(140, 45, cassette, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Cassette plate with reels moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws one reel at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no reels to turn"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the reels their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(386.));
    assert_eq!(plate.size.height, px(114.));
    assert!(cx.debug_bounds("identity-cassette").is_some());
    // Advancing the corner's clock never moves the words or the art box: only
    // the teeth inside the canvas turn.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Rose Window plate varies its companion facets' brightness only while it
/// is expanded and has a rosette: its folded tab draws no motion, and a covered
/// badge or a plate with no accepted slot asks for no frames (ID-05, MT-02,
/// PRD §39).
#[gpui::test]
fn a_rosewindow_plate_breathes_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let rosewindow = Treatment::new(14).unwrap();
    let (view, cx) = window_with(140, 45, rosewindow, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Rose Window plate with a rosette moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws no moving facets"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no rosette to breathe"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the facets their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(370.));
    assert_eq!(plate.size.height, px(111.));
    assert!(cx.debug_bounds("identity-rosewindow").is_some());
    assert!(cx.debug_bounds("identity-rosewindow-tab").is_none());
    // Advancing the corner's clock never moves the words or the art box: only
    // the companion facets' brightness inside the canvas breathes.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}
