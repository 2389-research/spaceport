//! The ambient picker over the Sidebar page: the row's control opens it, the
//! field filters the gallery it draws, the arrows and Home/End step it where
//! the field would otherwise keep them, and a pick or an Escape closes it.
use super::*;
use crate::settings_window::controls::preferences::PreferenceIo;
use spaceport_settings::Ambient;
use spaceport_settings_window::pages::sidebar::ambient;

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// A config file this test owns, and the preference seam bound to it: a save
/// writes `config.local.toml` through `save_preference_path` and its reload
/// reads that file back, as the app does. A pick therefore lands in a file of
/// the test's own rather than the overrides file every test in this binary
/// shares, so two tests picking at once cannot read each other's style.
fn private_config(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.local.toml");
    std::fs::write(&path, "[sidebar]\nambient = \"off\"\n").unwrap();
    let (write, read) = (path.clone(), path.clone());
    view.update(cx, |view, _| {
        view.controls.preference_io = Some(PreferenceIo::with_load(
            move |edit| Config::save_preference_path(edit, &write).unwrap(),
            move || {
                let mut loaded = skill_load()?;
                loaded.config =
                    Config::parse_under_defaults(&std::fs::read_to_string(&read).unwrap())?;
                Ok(loaded)
            },
        ));
    });
    dir
}

/// The Sidebar page with the gallery closed and every control live, over a
/// config file the test owns.
fn sidebar(
    cx: &mut TestAppContext,
) -> (
    Entity<SettingsWindow>,
    &mut VisualTestContext,
    tempfile::TempDir,
) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let config = private_config(&view, cx);
    cx.simulate_resize(size(px(960.), px(2200.)));
    cx.update(|window, _| window.activate_window());
    view.update(cx, |view, cx| {
        view.section = Section::Sidebar;
        cx.notify();
    });
    draw(cx);
    (view, cx, config)
}

/// Clicks the row's control, which opens the gallery on the scene in force.
fn open(cx: &mut VisualTestContext) {
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap().center();
    cx.simulate_click(control, Default::default());
    cx.run_until_parked();
    draw(cx);
}

/// Where `style` sits in the list of tiles, which is the row its keys reach.
fn place(style: Ambient) -> usize {
    Ambient::ALL
        .iter()
        .position(|candidate| *candidate == style)
        .unwrap()
}

/// The tile the gallery's keys are on, as the window holds it.
fn selected(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |view, _| {
        assert!(view.controls.ambient.is_open(), "the gallery is open");
        let open = view.controls.ambient.picker.as_ref().unwrap();
        open.selected()
    })
}

/// The text the field holds, which filters the gallery.
fn query(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.controls.ambient.search.read(cx).text().to_owned()
    })
}

/// The tile sits inside the box the gallery scrolls.
fn in_view(cx: &mut VisualTestContext, tile: &'static str) -> bool {
    let gallery = cx.debug_bounds("settings-ambient-gallery").unwrap();
    let tile = cx.debug_bounds(tile).unwrap();
    tile.top() >= gallery.top() && tile.bottom() <= gallery.bottom() + px(1.)
}

/// The row's control draws the scene in force in the composed panel's own
/// portrait proportions beside its name, every tile draws its own preview above
/// the name it is picked by, and the scene in force carries the check.
#[gpui::test]
fn the_control_and_every_tile_show_their_scene(cx: &mut TestAppContext) {
    let (_view, cx, _config) = sidebar(cx);
    let thumb = cx
        .debug_bounds("sidebar-ambient-thumb")
        .unwrap_or_else(|| panic!("the row draws the scene in force"));
    let aspect = f32::from(thumb.size.width) / f32::from(thumb.size.height);
    assert!(
        (aspect - spaceport_sidebar::ambient::PREVIEW_ASPECT).abs() < 0.01,
        "the row's thumbnail is the sidebar panel's tall figure: {thumb:?}"
    );
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap();
    assert!(
        thumb.left() >= control.left() && thumb.right() < control.right(),
        "the thumbnail sits inside the control"
    );
    open(cx);
    for style in [Ambient::Off, Ambient::Strata, Ambient::Cleavage] {
        let thumb = cx
            .debug_bounds(Box::leak(
                format!("settings-ambient-tile-{}-thumb", style.as_str()).into_boxed_str(),
            ))
            .unwrap_or_else(|| panic!("{style:?} draws no preview"));
        let aspect = f32::from(thumb.size.width) / f32::from(thumb.size.height);
        assert!(
            (aspect - spaceport_sidebar::ambient::PREVIEW_ASPECT).abs() < 0.01,
            "{style:?} draws its preview off the sidebar panel's aspect: {thumb:?}"
        );
    }
    // The window opens on Off, so Off's tile is the one carrying the check.
    let check = cx
        .debug_bounds("settings-ambient-check")
        .unwrap_or_else(|| panic!("the scene in force carries the check"));
    let off = cx.debug_bounds("settings-ambient-tile-off").unwrap();
    assert!(
        check.right() <= off.right() && check.top() >= off.top(),
        "the check sits on the tile of the scene in force"
    );
}

