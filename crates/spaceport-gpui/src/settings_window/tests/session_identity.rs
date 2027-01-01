// ABOUTME: Exercises the Session identity page's live preview, tint hex entry and write path.
// ABOUTME: Drives confirm, refusal and retry through the window's writer seam.
//! Session identity in the Settings window: the focused pane's badge painted at
//! both sizes from the draft values without touching the source window, a typed
//! custom tint that previews without writing, and the confirm/retry write path
//! reloading the file's values.
use super::*;
use gpui::WindowHandle;
use spaceport_client::protocol::{
    ClientShellSnapshot, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use spaceport_settings::session_identity_draft::SessionIdentityChange;
use spaceport_settings::{Motion, SessionIdentity, StartingSize, Tint, Treatment};
use spaceport_settings_window::pages::session_identity::Report;
use std::sync::atomic::{AtomicBool, Ordering};

mod afterimage;
mod breakwater;
mod broadside;
mod cassette;
mod confetti;
mod contactsheet;
mod exlibris;
mod flyback;
mod gridline;
mod herbarium;
mod interchange;
mod international;
mod patchbay;
mod phaseportrait;
mod primary;
mod rosewindow;
mod truss;
mod waterfall;

/// The store the Session identity page writes through in a test, with a switch
/// that refuses the next write.
struct Store {
    disk: Arc<Mutex<SessionIdentity>>,
    fail: Arc<AtomicBool>,
    writes: Arc<Mutex<Vec<(SessionIdentity, SessionIdentity)>>>,
}

impl Store {
    fn new() -> Self {
        Self {
            disk: Arc::new(Mutex::new(SessionIdentity::default())),
            fail: Arc::new(AtomicBool::new(false)),
            writes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn io(&self) -> SessionIdentityIo {
        let disk = self.disk.clone();
        let fail = self.fail.clone();
        let writes = self.writes.clone();
        let stored = self.disk.clone();
        SessionIdentityIo {
            write: Arc::new(move |committed, wanted| {
                writes.lock().unwrap().push((committed, wanted));
                if fail.load(Ordering::SeqCst) {
                    return Err(crate::Error::MissingHome);
                }
                *disk.lock().unwrap() = wanted;
                Ok(())
            }),
            load: Arc::new(move || {
                let mut loaded = fixture();
                loaded.config.session_identity = *stored.lock().unwrap();
                Ok(loaded)
            }),
        }
    }
}

/// A Settings window over the plain fixture source, with its writer seam set.
fn settings(
    cx: &mut TestAppContext,
    io: SessionIdentityIo,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    settings_over(cx, io, None)
}

/// A Settings window over a source window `focused` prepares, on the Session
/// identity page.
fn settings_over(
    cx: &mut TestAppContext,
    io: SessionIdentityIo,
    source: Option<WindowHandle<SpaceportWindow>>,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    let source =
        source.unwrap_or_else(|| cx.add_window(crate::sidebar::layout_tests::fixture_window));
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    })
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// Hands one of the page's reports to the window, as its controls do.
fn report(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext, report: Report) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.answer_session_identity(report, window, cx)
        })
    });
}

/// A source change while the Session identity page is open repaints the page:
/// the focused pane going away turns the preview back into its samples.
#[gpui::test]
fn a_source_change_repaints_the_open_session_identity_page(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (_view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    assert!(
        cx.debug_bounds("identity-preview-expanded").is_some(),
        "the focused pane painted the preview"
    );
    cx.update(|_, cx| {
        source
            .update(cx, |source, _, cx| {
                let snapshot = Arc::make_mut(source.live.snapshot.as_mut().unwrap());
                snapshot.focused_pane_id = None;
                cx.notify();
            })
            .unwrap();
    });
    cx.run_until_parked();
    draw(cx);
    assert!(
        cx.debug_bounds("identity-preview-sample").is_some(),
        "the page kept a stale preview after the source changed"
    );
    assert!(cx.debug_bounds("identity-preview-expanded").is_none());
}

/// A source window with one focused agent pane and its presented frame.
fn source_with_focused_pane(cx: &mut TestAppContext) -> WindowHandle<SpaceportWindow> {
    cx.add_window(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        let mut shown = crate::sidebar::layout_tests::snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, 100, 30)));
        view
    })
}

