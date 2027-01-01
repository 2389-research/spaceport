// ABOUTME: The Session identity page tests' shared harness: the writer store, the fixture windows and the draw helpers.
//! The harness every Session identity page test builds on: a writer store with
//! a switch that refuses the next write, a Settings window and its source
//! window drawing one focused agent pane, and the reset and report helpers.
use super::*;

/// The store the Session identity page writes through in a test, with a switch
/// that refuses the next write.
pub(crate) struct Store {
    pub(crate) disk: Arc<Mutex<SessionIdentity>>,
    pub(crate) fail: Arc<AtomicBool>,
    pub(crate) writes: Arc<Mutex<Vec<(SessionIdentity, SessionIdentity)>>>,
}

impl Store {
    pub(crate) fn new() -> Self {
        Self {
            disk: Arc::new(Mutex::new(SessionIdentity::default())),
            fail: Arc::new(AtomicBool::new(false)),
            writes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub(crate) fn io(&self) -> SessionIdentityIo {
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
pub(crate) fn settings(
    cx: &mut TestAppContext,
    io: SessionIdentityIo,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    settings_over(cx, io, None)
}

/// A Settings window over a source window `focused` prepares, on the Session
/// identity page.
pub(crate) fn settings_over(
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

pub(crate) fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// Hands one of the page's reports to the window, as its controls do.
pub(crate) fn report(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext, report: Report) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.answer_session_identity(report, window, cx)
        })
    });
}

/// A source window with one focused agent pane and its presented frame.
pub(crate) fn source_with_focused_pane(cx: &mut TestAppContext) -> WindowHandle<SpaceportWindow> {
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
pub(crate) fn surface(snapshot: &ClientShellSnapshot, cols: u16, rows: u16) -> PaneSurfaceFrame {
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

/// The source window's `WeakEntity`, for a fixture closure that runs after the
/// test's source window is created.
pub(crate) fn cx_update_weak(
    cx: &mut TestAppContext,
    source: &WindowHandle<SpaceportWindow>,
) -> WeakEntity<SpaceportWindow> {
    cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap())
}
