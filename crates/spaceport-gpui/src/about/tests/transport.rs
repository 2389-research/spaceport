//! The transport row and the page's keyboard: what each control does, what the
//! ones that cannot act say about themselves, how much of the picker's name the
//! row draws at each width, and the order Tab and Escape take through the box.

use super::*;
use crate::about::document::TRANSPORT;
use crate::about::transport::{SHELL, VOLUME, Words, transport_height, words};

/// Draws the box on the ordinary route at the reference's size.
fn draw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// A process that may play no sound at all takes no press on the Music control:
/// its box is drawn, it says it is unavailable, and pressing it turns nothing on
/// and asks for nothing.
#[gpui::test]
fn the_music_toggle_takes_no_press_where_the_process_plays_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    view.update(cx, |view, cx| {
        view.about.sound = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let shell = bounds(cx, Control::Music.id());
    cx.simulate_click(shell.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(view.about.music_off, "a silent box turned its music on");
        assert!(view.about_music.asked().is_empty(), "a silent box asked");
        assert_eq!(view.about_music.decoded(), 0, "a silent box decoded");
    });
    // Nor does any other press of that control reach anything else.
    assert_eq!(cx.opened_url(), None);
}

/// The page's own two surfaces answer a press: the display options open over the
/// artwork, and the stage expands and returns.
#[gpui::test]
fn the_pages_own_surfaces_work(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let options = bounds(cx, Control::Options.id());
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let stage = bounds(cx, "about-stage");
    let opened = bounds(cx, "about-options");
    assert!(opened.left() >= stage.left() && opened.right() <= stage.right());

    let expand = bounds(cx, Control::Expand.id());
    cx.simulate_click(expand.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert!(view.about.expanded));
    assert!(
        cx.debug_bounds("about-reading").is_none(),
        "the document stays on screen when the stage has the box"
    );
    let expand = bounds(cx, Control::Expand.id());
    cx.simulate_click(expand.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert!(!view.about.expanded));
    assert!(cx.debug_bounds("about-reading").is_some());
}

/// Tab walks the stops the box offers, in the order the reader reads them, and
/// never lands on a control that cannot act.
#[gpui::test]
fn tab_walks_the_stops_the_box_offers(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    // A box that opened silent has no level to set, so the volume row keeps no
    // stop: Tab visits every other stop and never lands on it.
    let offered: Vec<Field> = Field::ALL
        .into_iter()
        .filter(|stop| *stop != Field::Volume)
        .collect();
    let mut quiet = Vec::new();
    for _ in 0..offered.len() {
        cx.simulate_keystrokes("tab");
        quiet.push(view.read_with(cx, |view, _| view.about.focused));
    }
    assert_eq!(quiet, offered);

    // With the reader's consent the row is a stop of its own, after Music.
    cx.simulate_keystrokes("m");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.update(cx, |view, _| view.about.focused = Field::Ok);
    let mut walked = Vec::new();
    for _ in 0..Field::ALL.len() {
        cx.simulate_keystrokes("tab");
        walked.push(view.read_with(cx, |view, _| view.about.focused));
    }
    assert_eq!(walked, Field::ALL);
    // Every one of those stops is a control the stage can honour.
    for stop in walked {
        assert!(
            stop.available(&view.read_with(cx, |view, _| view.about.clone())),
            "Tab stops on {stop:?}, which cannot act"
        );
    }
    // Shift-Tab walks the same ring backwards.
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.focused),
        Field::Notices
    );
}

/// Escape unwinds the page before the box: the display options first, then the
/// expansion, and only then About closes.
#[gpui::test]
fn escape_unwinds_the_page_before_the_box(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    cx.simulate_keystrokes("f");
    view.read_with(cx, |view, _| assert!(view.about.expanded));
    cx.simulate_keystrokes("f");
    view.read_with(cx, |view, _| assert!(!view.about.expanded));

    let options = bounds(cx, Control::Options.id());
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(!view.about.options, "the options are the first surface");
        assert_eq!(view.menu.page, Some(Page::About));
    });

    let picker = bounds(cx, Control::Picker.id());
    cx.simulate_click(picker.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("about-picker-menu").is_some());
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(!view.about.picker, "the scene menu is a surface too");
        assert_eq!(view.menu.page, Some(Page::About));
    });
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
}

