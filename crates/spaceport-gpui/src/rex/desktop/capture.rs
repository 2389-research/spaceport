// ABOUTME: Exercise private Mac and Linux shells with GPUI key events in the integration build.
// ABOUTME: Assert the shell output and grid, optionally saving the Mac test's rendered frames.
use super::{Health, Monitor};
use crate::{
    SpaceportWindow,
    smoke::{draw, screen_text, with_root},
};
use anyhow::{Context as _, Result, bail, ensure};
use gpui::{prelude::*, *};
use std::{
    path::Path,
    time::{Duration, Instant},
};

type Handle = WindowHandle<SpaceportWindow>;

async fn capture(
    handle: Handle,
    cx: &mut AsyncApp,
    root: &Path,
    name: &str,
    marker: &str,
    viewport: Size<Pixels>,
) -> Result<(u16, u16)> {
    wait_frame(handle, cx, Some(root), name, marker, viewport).await
}

async fn wait_frame(
    handle: Handle,
    cx: &mut AsyncApp,
    root: Option<&Path>,
    name: &str,
    marker: &str,
    viewport: Size<Pixels>,
) -> Result<(u16, u16)> {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        let image = with_root(handle, cx, |host, window, cx| {
            if window.viewport_size() != viewport {
                return Ok(None);
            }
            draw(window, cx);
            let pane = host
                .read(cx)
                .rex_terminal
                .as_ref()
                .context("missing Rex surface")?;
            let view = pane.active.view.read(cx);
            if let Some(message) = view.failure() {
                bail!("terminal failed during {name}: {message}")
            }
            ensure!(!view.ended(), "terminal ended before {name}");
            let (Some(frame), Some(size)) = (view.live_frame(), view.size()) else {
                return Ok(None);
            };
            if frame.width != size.cols()
                || frame.height != size.rows()
                || !screen_text(frame).contains(marker)
            {
                return Ok(None);
            }
            let dimensions = (frame.height, frame.width);
            let pixels = root.map(|_| window.render_to_image()).transpose()?;
            Ok(Some((dimensions, pixels)))
        })?;
        if let Some((dimensions, pixels)) = image {
            if let (Some(root), Some(pixels)) = (root, pixels) {
                let path = root.join(format!("{name}.png"));
                cx.background_spawn(async move { pixels.save(path) })
                    .await?;
            }
            return Ok(dimensions);
        }
        ensure!(Instant::now() < deadline, "Rex did not paint {name}");
        cx.background_executor()
            .timer(Duration::from_millis(16))
            .await;
    }
}

fn type_line(handle: Handle, cx: &mut AsyncApp, line: &str) -> Result<()> {
    with_root(handle, cx, |host, window, cx| {
        let before = host.read(cx).input_probe;
        let pane = host
            .read(cx)
            .rex_terminal
            .as_ref()
            .context("terminal detached")?;
        let view = pane.active.view.read(cx);
        ensure!(
            view.live_frame().is_some()
                && view.focus_handle().is_focused(window)
                && cx.global::<Monitor>().health == Health::Live,
            "no live terminal focus"
        );
        for c in line.chars() {
            ensure!(
                window.dispatch_keystroke(
                    Keystroke {
                        modifiers: Modifiers::default(),
                        key: c.to_string(),
                        key_char: Some(c.to_string()),
                    },
                    cx
                ),
                "terminal missed text"
            );
        }
        ensure!(
            window.dispatch_keystroke(spaceport_keymap::parse_keystroke("enter")?, cx),
            "terminal missed Enter"
        );
        let after = host.read(cx).input_probe;
        ensure!(
            (before.keys, before.text) == (after.keys, after.text),
            "input reached the underlying window"
        );
        Ok(())
    })
}

fn click_other(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    use crate::sidebar::native_tests::{HostArrows, Target};
    let (target, point, key) = with_root(handle, cx, |host, window, cx| {
        cx.default_global::<HostArrows>().0.clear();
        draw(window, cx);
        let panes = host
            .read(cx)
            .rex_terminal
            .as_ref()
            .context("missing shells")?;
        let other = panes.other.as_ref().context("missing second shell")?;
        ensure!(other.state(cx) == Health::Live, "second shell unavailable");
        let observation = cx
            .global::<Monitor>()
            .observation
            .as_ref()
            .context("missing roster")?;
        let index = observation
            .spaces
            .iter()
            .position(|space| space.id == other.key.0)
            .context("missing sidebar shell")?;
        let point = cx
            .global::<HostArrows>()
            .0
            .get(&format!("rex-row-{index}"))
            .context("missing painted shell row")?
            .center();
        Ok((Target::acquire(window)?, point, other.key.clone()))
    })?;
    target.click(point.x.to_f64(), point.y.to_f64())?;
    drop(target);
    with_root(handle, cx, |host, window, cx| {
        draw(window, cx);
        let panes = host
            .read(cx)
            .rex_terminal
            .as_ref()
            .context("shells detached")?;
        ensure!(
            panes.active.key == key && panes.active.view.read(cx).focus_handle().is_focused(window),
            "sidebar did not focus the clicked shell"
        );
        Ok(())
    })
}

