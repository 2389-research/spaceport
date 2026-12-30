// ABOUTME: Captures the real footer app menu's rows in the native window.
// ABOUTME: Saves the never-connected menu, the connected release-notes row and the last row in a short window.
//! Opt-in native footer menu frames, reached only through `--sidebar-test`.
//!
//! The footer menu opens from the sidebar's own button and nowhere else: no
//! command, shortcut or CLI verb reaches it. So this fixture calls the
//! window's own `open_menu`, the entry that button's click handler takes, on
//! the real [`SpaceportWindow`] this run owns, and saves what it paints.
//!
//! Nothing here connects to a daemon, starts an observer, SSH or shell, or
//! opens a terminal: every host, pane, title and time below is invented. The
//! connected frame installs one synthetic snapshot carrying release notes into
//! the endpoint, and the never-connected frame draws the window before any
//! snapshot arrives. The harness that asks for the frames runs it in a
//! disposable sandbox, so this window reads only that sandbox.
//!
//! The capture is fail-closed like the Briefing frames: the run must name an
//! absolute directory, and a relative value saves nothing and fails.
use crate::{SpaceportWindow, smoke::*, state::ConnectionStatus};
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

/// The version the connected frame's synthetic release notes name.
const NOTES_VERSION: &str = "0.12.52";

/// Entry: draw the footer menu in this run's own window and save its frames.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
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
    with_root(handle, cx, |view, window, cx| -> Result<RgbaImage> {
        view.update(cx, |view, cx| {
            view.live.snapshot = None;
            view.live.status = ConnectionStatus::Disconnected;
            view.menu.anchor = footer_anchor(HEIGHT);
            if !view.open_menu(window, cx) {
                bail!("the window refused to open the footer menu");
            }
            Ok::<(), anyhow::Error>(())
        })?;
        settle(window, cx);
        window.render_to_image()
    })
}

/// The frame the window paints with a connected snapshot whose daemon has
/// release notes: the same groups, with the update/what's-new row at the end.
async fn connected_notes(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<RgbaImage> {
    let snapshot = synthetic_snapshot_with_notes();
    resized(handle, cx, WIDTH, HEIGHT).await?;
    with_root(handle, cx, |view, window, cx| -> Result<RgbaImage> {
        view.update(cx, |view, cx| {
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
            view.menu.anchor = footer_anchor(HEIGHT);
            if !view.open_menu(window, cx) {
                bail!("the window refused to open the footer menu");
            }
            Ok::<(), anyhow::Error>(())
        })?;
        settle(window, cx);
        window.render_to_image()
    })
}

/// The frame a short window paints after one keyboard move to the last row:
/// the selection the keyboard took is scrolled into view with its focus ring.
async fn last_row(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<RgbaImage> {
    let snapshot = synthetic_snapshot_with_notes();
    resized(handle, cx, WIDTH, SHORT_HEIGHT).await?;
    with_root(handle, cx, |view, window, cx| -> Result<RgbaImage> {
        view.update(cx, |view, cx| {
            if view.endpoints.is_empty() {
                bail!("the fixture window has no endpoint to read");
            }
            view.endpoints[0].install_snapshot_for_capture(snapshot.clone());
            view.live.snapshot = Some(Arc::new(snapshot.clone()));
            view.live.status = ConnectionStatus::Connected;
            view.menu.anchor = footer_anchor(SHORT_HEIGHT);
            if !view.open_menu(window, cx) {
                bail!("the window refused to open the footer menu");
            }
            Ok::<(), anyhow::Error>(())
        })?;
        // An up move from no selection wraps to the last row, which the
        // keyboard then scrolls into view inside the short panel.
        let event = KeyDownEvent {
            keystroke: spaceport_keymap::parse_keystroke("up")
                .map_err(|error| anyhow::anyhow!("the up keystroke did not parse: {error}"))?,
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(event), cx);
        settle(window, cx);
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

/// Where the sidebar's footer menu button sits: the bottom left of the window.
fn footer_anchor(height: f32) -> Point<Pixels> {
    point(px(56.), px(height - 30.))
}

/// Lays the menu out and settles a frame the keyboard scrolled inside it.
fn settle(window: &mut Window, cx: &mut App) {
    for _ in 0..3 {
        draw(window, cx);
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
