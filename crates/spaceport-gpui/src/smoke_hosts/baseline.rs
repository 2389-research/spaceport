// ABOUTME: Saves this fixture's host window as an opt-in native baseline frame.
// ABOUTME: Holds the frame to the fixture's synthetic hosts, agents and repositories.
use crate::{
    SpaceportWindow,
    smoke::{draw, with_root},
};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use std::path::PathBuf;

/// The opt-in directory a run saves its native baselines into. The integration
/// harness refuses a relative value, creates the directory, and passes it only
/// to the fixture that asked for baselines, so the rule lives there and not
/// here.
const DIRECTORY: &str = "HERDR_TEST_BASELINE_CAPTURE";

/// Saves this fixture's own window as `<name>.png` under the directory the run
/// named, or writes nothing when it named none.
///
/// Every row this fixture paints is synthetic, so a baseline frame holds no
/// personal terminal text, repository path or host name. The capture only
/// paints: it changes no view state, so it cannot disturb the checks after it.
pub(super) async fn save(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    name: &str,
) -> Result<()> {
    let Some(root) = std::env::var_os(DIRECTORY)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    else {
        return Ok(());
    };
    if !root.is_absolute() {
        bail!("{DIRECTORY} requires an absolute path");
    }
    let pixels = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let (width, height) = (pixels.width(), pixels.height());
    if width == 0 || height == 0 {
        bail!("the fixture window painted nothing to save");
    }
    let path = root.join(format!("{name}.png"));
    let saved = path.display().to_string();
    cx.background_spawn(async move { pixels.save(&path) })
        .await
        .with_context(|| format!("saving native baseline {saved}"))?;
    eprintln!("SIDEBAR baseline saved: {saved} ({width}x{height})");
    Ok(())
}