async fn check_switch(
    handle: Handle,
    cx: &mut AsyncApp,
    viewport: Size<Pixels>,
    pid: u32,
    other: u32,
) -> Result<()> {
    type_line(handle, cx, "saved=$$")?;
    wait_frame(
        handle,
        cx,
        None,
        "set shell variable",
        "saved=$$\nbash-",
        viewport,
    )
    .await?;
    click_other(handle, cx)?;
    wait_frame(handle, cx, None, "second shell", "bash-", viewport).await?;
    type_line(handle, cx, "echo $$ ${saved-unset}")?;
    let independent = format!("\n{other} unset\n");
    wait_frame(
        handle,
        cx,
        None,
        "independent shell",
        &independent,
        viewport,
    )
    .await?;
    click_other(handle, cx)?;
    wait_frame(
        handle,
        cx,
        None,
        "original shell",
        "saved=$$\nbash-",
        viewport,
    )
    .await?;
    type_line(handle, cx, "echo $$ $saved")?;
    let original = format!("\n{pid} {pid}\n");
    wait_frame(handle, cx, None, "restored shell", &original, viewport).await?;
    Ok(())
}

pub(super) async fn exercise(handle: Handle, root: &Path, cx: &mut AsyncApp) -> Result<()> {
    let wide = size(px(1280.), px(740.));
    let compact = size(px(900.), px(560.));
    handle.update(cx, |_, window, _| window.resize(wide))?;
    if let Ok(pids) = std::env::var("SPACEPORT_REX_CHECK_PIDS") {
        let (pid, other) = pids.split_once(' ').context("missing second PID")?;
        let pid = pid.parse::<u32>()?;
        wait_frame(handle, cx, None, "Bash", "bash-", wide).await?;
        type_line(handle, cx, "uname")?;
        let first = wait_frame(handle, cx, None, "Linux", "uname\nLinux", wide).await?;
        type_line(handle, cx, "echo $$")?;
        let answer = format!("echo $$\n{pid}\n");
        wait_frame(handle, cx, None, "remote PID", &answer, wide).await?;
        handle.update(cx, |_, window, _| window.resize(compact))?;
        let grid = wait_frame(handle, cx, None, "compact", &answer, compact).await?;
        ensure!(grid.0 < first.0 && grid.1 < first.1, "unchanged Linux grid");
        type_line(handle, cx, "stty size")?;
        let dimensions = format!("stty size\n{} {}", grid.0, grid.1);
        wait_frame(handle, cx, None, "Linux resize", &dimensions, compact).await?;
        return check_switch(handle, cx, compact, pid, other.parse()?).await;
    }
    let initial = capture(handle, cx, root, "ready", "rex $", wide).await?;
    type_line(handle, cx, "uname -sm | tee receipt")?;
    capture(handle, cx, root, "input", "Darwin ", wide).await?;
    type_line(handle, cx, "stty size")?;
    capture(
        handle,
        cx,
        root,
        "wide",
        &format!("{} {}", initial.0, initial.1),
        wide,
    )
    .await?;
    handle.update(cx, |_, window, _| window.resize(compact))?;
    let changed = capture(handle, cx, root, "resized", "Darwin ", compact).await?;
    ensure!(
        changed.0 < initial.0 && changed.1 < initial.1,
        "grid did not follow the window"
    );
    type_line(handle, cx, "stty size")?;
    capture(
        handle,
        cx,
        root,
        "resize",
        &format!("{} {}", changed.0, changed.1),
        compact,
    )
    .await?;
    type_line(
        handle,
        cx,
        "vim --clean -n -R -c 'set bg=dark number' surface.rs",
    )?;
    capture(handle, cx, root, "compact-editor", "MAX_CONTROL", compact).await?;
    handle.update(cx, |_, window, _| window.resize(wide))?;
    capture(
        handle,
        cx,
        root,
        "editor-wide",
        "AwaitResize(Emulator)",
        wide,
    )
    .await?;
    type_line(handle, cx, ":/^pub struct Stream")?;
    capture(handle, cx, root, "editor", "control: Option<Vec<u8>>", wide).await?;
    type_line(handle, cx, ":q")?;
    capture(handle, cx, root, "returned", "Darwin ", wide).await?;
    type_line(handle, cx, "cat receipt")?;
    capture(handle, cx, root, "shell", "cat receipt\nDarwin ", wide).await?;
    Ok(())
}
