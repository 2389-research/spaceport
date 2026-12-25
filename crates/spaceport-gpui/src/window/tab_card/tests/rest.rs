// ABOUTME: Checks when a resting pointer opens, switches and closes a tab's card.
// ABOUTME: Feeds each pointer reading with its own time, so nothing waits on a clock.
use super::*;
use gpui::{Pixels, Point, point, px};
use std::time::{Duration, Instant};

/// A pointer over a strip of tabs whose cards hang below it.
struct Hand {
    now: Instant,
    rest: Rest,
}

fn tab(id: &str) -> CardTab {
    CardTab::Herdr(id.into())
}

impl Hand {
    fn new() -> Self {
        let mut hand = Self {
            now: Instant::now(),
            rest: Rest::default(),
        };
        // The window has seen the pointer somewhere before it reaches a tab.
        hand.at(0., 300., None, false, 0);
        hand
    }

    /// The pointer at `(x, y)` over `over`, `after` milliseconds later.
    fn at(&mut self, x: f32, y: f32, over: Option<&str>, inside: bool, after: u64) -> Option<Act> {
        self.now += Duration::from_millis(after);
        let over = over.map(tab);
        let at: Point<Pixels> = point(px(x), px(y));
        self.rest.step(Reading {
            at,
            inside,
            now: self.now,
            over: over.as_ref(),
            rises: false,
        })
    }

    /// Rests on `a` until its card opens.
    fn open() -> Self {
        let mut hand = Self::new();
        assert_eq!(hand.at(10., 10., Some("a"), false, 16), None);
        assert_eq!(
            hand.at(10., 10., Some("a"), false, 600),
            Some(Act::Open(tab("a")))
        );
        hand
    }
}

#[::std::prelude::v1::test]
fn a_card_opens_only_after_the_pointer_rests() {
    let mut hand = Hand::new();
    assert_eq!(hand.at(10., 10., Some("a"), false, 16), None);
    assert_eq!(hand.at(10., 10., Some("a"), false, 599), None);
    // Drifting past the slop starts the wait again; a tremor does not.
    assert_eq!(hand.at(20., 10., Some("a"), false, 0), None);
    assert_eq!(hand.at(21., 10., Some("a"), false, 599), None);
    assert_eq!(
        hand.at(21., 10., Some("a"), false, 1),
        Some(Act::Open(tab("a")))
    );
}

#[::std::prelude::v1::test]
fn a_tab_that_slides_under_a_still_pointer_opens_nothing() {
    let mut hand = Hand::new();
    hand.at(10., 10., None, false, 16);
    assert_eq!(hand.at(10., 10., Some("a"), false, 16), None);
    assert_eq!(hand.at(10., 10., Some("a"), false, 5_000), None);
}

#[::std::prelude::v1::test]
fn an_open_card_switches_at_once_along_the_strip() {
    let mut hand = Hand::open();
    assert_eq!(
        hand.at(60., 10., Some("b"), false, 16),
        Some(Act::Open(tab("b")))
    );
}

/// The card is wider than its tab, so the way to its far side crosses the
/// next tab.
#[::std::prelude::v1::test]
fn crossing_a_neighbor_on_the_way_to_the_card_keeps_it() {
    let mut hand = Hand::open();
    assert_eq!(hand.at(40., 24., Some("b"), false, 16), None);
    assert_eq!(hand.at(60., 36., None, false, 16), None);
    assert_eq!(hand.at(70., 60., None, true, 16), None);
    assert_eq!(hand.at(70., 60., None, true, 9_000), None);
    // Stopping on the neighbor instead means the neighbor.
    let mut hand = Hand::open();
    assert_eq!(hand.at(40., 24., Some("b"), false, 16), None);
    assert_eq!(
        hand.at(40., 24., Some("b"), false, 250),
        Some(Act::Open(tab("b")))
    );
}

#[::std::prelude::v1::test]
fn leaving_closes_after_a_short_grace() {
    let mut hand = Hand::open();
    assert_eq!(hand.at(10., 300., None, false, 16), None);
    assert_eq!(hand.at(10., 300., None, false, 249), None);
    assert_eq!(hand.at(10., 300., None, false, 1), Some(Act::Close));
    assert_eq!(hand.at(10., 300., None, false, 900), None);
}

#[::std::prelude::v1::test]
fn typing_or_pressing_silences_the_tab_until_the_pointer_returns() {
    for mut hand in [Hand::open(), {
        let mut waiting = Hand::new();
        waiting.at(10., 10., Some("a"), false, 16);
        waiting
    }] {
        hand.rest.silence();
        assert_eq!(hand.at(12., 10., Some("a"), false, 16), None);
        assert_eq!(hand.at(12., 10., Some("a"), false, 5_000), None);
        hand.at(12., 300., None, false, 16);
        hand.at(10., 10., Some("a"), false, 16);
        assert_eq!(
            hand.at(10., 10., Some("a"), false, 600),
            Some(Act::Open(tab("a")))
        );
    }
}

/// A tab closed to the left slides its neighbor under the pointer.
#[::std::prelude::v1::test]
fn a_neighbor_that_slides_under_a_still_pointer_takes_no_card() {
    let mut hand = Hand::open();
    assert_eq!(hand.at(10., 10., Some("b"), false, 16), None);
    assert_eq!(hand.at(10., 10., Some("b"), false, 250), Some(Act::Close));
    assert_eq!(hand.at(10., 10., Some("b"), false, 5_000), None);
}
