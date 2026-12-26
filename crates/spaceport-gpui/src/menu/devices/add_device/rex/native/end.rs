// ABOUTME: End one disposable workspace from its confirmation, on a real Rex server.
// ABOUTME: Captures the question and the answer, one width per launch.
use super::*;
use crate::menu::Page;

/// Ends `session`, which the test created for this launch alone.
pub(super) async fn exercise(handle: Handle, cx: &mut AsyncApp, session: &str) -> Result<()> {
    let width = match std::env::var("SPACEPORT_REX_TEST_STEP")?.as_str() {
        "add" => 1280.,
        _ => 390.,
    };
    handle.update(cx, |_, window, _| window.resize(size(px(width), px(600.))))?;
    ensure!(
        handle.update(cx, |view, window, cx| view
            .select_rex_space(session, window, cx))?,
        "missing disposable workspace"
    );
    until(handle, cx, |cx| {
        Monitor::current(cx)
            .input_view()
            .is_some_and(|view| view.read(cx).live_frame().is_some())
    })
    .await
    .context("disposable terminal")?;
    capture(handle, cx, &format!("rex-end-before-{width:.0}")).await?;
    with_root(handle, cx, |view, window, cx| -> Result<()> {
        let target = Monitor::current(cx)
            .device
            .as_ref()
            .map(|device| device.as_str().to_owned());
        view.update(cx, |view, cx| {
            view.open_rex_end_confirmation(target.as_deref(), session, window, cx)
        });
        draw(window, cx);
        ensure!(
            view.read(cx).menu.page == Some(Page::ConfirmClose),
            "ending a workspace did not ask first"
        );
        Ok(())
    })?;
    capture(handle, cx, &format!("rex-end-question-{width:.0}")).await?;
    ensure!(
        cx.update(|cx| Monitor::current(cx).holds_session(session)),
        "the question ended the workspace"
    );
    with_root(handle, cx, |_, window, cx| {
        key("tab", window, cx)?;
        key("enter", window, cx)
    })?;
    until(handle, cx, |cx| {
        let monitor = Monitor::current(cx);
        monitor.operation().ticket().is_none() && !monitor.holds_session(session)
    })
    .await
    .context("Rex did not end the workspace")?;
    capture(handle, cx, &format!("rex-end-answer-{width:.0}")).await
}

/// Saves the window as `name` once its fades have settled.
async fn capture(handle: Handle, cx: &mut AsyncApp, name: &str) -> Result<()> {
    with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        Ok(())
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(260))
        .await;
    let image = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") else {
        return Ok(());
    };
    let root = std::path::PathBuf::from(root);
    ensure!(root.is_absolute(), "capture directory must be absolute");
    let path = root.join(format!("{name}.png"));
    cx.background_spawn(async move { image.save(path) }).await?;
    Ok(())
}