#[gpui::test]
fn the_control_opens_the_gallery_and_a_tile_picks_its_style(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    assert!(
        cx.debug_bounds("settings-ambient-picker").is_none(),
        "the gallery opens closed"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Off
    );
    open(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_some());
    assert!(
        cx.debug_bounds("settings-ambient-tile-vigil").is_some(),
        "every style is a tile"
    );
    view.read_with(cx, |view, _| assert!(view.controls.ambient.is_open()));
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .controls
                .ambient
                .search
                .read(cx)
                .focus
                .is_focused(window),
            "the gallery's field holds the keyboard"
        );
    });
    // The field narrows the gallery to the styles its query matches.
    view.update(cx, |view, cx| {
        view.controls
            .ambient
            .search
            .update(cx, |input, cx| input.set_text_at("vigil", 5, cx));
    });
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_some());
    assert!(cx.debug_bounds("settings-ambient-tile-strata").is_none());
    // A tile sets the scene it names and closes the gallery.
    let tile = cx
        .debug_bounds("settings-ambient-tile-vigil")
        .unwrap()
        .center();
    cx.simulate_click(tile, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Vigil
    );
}

/// A gallery opened again after a query drops that query and comes back on the
/// scene in force, scrolled to it, rather than on the first tile.
#[gpui::test]
fn a_reopened_gallery_opens_on_the_scene_in_force_and_in_view(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    open(cx);
    view.update(cx, |view, cx| {
        view.controls
            .ambient
            .search
            .update(cx, |input, cx| input.set_text_at("vigil", 5, cx));
    });
    draw(cx);
    let tile = cx
        .debug_bounds("settings-ambient-tile-vigil")
        .unwrap()
        .center();
    cx.simulate_click(tile, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert_eq!(query(&view, cx), "vigil", "the pick leaves the query typed");
    // The query goes when the gallery opens, and the keys land on the scene a
    // pick just set: the clear's refilter must not put them back on the first.
    open(cx);
    assert_eq!(query(&view, cx), "", "the gallery opens on every style");
    assert_eq!(
        selected(&view, cx),
        place(Ambient::Vigil),
        "the keys open on the scene in force"
    );
    assert!(
        in_view(cx, "settings-ambient-tile-vigil"),
        "the tile the keys are on is scrolled into view"
    );
}

/// The arrows and Home/End move the gallery's tiles even though the field they
/// are pressed in takes them as caret moves, and typing still filters it.
#[gpui::test]
fn the_gallery_takes_the_arrows_and_home_end_from_the_field(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    open(cx);
    // Typing reaches the field, which filters the gallery.
    cx.simulate_input("strata");
    draw(cx);
    assert_eq!(query(&view, cx), "strata");
    assert!(cx.debug_bounds("settings-ambient-tile-strata").is_some());
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_none());
    // The arrows step the tiles rather than moving the field's caret.
    cx.simulate_keystrokes("right");
    draw(cx);
    assert_eq!(selected(&view, cx), 0, "one match wraps onto itself");
    view.update(cx, |view, cx| {
        view.controls
            .ambient
            .search
            .update(cx, |input, cx| input.set_text_at("", 0, cx));
    });
    draw(cx);
    cx.simulate_keystrokes("right");
    draw(cx);
    assert_eq!(selected(&view, cx), 1, "Right steps one tile");
    cx.simulate_keystrokes("left");
    draw(cx);
    assert_eq!(selected(&view, cx), 0);
    cx.simulate_keystrokes("down");
    draw(cx);
    let row = ambient::columns(960.);
    assert_eq!(selected(&view, cx), row, "Down steps by the columns drawn");
    cx.simulate_keystrokes("home");
    draw(cx);
    assert_eq!(selected(&view, cx), 0);
    cx.simulate_keystrokes("end");
    draw(cx);
    assert_eq!(selected(&view, cx), Ambient::ALL.len() - 1);
    // Enter takes the tile the keys reached.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::ALL[Ambient::ALL.len() - 1]
    );
}