/// The frame the focused pane fills, 100 × 30 cells.
fn surface(snapshot: &ClientShellSnapshot, cols: u16, rows: u16) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width: cols,
            height: rows,
            cells: Vec::new(),
            cursor: None,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        },
        panes: vec![PaneSurfacePane {
            pane_id: "p0".into(),
            content_revision: 1,
            rect,
            inner_rect: rect,
            scrollbar_rect: None,
            scroll: None,
            focused: true,
            mouse_reporting: false,
            sgr_pixel_mouse: false,
            alternate_screen_active: false,
            pixel_width: 0,
            pixel_height: 0,
        }],
        splits: Vec::new(),
        popup: None,
        graphics: Default::default(),
    }
}

/// A focused pane paints the live badge at both sizes, and the draft values
/// repaint it without enabling the feature, allocating in the source window or
/// writing anything.
#[gpui::test]
fn a_focused_pane_paints_the_preview_at_both_sizes(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    let expanded = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("the expanded badge is painted"));
    assert_eq!(expanded.size.width, px(283.));
    assert_eq!(expanded.size.height, px(78.));
    let tab = cx
        .debug_bounds("identity-preview-tab")
        .unwrap_or_else(|| panic!("the folded tab is painted"));
    assert_eq!(tab.size.height, px(32.));
    assert!(
        cx.debug_bounds("identity-mark").is_some(),
        "the painter drew the mark"
    );
    assert!(
        cx.debug_bounds("identity-preview-sample").is_none(),
        "a painted preview needs no sample"
    );

    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0x00_8353))),
    );
    draw(cx);
    assert!(cx.debug_bounds("identity-preview-expanded").is_some());
    let _ = source.read_with(cx, |source, _| {
        assert!(
            !source.config.session_identity.enabled,
            "previewing does not turn the feature on"
        );
        assert_eq!(
            source.identity_slots_held(),
            (0, 0),
            "previewing allocates nothing in the source window"
        );
    });
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "nothing was written"
    );
    assert!(view.read_with(cx, |view, _| view.session_identity.previewing()));
    assert!(view.read_with(cx, |view, _| view.session_identity_asked.is_none()));
}

/// With no focused pane that can hold a badge the page keeps its samples.
#[gpui::test]
fn no_focused_pane_keeps_the_labelled_sample(cx: &mut TestAppContext) {
    let store = Store::new();
    let (_view, cx) = settings(cx, store.io());
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    assert!(cx.debug_bounds("identity-preview-sample").is_some());
    assert!(cx.debug_bounds("identity-preview-expanded").is_none());
}

/// A valid typed tint previews the draft and writes nothing; text that is not
/// a colour keeps the draft and the marked field, and Escape drops it.
#[gpui::test]
fn the_tint_hex_field_previews_without_writing(cx: &mut TestAppContext) {
    let store = Store::new();
    let (view, cx) = settings(cx, store.io());
    cx.simulate_resize(size(px(960.), px(1400.)));
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0x45_44EE))),
    );
    cx.update(|window, cx| view.update(cx, |view, cx| view.begin_tint_edit(window, cx)));
    let input = view.read_with(cx, |view, _| view.tint_edit.as_ref().unwrap().input.clone());
    assert_eq!(
        cx.update(|_, cx| input.read(cx).text().to_owned()),
        "4544ee"
    );
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_text_selected("#00FF00", cx)));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.tint_edit.is_none());
        assert_eq!(view.session_identity.shown().tint, Tint::Custom(0x00_FF00));
    });
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );

    cx.update(|window, cx| view.update(cx, |view, cx| view.begin_tint_edit(window, cx)));
    let input = view.read_with(cx, |view, _| view.tint_edit.as_ref().unwrap().input.clone());
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_text_selected("nope", cx)));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(
            view.tint_edit.as_ref().unwrap().invalid,
            "the field is marked"
        );
        assert_eq!(
            view.session_identity.shown().tint,
            Tint::Custom(0x00_FF00),
            "an invalid value leaves the draft alone"
        );
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(view.read_with(cx, |view, _| view.tint_edit.is_none()));
    assert!(store.writes.lock().unwrap().is_empty());
}

/// Confirm writes the changed values once and the reload adopts them.
#[gpui::test]
fn confirm_writes_and_reloads_the_session_identity_draft(cx: &mut TestAppContext) {
    let store = Store::new();
    let (view, cx) = settings(cx, store.io());
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Motion(Motion::Still)),
    );
    let wanted = view.read_with(cx, |view, _| view.session_identity.shown());
    assert_eq!(
        wanted,
        SessionIdentity {
            motion: Motion::Still,
            starting_size: StartingSize::Tab,
            ..SessionIdentity::default()
        }
    );
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );
    report(&view, cx, Report::Confirm);
    cx.run_until_parked();
    assert_eq!(
        store.writes.lock().unwrap().as_slice(),
        &[(SessionIdentity::default(), wanted)]
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.session_identity, wanted);
        assert_eq!(view.session_identity.committed(), wanted);
        assert_eq!(view.session_identity.shown(), wanted);
        assert!(!view.session_identity.previewing());
        assert!(view.session_identity_asked.is_none());
        assert!(!view.session_identity_pending());
    });
}

