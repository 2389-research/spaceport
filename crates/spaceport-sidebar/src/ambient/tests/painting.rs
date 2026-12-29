//! How a frame's draws reach GPUI: grouped so the window orders a few layers
//! rather than every shape, with no shape drawn out of its turn.

use super::*;
use crate::ambient::draw::{Draw, Ink, Part};
use gpui::{point, px};

fn quad() -> Draw {
    Draw::Quad {
        x: 0.,
        y: 0.,
        w: 4.,
        h: 4.,
        ink: Ink::Primary,
        alpha: 0.5,
        part: Part::Figure,
    }
}

fn line(points: &[(f32, f32)], width: f32) -> Draw {
    Draw::Path {
        points: points.to_vec(),
        width,
        ink: Ink::Primary,
        alpha: 0.5,
        part: Part::Figure,
    }
}

const CLIP: Clip = Clip {
    x: 0.,
    y: 0.,
    w: 100.,
    h: 100.,
};

/// GPUI draws a layer's rectangles before its paths, so a rectangle that
/// follows a path has to open a layer of its own or it slides under the path.
#[test]
fn a_rectangle_after_a_path_opens_a_layer() {
    let path = || line(&[(0., 0.), (9., 9.), (3., 9.)], 0.);
    let draws = [quad(), quad(), path(), path(), quad(), path()];
    let sizes: Vec<_> = layers(&draws).map(<[Draw]>::len).collect();
    assert_eq!(sizes, [4, 2]);
}

#[test]
fn layers_keep_every_draw_in_order() {
    let fleet = preview_fleet(Scene::Weather);
    for &style in Ambient::ALL {
        let Some(scene) = study::scene(style) else {
            continue;
        };
        let frame = study::frame(scene, 232., 700., 3., &[], &fleet);
        let regrouped: Vec<_> = layers(&frame.draws).flatten().collect();
        assert!(
            regrouped.into_iter().eq(frame.draws.iter()),
            "{style:?} lost its order"
        );
        for layer in layers(&frame.draws) {
            let paths = layer
                .iter()
                .skip_while(|draw| matches!(draw, Draw::Quad { .. }));
            assert!(
                paths
                    .into_iter()
                    .all(|draw| matches!(draw, Draw::Path { .. })),
                "{style:?} puts a rectangle after a path in one layer"
            );
        }
    }
}

#[test]
fn a_line_with_no_length_paints_nothing() {
    let origin = point(px(0.), px(0.));
    assert!(outline(&line(&[(5., 5.), (5., 5.)], 2.), origin, CLIP).is_none());
    assert!(outline(&line(&[(5., 5.), (9., 5.)], 2.), origin, CLIP).is_some());
}