/// A client-decorated window — GNOME's Wayland session, or X11 without a
/// window manager frame — draws its own shadow band and border around the page,
/// so the box the gallery is laid out in is the viewport less that chrome. The
/// grid and the keys both read the box, or every full row wraps a tile short of
/// the row the arrows step.
#[gpui::test]
fn a_client_decorated_window_draws_the_rows_its_keys_step(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    let handle = cx.update(|window, _| window.window_handle());
    let floating = Decorations::Client {
        tiling: Tiling {
            top: false,
            left: false,
            right: false,
            bottom: false,
        },
    };
    cx.simulate_window_decorations_change(handle, floating);
    draw(cx);
    open(cx);
    let (page, _) = cx.update(|window, _| crate::settings_window::page_size(window));
    assert_eq!(
        page,
        960. - 22.,
        "the page is the viewport less the band and border it draws"
    );
    let columns = ambient::columns(page);
    assert_eq!(columns, 4, "the page holds four larger tiles");
    // The ten Alien Instruments are a group of their own: four a row, then
    // four again and the rest.
    let alien: Vec<Ambient> = Ambient::ALL
        .iter()
        .copied()
        .filter(|style| ambient::section(*style) == ambient::Section::Alien)
        .collect();
    let tops: Vec<Pixels> = alien
        .iter()
        .map(|style| {
            cx.debug_bounds(Box::leak(
                format!("settings-ambient-tile-{}", style.as_str()).into_boxed_str(),
            ))
            .unwrap_or_else(|| panic!("{style:?} is a tile"))
            .top()
        })
        .collect();
    assert_eq!(
        tops.iter().filter(|top| **top == tops[0]).count(),
        columns,
        "the first row draws the columns the keys step: {tops:?}"
    );
    // The keys step by the columns the grid drew, from the same box.
    cx.simulate_keystrokes("home");
    draw(cx);
    cx.simulate_keystrokes("down");
    draw(cx);
    assert_eq!(
        selected(&view, cx),
        columns,
        "Down steps one drawn row of tiles"
    );
}

/// Escape closes the gallery without setting a scene.
#[gpui::test]
fn escape_closes_without_picking(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    open(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Off
    );
}

/// The tile the keys are on is only announced while the gallery holds the
/// keyboard, so the first key that steps the cursor hands it over from the
/// field; a key the gallery does not take — a character — hands it back, so a
/// reader can go on filtering the gallery it stepped.
#[gpui::test]
fn the_keys_hand_the_gallery_the_keyboard_and_typing_hands_it_back(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    open(cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(
            view.controls
                .ambient
                .search
                .read(cx)
                .focus
                .is_focused(window),
            "the field takes the query the gallery opens on"
        );
        assert!(
            !view.controls.ambient.gallery.is_focused(window),
            "the gallery opens without the keyboard"
        );
    });
    cx.simulate_keystrokes("down");
    draw(cx);
    cx.update(|window, cx| {
        assert!(
            view.read(cx).controls.ambient.gallery.is_focused(window),
            "the gallery holds the keyboard the cursor lives in"
        );
    });
    assert_eq!(
        selected(&view, cx),
        ambient::columns(960.),
        "the key stepped the cursor and handed the gallery the keyboard with it"
    );
    // A key the gallery has nothing for is the field's, which takes the
    // keyboard back and filters the gallery with it.
    cx.simulate_input("vigil");
    draw(cx);
    assert_eq!(
        query(&view, cx),
        "vigil",
        "every key of the query reached the field"
    );
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_some());
    assert!(
        cx.debug_bounds("settings-ambient-tile-strata").is_none(),
        "the query narrowed the gallery again"
    );
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .controls
                .ambient
                .search
                .read(cx)
                .focus
                .is_focused(window),
            "the field holds the keyboard it is typed into again"
        );
    });
}