/// A refused write shows the file's values again, keeps the asked values and
/// offers the retry.
#[gpui::test]
fn a_refused_write_keeps_the_asked_values_and_offers_retry(cx: &mut TestAppContext) {
    let store = Store::new();
    store.fail.store(true, Ordering::SeqCst);
    let (view, cx) = settings(cx, store.io());
    cx.simulate_resize(size(px(960.), px(1400.)));
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0x00_8353))),
    );
    let wanted = view.read_with(cx, |view, _| view.session_identity.shown());
    report(&view, cx, Report::Confirm);
    cx.run_until_parked();
    assert_eq!(
        store.writes.lock().unwrap().as_slice(),
        &[(SessionIdentity::default(), wanted)]
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.session_identity.shown(),
            SessionIdentity::default(),
            "the file's values are back"
        );
        assert_eq!(
            view.session_identity_asked,
            Some(wanted),
            "the asked values wait for the retry"
        );
        assert!(view.session_identity_pending());
    });
    draw(cx);
    assert!(cx.debug_bounds("identity-retry").is_some());
    assert!(cx.debug_bounds("identity-confirm").is_none());
}

/// Retry asks for the refused values again and lands them.
#[gpui::test]
fn retry_resubmits_the_refused_values(cx: &mut TestAppContext) {
    let store = Store::new();
    store.fail.store(true, Ordering::SeqCst);
    let (view, cx) = settings(cx, store.io());
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Tint(Tint::Custom(0x00_8353))),
    );
    let wanted = view.read_with(cx, |view, _| view.session_identity.shown());
    report(&view, cx, Report::Confirm);
    cx.run_until_parked();
    store.fail.store(false, Ordering::SeqCst);
    report(&view, cx, Report::Retry);
    cx.run_until_parked();
    assert_eq!(
        store.writes.lock().unwrap().as_slice(),
        &[
            (SessionIdentity::default(), wanted),
            (SessionIdentity::default(), wanted)
        ]
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.session_identity, wanted);
        assert_eq!(view.session_identity.shown(), wanted);
        assert!(view.session_identity_asked.is_none());
        assert!(!view.session_identity_pending());
    });
}

/// A write that lands and then reloads another writer's values is still a
/// landed write: no retry is offered, and the page draws what the file holds.
#[gpui::test]
fn a_landed_write_draws_the_reloaded_file_when_another_writer_changed_it(cx: &mut TestAppContext) {
    let theirs = SessionIdentity {
        motion: Motion::Still,
        ..SessionIdentity::default()
    };
    let io = SessionIdentityIo {
        write: Arc::new(|_, _| Ok(())),
        load: Arc::new(move || {
            let mut loaded = fixture();
            loaded.config.session_identity = theirs;
            Ok(loaded)
        }),
    };
    let (view, cx) = settings(cx, io);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    report(&view, cx, Report::Confirm);
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(
            view.session_identity_asked.is_none(),
            "a landed write offers no retry"
        );
        assert_eq!(
            view.session_identity.shown(),
            theirs,
            "the page draws the file the reload read"
        );
        assert!(!view.session_identity_pending());
    });
}

/// A write that lands and then fails to reload does not flush itself again:
/// the write is settled and the window says the reload failed instead.
#[gpui::test]
fn a_landed_write_with_a_failed_reload_does_not_resubmit(cx: &mut TestAppContext) {
    let writes = Arc::new(Mutex::new(0usize));
    let counted = writes.clone();
    let io = SessionIdentityIo {
        write: Arc::new(move |_, _| {
            *counted.lock().unwrap() += 1;
            Ok(())
        }),
        load: Arc::new(|| Err(crate::Error::MissingHome)),
    };
    let (view, cx) = settings(cx, io);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    report(&view, cx, Report::Confirm);
    cx.run_until_parked();
    assert_eq!(
        *writes.lock().unwrap(),
        1,
        "a failed reload resubmitted the landed write"
    );
    view.read_with(cx, |view, _| {
        assert!(
            view.session_identity_asked.is_none(),
            "a landed write offers no retry"
        );
        assert!(!view.session_identity_pending());
    });
}

