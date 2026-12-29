//! The solids: each shows the camera about half of itself, whichever way it is
//! turned, and none of them leaves a gap or a stray point.

use super::*;

const PLAIN: Finish = Finish {
    ink: Ink::Primary,
    face: 0.2,
    edge: 0.,
    width: 1.,
};

fn turns() -> impl Iterator<Item = Pose> {
    (0..12).map(|n| {
        Pose::FRONT
            .turned(unit([1., 0.4, 0.2]), 0.13 + n as f32 * TAU / 12.)
            .turned([0., 1., 0.], 0.37 * n as f32)
    })
}

#[test]
fn a_box_shows_one_to_three_faces() {
    for pose in turns() {
        let mut space = Space::behind(Vec::new());
        space.block(&pose, [20., 12., 7.], PLAIN);
        assert!((1..=3).contains(&drawn(space).len()));
    }
}

#[test]
fn a_ball_shows_about_half_its_faces_from_anywhere() {
    for pose in turns() {
        let mut space = Space::behind(Vec::new());
        space.ball(&pose, 20., 12, PLAIN);
        let faces = drawn(space).len();
        // Twelve sides by six rings.
        assert!((24..=40).contains(&faces), "{faces}");
    }
}

/// A profile may run either way along its axis: the wall still looks outward.
#[test]
fn a_turned_shape_looks_outward_whichever_way_its_profile_runs() {
    let side = Pose::FRONT.turned([1., 0., 0.], TAU / 4.);
    for profile in [[(10., -20.), (10., 20.)], [(10., 20.), (10., -20.)]] {
        let mut space = Space::behind(Vec::new());
        space.lathe(&side, &profile, 12, PLAIN);
        let faces = drawn(space).len();
        assert!((4..=6).contains(&faces), "{faces}");
    }
}

#[test]
fn a_pipe_keeps_its_thickness_through_a_bend() {
    let points: Vec<V3> = (0..=8)
        .map(|n| round(40., TAU * n as f32 / 16., 3. * n as f32))
        .collect();
    let mut space = Space::behind(Vec::new());
    space.pipe(&points, |_| 5., 8, PLAIN);
    let faces = drawn(space).len();
    // Eight lengths, each showing three to five of its eight sides.
    assert!((24..=40).contains(&faces), "{faces}");
}

#[test]
fn a_drape_shows_every_cell_from_either_side() {
    for tilt in [0.4, 2.8] {
        let pose = Pose::FRONT.turned([1., 0., 0.], tilt);
        let mut space = Space::behind(Vec::new());
        space.drape(
            (5, 3),
            |u, v| pose.place([40. * u - 20., 30. * v - 15., 4. * (6. * u).sin()]),
            PLAIN,
        );
        assert_eq!(drawn(space).len(), 15);
    }
}

#[test]
fn a_pose_along_a_line_points_down_it() {
    for to in [[0., 0., 9.], [0., 9., 0.], [3., -4., 5.], [0., 0., -9.]] {
        let pose = Pose::along([1., 1., 1.], add([1., 1., 1.], to));
        let off = sub(pose.facing(), unit(to));
        assert!(dot(off, off) < 1e-6, "{to:?}");
        assert!(dot(pose.aim([1., 0., 0.]), pose.facing()).abs() < CLOSE);
    }
}

/// A figure laid out on a bench is carried through it: the same marks, moved and
/// scaled together.
#[test]
fn a_space_drawn_through_a_frame_moves_with_it() {
    let mut draws = Vec::new();
    let stage = stage(0, 232., 640., &[], false);
    let mut space = Space::behind(Vec::new());
    space.line(&[[0., 0., 0.], [10., 0., 0.]], 0.5, 2., Ink::Primary);
    space.draw_through(
        &mut G::new(0, 232., 0., 0.5, stage, &mut draws),
        |(x, y)| (20. + 0.5 * x, y),
        0.5,
    );
    let Draw::Path { points, width, .. } = &draws[0] else {
        panic!("a line is a path");
    };
    assert_eq!(points[1].0 - points[0].0, 5.);
    assert!((width - 1.).abs() < CLOSE);
}
