// ABOUTME: Checks native local-control actions without a profile or personal daemon.
// ABOUTME: Captures fresh window frames and verifies popup input and focus isolation.
use crate::menu::Page;
use crate::smoke::*;
use crate::{Command, SpaceportWindow};
use anyhow::{Result, bail};
use gpui::*;
use std::time::Duration;

#[path = "smoke_local_controls/close_prompt.rs"]
mod close_prompt;
#[path = "smoke_local_controls/tab_card.rs"]
mod tab_card;
#[path = "smoke_local_controls/links.rs"]
mod links;

/// Entry: the local actions, their popup isolation, and the About box.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "LOCAL CONTROLS native",
            "local actions, popup isolation and focus at two sizes",
            verify(handle, cx).await,
        );
    })
    .detach();
}

pub(super) async fn verify(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    #[cfg(target_os = "macos")]
    if let Ok(target) = std::env::var("SPACEPORT_REX_TEST_HOST") {
        return crate::menu::devices::RexDevices::verify(handle, cx, target).await;
    }
    let light = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_LIGHT").is_some();
    #[cfg(target_os = "macos")]
    if std::env::var_os("SPACEPORT_REX_PREVIEW").is_some() {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !cx.update(|cx| {
            crate::rex::Monitor::try_current(cx)
                .is_some_and(|monitor| {
                    monitor.session.health() == crate::rex::Health::Live
                        && monitor
                            .observation
                            .as_ref()
                            .is_some_and(|o| !o.rows.is_empty())
                })
        }) {
            if std::time::Instant::now() >= deadline {
                bail!("No live Rex rows for capture")
            }
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
        }
    }
    handle.update(cx, |view, window, cx| -> Result<()> {
        view.focus.focus(window, cx);
        view.theme = if light {
            view.config.theme_named("Catppuccin Latte", true)? // i18n: data
        } else {
            crate::config::Theme::default()
        };
        view.theme_light = light;
        cx.notify();
        Ok(())
    })??;
    let capture = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE");
    let extra = capture.as_ref().map(|_| [1280., 390.]);
    for width in [800., 360.].into_iter().chain(extra.into_iter().flatten()) {
        handle.update(cx, |_, window, _| window.resize(size(px(width), px(600.))))?;
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        if let Some(root) = capture.as_ref() {
            capture_frame(handle, cx, root, width, light).await?;
        }
        for (command, expected) in [
            (Command::Keybinds, Page::Keybinds),
            (Command::About, Page::About),
        ] {
            with_root(handle, cx, |view, window, cx| -> Result<()> {
                view.update(cx, |view, cx| view.command(command, window, cx));
                draw(window, cx);
                let before = view.read(cx).input_probe;
                if view.read(cx).menu.page != Some(expected) {
                    bail!("native local action {command:?} did not open {expected:?}");
                }
                view.update(cx, |view, cx| view.command(Command::Tab, window, cx));
                window.dispatch_keystroke(spaceport_keymap::parse_keystroke("escape")?, cx);
                let state = view.read(cx);
                if state.menu.page.is_some()
                    || state.input_probe.text != before.text
                    || state.input_probe.keys != before.keys
                    || state.input_probe.actions != before.actions
                    || !state.focus.is_focused(window)
                {
                    bail!("native local action {command:?} leaked input or lost focus");
                }
                Ok(())
            })?;
        }
    }
    verify_theme_opens_settings(handle, cx).await?;
    about::verify(handle, cx).await?;
    #[cfg(target_os = "macos")]
    crate::settings_window::capture_branding(handle, cx).await?;
    #[cfg(target_os = "macos")]
    crate::settings_window::verify_core_opt_in(handle, cx).await?;
    if !cx
        .background_spawn(async { crate::diagnostics::flush(Duration::from_secs(2)) })
        .await
    {
        bail!("native local-controls diagnostics did not flush");
    }
    Ok(())
}

/// The theme command leaves the popup shell: it opens Settings rather than a
/// menu page, so the window count grows and no page holds this window. The
/// Settings window it opened is closed again so the Fonts capture after this
/// gets its own window initialised to the Fonts specimen.
async fn verify_theme_opens_settings(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before: Vec<_> = cx.update(|cx| cx.windows());
    with_root(handle, cx, |view, window, cx| -> Result<()> {
        view.update(cx, |view, cx| view.command(Command::Themes, window, cx));
        draw(window, cx);
        if view.read(cx).menu.page.is_some() {
            bail!("theme command opened a menu page");
        }
        Ok(())
    })?;
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let opened = loop {
        if let Some(opened) = cx
            .update(|cx| cx.windows())
            .into_iter()
            .find(|window| !before.contains(window))
        {
            break opened;
        }
        if std::time::Instant::now() >= deadline {
            bail!("theme command did not open Settings");
        }
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    };
    opened.update(cx, |_, window, _| window.remove_window())?;
    Ok(())
}

async fn capture_frame(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    root: &std::ffi::OsStr,
    width: f32,
    light: bool,
) -> Result<()> {
    let pixels = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let root = std::path::PathBuf::from(root);
    if !root.is_absolute() {
        bail!("local-controls capture root must be absolute");
    }
    let theme = if light { "light" } else { "dark" };
    let path = root.join(format!("{theme}-{width:.0}.png"));
    cx.background_spawn(async move { pixels.save(&path) })
        .await?;
    if std::env::var_os("SPACEPORT_REX_PREVIEW").is_none() {
        let name = format!("{theme}-{width:.0}");
        tab_card::verify(handle, cx, &root, &name).await?;
        links::verify(handle, cx, &root, &name).await?;
        close_prompt::verify(handle, cx, &root, &name).await?;
    }
    if width != 800. && width != 360. && std::env::var_os("SPACEPORT_REX_PREVIEW").is_none() {
        let target = handle.update(cx, |view, window, cx| {
            // Exercise the normal local catalog in this daemon-free fixture only.
            let target = std::mem::replace(
                &mut view.endpoints[0].connection.target,
                spaceport_client::ConnectTarget::Local,
            );
            view.open_device_setup(window, cx);
            target
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(260))
            .await;
        let form = with_root(handle, cx, |view, window, cx| -> Result<_> {
            draw(window, cx);
            let image = (view.read(cx).menu.page == Some(Page::AddDevice))
                .then(|| window.render_to_image())
                .transpose()?;
            view.update(cx, |view, cx| {
                view.dismiss_menu(window, cx);
                view.endpoints[0].connection.target = target;
            });
            Ok(image)
        })?;
        if let Some(image) = form {
            let path = root.join(format!("{theme}-add-{width:.0}.png"));
            cx.background_spawn(async move { image.save(&path) })
                .await?;
        }
    }
    Ok(())
}
