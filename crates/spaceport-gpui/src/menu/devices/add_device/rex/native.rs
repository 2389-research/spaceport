// ABOUTME: Exercise the existing native SSH form, restart and saved device against Linux Rex.
// ABOUTME: Keep screen inspection passive unless the test supplies both disposable panes.
use super::*;
use crate::smoke::{draw, key, with_root};
use anyhow::{Context as _, Result, ensure};
use std::time::{Duration, Instant};
mod end;
mod graphics;
mod hosts;
mod input;

type Handle = WindowHandle<SpaceportWindow>;

async fn until(handle: Handle, cx: &mut AsyncApp, ready: impl Fn(&App) -> bool) -> Result<()> {
    let window = handle.window_id();
    until_checked(handle, cx, |cx| {
        if let Some(monitor) = Monitor::try_current(cx)
            && monitor.stale_device().is_none()
            && std::env::var_os("SPACEPORT_REX_TEST_SESSION").is_some()
        {
            ensure!(
                !crate::rex::report(cx).is_some_and(|r| matches!(
                    r["selected"]["state"].as_str(),
                    Some("error" | "stale")
                )),
                "{}",
                monitor.pane_status(window, cx)
            );
        }
        Ok(ready(cx))
    })
    .await
}

async fn until_checked(
    handle: Handle,
    cx: &mut AsyncApp,
    check: impl Fn(&App) -> Result<bool>,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(55);
    loop {
        let done = handle.update(cx, |view, window, cx| -> Result<bool> {
            // The sidebar fixture pauses the live Herdr timer. Consume Rex frames only.
            crate::rex::input::poll(view, window, cx);
            if let Some(message) = &cx.global::<Devices>().error {
                anyhow::bail!("Device catalog or reconnect failed: {message}");
            }
            if let Some(message) = view
                .menu
                .device_setup
                .as_ref()
                .and_then(|f| f.error.as_ref())
            {
                anyhow::bail!("Add Device failed: {message}");
            }
            check(cx)
        })??;
        if done {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "Rex did not reach the expected state"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
}

async fn add(handle: Handle, cx: &mut AsyncApp, target: &str, label: &str) -> Result<()> {
    handle.update(cx, |view, window, cx| view.open_device_setup(window, cx))?;
    with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        key("ctrl-tab", window, cx)
    })?;
    if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
        let root = std::path::PathBuf::from(root);
        ensure!(root.is_absolute(), "capture directory must be absolute");
        for width in [1280., 390.] {
            handle.update(cx, |_, window, _| window.resize(size(px(width), px(600.))))?;
            cx.background_executor()
                .timer(Duration::from_millis(260))
                .await;
            let image = with_root(handle, cx, |_, window, cx| {
                draw(window, cx);
                window.render_to_image()
            })?;
            let path = root.join(format!("rex-add-{width:.0}.png"));
            cx.background_spawn(async move { image.save(path) }).await?;
        }
    }
    with_root(handle, cx, |view, window, cx| {
        let form = view
            .read(cx)
            .menu
            .device_setup
            .as_ref()
            .context("no Add Device form")?;
        ensure!(form.runtime == Runtime::Rex, "Rex choice missing");
        let fields = form.fields.clone();
        fields[0].update(cx, |f, cx| f.set_text_at(target, target.len(), cx));
        fields[1].update(cx, |f, cx| f.set_text_at(label, label.len(), cx));
        draw(window, cx);
        key("enter", window, cx)
    })
}

async fn capture_picker(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    if std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE").is_none() {
        return Ok(());
    }
    handle.update(cx, |view, window, cx| -> Result<()> {
        ensure!(view.open_menu(window, cx), "cannot open Devices");
        view.menu.anchor = view.sessions_anchor.get();
        view.menu.page = Some(crate::menu::Page::Devices);
        view.menu.selected = Some(0);
        Ok(())
    })??;
    input::capture_pane(handle, cx, "devices").await?;
    handle.update(cx, |view, window, cx| view.dismiss_menu(window, cx))?;
    Ok(())
}

