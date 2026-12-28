//! The camera and the solids: what is near is larger, what faces away is gone,
//! what is behind something is dimmed, and what is far is drawn first.

use super::*;
use crate::ambient::draw::Draw;
use crate::ambient::stage::stage;
use std::f32::consts::PI;

const CLOSE: f32 = 1e-3;

mod solids;

fn drawn(space: Space) -> Vec<Draw> {
    let mut draws = Vec::new();
    let stage = stage(0, 232., 640., &[], false);
    space.draw(&mut G::new(0, 232., 0., 0.5, stage, &mut draws));
    draws
}

fn alpha(draw: &Draw) -> f32 {
    match draw {
        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
    }
}

fn square(z: f32) -> [V3; 4] {
    [[-9., -9., z], [9., -9., z], [9., 9., z], [-9., 9., z]]
}

#[test]
fn a_nearer_point_lands_farther_from_the_middle() {
    let (far, level, near) = (
        project([50., 0., -100.]),
        project([50., 0., 0.]),
        project([50., 0., 100.]),
    );
    assert!(far.0 < level.0 && level.0 < near.0);
    assert!((level.0 - 50.).abs() < CLOSE);
}

#[test]
fn a_full_turn_about_any_axis_comes_back() {
    let axis = unit([1., 2., -0.5]);
    let turned = Pose::FRONT.turned(axis, TAU);
    for p in [[1., 0., 0.], [0., 1., 0.], [3., -4., 5.]] {
        let gone = sub(turned.place(p), p);
        assert!(dot(gone, gone).sqrt() < CLOSE, "{gone:?}");
    }
}

#[test]
fn a_hung_solid_turns_about_the_outer_ones_hinge() {
    let outer = Pose::FRONT.turned([1., 0., 0.], PI / 2.);
    let inner = outer.turned([0., 1., 0.], 0.7);
    // The hinge is the outer solid's own Y axis, so the turn leaves it alone.
    let moved = sub(inner.aim([0., 1., 0.]), outer.aim([0., 1., 0.]));
    assert!(dot(moved, moved).sqrt() < CLOSE);
}

#[test]
fn only_a_face_turned_to_the_camera_is_drawn() {
    for (normal, count) in [([0., 0., 1.], 1), ([0., 0., -1.], 0)] {
        let mut space = Space::behind(Vec::new());
        space.face(&square(0.), normal, 0.2, Ink::Primary);
        assert_eq!(drawn(space).len(), count, "{normal:?}");
    }
}

#[test]
fn a_face_toward_the_light_is_brighter_than_one_in_shade() {
    let shade = |normal: V3| {
        let mut space = Space::behind(Vec::new());
        space.face(&square(0.), unit(normal), 0.2, Ink::Primary);
        alpha(&drawn(space)[0])
    };
    assert!(shade([-0.5, -0.6, 0.62]) > 1.5 * shade([0.5, 0.6, 0.62]));
}

#[test]
fn the_far_marks_are_drawn_first_and_fainter() {
    let mut space = Space::behind(Vec::new());
    for z in [60., -80., 0.] {
        space.line(&[[-20., 0., z], [20., 0., z]], 0.4, 1., Ink::Primary);
    }
    let shown: Vec<f32> = drawn(space).iter().map(alpha).collect();
    assert_eq!(shown.len(), 3);
    assert!(shown.is_sorted() && shown[0] < shown[2], "{shown:?}");
}

/// The dimming follows sight lines: a ring's hole hides nothing, and nothing in
/// front of a cover is dimmed by it.
#[test]
fn a_cover_hides_only_what_is_behind_it() {
    let ring = Cover::Ring {
        pose: Pose::FRONT,
        inner: 20.,
        outer: 40.,
    };
    assert!(ring.hides([30., 0., -40.]));
    assert!(!ring.hides([30., 0., 40.]));
    assert!(!ring.hides([5., 0., -40.]));
    assert!(!ring.hides([30., 0., 0.]), "a ring hid itself");

    let panel = Cover::Panel {
        pose: Pose::FRONT,
        half: (30., 10.),
    };
    assert!(panel.hides([20., 0., -40.]));
    assert!(!panel.hides([20., 0., 40.]));
    assert!(!panel.hides([0., 25., -40.]));

    let ball = Cover::Ball {
        at: [0.; 3],
        r: 20.,
    };
    assert!(ball.hides([0., 0., -40.]));
    assert!(!ball.hides([0., 0., 40.]));
    assert!(!ball.hides([60., 0., -40.]));
    assert!(!ball.hides([0., 0., 20.]), "a ball hid its own near side");
}

