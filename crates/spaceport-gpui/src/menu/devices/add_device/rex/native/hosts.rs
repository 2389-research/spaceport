// ABOUTME: Verify switching devices with distinct or identical session IDs.
// ABOUTME: Create one workspace on the selected target and keep it open through disconnect.
use super::*;

fn live(cx: &App, target: &str) -> bool {
    let monitor = Monitor::current(cx);
    monitor.device.as_deref() == Some(target)
        && monitor
            .input_view()
            .is_some_and(|v| v.read(cx).live_frame().is_some())
}

pub(super) async fn exercise(
    handle: Handle,
    cx: &mut AsyncApp,
    first: &str,
    second: &str,
) -> Result<()> {
    let session = std::env::var("SPACEPORT_REX_TEST_SESSION")?;
    ensure!(first != second, "two distinct targets required");
    ensure!(
        handle.update(cx, |v, w, cx| v.select_rex_space(&session, w, cx))?,
        "missing first workspace"
    );
    until(handle, cx, |cx| live(cx, first))
        .await
        .context("first host")?;
    // i18n: data
    add(handle, cx, second, "Second").await?;
    until(handle, cx, |cx| Monitor::find(Some(second), cx).is_some())
        .await
        .context("second host")?;
    ensure!(
        cx.update(|cx| Monitor::all(cx).len() == 2 && live(cx, first)),
        "second host replaced first"
    );
    let other =
        std::env::var("SPACEPORT_REX_TEST_SECOND_SESSION").unwrap_or_else(|_| session.clone());
    for (target, id) in [(second, &other), (first, &session), (second, &other)] {
        ensure!(
            handle.update(cx, |v, w, cx| v.select_rex_device_space(
                Some(target),
                id,
                w,
                cx
            ))?,
            "cannot select workspace"
        );
        until(handle, cx, |cx| live(cx, target))
            .await
            .context("switching hosts")?;
    }
    check_background_recovery(handle, cx, first, second).await?;
    let before = cx
        .update(|cx| {
            Monitor::current(cx)
                .observation
                .as_ref()
                .map(|o| o.spaces.iter().map(|s| s.id.clone()).collect::<Vec<_>>())
        })
        .context("missing roster")?;
    handle.update(cx, |v, w, cx| {
        v.command(crate::controls::Command::Workspace, w, cx)
    })?;
    if std::env::var_os("SPACEPORT_REX_TEST_EXTERNAL_TAB").is_some() {
        select_external_tab(handle, cx, &before).await?;
    }
    until(handle, cx, |cx| {
        live(cx, second)
            && Monitor::current(cx)
                .shown()
                .is_some_and(|drawn| !before.contains(&drawn.space.id))
    })
    .await
    .context("opening created terminal")?;
    let created = cx.update(|cx| {
        let m = Monitor::current(cx);
        let drawn = m.shown()?;
        eprintln!("rex_created={} {}", drawn.space.id, drawn.space.label);
        m.input_view().map(Entity::entity_id)
    });
    handle.update(cx, |host, _, _| {
        host.sidebar_scroll[0].set_offset(point(px(0.), px(-1_000_000.)))
    })?;
    input::capture_pane(handle, cx, "hosts").await?;
    handle.update(cx, |view, _, cx| view.disconnect_rex(first, cx))?;
    ensure!(
        cx.update(|cx| live(cx, second)
            && Monitor::find(Some(first), cx).is_none()
            && Monitor::current(cx).input_view().map(Entity::entity_id) == created),
        "lost second connection"
    );
    handle.update(cx, |view, _, cx| view.disconnect_rex(second, cx))?;
    cx.update(Devices::finish_input).await;
    ensure!(
        cx.update(|cx| Monitor::current(cx).choosing_a_destination()
            && Monitor::current(cx).input_view().is_none()
            && Monitor::find(Some(first), cx).is_none()
            && Monitor::find(Some(second), cx).is_none()
            && cx.global::<Devices>().hosts.len() == 2),
        "lost saved devices"
    );
    // i18n: data
    eprintln!("Rex device PASS");
    Ok(())
}

async fn check_background_recovery(
    handle: Handle,
    cx: &mut AsyncApp,
    first: &str,
    second: &str,
) -> Result<()> {
    let selected = cx.update(|cx| Monitor::current(cx).input_view().map(Entity::entity_id));
    cx.update(|cx| {
        Monitor::find_mut(Some(first), cx)
            .context("missing background device")?
            .interrupt_device();
        Ok::<_, anyhow::Error>(())
    })?;
    for expected in [crate::rex::Health::Stale, crate::rex::Health::Live] {
        until(handle, cx, |cx| {
            Monitor::find(Some(first), cx).is_some_and(|m| m.session.health() == expected)
        })
        .await
        .context("recovering the background device")?;
        ensure!(
            cx.update(|cx| live(cx, second)
                && Monitor::current(cx).input_view().map(Entity::entity_id) == selected
                && Monitor::find(Some(first), cx).is_some_and(|m| m.input_view().is_none())),
            "background recovery took over the selected terminal"
        );
    }
    Ok(())
}

async fn select_external_tab(handle: Handle, cx: &mut AsyncApp, before: &[Arc<str>]) -> Result<()> {
    // The sandbox blocks login. The probe checks its exit before opening Bash.
    // Signal only after Spaceport selects the new workspace and observes the exit.
    until_checked(handle, cx, |cx| {
        use crate::rex::Health;
        let monitor = Monitor::current(cx);
        ensure!(
            monitor.session.health() == Health::Live,
            "lost the local roster"
        );
        let Some(drawn) = monitor
            .shown()
            .filter(|drawn| !before.contains(&drawn.space.id))
        else {
            ensure!(
                live(cx, monitor.device.as_deref().context("missing device")?),
                "lost the initial shell"
            );
            return Ok(false);
        };
        ensure!(drawn.space.tabs.len() == 1, "unexpected initial tab count");
        // Login can exit before attachment or send its last frame to an attached view.
        Ok(monitor.input_health(cx) == Some(Health::Error)
            || monitor.input_view().is_some_and(|v| v.read(cx).ended()))
    })
    .await
    .context("observing the sandbox login exit")?;
    println!("rex_fixture_workspace_ready");
    until_checked(handle, cx, |cx| {
        let monitor = Monitor::current(cx);
        ensure!(
            monitor.session.health() == crate::rex::Health::Live,
            "lost the local roster"
        );
        Ok(monitor
            .shown()
            .is_some_and(|drawn| !before.contains(&drawn.space.id) && drawn.space.tabs.len() == 2))
    })
    .await
    .context("observing external tab")?;
    let key = handle.update(cx, |view, window, cx| -> Result<_> {
        let monitor = Monitor::current(cx);
        let space = monitor.shown().context("missing workspace")?.space;
        ensure!(
            space
                .tab()
                .is_some_and(|tab| tab.key() == space.tabs[0].key()),
            "external tab stole focus"
        );
        let key = space.tabs[1].key().clone();
        ensure!(view.select_rex_pane(&key, window, cx), "missing new shell");
        Ok(key)
    })??;
    until(handle, cx, |cx| {
        crate::rex::report(cx).is_some_and(|report| {
            let pane = &report["selected"];
            pane["session_id"] == key.0.as_ref()
                && pane["block_id"] == key.1.as_ref()
                && pane["read_only"] == false
                && pane["state"] == "live"
        })
    })
    .await
    .context("external shell did not accept input")
}