impl Devices {
    pub(crate) async fn verify(handle: Handle, cx: &mut AsyncApp, target: String) -> Result<()> {
        handle.update(cx, |view, _, cx| -> Result<()> {
            ensure!(
                view.rex_enabled && view.core_enabled(),
                "both startup flags must be on (Rex {}, Core {})",
                view.rex_enabled,
                view.core_enabled()
            );
            ensure!(!Monitor::present(cx), "unexpected implicit connection");
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            Ok(())
        })??;
        if std::env::var("SPACEPORT_REX_TEST_STEP")? == "add" {
            // i18n: data
            add(handle, cx, &target, "Fixture").await?;
        } else {
            until(handle, cx, |cx| !cx.global::<Devices>().hosts.is_empty()).await?;
            handle.update(cx, |view, window, cx| -> Result<()> {
                let host = cx.global::<Devices>().hosts[0].clone();
                ensure!(
                    host.target == target && host.label == "Fixture",
                    "wrong saved device"
                );
                view.join_rex(
                    host.target.clone(),
                    host.label.clone(),
                    Some(host),
                    Keys::Person,
                    window,
                    cx,
                );
                Ok(())
            })??;
        }
        until(handle, cx, Monitor::present)
            .await
            .context("device connection")?;
        if let Ok(second) = std::env::var("SPACEPORT_REX_TEST_HOST_TWO") {
            return hosts::exercise(handle, cx, &target, &second).await;
        }
        if let Ok(session) = std::env::var("SPACEPORT_REX_TEST_ENDING") {
            end::exercise(handle, cx, &session).await?;
            handle.update(cx, |view, _, cx| view.disconnect_rex(&target, cx))?;
            cx.update(Devices::finish_input).await;
            return Self::check_saved(cx, &target);
        }
        capture_picker(handle, cx).await?;
        handle.update(cx, |view, window, cx| -> Result<()> {
            let monitor = Monitor::current(cx);
            ensure!(
                monitor.device.as_deref() == Some(target.as_str()),
                "unexpected host"
            );
            if let Ok(block) = std::env::var("SPACEPORT_REX_TEST_GRAPHICS") {
                let key = (
                    std::env::var("SPACEPORT_REX_TEST_SESSION")?.into(),
                    block.into(),
                );
                ensure!(view.select_rex_pane(&key, window, cx), "missing Pixel pane");
                return Ok(());
            }
            if let (Ok(session), Ok(block)) = (
                std::env::var("SPACEPORT_REX_TEST_SESSION"),
                std::env::var("SPACEPORT_REX_TEST_BLOCK"),
            ) {
                ensure!(
                    view.select_rex_space(&session, window, cx)
                        && view.rex_pane_key(cx) == Some((session.into(), block.into())),
                    "missing exact disposable terminal"
                );
                return Ok(());
            }
            let id = monitor
                .shown()
                .map(|drawn| drawn.key.clone())
                .context("missing terminal")?;
            ensure!(
                view.preview_rex_pane(&id, window, cx),
                "workspace not selectable"
            );
            Ok(())
        })??;
        if std::env::var_os("SPACEPORT_REX_TEST_GRAPHICS").is_some() {
            graphics::exercise(handle, cx).await?;
        } else if std::env::var_os("SPACEPORT_REX_TEST_BLOCK").is_some() {
            input::exercise(handle, cx).await?;
        } else {
            until(handle, cx, |cx| {
                crate::rex::report(cx).is_some_and(|r| {
                    r["selected"]["state"] == "live"
                        && r["selected"]["read_only"] == true
                        && r["selected"]["columns"].as_u64().is_some_and(|n| n > 0)
                })
            })
            .await
            .context("passive screen")?;
        }
        handle.update(cx, |view, _, cx| view.disconnect_rex(&target, cx))?;
        // The fixture exits directly, before normal app quit observers.
        cx.update(Devices::finish_input).await;
        Self::check_saved(cx, &target)
    }

    fn check_saved(cx: &mut AsyncApp, target: &str) -> Result<()> {
        ensure!(
            cx.update(|cx| Monitor::try_current(cx).is_some_and(|monitor| monitor
                .choosing_a_destination()
                && monitor.input_view().is_none())
                && Monitor::find(Some(target), cx).is_none()
                && cx
                    .global::<Devices>()
                    .hosts
                    .iter()
                    .any(|h| h.target == target)),
            "disconnect lost saved device"
        );
        let report = cx
            .update(|cx| crate::rex::report(cx))
            .context("missing saved device report")?;
        ensure!(
            report["state"] == "disconnected" && report["devices"][0]["target"] == target,
            "disconnect lost the saved CLI target"
        );
        // i18n: data
        eprintln!("Rex device PASS");
        Ok(())
    }
}
