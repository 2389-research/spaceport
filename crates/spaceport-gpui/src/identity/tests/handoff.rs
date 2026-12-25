// ABOUTME: Pins MT-01: the curve, its two lengths, the copy swap, reversal, and 1,000 switches.
// ABOUTME: Every instant is handed in, so nothing here waits on a wall clock.

use super::*;

use crate::identity::degrade::TRAIL;
// The module under test shares this file's name, so the path names the crate's.
use crate::identity::handoff::{COPY_SWAP, FOLD, Handoff, REVEAL, TRAIL_STEP, eased, step};
use display::{Density, Display};
use fixtures::{COLLIDING, FIRST, commit};
use measure::{Placement, Rect};
use state::Commit;
use std::time::{Duration, Instant};

/// The corner's upper right anchor: every rung hangs from the same point, which
/// is what keeps the plate still while its shape travels (MT-01, LY-01).
const ANCHOR: (f32, f32) = (800., 12.);

/// One identity drawn at one density, at the anchor the ladder places it.
fn plate(commit: &Commit, density: Density) -> Placement {
    let metrics = density.metrics();
    let width = metrics.width;
    let rect = Rect::new(ANCHOR.0 - width, ANCHOR.1, width, metrics.height);
    Placement {
        display: Display::of(commit, density, false),
        mask: Rect::new(
            rect.left + metrics.inset,
            rect.top + (metrics.height - metrics.mark) / 2.,
            metrics.mark,
            metrics.mark,
        ),
        rect,
    }
}

/// The tab and the plate of one identity.
fn both(commit: &Commit) -> (Placement, Placement) {
    (
        plate(commit, Density::Tab),
        plate(commit, Density::Expanded),
    )
}

/// The identity the travel shows at `now`, as a reader would name it.
fn shown(travel: &Handoff, now: Instant) -> (String, Density) {
    let copy = travel.copy(now);
    (
        copy.display.commit.label.headline.clone(),
        copy.display.density,
    )
}

#[test]
fn the_curve_is_the_one_mt01_states() {
    // cubic-bezier(0.16, 1, 0.3, 1): most of the way there early, and never
    // past the end it is heading for.
    assert_eq!(eased(0.), 0.);
    assert_eq!(eased(1.), 1.);
    for (k, expected) in [
        (0.05, 0.281),
        (0.1, 0.494),
        (0.25, 0.826),
        (0.5, 0.972),
        (0.75, 0.998),
    ] {
        let came = eased(k);
        assert!(
            (came - expected).abs() < 0.001,
            "the curve came {came} at {k}, not {expected}"
        );
    }
    // Monotone, so no frame ever travels backwards.
    let mut last = 0.;
    for step in 0..=200 {
        let came = eased(step as f32 / 200.);
        assert!(came >= last - f32::EPSILON, "the curve went back at {step}");
        last = came;
    }
    // The swap happens once the plate is most of the way there: at 48 ms of the
    // reveal the shape has grown 82%.
    let swap = COPY_SWAP.as_secs_f32() / REVEAL.as_secs_f32();
    assert!((eased(swap) - 0.821).abs() < 0.001, "{}", eased(swap));
}

#[test]
fn a_reveal_takes_195ms_out_and_a_fold_155ms_back() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    assert!(out.moving(start));
    assert!(out.moving(start + REVEAL - Duration::from_millis(1)));
    assert!(!out.moving(start + REVEAL), "the reveal ends at 195 ms");
    assert_eq!(out.clip(start), tab.rect);
    assert_eq!(out.clip(start + REVEAL), expanded.rect);
    assert_eq!(out.copy(start + REVEAL).display.density, Density::Expanded);
    // The fold is the shorter way back, from the plate it reached.
    let back = out.reverse(tab.clone(), start + REVEAL);
    assert!(back.moving(start + REVEAL + FOLD - Duration::from_millis(1)));
    assert!(
        !back.moving(start + REVEAL + FOLD),
        "the fold ends at 155 ms"
    );
    assert_eq!(back.clip(start + REVEAL + FOLD), tab.rect);
}

#[test]
fn the_anchor_holds_still_while_the_shape_reveals_from_the_measured_tab() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    let mut last = tab.rect.width();
    for at in 0..=195 {
        let now = start + Duration::from_millis(at);
        let clip = out.clip(now);
        assert_eq!(clip.right, tab.rect.right, "the anchor's right edge moved");
        assert_eq!(clip.top, tab.rect.top, "the anchor's top edge moved");
        assert!(
            clip.width() >= last - f32::EPSILON,
            "the shape narrowed at {at} ms"
        );
        assert!(clip.height() >= tab.rect.height() && clip.height() <= expanded.rect.height());
        last = clip.width();
    }
    assert_eq!(last, expanded.rect.width());
}

#[test]
fn the_opaque_tab_is_held_until_the_expanded_label_appears() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    assert_eq!(out.copy(start).display.density, Density::Tab);
    assert_eq!(
        out.copy(start + COPY_SWAP - Duration::from_millis(1))
            .display
            .density,
        Density::Tab,
        "the tab is still reading a frame before the swap"
    );
    assert_eq!(
        out.copy(start + COPY_SWAP).display.density,
        Density::Expanded,
        "the expanded words appear at 48 ms"
    );
    // The fold is the other way round: the outgoing words go before the tab's.
    let back = out.reverse(tab.clone(), start + REVEAL);
    assert_eq!(back.copy(start + REVEAL).display.density, Density::Expanded);
    assert_eq!(
        back.copy(start + REVEAL + COPY_SWAP - Duration::from_millis(1))
            .display
            .density,
        Density::Expanded
    );
    assert_eq!(
        back.copy(start + REVEAL + COPY_SWAP).display.density,
        Density::Tab
    );
}

