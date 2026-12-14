// ABOUTME: Click a dedicated live Rex terminal through the native macOS window.
// ABOUTME: Only type after the CLI confirms both IDs and the active input state.
use super::*;

pub(super) async fn exercise(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    let left = std::env::var("SPACEPORT_REX_TEST_BLOCK")?;
    let right = std::env::var("SPACEPORT_REX_TEST_SECOND")?;
    ensure!(left != right, "expected distinct blocks");
    let operand = u64::from(std::process::id()) + 1_000_000;
    type_and_verify(handle, cx, &left, operand).await?;
    let initial = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
    let (target, point) = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        let tab = cx
            .global::<Monitor>()
            .space()
            .and_then(|s| s.tab())
            .context("missing tab")?;
        ensure!(
            tab.panes.len() == 2 && tab.panes[1].key.1.as_ref() == right,
            "missing right pane"
        );
        let viewport = window.viewport_size();
        Ok((
            crate::sidebar::native_tests::Target::acquire(window)?,
            point(viewport.width * 0.85, viewport.height * 0.5),
        ))
    })?;
    target.click(point.x.to_f64(), point.y.to_f64())?;
    drop(target);
    type_and_verify(handle, cx, &right, operand + 100_000).await?;
    let session = std::env::var("SPACEPORT_REX_TEST_SESSION")?;
    handle.update(cx, |view, window, cx| -> Result<()> {
        let key = (session.as_str().into(), left.as_str().into());
        let prior = cx
            .global::<Monitor>()
            .sibling_view(&key)
            .and_then(|v| v.read(cx).live_frame())
            .context("missing live sibling frame")?;
        ensure!(
            crate::smoke::screen_text(prior).contains(&(operand * 7).to_string()),
            "the unfocused split lost its shell output"
        );
        ensure!(
            view.select_rex_pane(&key, window, cx),
            "missing original pane"
        );
        ensure!(
            cx.global::<Monitor>().input_view().map(Entity::entity_id) == initial,
            "split selection reconnected the terminal"
        );
        Monitor::show_herdr(cx);
        ensure!(
            cx.global::<Monitor>().input_view().is_none(),
            "hidden Rex accepts input"
        );
        let started = Instant::now();
        ensure!(
            view.select_rex_space(&session, window, cx),
            "missing workspace after Herdr"
        );
        ensure!(
            cx.global::<Monitor>().input_view().map(Entity::entity_id) == initial,
            "workspace switch reconnected the terminal"
        );
        ensure!(
            cx.global::<Monitor>()
                .input_view()
                .and_then(|v| v.read(cx).live_frame())
                .is_some(),
            "returning to the workspace waited for a replacement screen"
        );
        eprintln!(
            "rex_workspace_reselect_us={}",
            started.elapsed().as_micros()
        );
        Ok(())
    })??;
    type_and_verify(handle, cx, &left, operand + 200_000).await?;
    // Cut the real SSH connection after the first launch. Explicit recovery
    // must show a new worker for the same IDs before any more keys.
    if std::env::var("SPACEPORT_REX_TEST_STEP")? == "add" {
        cx.update(|cx| cx.global_mut::<Monitor>().interrupt_device());
        until(handle, cx, |cx| {
            cx.global::<Monitor>().stale_device().is_some()
        })
        .await?;
        handle.update(cx, |view, window, cx| view.reconnect_rex(window, cx))?;
        until(handle, cx, |cx| {
            cx.global::<Monitor>().stale_device().is_none()
        })
        .await?;
        let recovered = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
        ensure!(
            recovered.is_some() && recovered != initial,
            "missing replacement worker"
        );
        type_and_verify(handle, cx, &left, operand + 300_000).await?;
    }
    Ok(())
}

async fn type_and_verify(
    handle: Handle,
    cx: &mut AsyncApp,
    block: &str,
    operand: u64,
) -> Result<()> {
    let expected = (operand * 7).to_string();
    let session = std::env::var("SPACEPORT_REX_TEST_SESSION")?;

    with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        let monitor = cx.global::<Monitor>();
        ensure!(
            monitor.input_view().is_some(),
            "opening workspace left the terminal in {}",
            monitor.pane_status(cx)
        );
        Ok(())
    })?;
    until(handle, cx, |cx| {
        crate::rex::report(cx).is_some_and(|report| {
            let pane = &report["selected"];
            pane["session_id"] == session
                && pane["block_id"] == block
                && pane["read_only"] == false
                && pane["state"] == "live"
        })
    })
    .await
    .context("workspace selection did not enable input")?;
    with_root(handle, cx, |host, window, cx| {
        draw(window, cx);
        let before = host.read(cx).input_probe;
        let view = cx
            .global::<Monitor>()
            .input_view()
            .context("no live input")?
            .read(cx);
        ensure!(
            view.focus_handle().is_focused(window),
            "missing input focus"
        );
        ensure!(
            !crate::smoke::screen_text(view.live_frame().context("missing frame")?)
                .contains(&expected),
            "stale test output"
        );
        for c in format!("echo $(({operand}*7))").chars() {
            ensure!(
                window.dispatch_keystroke(
                    Keystroke {
                        modifiers: Modifiers::default(),
                        key: c.to_string(),
                        key_char: Some(c.to_string())
                    },
                    cx
                ),
                "missed text"
            );
        }
        key("enter", window, cx)?;
        let after = host.read(cx).input_probe;
        ensure!(
            (before.keys, before.text) == (after.keys, after.text),
            "input leaked to Herdr"
        );
        Ok(())
    })?;
    until(handle, cx, |cx| {
        cx.global::<Monitor>()
            .input_view()
            .and_then(|v| v.read(cx).live_frame())
            .is_some_and(|frame| crate::smoke::screen_text(frame).contains(&expected))
    })
    .await
    .context("missing Bash result")?;
    Ok(())
}
