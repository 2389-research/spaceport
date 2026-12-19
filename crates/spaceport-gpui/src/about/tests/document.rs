//! The 1.0 route's document: the still's stage in its own box, the transport
//! under it, the reading area with every release fact in it, and the footer.
//!
//! These are the bounds A1 asks for: no animated pixel and no options surface
//! enters the reading area, a scene or display switch moves no row at a fixed
//! size, and at the reference's 505 × 627 the whole standard English release
//! fits the panel without scrolling.

use super::document::Room;
use super::*;

/// The window sizes the layout is read at: the PRD's compact pair, its phone,
/// the reference's own box, a middling desktop window and a large one.
const SIZES: [(f32, f32); 6] = [
    (320., 580.),
    (360., 600.),
    (375., 800.),
    (505., 627.),
    (800., 600.),
    (1024., 768.),
];

/// Every row the document says, in the order the box says them.
const ROWS: [&str; 15] = [
    "about-name",
    "about-version",
    "about-publisher",
    "about-repository",
    "about-summary",
    "about-upstream-credits",
    "about-unaffiliated",
    "about-website",
    "about-upstream-repository",
    "about-modifications",
    "about-original-copyright",
    "about-license",
    "about-notices",
    "about-greets",
    "about-close",
];

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Draws the box on the ordinary route at `width` × `height`.
fn draw_at(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, width: f32, height: f32) {
    cx.simulate_resize(size(px(width), px(height)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The room the panel leaves the box at `width` × `height`.
fn room(width: f32, height: f32) -> Room {
    Room::of(size(px(width), px(height)))
}

/// Whether two rectangles share any pixel.
fn overlap(left: Bounds<Pixels>, right: Bounds<Pixels>) -> bool {
    left.left() < right.right()
        && right.left() < left.right()
        && left.top() < right.bottom()
        && right.top() < left.bottom()
}

/// The box reads top to bottom: the still's stage, the transport that drives it,
/// the document, and the sign-off.
#[gpui::test]
fn the_document_lays_the_stage_above_the_reading_area(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 505., 627.);
    let stage = bounds(cx, "about-stage");
    let transport = bounds(cx, "about-transport");
    let reading = bounds(cx, "about-reading");
    let footer = bounds(cx, "about-footer");
    assert!(stage.bottom() <= transport.top());
    assert!(transport.bottom() <= reading.top());
    assert!(reading.bottom() <= footer.top());
    // The reading area is the panel's own width, and the still is centred in it.
    assert_eq!(reading.size.width, px(room(505., 627.).width));
    assert!(
        (f32::from(stage.center().x) - f32::from(reading.center().x)).abs() <= 1.,
        "the still is not centred in the document"
    );
}

/// The still keeps the surface's aspect in its own clipped box at every size:
/// never stretched, never drawn past the box it was given.
#[gpui::test]
fn the_stage_keeps_the_stills_aspect_at_every_size(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, height) in SIZES {
        draw_at(&view, cx, width, height);
        let stage = bounds(cx, "about-stage");
        let still = bounds(cx, "about-still");
        let reading = bounds(cx, "about-reading");
        let aspect = f32::from(stage.size.width) / f32::from(stage.size.height);
        assert!(
            (aspect - 16. / 9.).abs() < 0.01,
            "{width} × {height}: the stage is {aspect:.3}:1"
        );
        assert!(
            stage.size.width <= reading.size.width,
            "{width} × {height}: the stage is wider than the document"
        );
        // The still fills the box it is clipped to, and the box is clipped.
        assert_eq!(still.size, stage.size);
        assert_eq!(still.origin, stage.origin);
    }
}

/// Nothing enters the reading area: not the stage, and not the display options,
/// which are anchored over the artwork inside the artwork's own box.
#[gpui::test]
fn nothing_reaches_the_reading_area(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, height) in SIZES {
        draw_at(&view, cx, width, height);
        view.update(cx, |view, cx| {
            view.about.toggle_options();
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let reading = bounds(cx, "about-reading");
        let stage = bounds(cx, "about-stage");
        let options = bounds(cx, "about-options");
        for (name, region) in [("stage", stage), ("options", options)] {
            assert!(
                !overlap(region, reading),
                "{width} × {height}: the {name} reaches the reading area"
            );
        }
        assert!(
            options.left() >= stage.left()
                && options.right() <= stage.right()
                && options.top() >= stage.top()
                && options.bottom() <= stage.bottom(),
            "{width} × {height}: the options are not over the artwork"
        );
    }
}

/// A scene, treatment, palette, lettering or music switch moves no row at a
/// fixed size: every fact in the reading area is the same size whatever the
/// stage beside it is set to. The switches go through the session, which is
/// where slice 2's renderer will read them.
#[gpui::test]
fn a_switch_moves_no_row_at_a_fixed_size(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 505., 627.);
    let before: Vec<Bounds<Pixels>> = ROWS.iter().map(|row| bounds(cx, row)).collect();
    let switches: [(Palette, Style); 3] = [
        (Palette::Mono, Style::Vector),
        (Palette::Tint, Style::Pixel),
        (Palette::FullColor, Style::Vector),
    ];
    for (palette, style) in switches {
        view.update(cx, |view, cx| {
            for scene in Scene::ALL {
                view.about.scene = scene;
            }
            view.about.palette = palette;
            view.about.style = style;
            view.about.lettering = !view.about.lettering;
            view.about.music_off = !view.about.music_off;
            view.about.paused = !view.about.paused;
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        for (row, was) in ROWS.iter().zip(&before) {
            assert_eq!(bounds(cx, row), *was, "{row} moved on a {palette:?} switch");
        }
    }
}

/// The standard English release fits the panel at 505 × 627 with nothing to
/// scroll: the document is no taller than the room the panel gives it, so every
/// row and the OK are inside the panel where the reader can see them.
#[gpui::test]
fn the_release_fits_the_panel_without_scrolling(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 505., 627.);
    let about = bounds(cx, "about");
    let close = bounds(cx, "about-close");
    let allowed = room(505., 627.).height;
    let document = f32::from(about.size.height);
    assert!(
        document <= allowed,
        "the document is {document} in {allowed} of room, so the panel scrolls"
    );
    assert!(about.top() >= px(0.) && about.bottom() <= px(627.));
    assert!(close.bottom() <= px(627.));
    for row in ROWS {
        let row = bounds(cx, row);
        assert!(row.top() >= px(0.) && row.bottom() <= px(627.), "{row:?}");
    }
}

/// A window narrower than the reference scrolls the reading area rather than
/// clipping a word of it: the rows are laid out whole — every one of them past
/// the box they are read in — and the long notices address keeps its whole
/// width.
#[gpui::test]
fn a_short_window_scrolls_the_reading_area_instead_of_clipping_it(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 320., 580.);
    let reading = bounds(cx, "about-reading");
    let greets = bounds(cx, "about-greets");
    assert!(
        greets.bottom() > reading.bottom(),
        "the reading area fits, so this size proves nothing"
    );
    for row in ROWS.into_iter().filter(|row| *row != "about-close") {
        let row = bounds(cx, row);
        assert!(row.size.height > px(0.), "{row} was clipped away");
        assert!(
            row.left() >= reading.left() && row.right() <= reading.right(),
            "{row} is cut off across the reading area"
        );
    }
}

/// The version the box says is the build's own, never a number captured from a
/// screenshot: the message is worded from the crate's version every time.
#[test]
fn the_document_says_the_builds_own_version() {
    let says = crate::i18n::fl!("about-version", version = crate::APP_VERSION);
    assert!(says.contains(crate::APP_VERSION), "{says}");
    // The Dev Kit's preview fixture, which must never become the compiled one.
    assert!(!says.contains("20261218.3"), "{says}");
}

/// A worktree build says its branch in the reading area, and links the pull
/// request it came from; a release build says neither.
#[gpui::test]
fn a_worktree_build_says_its_branch_in_the_reading_area(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 505., 627.);
    let worktree = env!("HERDR_BUILD_WORKTREE") == "1";
    assert_eq!(cx.debug_bounds("about-build").is_some(), worktree);
    assert_eq!(cx.debug_bounds("about-branch").is_some(), worktree);
    let reading = bounds(cx, "about-reading");
    for row in ["about-build", "about-branch"] {
        if let Some(inner) = cx.debug_bounds(row) {
            assert!(inner.left() >= reading.left() && inner.right() <= reading.right());
        }
    }
}

/// Nothing on the 1.0 route asks for a frame: the stage is one still, so a
/// redraw happens when the reader does something, never on a clock.
#[gpui::test]
fn nothing_on_the_document_asks_for_a_frame(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_at(&view, cx, 505., 627.);
    let frames = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = frames.clone();
    cx.update(|_, cx| {
        cx.observe(&view, move |_, _| counted.set(counted.get() + 1))
            .detach()
    });
    // The panel's own entrance settles first; after that the box is still.
    crate::sidebar::layout_tests::run_frames(cx, 4, std::time::Duration::from_millis(60));
    frames.set(0);
    crate::sidebar::layout_tests::run_frames(cx, 4, std::time::Duration::from_millis(60));
    assert_eq!(
        frames.get(),
        0,
        "the still asked for {} frames, and a still does not move",
        frames.get()
    );
}
