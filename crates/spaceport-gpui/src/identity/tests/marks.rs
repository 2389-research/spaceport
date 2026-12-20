// ABOUTME: Pins the 24 published sign paths, their even-odd holes, and the fit into both mark boxes.
// ABOUTME: Headless: the table and the fit are plain geometry, so they need no window.
use super::*;

use outline::{Outline, Point, Segment, VIEW};
use signs::SIGNS;

/// The two boxes a sign is drawn in: the expanded plate's 49 px mark and the
/// folded tab's 19 px silhouette (PRD §26).
const BOXES: [f32; 2] = [49., 19.];

/// The signs the acceptance checks name by hand.
const ORBIT: u8 = 1;
const STACK: u8 = 2;

/// Every contour of a sign as the polyline a fill reads, each contour's curves
/// sampled finely enough that a crossing test cannot land on the wrong side.
fn contours(outline: &Outline) -> Vec<Vec<Point>> {
    /// How many straight pieces one curve is drawn with.
    const STEPS: usize = 256;
    let mut contours = Vec::new();
    for subpath in &outline.subpaths {
        let mut at = subpath.start;
        let mut points = vec![at];
        for segment in &subpath.segments {
            let end = segment.to();
            match *segment {
                Segment::Line { .. } => points.push(end),
                Segment::Quadratic { control, .. } => {
                    for step in 1..=STEPS {
                        let t = step as f32 / STEPS as f32;
                        let left = (1. - t) * (1. - t);
                        let middle = 2. * (1. - t) * t;
                        points.push(Point {
                            x: left * at.x + middle * control.x + t * t * end.x,
                            y: left * at.y + middle * control.y + t * t * end.y,
                        });
                    }
                }
                Segment::Cubic {
                    control_a,
                    control_b,
                    ..
                } => {
                    for step in 1..=STEPS {
                        let t = step as f32 / STEPS as f32;
                        let left = (1. - t) * (1. - t) * (1. - t);
                        let first = 3. * (1. - t) * (1. - t) * t;
                        let second = 3. * (1. - t) * t * t;
                        let right = t * t * t;
                        points.push(Point {
                            x: left * at.x
                                + first * control_a.x
                                + second * control_b.x
                                + right * end.x,
                            y: left * at.y
                                + first * control_a.y
                                + second * control_b.y
                                + right * end.y,
                        });
                    }
                }
            }
            at = end;
        }
        contours.push(points);
    }
    contours
}

/// Every point of every contour, for the bounds and closure checks.
fn points(outline: &Outline) -> Vec<Point> {
    contours(outline).into_iter().flatten().collect()
}

/// Whether even-odd filling covers `at`, which is how §26 keeps a hole a hole:
/// a ray to the right crosses an odd number of contour edges.
fn covered(outline: &Outline, at: Point) -> bool {
    let mut crossings = 0;
    for contour in contours(outline) {
        let mut previous = *contour.last().unwrap();
        for point in contour {
            let (low, high) = if previous.y <= point.y {
                (previous, point)
            } else {
                (point, previous)
            };
            // Half-open on the lower edge, so a vertex is counted once, and
            // never on a horizontal edge, which no ray crosses.
            if high.y > low.y && at.y >= low.y && at.y < high.y {
                let t = (at.y - low.y) / (high.y - low.y);
                if low.x + (high.x - low.x) * t > at.x {
                    crossings += 1;
                }
            }
            previous = point;
        }
    }
    crossings % 2 == 1
}

/// The share of the view box even-odd filling covers, sampled on half units:
/// how much of the 32-unit box the sign actually draws in.
fn view_box_coverage(outline: &Outline) -> f64 {
    /// How many samples each side of the box takes.
    const SAMPLES: usize = 64;
    let mut filled = 0;
    for row in 0..SAMPLES {
        for column in 0..SAMPLES {
            let at = Point {
                x: (column as f32 + 0.5) * VIEW / SAMPLES as f32,
                y: (row as f32 + 0.5) * VIEW / SAMPLES as f32,
            };
            if covered(outline, at) {
                filled += 1;
            }
        }
    }
    f64::from(filled) / (SAMPLES * SAMPLES) as f64
}

/// One sign's contours in the view box, found by its name, so the checks read.
fn named(name: &str) -> Outline {
    let sign = SIGNS
        .iter()
        .find(|sign| sign.name == name)
        .unwrap_or_else(|| panic!("no {name} in the sign table"));
    Outline::parse(sign.path).unwrap_or_else(|| panic!("{name} does not parse"))
}

