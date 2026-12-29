// ABOUTME: Pins the identity notes deferred from B3: per-role faces, find bar geometry and composition width.
// ABOUTME: A GPUI window test: the real painter and layout decide what the corner yields to.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::identity::display::Role;
use crate::identity::measure::Rect;
use crate::identity::state::Corner;
use crate::sidebar::layout_tests::full_draw;
use crate::window::find::{BAR_INSET, BAR_WIDTH};
use crate::window::identity::role_font;
use gpui::{Entity, FontWeight, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::{
    CellData, ClientShellSnapshot, CursorState, FrameData, PaneSurfaceFrame, PaneSurfacePane,
    PaneSurfaceScrollMetrics, SurfaceRect,
};

/// A window with session identity on, drawing one focused agent pane that
/// fills a `cols` × `rows` frame.
fn window(
    cols: u16,
    rows: u16,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(one_pane_surface(&shown, cols, rows)));
        view.live.supports_copy_search = true;
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    draw(cx);
    (view, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

fn open_find(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.open_find(window, cx)));
    draw(cx);
}

/// The cells box in window coordinates, as the canvas under it reports it.
fn cells(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> gpui::Bounds<gpui::Pixels> {
    view.read_with(cx, |view, _| view.bounds)
}

/// A `pane_id` pane filling `rect`, with no scrollback.
fn pane(pane_id: &str, rect: SurfaceRect, focused: bool) -> PaneSurfacePane {
    PaneSurfacePane {
        pane_id: pane_id.into(),
        content_revision: 1,
        rect,
        inner_rect: rect,
        scrollbar_rect: None,
        scroll: None,
        focused,
        mouse_reporting: false,
        sgr_pixel_mouse: false,
        alternate_screen_active: false,
        pixel_width: 0,
        pixel_height: 0,
    }
}

/// One focused pane filling the whole `cols` × `rows` frame.
fn one_pane_surface(snapshot: &ClientShellSnapshot, cols: u16, rows: u16) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    surface(snapshot, cols, rows, vec![pane("p0", rect, true)], None)
}

/// A frame with `panes`, `cols` × `rows` cells and `cursor`.
fn surface(
    snapshot: &ClientShellSnapshot,
    cols: u16,
    rows: u16,
    panes: Vec<PaneSurfacePane>,
    cursor: Option<CursorState>,
) -> PaneSurfaceFrame {
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width: cols,
            height: rows,
            cells: Vec::new(),
            cursor,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        },
        panes,
        splits: Vec::new(),
        popup: None,
        graphics: Default::default(),
    }
}

