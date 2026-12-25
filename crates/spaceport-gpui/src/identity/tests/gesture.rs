// ABOUTME: Pins B4's gestures in the pure model: the click, Peek, Hide, the reveal, the tooltip, the fold.
// ABOUTME: Every clock here is a supplied Instant and every rectangle a value: nothing waits.
use super::*;

// The module under test shares this file's name, so the path names the crate's.
use crate::identity::allocator::Owner;
use crate::identity::gesture::{Control, DWELL, Fold, REVEAL, SLOP};
use display::Density;
use fixtures::{FIRST, owner};
use measure::Rect;
use std::time::{Duration, Instant};

/// The plate a badge draws at the corner: what a press lands in and what the
/// tooltip describes.
const PLATE: Rect = Rect {
    bottom: 90.,
    left: 893.,
    right: 1176.,
    top: 12.,
};

/// An instant zeroed for the tests: every clock below is this one plus a value,
/// so nothing reads the wall clock.
fn at(offset: Duration) -> Instant {
    Instant::now() + offset
}

/// A control with nothing asked of it yet.
fn control() -> Control {
    Control::default()
}

/// The owner the plate above draws.
fn shown() -> Owner {
    owner(FIRST)
}

/// The middle of the plate, where a reader presses.
fn middle() -> (f32, f32) {
    (
        (PLATE.left + PLATE.right) / 2.,
        (PLATE.top + PLATE.bottom) / 2.,
    )
}

#[test]
fn a_click_inside_the_plate_folds_the_badge_and_a_click_outside_asks_for_nothing() {
    let mut control = control();
    let owner = shown();
    // A press and its release in the same visible shape and on the same owner
    // is the one activation a click has.
    control.press(PLATE, PLATE, owner.clone(), middle());
    assert!(control.pressed(), "the press is in hand");
    assert!(
        control.covered(false),
        "a press takes the badge's pixels and hit testing off the frame"
    );
    assert!(control.released(Some(owner.clone()), Some(PLATE), middle()));
    assert!(!control.pressed());
    // A release outside the plate the press was made on is a cancelled press.
    control.press(PLATE, PLATE, owner.clone(), middle());
    assert!(!control.released(None, Some(PLATE), middle()));
    assert!(
        !control.released(Some(owner), Some(PLATE), middle()),
        "the press is gone"
    );
}

#[test]
fn a_travel_that_shrinks_the_plate_around_the_pointer_still_activates() {
    let mut control = control();
    let owner = shown();
    // MT-01: the shape is folding under the press, so the plate drawn at release
    // is not the one the press was made in. The rung the corner measured did not
    // change, and the pointer is still inside the shape it pressed, so the
    // reader's second toggle lands.
    control.press(PLATE, PLATE, owner.clone(), middle());
    assert!(control.released(Some(owner), Some(PLATE), middle()));
    // A release the travel has carried outside the shape that was pressed asks
    // for nothing, even over the same rung and owner.
    control.press(PLATE, PLATE, shown(), middle());
    let away = (PLATE.right + 1., PLATE.bottom + 1.);
    assert!(!control.released(Some(shown()), Some(PLATE), away));
}

#[test]
fn a_press_that_drags_past_the_slop_or_onto_another_owner_activates_nothing() {
    let mut control = control();
    let owner = shown();
    // One pixel past the platform's slop, still inside the plate: a drag.
    control.press(PLATE, PLATE, owner.clone(), middle());
    control.moved((middle().0 + SLOP + 1., middle().1));
    assert!(
        !control.released(Some(owner.clone()), Some(PLATE), middle()),
        "a drag is not a click"
    );
    // A rung remeasured under the press, as a resize makes: the release lands
    // in the plate drawn now, but over a shape the reader never pressed.
    control.press(PLATE, PLATE, owner.clone(), middle());
    let folded = Rect::new(PLATE.left, PLATE.top, 148., 32.);
    assert!(!control.released(Some(owner.clone()), Some(folded), middle()));
    // The owner changed between the press and its release: nothing is asked of
    // a destination the reader pressed and left.
    control.press(PLATE, PLATE, owner, middle());
    assert!(!control.released(Some(fixtures::owner(FIRST + 1)), Some(PLATE), middle()));
}

#[test]
fn peek_holds_the_badge_from_key_down_to_key_up_and_ignores_a_repeat() {
    let mut control = control();
    assert!(!control.peeking());
    control.hold();
    assert!(control.peeking() && control.covered(false));
    // The repeats a held key sends find the hold already on.
    control.hold();
    control.hold();
    assert!(control.peeking());
    control.release_hold();
    assert!(!control.peeking() && !control.covered(false));
    // Blur, a dialog and a destination change stand a hold down as the key-up
    // would.
    control.hold();
    assert!(control.stand_down());
    assert!(!control.peeking());
    assert!(!control.stand_down(), "nothing is left to stand down");
}

