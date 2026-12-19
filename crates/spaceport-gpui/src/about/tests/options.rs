//! The display options: what the stage draws and how, each offer a control that
//! acts, anchored over the artwork and giving the keyboard back when it goes.

use super::*;
use crate::about::session::Ground;

/// Draws the box on the ordinary route at `width` × `height`, with the options
/// open over the artwork.
fn draw_with_options(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    width: f32,
    height: f32,
) {
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(width), px(height)));
    open_document(view, cx);
    let options = cx.debug_bounds(Control::Options.id()).unwrap();
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Each offer changes what it says it changes, and nothing else: the palette,
/// the treatment, the lettering and the panel the drawing is previewed on.
#[gpui::test]
fn every_option_does_what_it_says(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_with_options(&view, cx, 505., 627.);
    let held = view.read_with(cx, |view, _| {
        (view.about.scene, view.about.paused, view.about.style)
    });
    for (field, palette, style) in [
        (Field::Mono, Palette::Mono, Style::Vector),
        (Field::Tint, Palette::Tint, Style::Vector),
        (Field::Pixel, Palette::Tint, Style::Pixel),
        (Field::Vector, Palette::Tint, Style::Vector),
        (Field::FullColor, Palette::FullColor, Style::Vector),
    ] {
        let shell = bounds(cx, field.id());
        cx.simulate_click(shell.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        view.read_with(cx, |view, _| {
            assert_eq!(view.about.palette, palette, "{field:?}");
            assert_eq!(view.about.style, style, "{field:?}");
            assert_eq!((view.about.scene, view.about.paused), (held.0, held.1));
            assert!(view.about.options, "{field:?} closed the options");
        });
    }

    // The lettering control says what pressing it does, and does it.
    let lettering = bounds(cx, Field::Lettering.id());
    cx.simulate_click(lettering.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert!(!view.about.lettering));

    // The local preview is the panel the drawing is resolved against.
    let light = bounds(cx, Field::GroundLight.id());
    cx.simulate_click(light.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert_eq!(view.about.ground, Ground::Light));
    let dark = bounds(cx, Field::GroundDark.id());
    cx.simulate_click(dark.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert_eq!(view.about.ground, Ground::Dark));
}

/// The Tint carries its own colour: a swatch inside its control, so the palette
/// named Tint says what the reader would get.
#[gpui::test]
fn the_tint_carries_its_swatch(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_with_options(&view, cx, 505., 627.);
    let tint = bounds(cx, Field::Tint.id());
    let swatch = bounds(cx, "about-tint-swatch");
    assert!(
        swatch.left() >= tint.left()
            && swatch.right() <= tint.right()
            && swatch.top() >= tint.top()
            && swatch.bottom() <= tint.bottom(),
        "the swatch left the palette that draws in it"
    );
    assert!(
        swatch.size.width > px(0.) && swatch.size.height > px(0.),
        "the swatch has no colour box"
    );
}

/// The options are anchored over the artwork at every size, and on a short stage
/// they replace it and scroll rather than growing past the box they sit in.
#[gpui::test]
fn the_options_replace_the_artwork_on_a_short_stage(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, height, scrolls) in [
        (320., 580., true),
        (505., 627., false),
        (1024., 768., false),
    ] {
        draw_with_options(&view, cx, width, height);
        let stage = bounds(cx, "about-stage");
        let options = bounds(cx, "about-options");
        assert_eq!(
            (options.origin, options.size),
            (stage.origin, stage.size),
            "{width} × {height}: the options do not cover the artwork"
        );
        let last = bounds(cx, Field::GroundLight.id());
        assert_eq!(
            last.bottom() > options.bottom(),
            scrolls,
            "{width} × {height}: the panel's last row is at {:?} of {:?}",
            last,
            options
        );
    }
}

/// Dismissing the options gives the keyboard back to the stop the page held
/// before them, and the options' own stops go with the surface.
#[gpui::test]
fn dismissing_the_options_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // Tab to the repository row, then open the options with the pointer.
    for _ in 0..Field::ALL.len() {
        if view.read_with(cx, |view, _| view.about.focused) == Field::Repository {
            break;
        }
        cx.simulate_keystrokes("tab");
    }
    assert_eq!(
        view.read_with(cx, |view, _| view.about.focused),
        Field::Repository
    );
    let options = bounds(cx, Control::Options.id());
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // The options hold the keyboard: Tab walks their own controls.
    let mut walked = Vec::new();
    for _ in 0..Field::OPTIONS.len() {
        walked.push(view.read_with(cx, |view, _| view.about.focused));
        cx.simulate_keystrokes("tab");
    }
    assert_eq!(walked, Field::OPTIONS);

    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(!view.about.options);
        assert_eq!(
            view.about.focused,
            Field::Repository,
            "the stop the options took did not come back"
        );
        assert_eq!(view.menu.page, Some(Page::About));
    });
}

/// The options announce themselves: the panel names the surface, and each control
/// names the choice it makes rather than its state alone.
#[gpui::test]
fn the_options_announce_their_choices(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw_with_options(&view, cx, 505., 627.);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    for name in [
        Palette::FullColor.name(),
        Palette::Mono.name(),
        Palette::Tint.name(),
        Style::Vector.name(),
        Style::Pixel.name(),
        Ground::Dark.name(),
        Ground::Light.name(),
    ] {
        assert!(tree.contains(&name), "{name} is not announced");
    }
    // The surface itself is announced, and the lettering control says what
    // pressing it will do rather than only what the lettering is.
    assert!(
        tree.contains(&crate::i18n::fl!("about-transport-options")),
        "the surface is not announced"
    );
    let hides = crate::i18n::fl!("about-options-lettering-hide");
    assert!(
        view.read_with(cx, |view, _| view.about.lettering) && tree.contains(&hides),
        "the lettering control does not say what it does"
    );
}
