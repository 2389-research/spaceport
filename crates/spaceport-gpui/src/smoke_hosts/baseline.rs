// ABOUTME: Saves this fixture's host window as an opt-in native baseline frame.
// ABOUTME: Holds the frame to the fixture's synthetic hosts, agents and repositories.
use crate::{
    SpaceportWindow,
    smoke::{capture_root, draw, with_root},
};
use anyhow::{Context as _, Result, bail};
use gpui::*;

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
    let Some(root) = capture_root()? else {
        return Ok(());
    };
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