/// The gallery holds the keyboard for the cursor it announces, and the keys it
/// has nothing for belong to the field — the character that types, and an edit
/// like Backspace. Each of those was dispatched along the gallery's path, where
/// the field is not, so each is handed back and applied to the field once
/// rather than lost with the gallery that has nothing to do with it.
#[gpui::test]
fn a_key_the_gallery_does_not_answer_is_applied_to_the_field(cx: &mut TestAppContext) {
    let (view, cx, _config) = sidebar(cx);
    open(cx);
    // The keys step into the gallery, which now holds the keyboard.
    cx.simulate_keystrokes("down");
    draw(cx);
    cx.update(|window, cx| {
        assert!(
            view.read(cx).controls.ambient.gallery.is_focused(window),
            "the gallery holds the keyboard the cursor is announced in"
        );
    });
    // The character was dispatched to the gallery, which only steps: the field
    // inserts it as the keyboard comes back to it.
    cx.simulate_keystrokes("v");
    draw(cx);
    assert_eq!(
        query(&view, cx),
        "v",
        "the field inserted the character the gallery handed back"
    );
    // A query typed in the field filters the gallery, as it always did.
    cx.simulate_input("igil");
    draw(cx);
    assert_eq!(query(&view, cx), "vigil", "the field took the whole query");
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_some());
    assert!(cx.debug_bounds("settings-ambient-tile-strata").is_none());
    // Stepping again takes the keyboard back, and Backspace — an edit, not a
    // character — is applied to the field the same way.
    cx.simulate_keystrokes("down");
    draw(cx);
    cx.update(|window, cx| {
        assert!(
            view.read(cx).controls.ambient.gallery.is_focused(window),
            "the stepped gallery holds the keyboard again"
        );
    });
    cx.simulate_keystrokes("backspace");
    draw(cx);
    assert_eq!(
        query(&view, cx),
        "vigi",
        "the field made the edit the gallery handed back"
    );
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .controls
                .ambient
                .search
                .read(cx)
                .focus
                .is_focused(window),
            "the field holds the keyboard it edits with"
        );
    });
    assert!(
        cx.debug_bounds("settings-ambient-tile-vigil").is_some(),
        "the edited query still lists the style it names"
    );
}

/// A study's colour disc in the Settings gallery commits only
/// `ambient_colour_studies`: the gallery stays open, the style stays as it was,
/// and the written file holds the list key and no other new one.
#[gpui::test]
fn a_disc_commits_only_the_study_list_in_the_settings_gallery(cx: &mut TestAppContext) {
    let (view, cx, config) = sidebar(cx);
    open(cx);
    cx.simulate_input("strata");
    draw(cx);
    let disc = cx
        .debug_bounds("settings-ambient-tile-strata-colours")
        .unwrap_or_else(|| panic!("Strata's tile carries a colour disc"));
    cx.simulate_click(disc.center(), Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.controls.ambient.is_open()),
        "the gallery stays open while its discs are pressed"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Off,
        "a disc does not change the style"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .config
            .sidebar_style
            .ambient_colour_studies
            .clone()),
        [Ambient::Strata]
    );
    let text = std::fs::read_to_string(config.path().join("config.local.toml")).unwrap();
    assert!(
        text.contains("ambient_colour_studies = [\"strata\"]"),
        "the disc wrote the list key: {text}"
    );
    assert!(
        !text.contains("ambient_colours") && !text.contains("activity_bar"),
        "the commit wrote no other sidebar key: {text}"
    );
}

/// Space on the tile the keys are on presses the study's disc in the Settings
/// gallery: the study joins the list and the draft commits only that key, as
/// the disc's own click does — and only once the gallery holds the keyboard,
/// which one cursor key takes. A tile with no study leaves Space for the
/// field, which types it.
#[gpui::test]
fn space_toggles_the_cursor_study_in_the_settings_gallery(cx: &mut TestAppContext) {
    let (view, cx, config) = sidebar(cx);
    open(cx);
    cx.simulate_input("strata");
    draw(cx);
    // One cursor key takes the keyboard from the field; with a single match
    // it steps onto the match itself.
    cx.simulate_keystrokes("right");
    draw(cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.controls.ambient.is_open()),
        "the gallery stays open while its discs are pressed"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Off,
        "a press does not change the style"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .config
            .sidebar_style
            .ambient_colour_studies
            .clone()),
        [Ambient::Strata]
    );
    let text = std::fs::read_to_string(config.path().join("config.local.toml")).unwrap();
    assert!(
        text.contains("ambient_colour_studies = [\"strata\"]"),
        "the key committed the list key: {text}"
    );
    assert!(
        !text.contains("ambient_colours") && !text.contains("activity_bar"),
        "the commit wrote no other sidebar key: {text}"
    );

    // Off has no study, so Space there is the field's: it types the character
    // and the list stays as the disc left it.
    view.update(cx, |view, cx| {
        view.controls
            .ambient
            .search
            .update(cx, |input, cx| input.set_text_at("", 0, cx));
    });
    draw(cx);
    cx.simulate_input("off");
    draw(cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(
        view.read_with(cx, |view, _| view
            .config
            .sidebar_style
            .ambient_colour_studies
            .clone()),
        [Ambient::Strata],
        "a tile with no study takes no toggle"
    );
    assert_eq!(
        view.update(cx, |view, window| view
            .controls
            .ambient
            .search
            .read(window)
            .text()
            .to_owned()),
        "off ",
        "the field typed the space its query asked for"
    );
}