#[test]
fn a_bound_peek_hold_ends_only_when_the_key_that_began_it_comes_up() {
    let mut control = control();
    control.hold();
    control.set_hold_key("p".into());
    // Another key's release leaves the hold standing.
    assert!(!control.release_hold_key("x"));
    assert!(control.peeking() && control.covered(false));
    // The activating key's release ends it, once.
    assert!(control.release_hold_key("p"));
    assert!(!control.peeking());
    assert!(!control.release_hold_key("p"));
    // A palette-activated hold owns no key, so any key-up ends it.
    control.hold();
    assert!(control.release_hold_key("x"));
    assert!(!control.peeking());
}

#[test]
fn hide_stays_until_show_and_the_timed_reveal_ends_on_the_clock() {
    let mut control = control();
    control.hide();
    assert!(control.hidden() && control.covered(false));
    // Hide outlives every other gesture: only Show brings the badge back. One
    // baseline keeps the reveal's start and both boundaries on one clock.
    let start = Instant::now();
    control.reveal(start);
    assert!(control.covered(false));
    control.show();
    assert!(!control.hidden());
    // The reveal covers the pane's text for five seconds and comes back on its
    // own, without anything else happening.
    assert!(control.revealing());
    assert!(!control.tick(start + REVEAL - Duration::from_millis(1)));
    assert!(control.revealing(), "still covering the text");
    assert!(control.covered(false));
    assert!(control.tick(start + REVEAL));
    assert!(!control.revealing() && !control.covered(false));
}

#[test]
fn the_tooltip_is_due_after_its_dwell_and_stays_away_once_dismissed() {
    let mut control = control();
    let arrived = at(Duration::ZERO);
    assert!(control.hover(true, arrived), "the dwell starts");
    assert!(!control.tip(arrived + DWELL - Duration::from_millis(1)));
    assert!(
        control.waiting(arrived),
        "a tooltip not yet due keeps the frames coming"
    );
    assert!(control.tip(arrived + DWELL));
    assert!(
        !control.waiting(arrived + DWELL),
        "once it is due nothing waits on the clock"
    );
    // Escape dismisses it while the pointer stays: only leaving and returning
    // asks for it again.
    control.dismiss_tip();
    assert!(!control.tip(arrived + DWELL));
    assert!(!control.hover(true, arrived + DWELL), "still there");
    assert!(!control.tip(arrived + DWELL * 2));
    assert!(
        control.hover(false, arrived + DWELL * 2),
        "the pointer left"
    );
    assert!(control.hover(true, arrived + DWELL * 2));
    assert!(control.tip(arrived + DWELL * 3));
}

#[test]
fn the_tooltip_waits_for_nothing_that_covers_the_badge() {
    let mut control = control();
    let arrived = at(Duration::ZERO);
    control.hover(true, arrived);
    control.hold();
    assert!(!control.tip(arrived + DWELL), "Peek hides the badge");
    control.release_hold();
    assert!(control.tip(arrived + DWELL));
    // A selection drag through the corner takes the badge away for as long as
    // it lasts, and the tooltip with it: the window draws neither.
    assert!(control.covered(true), "a selection drag covers the badge");
}

#[test]
fn a_fold_asked_for_where_the_plate_fits_is_kept_without_a_word() {
    let mut fold = Fold::default();
    assert_eq!(fold.size(), None, "a window follows its starting size");
    assert_eq!(fold.toggle(Some(Density::Expanded)), Some(Density::Tab));
    assert!(!fold.observe(Some(Density::Tab)), "the fold is what fits");
    // Asking for the plate again is answered by the ladder at once.
    assert_eq!(fold.toggle(Some(Density::Tab)), Some(Density::Expanded));
    assert!(!fold.observe(Some(Density::Expanded)));
    assert_eq!(fold.size(), Some(Density::Expanded));
}

#[test]
fn an_expansion_that_cannot_fit_keeps_the_request_and_explains_once() {
    let mut fold = Fold::default();
    // From the tab a small pane folded to, ask for the plate.
    assert_eq!(fold.toggle(Some(Density::Tab)), Some(Density::Expanded));
    assert!(
        fold.observe(Some(Density::Tab)),
        "the window says the pane must grow"
    );
    assert!(
        !fold.observe(Some(Density::Tab)),
        "and says it once, not every frame"
    );
    assert_eq!(
        fold.size(),
        Some(Density::Expanded),
        "the request and the compact tab both stay (IN-02)"
    );
    // A second activation cancels it: the size the reader had comes back, and
    // nothing is asked for again.
    assert_eq!(fold.toggle(Some(Density::Tab)), None);
    assert!(!fold.observe(Some(Density::Tab)));
}

#[test]
fn a_request_the_pane_can_satisfy_later_settles_on_its_own() {
    let mut fold = Fold::default();
    fold.toggle(Some(Density::Tab));
    assert!(fold.observe(Some(Density::Tab)));
    // The pane grew: the plate the reader asked for is drawn and nothing else
    // is said.
    assert!(!fold.observe(Some(Density::Expanded)));
    assert_eq!(fold.size(), Some(Density::Expanded));
    // A second activation the pane has already satisfied asks for the fold, not
    // for another request: the fold is the window's own state whether or not a
    // preference named it.
    assert_eq!(fold.toggle(Some(Density::Expanded)), Some(Density::Tab));
}