/// A focused search box keeps Enter and Escape for its results while a stale
/// tint field waits open behind it.
#[gpui::test]
fn a_focused_search_box_keeps_enter_over_a_stale_tint_field(cx: &mut TestAppContext) {
    let store = Store::new();
    let (view, cx) = settings(cx, store.io());
    cx.simulate_resize(size(px(960.), px(1400.)));
    report(&view, cx, Report::TypeTint);
    let tint = view.read_with(cx, |view, _| view.tint_edit.as_ref().unwrap().input.clone());
    cx.update(|_, cx| tint.update(cx, |input, cx| input.set_text_selected("nope", cx)));
    // Blurring the invalid field leaves it open; search takes the keyboard.
    let search = view.read_with(cx, |view, _| view.nav_search.clone());
    let focus = search.read_with(cx, |input, _| input.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.tint_edit.is_some(), "the invalid field stayed open")
    });
    view.update(cx, |view, cx| view.set_search_query("tabs", cx));
    draw(cx);
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| {
        assert!(view.search_results.is_none(), "escape cleared the search");
        assert!(
            view.tint_edit.is_some(),
            "escape closed the unfocused field"
        )
    });
    view.update(cx, |view, cx| view.set_search_query("tabs", cx));
    let focus = search.read_with(cx, |input, _| input.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert_ne!(
            view.section,
            Section::SessionIdentity,
            "enter did not open the result"
        );
        assert!(view.search_results.is_none());
    });
}

/// The footer's Save now confirms a waiting Session identity draft through the
/// same write path.
#[gpui::test]
fn save_now_confirms_a_waiting_session_identity_draft(cx: &mut TestAppContext) {
    let store = Store::new();
    let (view, cx) = settings(cx, store.io());
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::StartingSize(StartingSize::Tab)),
    );
    let wanted = view.read_with(cx, |view, _| view.session_identity.shown());
    view.update(cx, |view, cx| view.save_pending_drafts(cx));
    cx.run_until_parked();
    assert_eq!(
        store.writes.lock().unwrap().as_slice(),
        &[(SessionIdentity::default(), wanted)]
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.session_identity, wanted);
        assert_eq!(view.session_identity.shown(), wanted);
        assert!(!view.session_identity_pending());
    });
}

/// The footer names the session identity draft while it waits to be written.
#[gpui::test]
fn the_footer_names_the_session_identity_draft(cx: &mut TestAppContext) {
    let store = Store::new();
    let (view, cx) = settings(cx, store.io());
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Show(true)),
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.footer_text(),
            "Unsaved: \u{2068}session identity\u{2069} \u{2014} Save now keeps them; closing keeps theme, layout and sidebar, not session identity"
        );
    });
}

/// Stepping the treatment to 03 previews Orrery's 381 × 118 dark sky at the
/// expanded size and its 28 px orb in the folded tab, without writing the file
/// or changing the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_orrery(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(Treatment::new(3).unwrap())),
    );
    draw(cx);
    let orrery = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Orrery's sky is painted"));
    assert_eq!(orrery.size.width, px(381.));
    assert_eq!(orrery.size.height, px(118.));
    assert!(
        cx.debug_bounds("identity-orb").is_some(),
        "the preview draws the globe"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Orrery draws no stub"
    );
    let tab = cx
        .debug_bounds("identity-preview-tab")
        .unwrap_or_else(|| panic!("the folded tab is painted"));
    assert_eq!(tab.size.height, px(32.));
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );
    assert_eq!(
        source
            .read_with(cx, |source, _| source.config.session_identity.treatment)
            .unwrap_or_else(|_| panic!("the source window is alive")),
        Treatment::CALLSIGN,
        "the source window keeps its saved treatment"
    );
}

/// Stepping the treatment to 05 previews Silk's 405 × 118 frosted plate with
/// its ribbon and its 22 px folded tab, without writing the file or changing
/// the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_silk(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(Treatment::new(5).unwrap())),
    );
    draw(cx);
    let silk = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Silk's plate is painted"));
    assert_eq!(silk.size.width, px(405.));
    assert_eq!(silk.size.height, px(118.));
    assert!(
        cx.debug_bounds("identity-silk").is_some(),
        "the preview draws the ribbon"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Silk draws no stub"
    );
    let tab = cx
        .debug_bounds("identity-preview-tab")
        .unwrap_or_else(|| panic!("the folded tab is painted"));
    assert_eq!(tab.size.height, px(32.));
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );
    assert_eq!(
        source
            .read_with(cx, |source, _| source.config.session_identity.treatment)
            .unwrap_or_else(|_| panic!("the source window is alive")),
        Treatment::CALLSIGN,
        "the source window keeps its saved treatment"
    );
}

