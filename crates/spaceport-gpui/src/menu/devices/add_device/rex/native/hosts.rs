// ABOUTME: Verify switching devices with distinct or identical session IDs.
// ABOUTME: Create one workspace on the selected target and keep it open through disconnect.
use super::*;

fn live(cx: &App, target: &str) -> bool {
    let monitor = cx.global::<Monitor>();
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
    let before = cx
        .update(|cx| {
            cx.global::<Monitor>()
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
            && cx
                .global::<Monitor>()
                .space()
                .is_some_and(|s| !before.contains(&s.id))
    })
    .await
    .context("opening created terminal")?;
    let created = cx.update(|cx| {
        let m = cx.global::<Monitor>();
        let workspace = m.space()?;
        eprintln!("rex_created={} {}", workspace.id, workspace.label);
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
            && cx.global::<Monitor>().input_view().map(Entity::entity_id) == created),
        "lost second connection"
    );
    handle.update(cx, |view, _, cx| view.disconnect_rex(second, cx))?;
    cx.update(Devices::finish_input).await;
    ensure!(
        cx.update(|cx| Monitor::all(cx).is_empty() && cx.global::<Devices>().hosts.len() == 2),
        "lost saved devices"
    );
    // i18n: data
    eprintln!("Rex device PASS");
    Ok(())
}

async fn select_external_tab(handle: Handle, cx: &mut AsyncApp, before: &[Arc<str>]) -> Result<()> {
    // The Mac fixture runs an explicit shell in an externally opened tab.
    until(handle, cx, |cx| {
        cx.global::<Monitor>()
            .space()
            .is_some_and(|s| !before.contains(&s.id) && s.tabs.len() == 2)
    })
    .await
    .context("observing external tab")?;
    handle.update(cx, |view, window, cx| -> Result<()> {
        let space = cx
            .global::<Monitor>()
            .space()
            .context("missing workspace")?;
        ensure!(
            space
                .tab()
                .is_some_and(|tab| tab.key() == space.tabs[0].key()),
            "external tab stole focus"
        );
        let key = space.tabs[1].key().clone();
        ensure!(view.select_rex_pane(&key, window, cx), "missing new shell");
        Ok(())
    })??;
    Ok(())
}
