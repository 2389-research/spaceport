//! The Demo Disk's case: PRD #1318 §3's measurements at every width it names,
//! §2.1's colours and §2.4's three bevels, the one still at the scale the
//! reference pins, and the box drawn around the credits it already carried.

use super::*;
use crate::about::frame::{self, Bevel, Case};

/// The viewports PRD §3 fixes the box against: the 976 px cap, the width the
/// footer starts wrapping at, the width the type steps down at, and a short
/// landscape window.
const VIEWPORTS: [(&str, f32, f32); 4] = [
    ("cap", 1200., 1000.),
    ("wrap", 790., 1000.),
    ("compact", 540., 900.),
    ("landscape", 900., 420.),
];

/// The case `name` at `width` × `height`.
fn case(width: f32, height: f32) -> Case {
    Case::of(size(px(width), px(height)))
}

/// The plate keeps the case's six-pixel margin, the title bar's 34, the
/// screen's two-pixel border under five of margin, the strip's 22 and two
/// rules, and the footer's own transport, picker and close.
#[test]
fn the_case_measures_what_the_design_pins() {
    let cap = case(1200., 1000.);
    assert_eq!(f32::from(cap.plate), 976., "the 976 px cap");
    assert_eq!((Case::PADDING, Case::TITLE_BAR), (6., 34.));
    assert_eq!((Case::SCREEN_BORDER, Case::SCREEN_MARGIN), (2., 5.));
    assert_eq!((Case::STRIP, Case::STRIP_RULE), (22., 2.));
    assert_eq!(
        (Case::TRANSPORT, Case::GROUP),
        (38., 4.),
        "the transport row and a group's gap"
    );
    assert_eq!(Case::PICKER, 236.);
    assert_eq!((Case::CLOSE_HEIGHT, Case::CLOSE_WIDTH), (27., 30.));
    assert_eq!((Case::FOCUS, Case::FOCUS_OFFSET), (2., 1.));
    assert_eq!(Case::ICON, 20.);

    // The default state's own numbers, which the responsive arms fall away
    // from: the footer's 7px 3px 2px inset, its 10 px group gap, a button's
    // 0 10 and 42 px least width, and the picker's 0 12 and 12 px gap.
    assert_eq!(
        (cap.footer_inset(), cap.footer_gap()),
        (3., 10.),
        "the footer's default inset and gap"
    );
    assert_eq!(
        (cap.button_padding(), cap.button_width()),
        (10., 42.),
        "a transport button's default padding and least width"
    );
    assert_eq!(
        (cap.picker_padding(), cap.picker_gap()),
        (12., 12.),
        "the picker's default padding and gap"
    );

    // The stage is the plate less the margin and the well's border, 16:9.
    let stage = cap.stage();
    assert_eq!(
        f32::from(stage.width),
        976. - 2. * 6. - 2. * 2.,
        "the stage is 960 px at the cap"
    );
    assert_eq!(f32::from(stage.height), 540., "and 540 px tall");
    assert_eq!(cap.scale(), 2., "so one source pixel is drawn in two");
}

/// The footer wraps at 790 px and at 565 px of height, steps its type down at
/// 540, and keeps one row in a short landscape window.
#[test]
fn the_footer_wraps_steps_down_and_keeps_one_row() {
    let wrap = case(790., 1000.);
    assert!(wrap.wrap && !wrap.compact && !wrap.landscape);
    assert!(wrap.wraps() && wrap.picker_flexes());
    assert_eq!(wrap.footer_gap(), 6.);
    assert_eq!(wrap.footer_inset(), 3.);
    assert_eq!((wrap.button_width(), wrap.button_padding()), (36., 8.));
    assert_eq!((wrap.picker_size(), wrap.picker_gap()), (15., 8.));
    assert_eq!((wrap.control_size(), wrap.count_size()), (15., 14.));

    let compact = case(540., 900.);
    assert!(compact.compact && compact.wrap && !compact.landscape);
    assert_eq!(f32::from(compact.plate), 540. * 0.96, "96vw");
    assert_eq!(
        (
            compact.control_size(),
            compact.picker_size(),
            compact.count_size()
        ),
        (14., 13., 12.),
        "the step-downs"
    );
    assert_eq!((compact.picker_padding(), compact.picker_gap()), (7., 6.));
    assert!(compact.aux_full(), "the playback group takes its own row");

    let landscape = case(900., 420.);
    assert!(landscape.landscape, "a short landscape window");
    assert!(
        landscape.wrap && !landscape.wraps(),
        "one row, never wrapping"
    );
    assert_eq!(landscape.footer_gap(), 4.);
    assert_eq!(landscape.footer_inset(), 0.);
    assert_eq!(
        (landscape.button_width(), landscape.button_padding()),
        (31., 5.)
    );
    assert_eq!(
        (landscape.picker_size(), landscape.picker_padding()),
        (12., 5.)
    );
    assert!(
        !landscape.counts() && !landscape.caret(),
        "no count, no caret"
    );
    assert_eq!(
        f32::from(landscape.plate),
        560_f32.min(900. * 0.96).min((420. - 118.) * 1.63)
    );
}

