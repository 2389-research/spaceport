//! The layout matrix the review is read from: the PRD's own viewport set — 320 ×
//! 580, 360 × 600, 375 × 800, 505 × 627, 800 × 600, 1024 × 768 and a large
//! Retina window — at the window's normal text size and at an enlarged one, once
//! for each claim the PRD makes about the arrangement.
//!
//! Every claim is read against the numbers the PRD sets: the 16∶9 stage, the
//! 34 px transport floor, the 1.35–1.45 line height, the reference viewport that
//! holds the whole standard English release without scrolling, and the surfaces
//! that replace the artwork rather than growing the box. Where the box cannot
//! meet one of them, the measurement and its reason are in
//! `docs/spaceport/evidence/about-review.md` rather than hidden in a looser
//! assertion here.

use super::*;
use crate::about::document::{Room, TRANSPORT, reading_leading, reading_room, reading_size};
use crate::about::picker::row_selector;
use crate::about::transport::transport_height;

/// The viewports the PRD's test protocol names, plus the large Retina window it
/// asks for beside them. Declared once: the topic suites that read their own
/// bounds across the set read this list.
pub(super) const VIEWPORTS: [(f32, f32); 7] = [
    (320., 580.),
    (360., 600.),
    (375., 800.),
    (505., 627.),
    (800., 600.),
    (1024., 768.),
    (1728., 1117.),
];

