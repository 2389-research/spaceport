// ABOUTME: Click between live Herdr 1 and Rex sessions in the same Mac sidebar.
// ABOUTME: Verify Herdr shell identity and keyboard isolation after returning from Rex.
use crate::{
    SpaceportWindow,
    rex::{Health, Monitor},
    sidebar::{
        native_tests::{HostArrows, Target},
        workspace_label,
    },
    smoke::{
        clear_probes, conclude, draw, has_output, key, probe, shell_ready, type_text, with_root,
    },
};
use anyhow::{Context as _, Result, ensure};
use gpui::*;
use std::time::{Duration, Instant};

type Handle = WindowHandle<SpaceportWindow>;

pub(super) fn start(handle: Handle, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "Rex workspaces",
            "native workspace clicks, Rex screen, isolated keys and unchanged Herdr shell",
            verify(handle, cx).await,
        );
    })
    .detach();
}

async fn until(
    handle: Handle,
    cx: &mut AsyncApp,
    label: &str,
    ready: impl Fn(&SpaceportWindow, &App) -> bool,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if with_root(handle, cx, |view, window, cx| {
            draw(window, cx);
            let host = view.read(cx);
            ensure!(
                host.notices.is_none() && host.live.notices.is_none(),
                "notice while waiting for {label}: {:?} {:?}",
                host.notices,
                host.live.notices
            );
            Ok(ready(host, cx))
        })? {
            return Ok(());
        }
        if Instant::now() >= deadline {
            let status = with_root(handle, cx, |view, _, cx| {
                let host = view.read(cx);
                Ok((
                    host.live.status.is_connected(),
                    host.navigation_ready(),
                    crate::rex::report(cx)
                        .map(|v| (v["state"].clone(), v["selected"]["state"].clone())),
                ))
            })?;
            anyhow::bail!(
                "timed out waiting for {label}, Herdr connected/ready and Rex roster/screen states {status:?}"
            );
        }
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
}

fn click(handle: Handle, cx: &mut AsyncApp, rex: bool) -> Result<()> {
    let (target, point) = with_root(handle, cx, |view, window, cx| {
        clear_probes(cx);
        cx.default_global::<HostArrows>().0.clear();
        draw(window, cx);
        let herdr = view
            .read(cx)
            .live
            .snapshot
            .as_ref()
            .and_then(|s| s.workspaces.iter().find(|w| w.focused))
            .context("missing focused Herdr workspace")?;
        let local = probe(cx, workspace_label(herdr, false))?.bounds.center();
        let remote = cx
            .global::<HostArrows>()
            .0
            .get("rex-row-0")
            .context("missing Rex workspace alongside Herdr")?
            .center();
        ensure!(local.y != remote.y, "workspace rows overlap");
        Ok((Target::acquire(window)?, if rex { remote } else { local }))
    })?;
    target.click(point.x.to_f64(), point.y.to_f64())
}

fn herdr_line(handle: Handle, cx: &mut AsyncApp, command: &str) -> Result<()> {
    with_root(handle, cx, |view, window, cx| {
        draw(window, cx);
        ensure!(
            view.read(cx).rex_space_id(cx).is_none(),
            "Rex still selected"
        );
        ensure!(
            view.read(cx).focus.is_focused(window),
            "Herdr lost keyboard focus"
        );
        type_text(command, view, window, cx)?;
        key("enter", window, cx)
    })
}

async fn verify(handle: Handle, cx: &mut AsyncApp) -> Result<()> {
    until(handle, cx, "both backends", |host, cx| {
        host.navigation_ready()
            && host
                .live
                .surface
                .as_ref()
                .is_some_and(|s| shell_ready(&s.frame))
            && Monitor::try_current(cx).is_some_and(|m| {
                m.session.health() == Health::Live
                    && m.observation.as_ref().is_some_and(|o| !o.spaces.is_empty())
            })
    })
    .await?;
    herdr_line(handle, cx, r#"mixed=$$; echo MIXED"_READY""#)?;
    until(handle, cx, "Herdr shell marker", |host, _| {
        host.live
            .surface
            .as_ref()
            .is_some_and(|s| has_output(&s.frame, "MIXED_READY") && shell_ready(&s.frame))
    })
    .await?;
    click(handle, cx, true)?;
    until(handle, cx, "Rex screen", |host, cx| {
        let monitor = Monitor::current(cx);
        monitor.shown().is_some_and(|drawn| {
            let space = drawn.space;
            host.rex_pane_key(cx)
                .and_then(|k| monitor.screen(&k, space.revision))
                .is_some_and(|frame| has_output(frame, "SPACEPORT-BEFORE 界"))
        })
    })
    .await?;
    with_root(handle, cx, |view, window, cx| {
        let before = view.read(cx).input_probe;
        for ch in "mixed=leaked".chars() {
            window.dispatch_keystroke(
                Keystroke {
                    modifiers: Modifiers::default(),
                    key: ch.to_string(),
                    key_char: Some(ch.to_string()),
                },
                cx,
            );
        }
        window.dispatch_keystroke(spaceport_keymap::parse_keystroke("enter")?, cx);
        let after = view.read(cx).input_probe;
        ensure!(
            (before.keys, before.text) == (after.keys, after.text),
            "Rex keys reached Herdr"
        );
        Ok(())
    })?;
    click(handle, cx, false)?;
    until(handle, cx, "Herdr focus", |host, cx| {
        host.rex_space_id(cx).is_none()
            && host.navigation_ready()
            && host
                .live
                .surface
                .as_ref()
                .is_some_and(|s| shell_ready(&s.frame))
    })
    .await?;
    herdr_line(handle, cx, r#"test "$mixed" = "$$" && echo MIXED"_BACK""#)?;
    until(handle, cx, "original Herdr shell", |host, _| {
        host.live
            .surface
            .as_ref()
            .is_some_and(|s| has_output(&s.frame, "MIXED_BACK"))
    })
    .await
}