#[test]
fn the_sign_table_is_the_atlas_order_at_every_index() {
    assert_eq!(SIGNS.len(), 24);
    // §26 indexes the paths directly by `sign`, and the acceptance checks name
    // Bolt, Orbit and Bloom by position: the table's order is the index.
    assert_eq!(SIGNS[usize::from(ORBIT)].name, "Orbit");
    assert_eq!(SIGNS[usize::from(STACK)].name, "Stack");
    assert_eq!(SIGNS[0].name, "Bolt");
    assert_eq!(SIGNS[4].name, "Bloom");
    for (index, sign) in SIGNS.iter().enumerate() {
        assert_eq!(signs::sign(index as u8).unwrap().name, sign.name);
        assert!(!sign.name.is_empty());
        assert!(!sign.path.is_empty());
    }
    assert!(signs::sign(SIGNS.len() as u8).is_none());
}

#[test]
fn every_published_sign_parses_into_closed_contours() {
    for (index, sign) in SIGNS.iter().enumerate() {
        let outline = Outline::parse(sign.path)
            .unwrap_or_else(|| panic!("sign {index} ({}) does not parse", sign.name));
        assert!(
            !outline.subpaths.is_empty(),
            "sign {index} ({}) draws nothing",
            sign.name
        );
        for subpath in &outline.subpaths {
            assert!(
                !subpath.segments.is_empty(),
                "sign {index} ({}) holds an empty contour",
                sign.name
            );
        }
        // The fill closes every contour, so a parsed sign has to enclose area:
        // a contour the data left open would not fill at all, and one that
        // filled everything would have no shape.
        let covered = view_box_coverage(&outline);
        assert!(
            (0.1..0.9).contains(&covered),
            "sign {index} ({}) fills {:.0}% of its box",
            sign.name,
            covered * 100.
        );
    }
}

#[test]
fn the_twenty_four_signs_are_pairwise_distinct() {
    // Mono draws 20 sessions whose only difference is the shape (VS-06), so no
    // two signs may be the same drawing.
    for (index, sign) in SIGNS.iter().enumerate() {
        for again in SIGNS.iter().skip(index + 1) {
            assert_ne!(
                Outline::parse(sign.path),
                Outline::parse(again.path),
                "{} and {} draw the same contours",
                sign.name,
                again.name
            );
            assert_ne!(
                sign.path, again.path,
                "{} repeats {}",
                again.name, sign.name
            );
        }
    }
    let mut names: Vec<&str> = SIGNS.iter().map(|sign| sign.name).collect();
    names.sort_unstable();
    let published = names.len();
    names.dedup();
    assert_eq!(names.len(), published, "two signs share a name");
}

#[test]
fn the_data_refuses_what_the_table_never_writes() {
    // A relative command, a rotated arc, a curve before any contour and data
    // with no contour at all are all refused rather than drawn half right.
    assert!(Outline::parse("m1 2l3 4z").is_none());
    assert!(Outline::parse("M16 1A15 15 45 1 1 15.99 1").is_none());
    assert!(Outline::parse("L1 2Z").is_none());
    assert!(Outline::parse("").is_none());
    assert!(Outline::parse("M1 1Z").is_none());
    assert!(Outline::parse("M1").is_none());
    // Numbers may abut, as the atlas writes them.
    assert!(Outline::parse("M1 1L2 2L2 1Z").is_some());
}

#[test]
fn orbit_keeps_its_hole_and_stack_keeps_its_split() {
    // Orbit is a 15-unit disc, an 8-unit hole punched through it and a 3-unit
    // disc inside that hole: even-odd filling is what leaves the ring hollow.
    let orbit = named("Orbit");
    assert_eq!(orbit.subpaths.len(), 3);
    assert!(
        covered(&orbit, Point { x: 27., y: 16. }),
        "the 15-unit ring"
    );
    assert!(
        !covered(&orbit, Point { x: 21., y: 16. }),
        "the 8-unit hole is filled"
    );
    assert!(
        covered(&orbit, Point { x: 18., y: 16. }),
        "the 3-unit disc in the hole"
    );

    // Stack is two chevrons with a seam between them: the upper one ends at
    // y = 18 and the lower one starts at y = 23, and neither covers the split
    // in between.
    let stack = named("Stack");
    assert_eq!(stack.subpaths.len(), 2);
    assert!(covered(&stack, Point { x: 16., y: 12. }));
    assert!(covered(&stack, Point { x: 16., y: 26. }));
    assert!(
        !covered(&stack, Point { x: 16., y: 20. }),
        "the split is filled in"
    );
}