/// The two text sizes every claim is read at: the window's own 12 px, which the
/// reading area sets at 12.5, and an enlarged 20 px, which it sets at the 16 it
/// is clamped to.
const TEXT: [f32; 2] = [12., 20.];

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Draws the box on the ordinary route at `width` × `height`, set at `text`.
fn draw_at(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    (width, height): (f32, f32),
    text: f32,
) {
    view.update(cx, |view, _| view.config.ui.size = text);
    cx.simulate_resize(size(px(width), px(height)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Whether `inner` is inside `outer` on every side.
fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

/// The stage is the one elastic piece of the page: 16∶9 in its own clipped box at
/// every viewport and text size, centred in the panel, never wider than the
/// reading area and never reaching into it. The reading area sits between the
/// transport and the footer, at the panel's own width, and the whole document is
/// inside the window.
#[gpui::test]
fn the_stage_keeps_the_surfaces_aspect_and_never_enters_the_reading_area(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for text in TEXT {
        for viewport in VIEWPORTS {
            let (width, height) = viewport;
            draw_at(&view, cx, viewport, text);
            let stage = bounds(cx, "about-stage");
            let frame = bounds(cx, "about-frame");
            let transport = bounds(cx, "about-transport");
            let reading = bounds(cx, "about-reading");
            let footer = bounds(cx, "about-footer");
            let about = bounds(cx, "about");
            let aspect = f32::from(stage.size.width) / f32::from(stage.size.height);
            assert!(
                (aspect - 16. / 9.).abs() < 0.01,
                "{width} × {height} at {text}: the stage is {aspect:.3}:1"
            );
            assert_eq!(
                frame.size, stage.size,
                "{width} × {height} at {text}: the picture does not fill the stage"
            );
            assert!(
                (f32::from(stage.center().x) - f32::from(reading.center().x)).abs() <= 1.,
                "{width} × {height} at {text}: the stage is not centred"
            );
            assert!(
                stage.size.width <= reading.size.width,
                "{width} × {height} at {text}: the stage is wider than the document"
            );
            assert_eq!(
                reading.size.width,
                px(Room::of(size(px(width), px(height))).width),
                "{width} × {height} at {text}: the document is not the panel's width"
            );
            assert!(
                stage.bottom() <= transport.top()
                    && transport.bottom() <= reading.top()
                    && reading.bottom() <= footer.top()
                    && footer.bottom() <= about.bottom(),
                "{width} × {height} at {text}: the page is not read top to bottom"
            );
            // A document taller than the panel's own content box is the panel
            // chrome's to scroll, so its pieces are held to the window across
            // always and down only where the document fits: the measurement for
            // the sizes that do not is in the evidence file.
            let fits = f32::from(about.size.height) <= Room::of(size(px(width), px(height))).height;
            for (name, box_) in [
                ("stage", stage),
                ("transport", transport),
                ("reading", reading),
                ("footer", footer),
            ] {
                assert!(
                    box_.left() >= px(0.) && box_.right() <= px(width),
                    "{width} × {height} at {text}: the {name} is off the window at {box_:?}"
                );
                if fits {
                    assert!(
                        box_.top() >= px(0.) && box_.bottom() <= px(height),
                        "{width} × {height} at {text}: the {name} is off the window at {box_:?}"
                    );
                }
            }
        }
    }
}

/// The transport keeps the reference's 34 px floor at every size and grows with
/// the text rather than shrinking it: where the row cannot hold every control on
/// one line it wraps and grows, and no control is ever drawn outside the row it
/// is in.
#[gpui::test]
fn the_transport_keeps_the_references_floor_and_no_control_leaves_the_row(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for text in TEXT {
        for viewport in VIEWPORTS {
            let (width, height) = viewport;
            draw_at(&view, cx, viewport, text);
            let row = bounds(cx, "about-transport");
            let drawn = f32::from(row.size.height);
            let wanted = transport_height(reading_size(text));
            assert!(
                drawn >= wanted - 0.5,
                "{width} × {height} at {text}: the row is {drawn} where {wanted} is its floor"
            );
            assert!(
                drawn >= TRANSPORT,
                "{width} × {height} at {text}: the row is under the reference's 34 px"
            );
            for control in Control::ALL {
                let shell = bounds(cx, control.id());
                assert!(
                    inside(shell, row),
                    "{width} × {height} at {text}: {control:?} leaves the row at {shell:?}"
                );
                assert!(
                    shell.size.width > px(0.) && shell.size.height > px(0.),
                    "{width} × {height} at {text}: {control:?} drew nothing"
                );
            }
        }
    }
}

/// The reading area is set in the band the reference asks for — a mono face at
/// 1.35–1.45 of its size — and enlarged type never shrinks it to make room for an
/// artwork preference: past the clamp the words stay the size they are and the
/// document scrolls instead.
#[gpui::test]
fn the_reading_area_keeps_the_references_line_height_and_never_shrinks(cx: &mut TestAppContext) {
    for text in [11., 12., 13., 16., 20., 32.] {
        let size = reading_size(text);
        // This guards the leading constant against drifting out of the PRD band;
        // it is the constant's ratio, not a measure of laid-out text.
        let leading = reading_leading(size) / size;
        assert!(
            (1.35..=1.45).contains(&leading),
            "at {text} the reading area is set at {leading:.3} of its size"
        );
        assert!(
            size >= 11.,
            "at {text} the reading area shrank to {size}, under a readable size"
        );
    }
    // Enlarged type reaches the clamp and stops there, so a huge window text size
    // sets the same document a merely large one does.
    assert_eq!(reading_size(32.), reading_size(20.));
    assert!(reading_size(13.) > reading_size(12.));
    // The document keeps the room the standard release needs wherever the panel
    // can give it, and gives up the stage before it gives up a row.
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for viewport in [(320., 580.), (505., 627.), (1728., 1117.)] {
        draw_at(&view, cx, viewport, 32.);
        let reading = bounds(cx, "about-reading");
        let stage = bounds(cx, "about-stage");
        let held = f32::from(reading.size.height);
        let room = reading_room(reading_size(32.));
        assert!(
            (held - room).abs() <= 1.,
            "{viewport:?}: the enlarged document keeps {held} of the {room} it asks for"
        );
        assert!(
            stage.size.height > px(0.),
            "{viewport:?}: the enlarged document left the stage no picture"
        );
    }
}

/// The reference's viewport holds the whole standard English release with nothing
/// to scroll: every row, the greeting and the OK are inside the panel, and the
/// document is no taller than the room the panel gives it.
#[gpui::test]
fn the_standard_release_fits_the_references_viewport_without_scrolling(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, (505., 627.), 12.);
    let about = bounds(cx, "about");
    let reading = bounds(cx, "about-reading");
    let allowed = Room::of(size(px(505.), px(627.))).height;
    assert!(
        f32::from(about.size.height) <= allowed,
        "the document is {} in {allowed} of room",
        f32::from(about.size.height)
    );
    // Every row the release says is inside the reading area, so the panel has
    // nothing to scroll while the reader reads it.
    for row in ROWS.into_iter().filter(|row| *row != "about-close") {
        let row = bounds(cx, row);
        assert!(
            inside(row, reading),
            "{row} is outside the reading area at the reference's viewport"
        );
        assert!(row.size.height > px(0.), "{row} drew nothing");
    }
    assert!(inside(bounds(cx, "about-close"), about));
}

/// A viewport that cannot hold the release scrolls the reading area rather than
/// clipping a word: the compact pair and the phone at the normal text size, and
/// the reference's viewport at an enlarged one, all lay every row out whole —
/// every one of them past the box they are read in — and the last of them is the
/// greeting the reader scrolls to.
#[gpui::test]
fn a_viewport_that_cannot_hold_the_release_scrolls_the_reading_area_whole(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (viewport, text) in [
        ((320., 580.), 12.),
        ((360., 600.), 12.),
        ((375., 800.), 12.),
        ((505., 627.), 20.),
    ] {
        draw_at(&view, cx, viewport, text);
        let reading = bounds(cx, "about-reading");
        let greets = bounds(cx, "about-greets");
        assert!(
            greets.bottom() > reading.bottom(),
            "{viewport:?} at {text} fits, so it proves nothing"
        );
        for row in ROWS.into_iter().filter(|row| *row != "about-close") {
            let row = bounds(cx, row);
            assert!(row.size.height > px(0.), "{viewport:?}: {row} was cut away");
            assert!(
                row.left() >= reading.left() && row.right() <= reading.right(),
                "{viewport:?}: {row} is cut off across the reading area"
            );
        }
        // The greeting is the last row of the document, so the scroller reaches
        // it: the offset it moves to brings the row into the box.
        view.update(cx, |view, cx| {
            let room = reading_room(reading_size(text));
            view.about.reading.set_offset(point(px(0.), px(-(room))));
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let reading = bounds(cx, "about-reading");
        let greets = bounds(cx, "about-greets");
        assert!(
            greets.top() >= reading.top()
                && f32::from(greets.bottom()) <= f32::from(reading.bottom()) + 0.5,
            "{viewport:?} at {text}: the scroller never reached the greeting, \
             which ends at {:?} of {:?}",
            greets,
            reading
        );
    }
}

/// The display options are anchored over the artwork in the artwork's own box at
/// every viewport and text size, and every offer is laid out whole inside it: a
/// short stage scrolls the panel rather than dropping a display choice or growing
/// the surface past the picture.
#[gpui::test]
fn the_display_options_cover_the_artwork_at_every_viewport(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for text in TEXT {
        for viewport in VIEWPORTS {
            let (width, height) = viewport;
            draw_at(&view, cx, viewport, text);
            view.update(cx, |view, cx| {
                view.about.toggle_options();
                cx.notify();
            });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let stage = bounds(cx, "about-stage");
            let options = bounds(cx, "about-options");
            assert_eq!(
                (options.origin, options.size),
                (stage.origin, stage.size),
                "{width} × {height} at {text}: the options do not cover the artwork"
            );
            // Every offer is laid out whole whether the stage has room to show
            // it or the panel has to scroll: a surface that dropped an offer on a
            // short stage would make a display choice unreachable.
            for field in Field::OPTIONS {
                let offer = bounds(cx, field.id());
                assert!(
                    offer.size.width > px(0.)
                        && offer.size.height > px(0.)
                        && offer.left() >= options.left()
                        && offer.right() <= options.right(),
                    "{width} × {height} at {text}: {field:?} is not laid out in the panel"
                );
            }
        }
    }
}

/// The scene menu is the transport's picker over the artwork, and it lists all
/// ten scenes at every viewport: a short stage scrolls the menu rather than
/// dropping the scenes below the fold, so the picker and the arrows never
/// disagree about what there is to choose.
#[gpui::test]
fn the_scene_menu_keeps_its_ten_rows_at_every_viewport(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for text in TEXT {
        for viewport in VIEWPORTS {
            let (width, height) = viewport;
            draw_at(&view, cx, viewport, text);
            view.update(cx, |view, cx| {
                view.about.toggle_picker();
                cx.notify();
            });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let stage = bounds(cx, "about-stage");
            let menu = bounds(cx, "about-picker-menu");
            assert_eq!(
                (menu.origin, menu.size),
                (stage.origin, stage.size),
                "{width} × {height} at {text}: the menu does not cover the artwork"
            );
            let mut below = None;
            for scene in Scene::ALL {
                let row = bounds(cx, row_selector(scene));
                assert!(
                    row.size.height > px(0.) && row.size.width > px(0.),
                    "{width} × {height} at {text}: {} drew nothing",
                    scene.name()
                );
                assert!(
                    row.left() >= menu.left() && row.right() <= menu.right(),
                    "{width} × {height} at {text}: {} is cut off across the menu",
                    scene.name()
                );
                if let Some(above) = below {
                    assert!(
                        row.top() >= above,
                        "{width} × {height} at {text}: {} is above the scene before it",
                        scene.name()
                    );
                }
                below = Some(row.bottom());
            }
        }
    }
}

/// A box opened under the host's reduced motion opens on a composed still — the
/// scene clock holds where it is and the picture is asked for once — and the
/// still lays out exactly as the moving one does, so no word of the release moves
/// when the setting changes.
#[gpui::test]
fn the_stage_holds_a_composed_still_under_reduced_motion_at_every_viewport(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for text in TEXT {
        for viewport in VIEWPORTS {
            let (width, height) = viewport;
            draw_at(&view, cx, viewport, text);
            let moved: Vec<Bounds<Pixels>> = ROWS.iter().map(|row| bounds(cx, row)).collect();
            let moving_stage = bounds(cx, "about-stage");

            cx.update(|_, cx| cx.set_reduce_motion(true));
            draw_at(&view, cx, viewport, text);
            view.read_with(cx, |view, _| {
                assert!(
                    view.about.reduced && view.about.still(),
                    "{width} × {height} at {text}: the box did not open on a still"
                );
                assert!(
                    !view.about.paused,
                    "the host's setting is not the reader's pause"
                );
            });
            assert_eq!(bounds(cx, "about-stage"), moving_stage);
            for (row, was) in ROWS.iter().zip(&moved) {
                assert_eq!(
                    bounds(cx, row),
                    *was,
                    "{width} × {height} at {text}: {row} moved under reduced motion"
                );
            }
            cx.update(|_, cx| cx.set_reduce_motion(false));
        }
    }
}