/// Closing the box gives the keyboard back to the window, as every other page
/// does: nothing on the page keeps focus once the page is gone.
#[gpui::test]
fn closing_the_box_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    cx.simulate_keystrokes("tab");
    let ok = bounds(cx, "about-close");
    cx.simulate_click(ok.center(), Modifiers::default());
    cx.update(|window, cx| {
        view.read_with(cx, |view, _| {
            assert!(view.menu.page.is_none());
            assert!(view.focus.is_focused(window));
        });
    });
}

/// The display options stay inside the artwork's own box, whatever the window:
/// the scene they name, and the palette and treatment in use.
#[gpui::test]
fn the_display_options_stay_over_the_artwork(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    view.update(cx, |view, cx| {
        view.about.toggle_options();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let options = bounds(cx, "about-options");
    let stage = bounds(cx, "about-stage");
    let reading = bounds(cx, "about-reading");
    assert!(
        options.bottom() <= stage.bottom(),
        "the options leave the artwork"
    );
    assert!(
        stage.bottom() <= reading.top(),
        "the options leave the document"
    );
}

/// A control the still cannot honour is not announced as something a screen
/// reader can act on, and the ones that can act are: the difference has to be in
/// the node each one builds, not only in how it looks. The volume row is a
/// slider rather than a button, so it announces a level to move and the value it
/// stands at instead of an action to run.
#[gpui::test]
fn the_controls_announce_themselves_as_they_behave(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    let session = view.read_with(cx, |view, _| view.about.clone());
    for control in Control::ALL
        .into_iter()
        .filter(|control| *control != Control::Volume)
    {
        let label = control.label(&session);
        let node = node_named(&tree, &label);
        let acts = node.contains("\"on_action\"");
        assert_eq!(acts, control.enabled(&session), "{control:?}: {node}");
    }
    let slider = node_named(&tree, &Control::Volume.label(&session));
    assert!(slider.contains("\"role\": \"Slider\""), "{slider}");
    assert!(slider.contains("\"numeric_value\": 45.0"), "{slider}");
}

/// The accessibility node whose name is `label`.
fn node_named<'a>(tree: &'a str, label: &str) -> &'a str {
    tree.split("\"accesskit_id\": \"")
        .skip(1)
        .find(|node| node.contains(format!("\"label\": \"{label}\"").as_str()))
        .unwrap_or_else(|| panic!("{label} is not announced"))
}

/// The row keeps the reference's 34 px floor and grows with the text instead of
/// shrinking it: an artwork preference never makes the type smaller.
#[gpui::test]
fn the_transport_keeps_its_floor_and_grows_with_the_text(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let small = bounds(cx, "about-transport").size.height;
    assert!(small >= px(TRANSPORT), "the transport is {small}");
    assert_eq!(transport_height(13.), TRANSPORT);
    // A large text size makes the row taller, never narrower or smaller.
    for text in [20., 24., 32.] {
        assert!(
            transport_height(text) > TRANSPORT,
            "the row does not grow at {text}"
        );
    }
}