#[test]
fn the_view_box_fits_both_boxes_without_stretching() {
    for side in BOXES {
        let mask = measure::Rect::new(20., 30., side, side);
        let (scale, origin) = outline::fit(mask);
        // One scale for both axes: the fitted view box keeps its proportions.
        assert!((scale * VIEW - side).abs() < 1e-3, "{side} px mark");
        assert!((origin.x - mask.left).abs() < 1e-3);
        assert!((origin.y - mask.top).abs() < 1e-3);
    }
    // A box that is not square still takes one scale — the smaller side — and
    // centres the view box in the room it has.
    let wide = measure::Rect::new(10., 20., 60., 40.);
    let (scale, origin) = outline::fit(wide);
    assert!((scale * VIEW - 40.).abs() < 1e-3);
    assert!((origin.x - (wide.left + (wide.width() - 40.) / 2.)).abs() < 1e-3);
    assert!((origin.y - wide.top).abs() < 1e-3);
}

#[test]
fn the_fitted_sign_stays_inside_the_mark_box() {
    // Fitting the view box into the mask is the rule §26 states. Bloom is the
    // one published sign that draws past its own view box — its petals reach
    // 2.3 units left of it — which the mask clips, so it is pinned rather than
    // passed over.
    const OVERHANG: &[(&str, f32)] = &[("Bloom", 2.3)];
    for side in BOXES {
        let mask = measure::Rect::new(0., 0., side, side);
        for sign in &SIGNS {
            let fitted = Outline::parse(sign.path).unwrap().fitted(mask);
            let drawn = points(&fitted);
            let overhang = OVERHANG
                .iter()
                .find(|(name, _)| *name == sign.name)
                .map_or(0., |(_, overhang)| *overhang);
            let slack = overhang * side / VIEW + 1e-2;
            for point in drawn {
                assert!(
                    point.x >= mask.left - slack
                        && point.x <= mask.right + slack
                        && point.y >= mask.top - slack
                        && point.y <= mask.bottom + slack,
                    "{} at {side} px draws {point:?} outside {mask:?}",
                    sign.name
                );
            }
        }
    }
}

#[test]
fn a_fitted_sign_draws_the_same_shape_at_every_scale() {
    // 1×, 2× and a fractional scale land on the same drawing, for every one of
    // the 24 signs: the fit is a uniform scale of the same contours, so no size
    // redraws a different sign.
    for entry in SIGNS {
        let outline =
            Outline::parse(entry.path).unwrap_or_else(|| panic!("{} does not parse", entry.name));
        let contours = outline.subpaths.len();
        let drawn = points(&outline).len();
        let box_start = outline.subpaths[0].start;
        for side in [49., 98., 61.25] {
            let fitted = outline.fitted(measure::Rect::new(0., 0., side, side));
            assert_eq!(fitted.subpaths.len(), contours, "{}", entry.name);
            assert_eq!(points(&fitted).len(), drawn, "{}", entry.name);
            let start = fitted.subpaths[0].start;
            let (want_x, want_y) = (side * box_start.x / VIEW, side * box_start.y / VIEW);
            assert!((start.x - want_x).abs() < 1e-3, "{} {side} px", entry.name);
            assert!((start.y - want_y).abs() < 1e-3, "{} {side} px", entry.name);
        }
    }
}

/// A mask with no room is no fit: the scale is zero, or not a number, and the
/// fitted points cannot be drawn past their box.
#[test]
fn a_degenerate_mask_fits_nothing_drawable() {
    let bolt = named("Bolt");
    for (width, height) in [
        (0., 0.),
        (0., 49.),
        (49., 0.),
        (f32::NAN, 49.),
        (49., f32::NAN),
    ] {
        let fitted = bolt.fitted(measure::Rect::new(0., 0., width, height));
        let points = points(&fitted);
        // Either the coordinates are not numbers, or the sign collapses to a
        // line: no width, or no height, nothing a fill can draw.
        let flat = points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite())
            || points.iter().all(|point| point.x == points[0].x)
            || points.iter().all(|point| point.y == points[0].y);
        assert!(
            flat,
            "{width} × {height} produced a drawable sign: {points:?}"
        );
    }
}
