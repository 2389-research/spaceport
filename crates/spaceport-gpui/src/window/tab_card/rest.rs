// ABOUTME: Decides when a pointer resting on a tab opens, switches or closes its card.
// ABOUTME: Holds only the pointer's claim; the window reads the pointer and draws the card.
//! The claim a pointer makes on a tab. It waits as the sidebar's rows do: the
//! pointer must arrive, then stop. Once a card is open the next tab's opens at
//! once, unless the pointer only crosses that tab on its way into the card.

use super::CardTab;
use crate::sidebar::{HOVER_MENU_DELAY, HOVER_MENU_SLOP};
use gpui::{Pixels, Point, px};
use std::time::{Duration, Instant};

/// How long the pointer may be off both the tab and its card, which covers
/// the gap between them and a tab crossed on the way.
const GRACE: Duration = Duration::from_millis(250);

/// How steep a move must be to count as heading for the card: it is wider
/// than its tab, so the way to its far side is a shallow one.
const TOWARD: f32 = 0.3;

/// Where the pointer is now.
pub(super) struct Reading<'a> {
    pub(super) at: Point<Pixels>,
    /// Over the open card.
    pub(super) inside: bool,
    pub(super) now: Instant,
    pub(super) over: Option<&'a CardTab>,
    /// The card hangs above its tab, as over a strip at the window's foot.
    pub(super) rises: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Act {
    Close,
    Open(CardTab),
}

/// The pointer is off both the tab and its card.
#[derive(Debug)]
struct Left {
    /// The pointer moved since, so the tab it is on now is one it went to.
    moved: bool,
    since: Instant,
}

#[derive(Debug, Default)]
enum Claim {
    #[default]
    None,
    /// On a tab, and not yet still for long enough.
    Waiting {
        from: Point<Pixels>,
        since: Instant,
        tab: CardTab,
    },
    /// The tab's card is open.
    Open { left: Option<Left>, tab: CardTab },
    /// The tab opens nothing until the pointer leaves it.
    Silent(CardTab),
}

#[derive(Debug, Default)]
pub(super) struct Rest {
    claim: Claim,
    last: Option<Point<Pixels>>,
}

impl Rest {
    pub(super) fn step(&mut self, pointer: Reading<'_>) -> Option<Act> {
        let last = self.last.replace(pointer.at);
        let moved = last.is_some_and(|last| last != pointer.at);
        match &mut self.claim {
            Claim::Open { left, tab } => {
                if pointer.inside || pointer.over == Some(tab) {
                    *left = None;
                    return None;
                }
                let left = left.get_or_insert(Left {
                    moved: false,
                    since: pointer.now,
                });
                left.moved |= moved;
                let went = left.moved;
                let expired = pointer.now.saturating_duration_since(left.since) >= GRACE;
                match pointer.over {
                    // The strip moved, not the pointer.
                    Some(over) if expired && !went => {
                        self.claim = Claim::Silent(over.clone());
                        Some(Act::Close)
                    }
                    Some(_) if !expired && !moved => None,
                    Some(_) if !expired && heads_for_card(last, &pointer) => None,
                    Some(over) => {
                        let tab = over.clone();
                        self.claim = Claim::Open {
                            left: None,
                            tab: tab.clone(),
                        };
                        Some(Act::Open(tab))
                    }
                    None if expired => {
                        self.claim = Claim::None;
                        Some(Act::Close)
                    }
                    None => None,
                }
            }
            Claim::Waiting { from, since, tab } if pointer.over == Some(tab) => {
                if drifted(*from, pointer.at) {
                    (*from, *since) = (pointer.at, pointer.now);
                    return None;
                }
                if pointer.now.saturating_duration_since(*since) < HOVER_MENU_DELAY {
                    return None;
                }
                let tab = tab.clone();
                self.claim = Claim::Open {
                    left: None,
                    tab: tab.clone(),
                };
                Some(Act::Open(tab))
            }
            Claim::Silent(tab) if pointer.over == Some(tab) => None,
            _ => {
                // A tab that slid under a still pointer was not entered.
                self.claim = match pointer.over {
                    Some(tab) if moved => Claim::Waiting {
                        from: pointer.at,
                        since: pointer.now,
                        tab: tab.clone(),
                    },
                    Some(tab) => Claim::Silent(tab.clone()),
                    None => Claim::None,
                };
                None
            }
        }
    }

    /// Follows a pointer that is dragging something, so letting go over a tab
    /// is not a move onto it.
    pub(super) fn pass(&mut self, at: Point<Pixels>) {
        self.last = Some(at);
    }

    /// Ends the claim, and holds the tab quiet until the pointer leaves it: a
    /// key or a press already said what the user is doing.
    pub(super) fn silence(&mut self) {
        self.claim = match std::mem::take(&mut self.claim) {
            Claim::Waiting { tab, .. } | Claim::Open { tab, .. } | Claim::Silent(tab) => {
                Claim::Silent(tab)
            }
            Claim::None => Claim::None,
        };
    }
}

fn heads_for_card(last: Option<Point<Pixels>>, pointer: &Reading<'_>) -> bool {
    let Some(last) = last else {
        return false;
    };
    let step = pointer.at - last;
    let toward = if pointer.rises { -step.y } else { step.y };
    toward > px(0.) && toward >= step.x.abs() * TOWARD
}

fn drifted(from: Point<Pixels>, to: Point<Pixels>) -> bool {
    let drift = to - from;
    drift.x.abs() > px(HOVER_MENU_SLOP) || drift.y.abs() > px(HOVER_MENU_SLOP)
}