/// Stepping the treatment to 07 previews Punchcard's 380 × 104 warm-stock card
/// with its holes, read head and host code at the expanded size, and its 26 px
/// hole patch in the folded tab, in both a dark and a light theme, without
/// writing the file or changing the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_punchcard_in_both_themes(cx: &mut TestAppContext) {
    let mut expanded = Vec::new();
    for name in ["Default", "Catppuccin Latte"] {
        let store = Store::new();
        let source = source_with_focused_pane(cx);
        let weak = cx_update_weak(cx, &source);
        let io = store.io();
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let (view, cx) = cx.add_window_view(move |window, cx| {
            let mut view = SettingsWindow::new(weak, cx);
            view.session_identity_io = Some(io);
            view.section = Section::SessionIdentity;
            view.theme = theme;
            window.focus(&view.focus, cx);
            view
        });
        cx.simulate_resize(size(px(960.), px(1400.)));
        draw(cx);
        report(
            &view,
            cx,
            Report::Preview(SessionIdentityChange::Treatment(
                Treatment::new(crate::identity::punchcard::TREATMENT).unwrap(),
            )),
        );
        draw(cx);
        let card = cx
            .debug_bounds("identity-preview-expanded")
            .unwrap_or_else(|| panic!("{name}: Punchcard's card is painted"));
        assert_eq!(card.size.width, px(380.), "{name}");
        assert_eq!(card.size.height, px(104.), "{name}");
        assert!(
            cx.debug_bounds("identity-punchcard-card").is_some(),
            "{name}: the preview draws the card's own outline"
        );
        assert!(
            cx.debug_bounds("identity-punchcard").is_some(),
            "{name}: the preview draws the hole matrix"
        );
        assert!(
            cx.debug_bounds("identity-reader").is_some(),
            "{name}: the preview draws the read head at phase zero"
        );
        assert!(
            cx.debug_bounds("identity-host-code").is_some(),
            "{name}: the preview draws the host code"
        );
        let tab = cx
            .debug_bounds("identity-preview-tab")
            .unwrap_or_else(|| panic!("{name}: the folded tab is painted"));
        assert!(tab.size.height >= px(32.), "{name}");
        assert!(
            tab.size.width >= px(148.) && tab.size.width <= px(240.),
            "{name}"
        );
        assert!(
            cx.debug_bounds("identity-mark").is_some(),
            "{name}: the folded tab draws its hole patch box"
        );
        expanded.push(card);
        assert!(
            store.writes.lock().unwrap().is_empty(),
            "a preview writes nothing"
        );
        assert_eq!(
            source
                .read_with(cx, |source, _| source.config.session_identity.treatment)
                .unwrap_or_else(|_| panic!("the source window is alive")),
            Treatment::CALLSIGN,
            "the source window keeps its saved treatment"
        );
    }
    assert_eq!(expanded[0], expanded[1], "both themes draw the same card");
}