/// Expanding the stage takes the document off the panel and returning brings it
/// back where the reader left it: the reading area's own scroll position is the
/// session's, not the element's.
#[gpui::test]
fn an_expansion_keeps_the_readers_place(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(320.), px(580.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.update(cx, |view, cx| {
        view.about.reading.set_offset(point(px(0.), px(-30.)));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let scrolled = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(scrolled.y < px(0.), "the reading area did not scroll");
    let place = bounds(cx, "about-greets").origin;

    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()),
        scrolled,
        "returning lost the reader's place"
    );
    assert_eq!(bounds(cx, "about-greets").origin, place);
}

/// The last stop of the page's keyboard is drawn as held while it holds it: OK
/// already carries the panel's own frame, so its ring is that frame in the
/// accent and a pixel heavier, and the row measures differently either way. A
/// stop the keyboard has left looks the way the box opened.
#[gpui::test]
fn the_ok_says_so_while_it_holds_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    assert_eq!(view.read_with(cx, |view, _| view.about.focused), Field::Ok);
    let held = bounds(cx, "about-close");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.focused),
        Field::Previous
    );
    let left = bounds(cx, "about-close");
    assert_ne!(left.size, held.size, "OK is drawn the same focused or not");

    let stops = view.read_with(cx, |view, _| {
        Field::ALL
            .into_iter()
            .filter(|stop| stop.available(&view.about))
            .count()
    });
    for _ in 1..stops {
        cx.simulate_keystrokes("tab");
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(view.read_with(cx, |view, _| view.about.focused), Field::Ok);
    assert_eq!(bounds(cx, "about-close").size, held.size);
}

/// The reading area scrolls from the keyboard as it does from the wheel: a
/// narrow window folds rows the reader can still reach, and an expansion gives
/// the place back.
#[gpui::test]
fn the_keys_scroll_the_reading_area_and_an_expansion_keeps_the_place(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(320.), px(580.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()).y,
        px(0.),
        "the reading area starts at the top"
    );
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let scrolled = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(scrolled.y < px(0.), "a key did not scroll the reading area");
    cx.simulate_keystrokes("pagedown");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let further = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(further.y < scrolled.y, "a page key did not move further");
    cx.simulate_keystrokes("pageup");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let back = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(back.y >= further.y, "a page key did not come back");

    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()),
        back,
        "returning lost the place the keys left"
    );
}

/// The controls that drive the stage change the box: Previous and Next walk the
/// catalog's order, and Pause holds the drawing without touching the treatment.
#[gpui::test]
fn the_transports_controls_change_the_box(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let opened = view.read_with(cx, |view, _| view.about.scene);
    for (control, expected) in [
        (Control::Next, opened.step(true)),
        (Control::Previous, opened),
        (Control::Pause, opened),
    ] {
        let shell = bounds(cx, control.id());
        cx.simulate_click(shell.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        view.read_with(cx, |view, _| {
            assert_eq!(view.about.scene, expected, "{control:?}");
            assert_eq!(view.menu.page, Some(Page::About));
        });
    }
    assert!(view.read_with(cx, |view, _| view.about.paused));
    // A paused box keeps its treatment, its palette and its scene.
    assert!(view.read_with(cx, |view, _| {
        view.about.scene == opened && view.about.style == Style::Vector
    }));
}

/// The picker's name drops its tempo first and the scene's name second, and
/// what it announces is the whole of it however little it draws.
#[gpui::test]
fn the_picker_drops_the_tempo_before_the_name(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let text =
        crate::about::document::reading_size(view.read_with(cx, |view, _| view.config.ui.size));
    view.read_with(cx, |view, _| {
        let session = &view.about;
        // The same row at a smaller type has room for the tempo, and a narrower
        // one has room for neither the tempo nor the scene's name.
        assert_eq!(words(700., text / 2.5, session), Words::Full);
        assert_eq!(words(700., text, session), Words::Full);
        assert_eq!(words(560., text, session), Words::NoTempo);
        assert_eq!(words(300., text, session), Words::Slot);
        assert!(words(560., text, session).label(session) != session.scene_label());
        // The volume row's track and its shell come out of the picker's room:
        // the panel's own row shows the slot, and the same row with the track's
        // place given back shows the scene's name without its tempo.
        let panel = 466.;
        assert_eq!(words(panel, text, session), Words::Slot);
        assert_eq!(words(panel + VOLUME + SHELL, text, session), Words::NoTempo);
    });
}

/// A row too narrow for the whole name draws fewer words and still announces
/// all of them, at every width and every text size: the name a screen reader
/// hears never depends on how much of it the row has room to draw. The transport
/// is compact at the panel's own width once the volume row is in it, so the
/// picker draws its slot there and says the whole name regardless.
#[gpui::test]
fn a_shortened_picker_keeps_its_accessible_name(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, text) in [(900., 13.), (505., 13.), (320., 20.)] {
        view.update(cx, |view, _| view.config.ui.size = text);
        cx.simulate_resize(size(px(width), px(627.)));
        open_document(&view, cx);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let announced = view.read_with(cx, |view, _| Control::Picker.label(&view.about));
        let full = view.read_with(cx, |view, _| view.about.scene_label());
        assert_eq!(announced, full, "{width}: the picker lost its name");
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap_or_else(|| panic!("accessibility was not activated"));
        assert!(tree.contains(&full), "{width}: {full} is not announced");
        // What it draws is the slot, inside the row it is drawn in.
        let slot = view.read_with(cx, |view, _| view.about.slot_label());
        let drawn = bounds(cx, "about-picker");
        let row = bounds(cx, "about-transport");
        assert!(
            drawn.size.width <= row.size.width
                && drawn.left() >= row.left()
                && drawn.right() <= row.right(),
            "{width}: the picker left the row"
        );
        assert!(drawn.size.width > px(0.), "{width}: {slot} drew nothing");
    }
}