/// The box is as wide as PRD §3 says at the four viewports, and the still is
/// drawn at exactly two source pixels each at the cap, in a box that is never
/// stretched.
#[test]
fn the_still_is_two_source_pixels_at_the_cap() {
    for (name, width, height) in VIEWPORTS {
        let case = case(width, height);
        let stage = case.stage();
        assert_eq!(
            f32::from(stage.width),
            f32::from(case.plate) - 2. * Case::PADDING - 2. * Case::SCREEN_BORDER,
            "{name}: the stage fills the well"
        );
        let (across, down) = (
            f32::from(stage.height) * still::SOURCE_WIDTH,
            f32::from(stage.width) * still::SOURCE_HEIGHT,
        );
        assert!(
            (across - down).abs() < 0.5,
            "{name}: the stage keeps the still's own 16:9"
        );
    }
    assert_eq!(case(1200., 1000.).scale(), 2.);
    assert!(
        case(1200., 700.).scale() < 2.,
        "a height-starved window scales the whole frame down instead"
    );

    // The asset is the still's own size, so nothing is cropped to reach it.
    let header = &still::bytes()[16..24];
    assert_eq!(
        (
            u32::from_be_bytes(header[0..4].try_into().unwrap()),
            u32::from_be_bytes(header[4..8].try_into().unwrap())
        ),
        (still::SOURCE_WIDTH as u32, still::SOURCE_HEIGHT as u32),
        "the embedded PNG's own size"
    );
    // 8-bit RGBA, non-interlaced.
    assert_eq!(&still::bytes()[24..29], &[8, 6, 0, 0, 0]);
}

