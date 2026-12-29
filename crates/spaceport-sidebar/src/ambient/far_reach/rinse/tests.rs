//! Rinse's washer: the chain is one closed path of whole links, every agent has a
//! hook of its own in the fleet's order, nothing jumps between ticks, and a frame
//! keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;

const GAPS: [(f32, f32); 4] = [(116., 236.), (136., 112.), (116., 444.), (500., 128.)];

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(8, 4_800, 24_000);
}

#[test]
fn the_chain_is_closed_and_every_link_is_the_same_length() {
    for half in GAPS {
        let washer = Washer::at(0.3, 0.5, half, 12);
        for n in 0..washer.links {
            let [(a, b), (c, d)] = [n, n + 1].map(|n| washer.round(n as f32 / washer.links as f32));
            let long = (a - c).hypot(b - d);
            // A link bent round a wheel spans a chord of it.
            assert!(
                (long - washer.link).abs() < 0.02 * washer.link,
                "link {n} is {long} of {} in {half:?}",
                washer.link
            );
        }
    }
}

#[test]
fn every_agent_has_a_hook_of_its_own_in_order() {
    for n in [1, 3, 11, 12, 13, 40] {
        let washer = Washer::at(0., 0.5, GAPS[0], n);
        let riders: Vec<usize> = (0..washer.hooks).filter_map(|h| washer.rider(h)).collect();
        assert_eq!(riders, (0..n).collect::<Vec<_>>());
    }
}

#[test]
fn the_chain_never_jumps() {
    const FRAMES: usize = 1_440;
    for step in 0..FRAMES {
        let at = |step: usize| Washer::at((step % FRAMES) as f32 / FRAMES as f32, 0.5, GAPS[0], 12);
        let (now, next) = (at(step), at(step + 1));
        let by = fract(next.gone().0 - now.gone().0 + 0.5) - 0.5;
        assert!((-1e-4..0.004).contains(&by), "{by} at {step}");
        assert!((now.pressure() - next.pressure()).abs() < 0.2, "at {step}");
    }
}