/// The box's own keys drive the picture: V swaps the treatment, H the lettering,
/// Space the motion, and the arrows the scene. None of them moves another.
#[gpui::test]
fn the_boxes_own_keys_drive_the_picture(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let opened = view.read_with(cx, |view, _| view.about.scene);

    cx.simulate_keystrokes("v");
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.style, Style::Pixel);
        assert!(view.about.lettering && !view.about.paused);
        assert_eq!(view.about.scene, opened, "V changed the scene");
    });
    cx.simulate_keystrokes("h");
    view.read_with(cx, |view, _| {
        assert!(!view.about.lettering);
        assert_eq!(view.about.style, Style::Pixel, "H changed the treatment");
    });
    cx.simulate_keystrokes("space");
    view.read_with(cx, |view, _| {
        assert!(view.about.paused);
        assert_eq!(view.menu.page, Some(Page::About), "Space closed the box");
    });
    cx.simulate_keystrokes("right");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.scene),
        opened.step(true)
    );
    cx.simulate_keystrokes("left");
    assert_eq!(view.read_with(cx, |view, _| view.about.scene), opened);
}

/// A key held with a platform modifier is not the box's: the box's own state
/// does not move on it.
#[gpui::test]
fn a_system_shortcut_is_never_swallowed(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let opened = view.read_with(cx, |view, _| (view.about.scene, view.about.style));
    for keystroke in ["cmd-v", "cmd-h", "ctrl-right", "alt-left", "cmd-1"] {
        cx.simulate_keystrokes(keystroke);
    }
    view.read_with(cx, |view, _| {
        assert_eq!((view.about.scene, view.about.style), opened);
        assert_eq!(view.menu.page, Some(Page::About));
    });
}

/// Enlarged type shortens the picker's name rather than growing the row past the
/// panel or shrinking a word: the row keeps its floor, every control keeps its
/// box inside the row, and the picker still announces the whole name.
#[gpui::test]
fn enlarged_type_shortens_the_label_and_not_the_type(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update(cx, |view, _| view.config.ui.size = 32.);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let text =
        crate::about::document::reading_size(view.read_with(cx, |view, _| view.config.ui.size));
    let transport = bounds(cx, "about-transport");
    assert_eq!(transport.size.height, px(TRANSPORT), "the row grew");
    view.read_with(cx, |view, _| {
        assert_ne!(
            words(transport.size.width.into(), text, &view.about),
            Words::Full,
            "the enlarged row drew a name it cannot hold"
        );
        assert_eq!(Control::Picker.label(&view.about), view.about.scene_label());
    });
    for control in Control::ALL {
        let shell = bounds(cx, control.id());
        assert!(
            shell.left() >= transport.left() && shell.right() <= transport.right(),
            "{control:?} left the row"
        );
        assert!(
            shell.bottom() <= transport.bottom(),
            "{control:?} is clipped"
        );
    }
}
