// ABOUTME: Captures the real footer app menu's rows in the native window.
// ABOUTME: Saves the never-connected menu, the connected release-notes row and the last row in a short window.
//! Opt-in native footer menu frames, reached only through `--sidebar-test`.
//!
//! The footer menu opens from the sidebar's own button and nowhere else: no
//! command, shortcut or CLI verb reaches it. So this fixture opens it the way
//! a person does — it reads the sidebar's `menu` label back from the painted
//! frames, clicks the button at that label's own centre, and lets the button's
//! handler set the anchor and open the menu on the real [`SpaceportWindow`]
//! this run owns — and then waits for the panel's enter animation before it
//! saves what the window paints.
//!
//! Nothing here connects to a daemon, starts an observer, SSH or shell, or
//! opens a terminal: every host, pane, title and time below is invented. The
//! connected frames install one synthetic snapshot carrying release notes into
//! the endpoint, and the never-connected frame draws the window before any
//! snapshot arrives. The harness that asks for the frames runs it in a
//! disposable sandbox, so this window reads only that sandbox.
//!
//! The capture is fail-closed like the Briefing frames: the run must name an
//! absolute directory, and a relative value saves nothing and fails.
use crate::{i18n::fl, menu::Page, sidebar::layout_tests::PaintedProbes, smoke::*, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use image::RgbaImage;
use spaceport_client::protocol::{ClientShellReleaseNotes, ClientShellSnapshot};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The never-connected frame: the three groups with nothing connected.
const FRAME_NEVER_CONNECTED: &str = "footer-menu-never-connected.png";

/// The connected frame: the same groups with a release-notes row.
const FRAME_CONNECTED_NOTES: &str = "footer-menu-connected-notes.png";

/// The short-window frame: the last row selected and scrolled into view.
const FRAME_LAST_ROW: &str = "footer-menu-last-row.png";

/// The window the first two frames draw at.
const WIDTH: f32 = 960.;
const HEIGHT: f32 = 820.;

/// The window the last-row frame draws at: shorter than the three groups, so
/// the keyboard has to bring the selected row into view.
const SHORT_HEIGHT: f32 = 320.;

/// How long the menu's enter animation (`spaceport_motion::ENTER`, 180 ms) is
/// given to finish before a frame is drawn. A panel still sliding in is drawn
/// at its partial opacity, so a frame taken during it shows the window behind
/// through the panel.
const APPEAR_SETTLE: Duration = Duration::from_millis(400);

/// Where the fixture puts the sidebar's workspace/agents split, so the footer
/// menu button sits near the bottom of the window (the sidebar's own clamp is
/// 0.1 to 0.9).
const SIDEBAR_SPLIT: f32 = 0.9;

/// The version the connected frame's synthetic release notes name.
const NOTES_VERSION: &str = "0.12.52";

/// Entry: draw the footer menu in this run's own window and save its frames.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    // The painted-label probes the click is aimed through.
    cx.set_global(PaintedProbes::default());
    cx.spawn(async move |cx| {
        conclude(
            "FOOTER MENU native",
            "the real footer menu: the never-connected groups, the connected release-notes row and the last row scrolled into view",
            shoot(handle, cx).await,
        );
    })
    .detach();
}

/// Saves each frame the run asked for, in the order the harness asserts.
async fn shoot(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    let root = capture_root()?;
    // The footer menu opens beside its button and is capped by the room on
    // that side of it. At the default split the button sits at mid-height and
    // the panel has room for about two thirds of its rows; dragging the
    // sidebar split down, as a person does when their workspace list is long,
    // puts the button near the bottom where the whole panel fits above it.
    with_root(handle, cx, |view, _window, cx| -> Result<()> {
        view.update(cx, |view, _cx| {
            view.sidebar_split = Some(SIDEBAR_SPLIT);
        });
        Ok(())
    })?;
    let frames = [
        (FRAME_NEVER_CONNECTED, never_connected(handle, cx).await?),
        (FRAME_CONNECTED_NOTES, connected_notes(handle, cx).await?),
        (FRAME_LAST_ROW, last_row(handle, cx).await?),
    ];
    for (name, pixels) in &frames {
        let (width, height) = (pixels.width(), pixels.height());
        if width == 0 || height == 0 {
            bail!("the footer menu frame {name} painted nothing");
        }
        if let Some(root) = root.as_deref() {
            save(cx, root.join(name), pixels, width, height).await?;
        }
    }
    Ok(())
}

