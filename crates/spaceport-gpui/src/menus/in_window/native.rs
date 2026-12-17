//! Opt-in checks on a real Linux window, driven through GPUI's event dispatch.
//! This exercises native layout/painting, not compositor-delivered input or IME.

use super::*;
use anyhow::{Context as _, Result, ensure};
use std::time::Duration;

async fn settle(cx: &mut AsyncApp) {
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
}

/// Draws the frame the check that follows reads, instead of waiting on a
/// compositor frame callback a Wayland window may not get before it is
/// configured and visible.
fn paint(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    AnyWindowHandle::from(handle).update(cx, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })?;
    Ok(())
}

fn click(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    position: Point<Pixels>,
) -> Result<()> {
    AnyWindowHandle::from(handle).update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    Ok(())
}

fn key(handle: WindowHandle<SpaceportWindow>, key: &str, cx: &mut AsyncApp) -> Result<()> {
    AnyWindowHandle::from(handle).update(cx, |_, window, cx| {
        let event = KeyDownEvent {
            keystroke: spaceport_keymap::parse_keystroke(key)?,
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(event), cx);
        Ok(())
    })?
}

/// Entry: the application menu bar behind `HERDR_TEST_APPLICATION_MENUS`.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        crate::smoke::conclude(
            "APPLICATION MENUS native",
            "menu bar geometry, native clicks and keyboard reachability at two widths",
            run(handle, cx).await,
        );
    })
    .detach();
}

fn verify_open_menu(view: &SpaceportWindow, window: &Window) -> Result<()> {
    ensure!(
        view.menu.page == Some(Page::Application),
        "button did not open menu"
    );
    ensure!(view.menu.focus.is_focused(window), "menu lost focus");
    let crate::menu::Cover::Panel(panel) = view.menu.cover.get() else {
        anyhow::bail!("menu did not paint")
    };
    // The cover includes the eight-pixel shadow margin.
    ensure!(
        panel.right() <= window.viewport_size().width + px(8.),
        "dropdown horizontal overflow: {panel:?}, viewport {:?}, bar {:?}",
        window.viewport_size(),
        view.menu.application_bar.bar.get()
    );
    ensure!(
        panel.bottom() <= window.viewport_size().height + px(8.),
        "dropdown vertical overflow: {panel:?}, viewport {:?}, bar {:?}",
        window.viewport_size(),
        view.menu.application_bar.bar.get()
    );
    Ok(())
}

pub(crate) async fn run(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    for width in [1200., 360.] {
        handle.update(cx, |view, window, cx| {
            view.dismiss_menu(window, cx);
            view.sidebar_visible = false;
            window.resize(size(px(width), px(500.)));
            view.focus.focus(window, cx);
            cx.notify();
        })?;
        settle(cx).await;
        // The bar geometry is measured on a paint; draw the resized frame
        // here rather than waiting for a compositor frame the window may not
        // get before it is configured and visible.
        paint(handle, cx)?;
        let button = handle.update(cx, |view, window, _| -> Result<_> {
            let bar = view.menu.application_bar.bar.get();
            ensure!(bar.size.width > px(0.), "menu bar was not painted");
            ensure!(
                bar.right() <= window.viewport_size().width,
                "menu bar overflow: width={width} bar={bar:?} viewport={:?}",
                window.viewport_size()
            );
            let buttons = view.menu.application_bar.buttons.borrow();
            ensure!(
                buttons.len()
                    == if width < 560. {
                        1
                    } else {
                        super::super::menus(&view.config).len()
                    }
            );
            for button in buttons.iter() {
                ensure!(
                    button.left() >= bar.left() && button.right() <= bar.right(),
                    "heading clipped"
                );
            }
            buttons.first().copied().context("menu button missing")
        })??;
        click(handle, cx, button.center())?;
        settle(cx).await;
        if width < 560. {
            key(handle, "enter", cx)?;
            settle(cx).await;
        }
        // Wayland paints only after the compositor's first configure, which can
        // arrive seconds after the window opens, and a hidden window gets no
        // frame callback at all. Draw the frame the check reads instead of
        // waiting on a frame the compositor may never request.
        paint(handle, cx)?;
        handle.update(cx, |view, window, _| verify_open_menu(view, window))??;
        let before = handle.update(cx, |view, _, _| view.input_probe)?;
        key(handle, "a", cx)?;
        key(handle, "down", cx)?;
        key(handle, "up", cx)?;
        key(handle, "enter", cx)?; // About, from the shared native menu action.
        settle(cx).await;
        handle.update(cx, |view, window, cx| -> Result<()> {
            ensure!(
                view.menu.page == Some(Page::About),
                "menu action did not dispatch"
            );
            ensure!(
                view.input_probe.text == before.text && view.input_probe.keys == before.keys,
                "menu leaked terminal input"
            );
            view.dismiss_menu(window, cx);
            Ok(())
        })??;
        settle(cx).await;
        key(handle, "f10", cx)?;
        settle(cx).await;
        key(handle, "escape", cx)?;
        handle.update(cx, |view, window, _| -> Result<()> {
            ensure!(
                view.menu.page.is_none() && view.focus.is_focused(window),
                "dismissal lost focus"
            );
            Ok(())
        })??;
    }
    crate::menu::verify_shortcut_editor(handle, cx).await
}