/// The drawn box carries the case's own margins, title bar, well and transport,
/// and the credits still read inside it with no row clipped.
#[gpui::test]
fn the_case_draws_its_parts_around_the_credits(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (name, width, height) in VIEWPORTS {
        cx.simulate_resize(size(px(width), px(height)));
        open_about_with(&view, Demo::Starfield, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let case = case(width, height);
        let plate = cx.debug_bounds("about-disk").unwrap();
        // A fractional plate width lands on the pixel grid the window draws
        // in; what must hold is that the panel is the case's own width.
        assert!(
            (f32::from(plate.size.width) - f32::from(case.plate)).abs() < 0.5,
            "{name}: the plate's width, {} against {}",
            plate.size.width,
            case.plate
        );
        // The title bar spans the plate under its own margin, and the well,
        // the transport and the credits follow it.
        let bar = cx.debug_bounds("about-disk-title").unwrap();
        assert_eq!(bar.size.height, px(Case::TITLE_BAR), "{name}");
        assert_eq!(bar.left() - plate.left(), px(Case::PADDING), "{name}");
        assert_eq!(bar.top() - plate.top(), px(Case::PADDING), "{name}");
        let well = cx.debug_bounds("about-disk-screen").unwrap();
        assert_eq!(
            well.top() - bar.bottom(),
            px(Case::SCREEN_MARGIN),
            "{name}: the well keeps its margin under the bar"
        );
        assert_eq!(well.left() - plate.left(), px(Case::PADDING), "{name}");
        let stage = cx.debug_bounds("about-disk-stage").unwrap();
        for (measured, asked, which) in [
            (stage.size.width, case.stage().width, "width"),
            (stage.size.height, case.stage().height, "height"),
        ] {
            assert!(
                (f32::from(measured) - f32::from(asked)).abs() < 0.5,
                "{name}: the stage's {which}, {measured} against {asked}"
            );
        }
        assert!(
            stage.left() - well.left() >= px(Case::SCREEN_BORDER),
            "{name}: the well's border keeps the picture off its edge"
        );
        let transport = cx.debug_bounds("about-disk-transport").unwrap();
        assert!(transport.top() >= well.bottom(), "{name}");
        // The credits the box already carried stay below the plate, in the
        // document's own space, until the content slice moves them inside.
        let about = cx.debug_bounds("about").unwrap();
        assert!(
            about.top() >= transport.bottom(),
            "{name}: the credits follow"
        );
        assert_eq!(about.left(), plate.left(), "{name}: the same width");
        for row in [
            "about-version",
            "about-publisher",
            "about-repository",
            "about-summary",
            "about-greets",
            "about-close",
        ] {
            let bounds = cx.debug_bounds(row).unwrap();
            assert!(
                bounds.right() <= plate.right() && bounds.left() >= plate.left(),
                "{name}: {row} within the case's width"
            );
            assert!(bounds.top() >= about.top(), "{name}: {row} below the art");
        }
    }
}

/// Every colour PRD §2.1 names is the reference's, and the three bevels light
/// the edges the design lights.
#[test]
fn the_case_paints_the_reference_palette() {
    // The twelve tokens.
    for (name, colour, pinned) in [
        ("title-violet", frame::TITLE_VIOLET, 0x55319c),
        ("focus-pink", frame::FOCUS_PINK, 0xff48b0),
        ("counter-pink", frame::COUNTER_PINK, 0xff94ce),
        ("music-mint", frame::MUSIC_MINT, 0x94f3d6),
        ("case", frame::CASE, 0xbdbbcf),
        ("ink", frame::INK, 0x181629),
        ("lit", frame::LIT, 0xf4f3ff),
        ("lo", frame::LO, 0x696781),
        ("well", frame::WELL, 0x16132d),
        ("readout", frame::READOUT, 0xf9f4ff),
        ("hover", frame::HOVER, 0xdcd9ea),
        ("pressed", frame::PRESSED, 0xa7a4c0),
    ] {
        assert_eq!(colour, pinned, "{name}");
    }
    // The shell's own, which the token file does not carry.
    for (name, colour, pinned) in [
        ("title gradient start", frame::TITLE_START, 0x342176),
        ("title gradient end", frame::TITLE_END, 0x292063),
        ("vent line", frame::VENT_LINE, 0x9484d0),
        ("vent ground", frame::VENT_GROUND, 0x392378),
        ("plate shade", frame::DIALOG_SHADE, 0x54536d),
        ("pressed shade", frame::BUTTON_SHADE, 0x64617b),
        ("pressed light", frame::BUTTON_LIGHT, 0xf4f2ff),
        ("picker shade", frame::PICKER_SHADE, 0x605d77),
        ("picker hover", frame::WELL_HOVER, 0x32245f),
        ("caret", frame::CARET, 0xdbd1ff),
        ("screen dark", frame::SCREEN_DARK, 0x535267),
        ("screen light", frame::SCREEN_LIGHT, 0xedecff),
        ("screen ground", frame::SCREEN_GROUND, 0x06041c),
        ("strip rule", frame::STRIP_RULE, 0x714296),
        ("strip ground", frame::STRIP_GROUND, 0x0a0619),
    ] {
        assert_eq!(colour, pinned, "{name}");
    }
}

/// Raised lights the top and left and shades the bottom and right; pressed and
/// every well reverse exactly that; only the plate casts.
#[test]
fn the_bevel_lights_the_edges_the_design_lights() {
    let bands = |bevel: Bevel| {
        let shadows = frame::bands(bevel);
        assert_eq!(shadows.len(), 2, "a bevel is two bands");
        for shadow in &shadows {
            assert!(shadow.inset, "a bevel is drawn inside the surface");
            assert_eq!(shadow.spread_radius, px(0.));
            assert_eq!(shadow.blur_radius, px(0.));
        }
        (
            shadows[0].color,
            shadows[1].color,
            shadows[0].offset,
            shadows[1].offset,
        )
    };

    let (start, end, lit, shade) = bands(Bevel::RAISED);
    assert_eq!(
        (start, end, lit, shade),
        (
            rgb(frame::LIT).into(),
            rgb(frame::LO).into(),
            point(px(2.), px(2.)),
            point(px(-2.), px(-2.))
        ),
        "a raised surface lights its top and left"
    );

    let (start, end, lit, shade) = bands(Bevel::PRESSED);
    assert_eq!(
        (start, end, lit, shade),
        (
            rgb(frame::BUTTON_SHADE).into(),
            rgb(frame::BUTTON_LIGHT).into(),
            point(px(2.), px(2.)),
            point(px(-2.), px(-2.))
        ),
        "a pressed surface reverses the light"
    );

    let (start, end, ..) = bands(Bevel::WELL);
    assert_eq!(
        (start, end),
        (
            rgb(frame::PICKER_SHADE).into(),
            rgb(frame::BUTTON_LIGHT).into()
        ),
        "the picker's well reverses it too"
    );
    let (start, end, ..) = bands(Bevel::SCREEN);
    assert_eq!(
        (start, end),
        (
            rgb(frame::SCREEN_DARK).into(),
            rgb(frame::SCREEN_LIGHT).into()
        ),
        "the screen's well is dark on the top and left, light below and right"
    );
    assert_eq!(
        (Bevel::RAISED.face, Bevel::PRESSED.face, Bevel::WELL.face),
        (frame::CASE, frame::PRESSED, frame::WELL),
        "the faces each state sinks to"
    );

    // The plate is the one surface with a shadow of its own.
    let plate = frame::plate_bands();
    assert_eq!(plate.len(), 3);
    assert!(
        plate[2..]
            .iter()
            .all(|shadow| !shadow.inset && shadow.offset == point(px(0.), px(24.)))
    );
}

/// Every credit row stays inside the case's width, so the new frame clips
/// none of them.
#[gpui::test]
fn no_credit_row_is_clipped_by_the_case(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (name, width, height) in VIEWPORTS {
        cx.simulate_resize(size(px(width), px(height)));
        open_about_with(&view, Demo::Starfield, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let plate = cx.debug_bounds("about-disk").unwrap();
        for row in [
            "about-icon",
            "about-name",
            "about-version",
            "about-publisher",
            "about-repository",
            "about-summary",
            "about-upstream-credits",
            "about-unaffiliated",
            "about-website",
            "about-upstream-repository",
            "about-copyright",
            "about-modifications",
            "about-original-copyright",
            "about-license",
            "about-notices",
            "about-greets",
            "about-close",
        ] {
            let bounds = cx
                .debug_bounds(row)
                .unwrap_or_else(|| panic!("{name}: {row}"));
            assert!(
                bounds.left() >= plate.left() && bounds.right() <= plate.right(),
                "{name}: {row} is clipped by the case"
            );
        }
        if let Some(build) = cx.debug_bounds("about-build") {
            assert!(build.right() <= plate.right(), "{name}: the build row");
        }
    }
}

/// Every control draws the keyboard's ring, two pixels of focus pink one pixel
/// outside its own edge — the picker's well included.
#[gpui::test]
fn every_control_draws_the_focus_ring(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1200.), px(1000.)));
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let ring = Case::FOCUS_OFFSET + Case::FOCUS;
    for control in [
        "about-disk-prev",
        "about-disk-picker",
        "about-disk-next",
        "about-disk-pause",
        "about-disk-eye",
        "about-disk-close",
    ] {
        let control_bounds = cx.debug_bounds(control).unwrap();
        // `debug_bounds` takes a selector spelled at the call site, so each
        // control names its own ring.
        let ring_bounds = match control {
            "about-disk-prev" => cx.debug_bounds("about-disk-prev-ring"),
            "about-disk-picker" => cx.debug_bounds("about-disk-picker-ring"),
            "about-disk-next" => cx.debug_bounds("about-disk-next-ring"),
            "about-disk-pause" => cx.debug_bounds("about-disk-pause-ring"),
            "about-disk-eye" => cx.debug_bounds("about-disk-eye-ring"),
            _ => cx.debug_bounds("about-disk-close-ring"),
        }
        .unwrap_or_else(|| panic!("{control} draws no focus ring"));
        assert_eq!(
            ring_bounds.left(),
            control_bounds.left() - px(ring),
            "{control}: the ring's offset"
        );
        assert_eq!(
            ring_bounds.top(),
            control_bounds.top() - px(ring),
            "{control}"
        );
        assert_eq!(
            ring_bounds.size.width,
            control_bounds.size.width + px(2. * ring),
            "{control}"
        );
        assert_eq!(
            ring_bounds.size.height,
            control_bounds.size.height + px(2. * ring),
            "{control}"
        );
    }
}