/// The frame the window paints before any snapshot arrives: no daemon, no
/// release notes, the Connect row in place of Detach.
async fn never_connected(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<RgbaImage> {
    resized(handle, cx, WIDTH, HEIGHT).await?;
    with_root(handle, cx, |view, _window, cx| -> Result<()> {
        view.update(cx, |view, _cx| {
            view.live.snapshot = None;
            view.live.status = ConnectionStatus::Disconnected;
        });
        Ok(())
    })?;
    open_from_the_sidebar_button(handle, cx).await?;
    render(handle, cx)
}

/// The frame the window paints with a connected snapshot whose daemon has
/// release notes: the same groups, with the update/what's-new row at the end.
async fn connected_notes(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<RgbaImage> {
    resized(handle, cx, WIDTH, HEIGHT).await?;
    install_connected_snapshot(handle, cx)?;
    open_from_the_sidebar_button(handle, cx).await?;
    render(handle, cx)
}

/// The frame a short window paints after one keyboard move to the last row:
/// the selection the keyboard took is scrolled into view with its focus ring.
async fn last_row(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<RgbaImage> {
    resized(handle, cx, WIDTH, SHORT_HEIGHT).await?;
    install_connected_snapshot(handle, cx)?;
    open_from_the_sidebar_button(handle, cx).await?;
    // An up move from no selection wraps to the last row, which the keyboard
    // then scrolls into view inside the short panel.
    let event = KeyDownEvent {
        keystroke: spaceport_keymap::parse_keystroke("up")
            .map_err(|error| anyhow::anyhow!("the up keystroke did not parse: {error}"))?,
        is_held: false,
        prefer_character_input: false,
    };
    with_root(handle, cx, |_, window, cx| -> Result<()> {
        window.dispatch_event(PlatformInput::KeyDown(event), cx);
        // Draw the frame the key produced before waiting: a scroll that eases
        // is timed from the frame that first sees the new selection.
        draw(window, cx);
        Ok(())
    })?;
    cx.background_executor().timer(APPEAR_SETTLE).await;
    render(handle, cx)
}

/// Installs the synthetic connected snapshot: into the endpoint, as its event
/// reader would, and into the window's own copy of the reading.
fn install_connected_snapshot(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let snapshot = synthetic_snapshot_with_notes();
    with_root(handle, cx, |view, _window, cx| -> Result<()> {
        view.update(cx, |view, _cx| -> Result<()> {
            if view.endpoints.is_empty() {
                bail!("the fixture window has no endpoint to read");
            }
            if view.endpoints[0]
                .install_snapshot_for_capture(snapshot.clone())
                .is_none()
            {
                bail!("the endpoint read no snapshot");
            }
            view.live.snapshot = Some(Arc::new(snapshot.clone()));
            view.live.status = ConnectionStatus::Connected;
            Ok(())
        })
    })
}

/// Draws the window once, reads where the sidebar painted its `menu` label,
/// clicks that label's centre with the window's own mouse events, and checks
/// that the footer menu is what the click opened.
///
/// The click is the button's own path: its handler sets `menu.anchor` to the
/// click position and calls the window's `open_menu`. No coordinate is
/// assumed here beyond the painted label itself.
async fn open_from_the_sidebar_button(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // The label the sidebar paints on its footer menu button.
    let label = fl!("sidebar-menu");
    let centre = with_root(handle, cx, |view, window, cx| -> Result<Point<Pixels>> {
        // A frame after the first starts with the last frame's menu still
        // open: a click on the button would land in its panel and run a row,
        // so close it first, as a person would have.
        view.update(cx, |view, cx| view.dismiss_menu(window, cx));
        clear_probes(cx);
        draw(window, cx);
        let painted = probe(cx, &label)?;
        Ok(painted.bounds.center())
    })?;
    with_root(handle, cx, |view, window, cx| -> Result<()> {
        for event in [
            PlatformInput::MouseDown(MouseDownEvent {
                position: centre,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                position: centre,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }),
        ] {
            window.dispatch_event(event, cx);
        }
        let opened = view.read_with(cx, |view, _| view.menu.page) == Some(Page::Menu);
        if !opened {
            bail!("the click at the sidebar menu label did not open the footer menu");
        }
        // Move the pointer off the panel, so no row carries the hover fill the
        // click left under it in the saved frame.
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(900.), px(20.)),
                pressed_button: None,
                modifiers: Modifiers::none(),
            }),
            cx,
        );
        // The panel's enter animation starts at the first frame that draws it
        // open, not when `open_menu` ran: draw that frame here, so the wait
        // below is measured from the moment the animation began.
        draw(window, cx);
        Ok(())
    })?;
    // The panel fades in over about 180 ms; a frame taken during it shows the
    // window behind the panel through it.
    cx.background_executor().timer(APPEAR_SETTLE).await;
    Ok(())
}

/// Draws the settled frame and hands back its pixels.
fn render(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<RgbaImage> {
    with_root(handle, cx, |view, window, cx| -> Result<RgbaImage> {
        // The capture window is a real key window on the desktop while it
        // runs: typing that reaches it while nothing is connected draws the
        // window's own "input not sent" flash. Clear it so the frame shows
        // the menu, not somebody's stray keystroke.
        view.update(cx, |view, _cx| view.flash = None);
        for _ in 0..2 {
            draw(window, cx);
        }
        window.render_to_image()
    })
}

/// Resizes the window and waits for the platform to apply it, so a frame is
/// drawn at the size the run asked for rather than the previous frame's.
async fn resized(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    width: f32,
    height: f32,
) -> Result<()> {
    let want = fixture_size(width, height);
    AnyWindowHandle::from(handle).update(cx, |_, window, _| window.resize(want))?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        let now = AnyWindowHandle::from(handle).update(cx, |_, window, _| window.viewport_size())?;
        if now == want {
            return Ok(());
        }
        if Instant::now() > deadline {
            bail!("the window did not resize to {want:?}: it is {now:?}");
        }
    }
}

/// Saves one frame to the directory the run named.
async fn save(
    cx: &mut AsyncApp,
    path: PathBuf,
    pixels: &RgbaImage,
    width: u32,
    height: u32,
) -> Result<()> {
    let saved = path.display().to_string();
    let image = pixels.clone();
    cx.background_spawn(async move { image.save(&path) })
        .await
        .with_context(|| format!("saving native footer menu frame {saved}"))?;
    eprintln!("FOOTER MENU baseline saved: {saved} ({width}x{height})");
    Ok(())
}

/// The connected frame's one synthetic reading: no connection, no daemon and
/// no terminal, with the daemon's own release notes.
fn synthetic_snapshot_with_notes() -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.boot_id = "footer-menu-boot".into();
    snapshot.revision = 7;
    snapshot.update_available = None;
    snapshot.latest_release_notes_available = true;
    snapshot.release_notes = Some(ClientShellReleaseNotes {
        version: NOTES_VERSION.into(),
        body: "The footer menu now names each row's command and its shortcut.".into(),
        preview: false,
    });
    snapshot
}