/// A one-pane frame carrying the numbered rows smooth scroll compares, scrolled
/// back `offset` rows from a bottom that reads 1000, with its cursor at `at`.
fn scrolling_surface(
    snapshot: &ClientShellSnapshot,
    cols: u16,
    rows: u16,
    offset: u64,
    at: (u16, u16),
) -> PaneSurfaceFrame {
    let top = 1000 - offset as u32;
    let cells = (0..u32::from(rows))
        .flat_map(|y| {
            format!("{:>width$}", top + y, width = usize::from(cols))
                .chars()
                .map(|c| CellData {
                    symbol: c.to_string(),
                    fg: 0,
                    bg: 0,
                    modifier: 0,
                    skip: false,
                    hyperlink: None,
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    let mut pane = pane("p0", rect, true);
    pane.scroll = Some(PaneSurfaceScrollMetrics {
        offset_from_bottom: offset,
        max_offset_from_bottom: 1000,
        viewport_rows: u64::from(rows),
    });
    let mut frame = surface(
        snapshot,
        cols,
        rows,
        vec![pane],
        Some(CursorState {
            x: at.0,
            y: at.1,
            visible: true,
            shape: 0,
        }),
    );
    frame.frame.cells = cells;
    frame
}

/// Whether two rectangles have the same edges to within half a pixel, as the
/// shaped text and the layout round to device pixels.
fn close(left: Rect, right: Rect) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() <= 0.5;
    near(left.left, right.left)
        && near(left.top, right.top)
        && near(left.right, right.right)
        && near(left.bottom, right.bottom)
}

/// `bounds` in the cells box's own frame coordinates.
fn local(bounds: gpui::Bounds<gpui::Pixels>, origin: gpui::Point<gpui::Pixels>) -> Rect {
    Rect::new(
        f32::from(bounds.left() - origin.x),
        f32::from(bounds.top() - origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

/// The measure step reads the face the painter draws each role in: the project
/// line semibold in the project face, every other part in the terminal face
/// (`identity/paint.rs`).
#[::std::prelude::v1::test]
fn the_measure_faces_follow_the_painter_roles() {
    let mut config = crate::config::Config::default();
    config.sidebar.family = "Sidebar Face".into();
    config.terminal.family = "Terminal Face".into();
    let project = role_font(Role::Project, &config);
    assert_eq!(project.family.as_ref(), "Sidebar Face");
    assert_eq!(project.weight, FontWeight::SEMIBOLD);
    for role in [Role::Code, Role::Host, Role::Initials, Role::Ordinal] {
        let font = role_font(role, &config);
        assert_eq!(font.family.as_ref(), "Terminal Face", "{role:?}");
        assert_ne!(font.weight, FontWeight::SEMIBOLD, "{role:?}");
    }
}

/// The corner reserves the find bar the painter actually lays out: the plate
/// at the pane's upper right, flex-shrunk to a narrow pane, with its real
/// height.
#[gpui::test]
fn the_find_corner_reserves_the_bar_it_draws(cx: &mut TestAppContext) {
    for cols in [30u16, 100u16] {
        let (view, cx) = window(cols, 8, cx);
        open_find(&view, cx);
        let bar = cx.debug_bounds("find-bar").expect("the find bar draws");
        let drawn = local(bar, cells(&view, cx).origin);
        let expected_width = (f32::from(cols) * view.read_with(cx, |view, _| view.cell_width)
            - 2. * BAR_INSET)
            .clamp(0., BAR_WIDTH);
        assert!(
            (drawn.width() - expected_width).abs() <= 0.5,
            "{cols} cols: the bar drew {} wide, not {expected_width}",
            drawn.width()
        );
        let preview = view
            .read_with(cx, |view, _| view.identity_preview())
            .expect("a focused agent pane holds an identity");
        let obstacles = preview.reserved;
        assert!(
            obstacles.iter().any(|reserved| close(*reserved, drawn)),
            "{cols} cols: {obstacles:?} does not reserve the drawn bar {drawn:?}"
        );
    }
}

/// The identity a notice reads for its pane is the one the corner already
/// holds: the same owner, slot, suffix and label as the preview for the
/// focused pane, read without allocating anything new, and nothing for a pane or
/// an endpoint the window does not hold.
#[gpui::test]
fn a_notice_reads_the_commit_the_corner_already_holds(cx: &mut TestAppContext) {
    let (view, cx) = window(80, 24, cx);
    let before = view.read_with(cx, |view, _| view.identity_slots_held());
    view.read_with(cx, |view, _| {
        let endpoint = view.endpoints[view.selected_endpoint].id.clone();
        let notice = view
            .identity_commit_for(&endpoint, "p0")
            .expect("the corner's own commit");
        let preview = view.identity_preview().expect("a focused agent pane");
        assert_eq!(notice, preview.commit);
        assert!(
            view.identity_commit_for(&endpoint, "no-such-pane")
                .is_none()
        );
        assert!(view.identity_commit_for("no-such-endpoint", "p0").is_none());
    });
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_slots_held()),
        before,
        "reading a notice's identity allocated a slot or a suffix"
    );
}

/// The find bar's controls stay inside the plate the identity reserves as its
/// obstacle as long as a badge can be placed: the count elides and the fixed
/// controls fit in the narrowest badge-bearing pane.
#[gpui::test]
fn a_narrow_find_bar_paints_inside_the_reserved_plate(cx: &mut TestAppContext) {
    let (view, cx) = window(15, 8, cx);
    open_find(&view, cx);
    view.update(cx, |view, _| {
        view.find
            .as_mut()
            .expect("the find bar is open")
            .set_error_for_test(
                "Scroll not sent: the daemon refused a very long error message".into(),
            );
    });
    draw(cx);
    let bar = cx.debug_bounds("find-bar").expect("the find bar draws");
    for id in ["find-count", "find-older", "find-newer", "find-close"] {
        let bounds = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} draws"));
        assert!(
            bounds.left() >= bar.left() - px(0.5) && bounds.right() <= bar.right() + px(0.5),
            "{id} paints outside the reserved bar {bar:?}: {bounds:?}"
        );
    }
}

/// The badge clears the find bar it yields to: no plate pixel hides behind the
/// bar's real height.
#[gpui::test]
fn the_badge_clears_the_drawn_find_bar(cx: &mut TestAppContext) {
    let (view, cx) = window(30, 8, cx);
    open_find(&view, cx);
    let bar = cx.debug_bounds("find-bar").expect("the find bar draws");
    let badge = cx.debug_bounds("identity-badge").expect("the badge draws");
    assert!(
        badge.top() + px(0.5) >= bar.bottom(),
        "the badge at {} overlaps the bar ending at {}",
        badge.top(),
        bar.bottom()
    );
}

/// A find bar over another pane does not take the focused pane's corner: the
/// full plate still draws at the focused pane's anchor.
#[gpui::test]
fn a_find_bar_over_another_pane_leaves_the_focused_corner_free(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p1".into());
        let left = SurfaceRect {
            x: 0,
            y: 0,
            width: 50,
            height: 30,
        };
        let right = SurfaceRect {
            x: 50,
            y: 0,
            width: 50,
            height: 30,
        };
        let frame = surface(
            &shown,
            100,
            30,
            vec![pane("p0", left, false), pane("p1", right, true)],
            None,
        );
        view.live.snapshot = Some(Arc::new(shown));
        view.live.surface = Some(Arc::new(frame));
        view.live.supports_copy_search = true;
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    draw(cx);
    // The bar opens over p1 and the reader focuses the other pane in the same
    // turn, while the bar stays over p1.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_find(window, cx);
            let mut shown = (**view.live.snapshot.as_ref().unwrap()).clone();
            shown.focused_pane_id = Some("p0".into());
            view.live.snapshot = Some(Arc::new(shown));
        });
    });
    draw(cx);
    let surface = view
        .read_with(cx, |view, _| view.live.surface.clone())
        .expect("the frame on screen");
    assert_ne!(
        view.read_with(cx, |view, _| view.corner(Some(surface.as_ref()))),
        Corner::Find
    );
    assert!(
        cx.debug_bounds("find-bar").is_some(),
        "the bar stays over p1"
    );
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "the focused pane's corner is free for the expanded plate"
    );
}