/// Stepping the treatment to 09 previews Departures' 379 × 92 dark board with
/// its split-flap project cells, its arrow and six lamps at the expanded size,
/// and its 26 px departure box in the folded tab, in both a dark and a light
/// theme, without writing the file or changing the source window's own
/// treatment.
#[gpui::test]
fn stepping_the_treatment_previews_departures_in_both_themes(cx: &mut TestAppContext) {
    let mut expanded = Vec::new();
    for name in ["Default", "Catppuccin Latte"] {
        let store = Store::new();
        let source = source_with_focused_pane(cx);
        let weak = cx_update_weak(cx, &source);
        let io = store.io();
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let (view, cx) = cx.add_window_view(move |window, cx| {
            let mut view = SettingsWindow::new(weak, cx);
            view.session_identity_io = Some(io);
            view.section = Section::SessionIdentity;
            view.theme = theme;
            window.focus(&view.focus, cx);
            view
        });
        cx.simulate_resize(size(px(960.), px(1400.)));
        draw(cx);
        report(
            &view,
            cx,
            Report::Preview(SessionIdentityChange::Treatment(
                Treatment::new(crate::identity::departures::TREATMENT).unwrap(),
            )),
        );
        draw(cx);
        let board = cx
            .debug_bounds("identity-preview-expanded")
            .unwrap_or_else(|| panic!("{name}: Departures' board is painted"));
        assert_eq!(board.size.width, px(379.), "{name}");
        assert_eq!(board.size.height, px(92.), "{name}");
        assert!(
            cx.debug_bounds("identity-departures").is_some(),
            "{name}: the preview draws the arrow and its lamps"
        );
        assert!(
            cx.debug_bounds("identity-project").is_some(),
            "{name}: the preview draws the project in flap cells"
        );
        assert!(
            cx.debug_bounds("identity-flap").is_some(),
            "{name}: the preview draws a flap cell"
        );
        let tab = cx
            .debug_bounds("identity-preview-tab")
            .unwrap_or_else(|| panic!("{name}: the folded tab is painted"));
        assert!(tab.size.height >= px(32.), "{name}");
        assert!(
            tab.size.width >= px(148.) && tab.size.width <= px(240.),
            "{name}"
        );
        assert!(
            cx.debug_bounds("identity-mark").is_some(),
            "{name}: the folded tab draws its departure box"
        );
        assert!(
            cx.debug_bounds("identity-departures").is_some(),
            "{name}: the folded tab draws its arrow box"
        );
        expanded.push(board);
        assert!(
            store.writes.lock().unwrap().is_empty(),
            "a preview writes nothing"
        );
        assert_eq!(
            source
                .read_with(cx, |source, _| source.config.session_identity.treatment)
                .unwrap_or_else(|_| panic!("the source window is alive")),
            Treatment::CALLSIGN,
            "the source window keeps its saved treatment"
        );
    }
    assert_eq!(expanded[0], expanded[1], "both themes draw the same board");
}

/// The source window's `WeakEntity`, for a fixture closure that runs after the
/// test's source window is created.
fn cx_update_weak(
    cx: &mut TestAppContext,
    source: &WindowHandle<SpaceportWindow>,
) -> WeakEntity<SpaceportWindow> {
    cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap())
}

/// Stepping the treatment to 02 previews Waybill's 376 × 103 ticket at the
/// expanded size, and stepping back to 01 restores Callsign's 283 × 78 plate,
/// without writing the file or changing the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_waybill_and_returns_to_callsign(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    let callsign = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Callsign's preview is painted"));
    assert_eq!(callsign.size.width, px(283.));
    assert_eq!(callsign.size.height, px(78.));
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(Treatment::new(2).unwrap())),
    );
    draw(cx);
    let waybill = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Waybill's preview is painted"));
    assert_eq!(waybill.size.width, px(376.));
    assert_eq!(waybill.size.height, px(103.));
    assert!(
        cx.debug_bounds("identity-stub").is_some(),
        "the preview draws Waybill's stub"
    );
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(Treatment::CALLSIGN)),
    );
    draw(cx);
    let back = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Callsign's preview is painted again"));
    assert_eq!(back.size.width, px(283.));
    assert_eq!(back.size.height, px(78.));
    assert!(cx.debug_bounds("identity-stub").is_none());
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );
    assert_eq!(
        source
            .read_with(cx, |source, _| source.config.session_identity.treatment)
            .unwrap_or_else(|_| panic!("the source window is alive")),
        Treatment::CALLSIGN,
        "the source window keeps its saved treatment"
    );
}

/// Stepping the treatment to 04 previews Sprite's 368 × 103 stepped chassis
/// and its creature at the expanded size, without writing the file or changing
/// the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_sprite(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(
            Treatment::new(crate::identity::sprite::TREATMENT).unwrap(),
        )),
    );
    draw(cx);
    let sprite = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Sprite's preview is painted"));
    assert_eq!(sprite.size.width, px(368.));
    assert_eq!(sprite.size.height, px(103.));
    assert!(
        cx.debug_bounds("identity-sprite-chassis").is_some(),
        "the preview draws Sprite's stepped chassis"
    );
    assert!(
        cx.debug_bounds("identity-sprite").is_some(),
        "the preview draws Sprite's creature"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Sprite draws no Waybill stub"
    );
    assert!(
        store.writes.lock().unwrap().is_empty(),
        "a preview writes nothing"
    );
    assert_eq!(
        source
            .read_with(cx, |source, _| source.config.session_identity.treatment)
            .unwrap_or_else(|_| panic!("the source window is alive")),
        Treatment::CALLSIGN,
        "the source window keeps its saved treatment"
    );
}
