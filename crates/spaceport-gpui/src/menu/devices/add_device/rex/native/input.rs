// ABOUTME: Click a dedicated live Rex terminal through the native macOS window.
// ABOUTME: Only type after the CLI confirms both IDs and the active input state.
use super::*;

pub(super) async fn exercise(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    let left = std::env::var("SPACEPORT_REX_TEST_BLOCK")?;
    let right = std::env::var("SPACEPORT_REX_TEST_SECOND")?;
    ensure!(left != right, "expected distinct blocks");
    let operand = u64::from(std::process::id()) + 1_000_000;
    check_opening(handle, cx).await?;
    type_and_verify(handle, cx, &left, operand).await?;
    if std::env::var("SPACEPORT_REX_TEST_STEP")? == "add" {
        check_screen_recovery(handle, cx).await?;
    }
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
    // A pending write or resize deliberately makes this stream ineligible for parking.
    until(handle, cx, |cx| cx.global::<Monitor>().can_resume_input(cx)).await?;
    target.click(point.x.to_f64(), point.y.to_f64())?;
    drop(target);
    type_and_verify(handle, cx, &right, operand + 100_000).await?;
    capture_pane(handle, cx, "live").await?;
    let session = std::env::var("SPACEPORT_REX_TEST_SESSION")?;
    handle.update(cx, |view, window, cx| -> Result<()> {
        let key = (session.as_str().into(), left.as_str().into());
        let prior = cx
            .global::<Monitor>()
            .sibling_view(&key)
            .and_then(|v| v.read(cx).live_frame())
            .context("missing live sibling frame")?;
        ensure!(
            crate::smoke::has_output(prior, &(operand * 7).to_string()),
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
    if std::env::var("SPACEPORT_REX_TEST_STEP")? == "add" {
        check_recovery(handle, cx, &left, operand).await?;
    }
    Ok(())
}

// Cut each connection independently. Both replacements must type without another click.
async fn check_recovery(handle: Handle, cx: &mut AsyncApp, left: &str, operand: u64) -> Result<()> {
    let initial = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
    until(handle, cx, |cx| cx.global::<Monitor>().can_resume_input(cx)).await?;
    let cut = Instant::now();
    cx.update(|cx| cx.global_mut::<Monitor>().interrupt_device());
    until(handle, cx, |cx| {
        cx.global::<Monitor>().stale_device().is_some()
    })
    .await?;
    ensure!(
        cx.update(|cx| cx.global::<Monitor>().input_view().is_none()),
        "stale pane accepts input"
    );
    until(handle, cx, |cx| {
        cx.global::<Monitor>().stale_device().is_none()
    })
    .await?;
    let recovered = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
    ensure!(
        recovered.is_some() && recovered != initial,
        "missing replacement worker"
    );
    type_and_verify(handle, cx, left, operand + 300_000).await?;
    eprintln!(
        "rex_recovery_observer_to_result_ms={}",
        cut.elapsed().as_millis()
    );
    // Now cut only the data channel. The same roster must stay live.
    until(handle, cx, |cx| cx.global::<Monitor>().can_resume_input(cx)).await?;
    let socket = cx.update(|cx| cx.global::<Monitor>().terminal_socket());
    if let Some(socket) = socket {
        let cut = Instant::now();
        cx.background_spawn(async move {
            // Closing both local halves makes macOS reject SO_RCVTIMEO with EINVAL.
            // Close the read half to deliver the same EOF as a peer disconnect.
            socket
                .get()
                .context("terminal has no data channel")?
                .shutdown(std::net::Shutdown::Read)?;
            Ok::<_, anyhow::Error>(())
        })
        .await?;
        until(handle, cx, |cx| {
            let monitor = cx.global::<Monitor>();
            monitor
                .input_view()
                .is_some_and(|v| Some(v.entity_id()) != recovered)
        })
        .await
        .context("data stream did not recover")?;
        type_and_verify(handle, cx, left, operand + 400_000).await?;
        eprintln!(
            "rex_recovery_data_to_result_ms={}",
            cut.elapsed().as_millis()
        );
    } else {
        ensure!(
            !std::env::var("SPACEPORT_REX_TEST_HOST")?.starts_with("unix://"),
            "missing test socket"
        );
    }
    Ok(())
}

async fn check_screen_recovery(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    let Some(socket) = cx.update(|cx| cx.global_mut::<Monitor>().screen_socket.take()) else {
        ensure!(
            std::env::var("SPACEPORT_REX_TEST_HOST")?.starts_with("https://"),
            "missing screen socket"
        );
        return Ok(());
    };
    let initial = cx.update(|cx| cx.global::<Monitor>().input_view().map(Entity::entity_id));
    until(handle, cx, |cx| {
        cx.global::<Monitor>().screens_health() == Some(crate::rex::Health::Live)
    })
    .await?;
    let cut = Instant::now();
    cx.background_spawn(async move { socket.shutdown(std::net::Shutdown::Read) })
        .await?;
    until(handle, cx, |cx| {
        let monitor = cx.global::<Monitor>();
        monitor.screens_health() != Some(crate::rex::Health::Live)
    })
    .await
    .context("screen loss went unnoticed")?;
    ensure!(
        cx.update(|cx| cx.global::<Monitor>().screens_health())
            == Some(crate::rex::Health::Connecting),
        "screen loss stopped recovery"
    );
    until(handle, cx, |cx| {
        let monitor = cx.global::<Monitor>();
        monitor.screens_health() == Some(crate::rex::Health::Live)
            && monitor.space().is_some_and(|space| {
                space.tab().is_some_and(|tab| {
                    tab.panes.iter().any(|pane| {
                        &pane.key != tab.key()
                            && monitor.screen(&pane.key, space.revision).is_some()
                    })
                })
            })
    })
    .await
    .context("sibling screen did not recover")?;
    ensure!(
        cx.update(|cx| {
            let monitor = cx.global::<Monitor>();
            monitor.stale_device().is_none()
                && monitor.input_view().map(Entity::entity_id) == initial
        }),
        "screen recovery replaced the interactive shell"
    );
    eprintln!("rex_recovery_screen_ms={}", cut.elapsed().as_millis());
    Ok(())
}

async fn check_opening(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    let start = Instant::now();
    capture_pane(handle, cx, "opening").await?;
    until(handle, cx, |cx| {
        let monitor = cx.global::<Monitor>();
        monitor.space().is_some_and(|space| {
            space
                .key()
                .and_then(|key| monitor.screen(key, space.revision))
                .is_some()
        }) || monitor
            .input_view()
            .is_some_and(|v| v.read(cx).live_frame().is_some())
    })
    .await?;
    eprintln!("rex_first_screen_ms={}", start.elapsed().as_millis());
    capture_pane(handle, cx, "first").await?;
    until(handle, cx, |cx| {
        cx.global::<Monitor>()
            .input_view()
            .is_some_and(|v| v.read(cx).live_frame().is_some())
    })
    .await?;
    eprintln!("rex_first_live_ms={}", start.elapsed().as_millis());
    Ok(())
}

pub(super) async fn capture_pane(handle: Handle, cx: &mut AsyncApp, state: &str) -> Result<()> {
    let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") else {
        return Ok(());
    };
    let root = std::path::PathBuf::from(root);
    ensure!(root.is_absolute(), "capture directory must be absolute");
    let step = std::env::var("SPACEPORT_REX_TEST_STEP")?;
    let widths: &[f32] = if state == "first" {
        &[1280.]
    } else {
        &[390., 1280.]
    };
    for &width in widths {
        handle.update(cx, |_, window, _| window.resize(size(px(width), px(800.))))?;
        let deadline = Instant::now() + Duration::from_secs(4);
        while handle.update(cx, |_, window, _| window.viewport_size())? != size(px(width), px(800.))
        {
            ensure!(Instant::now() < deadline, "window failed to resize");
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
        if state == "devices" {
            with_root(handle, cx, |_, window, cx| {
                draw(window, cx);
                Ok(())
            })?;
            handle.update(cx, |view, _, _| {
                view.menu.anchor = view.sessions_anchor.get();
            })?;
            with_root(handle, cx, |_, window, cx| {
                draw(window, cx);
                Ok(())
            })?;
            while handle.update(cx, |view, _, _| {
                view.menu.appear.state.moving(crate::motion::now())
            })? {
                ensure!(Instant::now() < deadline, "Devices did not settle");
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        }
        if state == "live" {
            with_root(handle, cx, |_, window, cx| {
                draw(window, cx);
                Ok(())
            })?;
            until(handle, cx, split_fits)
                .await
                .context("Rex did not apply both visible grids")?;
            if width == 1280. {
                drag_history(handle, cx).await?;
            }
        }
        let image = with_root(handle, cx, |_, window, cx| {
            draw(window, cx);
            window.render_to_image()
        })?;
        let path = root.join(format!("rex-{step}-{state}-{width:.0}.png"));
        cx.background_spawn(async move { image.save(path) }).await?;
    }
    Ok(())
}

async fn drag_history(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    let (target, top, bottom) = with_root(handle, cx, |_, window, cx| {
        let bounds = cx
            .global::<Monitor>()
            .input_view()
            .and_then(|v| v.read(cx).bounds())
            .context("missing history bounds")?;
        let x = bounds.right().to_f64() - 3.;
        Ok((
            crate::sidebar::native_tests::Target::acquire(window)?,
            (x, bounds.top().to_f64() + 2.),
            (x, bounds.bottom().to_f64() - 2.),
        ))
    })?;
    for (from, to, live) in [(bottom, top, false), (top, bottom, true)] {
        target.drag(from, to)?;
        until(handle, cx, |cx| {
            cx.global::<Monitor>()
                .input_view()
                .and_then(|v| v.read(cx).live_screen())
                .and_then(|s| s.scroll)
                .is_some_and(|s| {
                    s.max_offset_from_bottom > 0
                        && s.offset_from_bottom == if live { 0 } else { s.max_offset_from_bottom }
                })
        })
        .await
        .context("scrollbar did not reach the requested end of the history")?;
    }
    Ok(())
}

fn split_fits(cx: &App) -> bool {
    let monitor = cx.global::<Monitor>();
    let Some(tab) = monitor.space().and_then(|space| space.tab()) else {
        return false;
    };
    tab.panes.len() == 2
        && tab.panes.iter().all(|pane| {
            let view = if &pane.key == tab.key() {
                monitor.input_view()
            } else {
                monitor.sibling_view(&pane.key)
            };
            view.is_some_and(|v| {
                let view = v.read(cx);
                view.live_frame()
                    .zip(view.size())
                    .is_some_and(|(frame, size)| {
                        (frame.width, frame.height) == (size.cols(), size.rows())
                            && view
                                .live_screen()
                                .and_then(|s| s.scroll)
                                .is_some_and(|s| s.max_offset_from_bottom > 0)
                    })
            })
        })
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
            !crate::smoke::has_output(view.live_frame().context("missing frame")?, &expected),
            "stale test output"
        );
        // Backspace must edit the queued text before Enter reaches this pane.
        let print = if std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE").is_some() {
            // At eight columns Bash wraps its prompt. On widening it erases
            // the preceding row too. Keep the marker outside that redraw.
            "seq 1 85; printf '%s\\n\\n'"
        } else {
            "echo"
        };
        for c in format!("{print} $(({operand}*7))x").chars() {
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
        key("backspace", window, cx)?;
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
            .is_some_and(|frame| crate::smoke::has_output(frame, &expected))
    })
    .await
    .context("missing Bash result")?;
    Ok(())
}