/// The composition obstacle is the shaped text at the caret, so a wide glyph
/// reserves the cells the painter draws, not its character count.
#[gpui::test]
fn the_composition_obstacle_is_the_shaped_width_at_the_caret(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    view.update(cx, |view, _| {
        let shown = (**view.live.snapshot.as_ref().unwrap()).clone();
        let frame = surface(
            &shown,
            100,
            30,
            vec![pane(
                "p0",
                SurfaceRect {
                    x: 0,
                    y: 0,
                    width: 100,
                    height: 30,
                },
                true,
            )],
            Some(CursorState {
                x: 90,
                y: 1,
                visible: true,
                shape: 0,
            }),
        );
        view.live.surface = Some(Arc::new(frame));
        // A wide glyph: one char, shaped wider than one cell. A count of chars
        // would reserve less than the painter shapes.
        view.marked = "😀".to_owned();
    });
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let cell_height = view.read_with(cx, |view, _| view.config.terminal.line_height());
    let shaped = cx.update(|window, cx| {
        view.read_with(cx, |view, _| {
            view.identity_composition_width_for_test(window)
        })
    });
    let guessed = cell_width;
    assert!(
        (shaped - guessed).abs() > 0.5,
        "the fixture must shape wider than chars x cell width: {shaped} vs {guessed}"
    );
    let preview_width = unicode_width::UnicodeWidthStr::width("😀") as f32 * cell_width;
    let preview_expected = Rect::new(
        90. * cell_width,
        1. * cell_height,
        preview_width,
        cell_height,
    );
    let preview = view
        .read_with(cx, |view, _| view.identity_preview())
        .expect("a focused agent pane holds an identity")
        .reserved;
    assert!(
        preview.iter().any(|rect| close(*rect, preview_expected)),
        "the preview obstacle {preview:?} is not the cell-width composition {preview_expected:?}"
    );
    let expected = Rect::new(90. * cell_width, 1. * cell_height, shaped, cell_height);
    let obstacles = cx.update(|window, cx| {
        view.read_with(cx, |view, _| view.identity_obstacles_for_test(window))
    });
    assert!(
        obstacles.iter().any(|rect| close(*rect, expected)),
        "the fit obstacle {obstacles:?} is not the shaped composition {expected:?}"
    );
}

/// The composition obstacle follows the mid-row shift a smooth scroll draws
/// it at, not its grid row.
#[gpui::test]
fn the_composition_obstacle_follows_the_mid_row_shift(cx: &mut TestAppContext) {
    let (view, cx) = window(20, 8, cx);
    let start = std::time::Instant::now();
    view.update(cx, |view, _| {
        let shown = (**view.live.snapshot.as_ref().unwrap()).clone();
        let ten = Arc::new(scrolling_surface(&shown, 20, 8, 10, (16, 1)));
        let eleven = Arc::new(scrolling_surface(&shown, 20, 8, 11, (16, 1)));
        view.live.surface = Some(ten.clone());
        view.presentation.scroll.wheel(&ten, "p0", 0.25, start);
        view.presentation.scroll.observe(&ten, &eleven);
        view.live.surface = Some(eleven);
        // Past the slide's spread, the gesture rests a quarter into row 11.
        view.presentation
            .scroll
            .slide(start + std::time::Duration::from_millis(100));
        view.marked = "x".to_owned();
    });
    let shift = view.read_with(cx, |view, _| view.ime_shift());
    assert!(shift < px(0.), "the pane is drawn mid-row: {shift:?}");
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let cell_height = view.read_with(cx, |view, _| view.config.terminal.line_height());
    let expected = Rect::new(
        16. * cell_width,
        1. * cell_height + f32::from(shift),
        cell_width,
        cell_height,
    );
    let obstacles = cx.update(|window, cx| {
        view.read_with(cx, |view, _| view.identity_obstacles_for_test(window))
    });
    assert!(
        obstacles.iter().any(|rect| close(*rect, expected)),
        "the fit obstacle {obstacles:?} does not follow the composition to {expected:?}"
    );
}
