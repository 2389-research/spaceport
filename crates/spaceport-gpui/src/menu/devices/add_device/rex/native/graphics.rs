// ABOUTME: Compare pixels from the remote canvas with the native window after image decode.
// ABOUTME: Only click links in the explicitly requested two-color browser fixture.
use super::*;

pub(super) async fn exercise(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    // The Add Device capture ends at 390px. Use the desktop viewport for the split.
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    until(handle, cx, |cx| {
        cx.global::<Monitor>()
            .input_view()
            .is_some_and(|v| v.read(cx).live_frame().is_some())
    })
    .await
    .context("opening the Pixel pane")?;
    let (other, color) = handle.update(cx, |_, _, cx| -> Result<_> {
        let m = cx.global::<Monitor>();
        let tab = m.space().and_then(|s| s.tab()).context("missing split")?;
        ensure!(
            tab.panes.len() == 2 && tab.panes[1].key == *tab.key(),
            "select the right pane"
        );
        let g = m
            .input_view()
            .context("missing view")?
            .read(cx)
            .live_screen()
            .and_then(|screen| screen.graphics.as_ref())
            .context("missing graphics")?;
        let placed = g.placed();
        let data = placed
            .images
            .get(&placed.placements[0].asset)
            .context("missing pixels")?
            .data();
        // Sample inside the browser page, away from the toolbar and the window border.
        let offset =
            data.len() / 2 / 4 * 4 + placed.placements[0].asset.image_width as usize / 10 * 4;
        Ok((
            tab.panes[0].key.clone(),
            [data[offset], data[offset + 1], data[offset + 2]],
        ))
    })??;
    handle.update(cx, |host, _, _| {
        host.sidebar_scroll[0].set_offset(point(px(0.), px(-1_000_000.)))
    })?;
    painted(handle, cx, color, "active").await?;
    if std::env::var_os("SPACEPORT_REX_TEST_LINKS").is_some() {
        follow_links(handle, cx, color).await?;
    }
    ensure!(
        handle.update(cx, |view, window, cx| view
            .select_rex_pane(&other, window, cx))?,
        "missing sibling terminal"
    );
    until(handle, cx, |cx| {
        cx.global::<Monitor>().input_view().is_some_and(|v| {
            v.read(cx)
                .live_frame()
                .is_some_and(|f| f.cells.iter().any(|cell| !cell.symbol.trim().is_empty()))
        })
    })
    .await
    .context("opening the shell beside Pixel")?;
    painted(handle, cx, color, "sibling").await?;
    if let Ok(session) = std::env::var("SPACEPORT_REX_TEST_OTHER_SESSION") {
        let initial = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
        ensure!(
            handle.update(cx, |view, window, cx| view
                .select_rex_space(&session, window, cx))?,
            "missing second workspace"
        );
        until(handle, cx, |cx| {
            let m = cx.global::<Monitor>();
            m.space().is_some_and(|s| s.id.as_ref() == session)
                && m.input_view()
                    .is_some_and(|v| v.read(cx).live_frame().is_some())
        })
        .await
        .context("switching to the second workspace")?;
        if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
            let path = std::path::PathBuf::from(root).join("rex-other.png");
            handle.update(cx, |view, window, cx| {
                crate::rex::input::poll(view, window, cx)
            })?;
            let image = with_root(handle, cx, |_, window, cx| {
                draw(window, cx);
                window.render_to_image()
            })?;
            cx.background_spawn(async move { image.save(path) }).await?;
        }
        ensure!(
            handle.update(cx, |view, window, cx| view
                .select_rex_space(&other.0, window, cx))?,
            "missing original workspace"
        );
        ensure!(
            cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id)) == initial,
            "switch replaced shell"
        );
        painted(handle, cx, color, "returned").await?;
    }
    Ok(())
}

async fn follow_links(handle: Handle, cx: &mut AsyncApp, color: [u8; 3]) -> Result<()> {
    let other = match color {
        [0, 102, 187] => [215, 85, 19],
        [215, 85, 19] => [0, 102, 187],
        _ => anyhow::bail!("unexpected browser fixture"),
    };
    let initial = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
    for (expected, stage) in [(other, "linked"), (color, "back")] {
        let (target, location) = with_root(handle, cx, |_, window, cx| {
            draw(window, cx);
            let bounds = cx
                .global::<Monitor>()
                .input_view()
                .and_then(|v| v.read(cx).bounds())
                .context("missing browser bounds")?;
            Ok((
                crate::sidebar::native_tests::Target::acquire(window)?,
                point(bounds.left() + bounds.size.width * 0.26, bounds.center().y),
            ))
        })?;
        target.click(location.x.to_f64(), location.y.to_f64())?;
        drop(target);
        painted(handle, cx, expected, stage).await?;
        ensure!(
            cx.update(|cx| cx
                .global::<Monitor>()
                .input_view()
                .is_some_and(
                    |v| Some(v.entity_id()) == initial && v.read(cx).live_frame().is_some()
                )),
            "browser disconnected"
        );
    }
    Ok(())
}

async fn painted(handle: Handle, cx: &mut AsyncApp, color: [u8; 3], stage: &str) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        handle.update(cx, |view, window, cx| {
            crate::rex::input::poll(view, window, cx)
        })?;
        let image = with_root(handle, cx, |_, window, cx| {
            draw(window, cx);
            window.render_to_image()
        })?;
        let (w, h) = image.dimensions();
        let painted = cx
            .background_spawn(async move {
                let mut matching = 0;
                let mut different = 0;
                for y in (h / 5..h * 4 / 5).step_by(3) {
                    for x in (w * 7 / 10..w * 9 / 10).step_by(3) {
                        let pixel = image.get_pixel(x, y);
                        let delta = (0..3)
                            .map(|c| pixel[c].abs_diff(color[c]))
                            .max()
                            .unwrap_or_default();
                        matching += usize::from(delta <= 4);
                        different += usize::from(delta > 48);
                    }
                }
                (matching, different, image)
            })
            .await;
        let solid = std::env::var_os("SPACEPORT_REX_TEST_LINKS").is_some();
        if painted.0 > 1000 && (painted.1 > 20 || solid && painted.0 > 5000) {
            if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
                let path = std::path::PathBuf::from(root).join(format!("rex-{stage}.png"));
                cx.background_spawn(async move { painted.2.save(path) })
                    .await?;
            }
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "missing {stage} graphics ({} matched, {} contrasting)",
            painted.0,
            painted.1
        );
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
}