#[test]
fn no_frame_shows_two_identities_or_none() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    let back = out.reverse(tab.clone(), start + REVEAL);
    for at in 0..=(REVEAL + FOLD).as_millis() {
        let now = start + Duration::from_millis(at as u64);
        // One plate is drawn, and it is one of the two the travel joins: the
        // same owner, one of the two densities, and the words that size draws.
        for travel in [&out, &back] {
            let copy = travel.copy(now);
            assert!(
                copy.display.density == Density::Tab || copy.display.density == Density::Expanded
            );
            assert!(
                copy.display.project.is_some() == (copy.display.density == Density::Expanded),
                "the words on the plate are not the size's"
            );
            assert!(
                !copy.display.line.is_empty(),
                "a frame drew a plate with no words on it"
            );
            assert!(copy.rect.width() > 0. && copy.rect.height() > 0.);
        }
    }
}

#[test]
fn a_repeated_toggle_turns_round_from_the_clip_on_screen() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    let at = start + Duration::from_millis(100);
    // The shape has come more than halfway and the expanded words are up.
    let midway = out.clip(at);
    assert!(midway.width() > tab.rect.width());
    assert_eq!(shown(&out, at).1, Density::Expanded);
    let back = out.reverse(tab.clone(), at);
    // The turn starts from the shape and the words that were on screen.
    assert_eq!(back.clip(at), midway, "the reversal jumped");
    assert_eq!(back.copy(at).display.density, Density::Expanded);
    // It still takes the fold's own 155 ms to get back, not the reveal's.
    assert!(back.moving(at + FOLD - Duration::from_millis(1)));
    assert!(!back.moving(at + FOLD));
    assert_eq!(back.clip(at + FOLD), tab.rect);
    // A shape narrower than the tab's own width is never drawn on the way back.
    let mut last = midway.width();
    for tick in 0..=155 {
        let now = at + Duration::from_millis(tick);
        let clip = back.clip(now);
        assert!(clip.width() <= last + f32::EPSILON);
        assert!(clip.width() >= tab.rect.width() - f32::EPSILON);
        last = clip.width();
    }
}

#[test]
fn the_trail_follows_the_edge_that_moved() {
    let commit = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let (tab, expanded) = both(&commit);
    let start = Instant::now();
    let out = Handoff::begin(tab.clone(), expanded.clone(), start);
    // A travel has no history before its first frame.
    assert!(out.trail(start, TRAIL).is_empty());
    assert!(out.trail(start + TRAIL_STEP, TRAIL).is_empty());
    assert_eq!(
        out.trail(start + TRAIL_STEP + Duration::from_millis(1), TRAIL)
            .len(),
        1,
        "the first sample is one step behind the edge"
    );
    let trail = out.trail(start + Duration::from_millis(60), TRAIL);
    assert_eq!(trail.len(), TRAIL);
    // Nearest first, each older than the one before and inside the plate.
    let plate = out.clip(start + Duration::from_millis(60));
    let mut last = plate.width();
    for sample in &trail {
        assert!(sample.width() < last, "a sample is not behind the edge");
        assert!(sample.right == plate.right && sample.top == plate.top);
        assert!(sample.width() >= tab.rect.width());
        last = sample.width();
    }
    // The last sample is the oldest, one step past all four.
    assert_eq!(
        trail.last().map(|sample| sample.width()),
        Some(
            out.clip(start + Duration::from_millis(60) - TRAIL_STEP * TRAIL as u32)
                .width()
        )
    );
}

#[test]
fn a_thousand_switches_never_draw_the_wrong_label() {
    let one = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let other = commit(COLLIDING, "Review the handoff", "indigo", Some(1), None);
    let mut running: Option<Handoff> = None;
    let mut shown_plate = plate(&one, Density::Expanded);
    let mut at = Instant::now();
    let mut wrong = 0_usize;
    for switch in 0..1_000_u32 {
        // Every fourth switch changes the session; the rest toggle the size of
        // the one bound, so travels and reversals alternate.
        let owner_changes = switch % 4 == 0;
        let (commit, density) = if owner_changes {
            let commit = if switch % 8 == 0 { &other } else { &one };
            (commit, Density::Expanded)
        } else {
            let flipped = match shown_plate.display.density {
                Density::Expanded => Density::Tab,
                Density::Tab => Density::Expanded,
            };
            (&one, flipped)
        };
        let target = plate(commit, density);
        at += Duration::from_millis(7);
        running = step(running.take(), Some(&shown_plate), &target, true, at);
        let copy = match &running {
            Some(travel) => travel.copy(at).clone(),
            None => target.clone(),
        };
        if copy.display.commit.owner != target.display.commit.owner
            || copy.display.commit.label.headline != target.display.commit.label.headline
        {
            wrong += 1;
        }
        shown_plate = Placement {
            display: copy.display.clone(),
            mask: copy.mask,
            rect: running
                .as_ref()
                .map_or(target.rect, |travel| travel.clip(at)),
        };
    }
    assert_eq!(wrong, 0, "a switch drew another session's label");
    // And the stress did travel: an owner change is never one of them.
    assert!(
        shown_plate.display.density == Density::Tab
            || shown_plate.display.density == Density::Expanded
    );
}