#[test]
fn a_solid_shows_at_most_half_of_its_faces() {
    let block = Sector {
        inner: 40.,
        outer: 60.,
        z: (-6., 6.),
        start: 0.2,
        span: 0.8,
    };
    let finish = Finish {
        ink: Ink::Primary,
        face: 0.2,
        edge: 0.,
        width: 1.,
    };
    for turn in 0..12 {
        let pose = Pose::FRONT.turned(unit([1., 0.3, 0.]), turn as f32 * TAU / 12. + 0.1);
        let mut space = Space::behind(Vec::new());
        space.sector(&pose, &block, finish);
        // Two flats, two caps, five outer and five inner walls.
        let faces = drawn(space).len();
        assert!((1..=9).contains(&faces), "{turn}: {faces}");
    }
}

#[test]
fn a_mark_at_the_camera_is_dropped() {
    let mut space = Space::behind(Vec::new());
    space.dot([0., 0., EYE], 4., 0.5, Ink::Primary);
    space.line(&[[0., 0., 0.], [0., 0., 2. * EYE]], 0.5, 1., Ink::Primary);
    assert!(drawn(space).is_empty());
}

/// A mark that has left the gap is not drawn, and one that only crosses its
/// edge is left for the painter to cut.
#[test]
fn a_mark_clear_of_the_gap_is_dropped_and_one_across_its_edge_is_kept() {
    let count = |from: f32, to: f32| {
        let mut space = Space::behind(Vec::new());
        space.line(&[[0., from, 0.], [0., to, 0.]], 0.5, 1., Ink::Primary);
        drawn(space).len()
    };
    // The gap is 640 pixels tall about the middle.
    assert_eq!(count(330., 400.), 0);
    assert_eq!(count(300., 400.), 1);
}

#[test]
fn a_cut_stone_is_closed_and_faces_outward() {
    let faces: Vec<[V3; 3]> = facets().collect();
    assert_eq!(faces.len(), 20);
    let mut out = [0.; 3];
    for [a, b, c] in faces {
        for corner in [a, b, c] {
            assert!((dot(corner, corner) - 1.).abs() < 1e-3);
        }
        // Equal faces about a middle cancel out only if none is missing.
        out = add(out, add(add(a, b), c));
    }
    assert!(dot(out, out).sqrt() < 1e-3, "{out:?}");
}

/// A thin sheet shows from both sides, whichever way its corners run.
#[test]
fn a_sheet_shows_from_either_side() {
    let front = square(0.);
    let mut back = front;
    back.reverse();
    for corners in [&front[..], &back[..], &front[..3], &back[..3]] {
        let mut space = Space::behind(Vec::new());
        space.sheet(corners, 0.2, Ink::Primary);
        assert_eq!(drawn(space).len(), 1, "{corners:?}");
    }
}

#[test]
fn what_a_clear_solid_holds_is_not_dimmed_by_it() {
    let shell = Cover::Ball {
        at: [0.; 3],
        r: 30.,
    };
    let mut space = Space::behind(vec![shell]);
    space.dot([0., 0., 0.], 3., 0.5, Ink::Primary);
    space.inside(|space| space.dot([0., 0., 0.], 3., 0.5, Ink::Primary));
    let shown: Vec<f32> = drawn(space).iter().map(alpha).collect();
    assert!(shown[0] < 0.5 * shown[1], "{shown:?}");
}

/// A status mark says what a row's dot says: distance and cover leave it alone.
#[test]
fn nothing_dims_a_status_mark() {
    let cover = Cover::Ball {
        at: [0.; 3],
        r: 30.,
    };
    let mut space = Space::behind(vec![cover]);
    space.dot([0., 0., -80.], 4., 0.5, Ink::Blocked);
    space.dot([0., 0., -80.], 4., 0.5, Ink::Primary);
    let alphas: Vec<f32> = space.marks.iter().map(|mark| mark.alpha).collect();
    assert_eq!(alphas[0], 0.5);
    assert!(alphas[1] < 0.1);
}
