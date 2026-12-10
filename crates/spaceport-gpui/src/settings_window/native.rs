// ABOUTME: Checks native Settings controls inside isolated GUI fixtures.
// ABOUTME: Captures real windows and verifies input, layout and persistence behavior.
//! Native checks run only inside live_gui's isolated HOME/XDG fixture process.
// i18n: migrated
use super::*;
use crate::sidebar::native_tests::Target;
use anyhow::{Context as _, Result, bail, ensure};
use std::time::{Duration, Instant};

pub(crate) mod branding;
pub(crate) mod core_opt_in;
mod fonts;
mod themes;
mod window_close;
use fonts::verify_fonts;
use themes::verify_themes;
pub(crate) use window_close::verify_native_close;

/// Opens Settings from `source` and waits for the window, since the app opens
/// it a turn after the call that asked for it (gpui 0.3.0 returns a task).
pub(super) async fn open_settings(
    source: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<WindowHandle<SettingsWindow>> {
    let weak = source.update(cx, |_, _, cx| cx.entity().downgrade())?;
    cx.update(|cx| open_with(weak, cx, |view, _, cx| view.initialize_controls(cx)));
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let opened = cx.update(|cx| {
            cx.windows()
                .into_iter()
                .find_map(|window| window.downcast::<SettingsWindow>())
        });
        if let Some(opened) = opened {
            return Ok(opened);
        }
        ensure!(Instant::now() < deadline, "Settings window did not open");
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

/// Where the Sidebar page painted, after the section rows.
pub(super) const SIDEBAR_PAGE: usize = Section::ALL.len();

/// The section rows, by index in `Section::ALL`, then the Sidebar page.
#[derive(Default)]
struct Layout([Option<Bounds<Pixels>>; SIDEBAR_PAGE + 1]);
impl Global for Layout {}

pub(super) fn probe(index: usize) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, _, cx| {
            cx.default_global::<Layout>().0[index] = Some(bounds);
        },
    )
    .absolute()
    .size_full()
}

#[cfg(feature = "integration-test")]
async fn capture_settings(
    settings: WindowHandle<SettingsWindow>,
    extension: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let Some(path) = std::env::var_os("HERDR_TEST_SETTINGS_CAPTURE") else {
        return Ok(());
    };
    let path = std::path::PathBuf::from(path).with_extension(extension);
    ensure!(
        path.is_absolute(),
        "HERDR_TEST_SETTINGS_CAPTURE must be absolute"
    );
    let deadline = Instant::now() + Duration::from_secs(3);
    let image = loop {
        let image =
            AnyWindowHandle::from(settings).update(cx, |root, window, cx| -> Result<_> {
                let view = root
                    .downcast::<SettingsWindow>()
                    .map_err(|_| anyhow::anyhow!("unexpected Settings root"))?;
                if view.read(cx).busy() || view.read(cx).native_font_search(cx).4 {
                    return Ok(None);
                }
                ensure!(
                    view.read(cx).section != Section::Fonts
                        || view.read(cx).config.theme == "Catppuccin Latte",
                    "font capture lost its light theme draft"
                );
                // Inspect readiness, draw, and capture without yielding to the watcher.
                window.draw(cx).clear(cx);
                Ok(Some(window.render_to_image()?))
            })??;
        if let Some(image) = image {
            break image;
        }
        ensure!(
            Instant::now() < deadline,
            "native Settings capture did not settle"
        );
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    };
    let printed_path = path.clone();
    cx.background_executor()
        .spawn(async move {
            use image::codecs::png::{CompressionType, FilterType, PngEncoder};
            let mut png = Vec::new();
            // Avoid adaptive filtering's debug-build cost inside the native fixture budget.
            image.write_with_encoder(PngEncoder::new_with_quality(
                &mut png,
                CompressionType::Fast,
                FilterType::Sub,
            ))?;
            std::fs::write(path, png).context("save native Settings capture")?;
            anyhow::Ok(())
        })
        .await?;
    // i18n: data
    eprintln!("SIDEBAR Settings GPU capture: {}", printed_path.display());
    Ok(())
}

#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "2026-11-27 baseline: complexity 27, 282 lines"
)]
pub(crate) async fn verify_native(
    source: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
) -> Result<()> {
    #[cfg(feature = "integration-test")]
    let capture = std::env::var_os("HERDR_TEST_SETTINGS_CAPTURE").map(std::path::PathBuf::from);
    let before = source.update(cx, |view, _, _| view.input_probe)?;
    AnyWindowHandle::from(source).update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        ensure!(
            window.dispatch_keystroke(Keystroke::parse("cmd-,")?, cx),
            "Settings shortcut was not handled"
        );
        Ok(())
    })??;
    let deadline = Instant::now() + Duration::from_secs(3);
    let settings = loop {
        let settings = cx.update(|cx| {
            cx.windows()
                .into_iter()
                .find_map(|window| window.downcast::<SettingsWindow>())
        });
        if let Some(settings) = settings
            && settings.update(cx, |view, _, _| !view.persistence.loading())?
        {
            break settings;
        }
        ensure!(
            Instant::now() < deadline,
            "standalone Settings open/load timed out (window opened: {}, source: {:?})",
            settings.is_some(),
            source.update(cx, |view, window, _| (
                view.menu.page,
                view.focus.is_focused(window),
                view.input_probe,
                view.theme_save_in_flight(),
            ))?
        );
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    };
    settings.update(cx, |view, window, _| -> Result<()> {
        ensure!(
            view.error.is_none() && !view.persistence.saving() && view.focus.is_focused(window),
            "Settings load/focus mismatch: {:?}",
            view.error
        );
        Ok(())
    })??;
    let source_actions = source.update(cx, |view, _, _| view.input_probe.actions)?;

    for expected in [size(px(680.), px(560.)), size(px(960.), px(780.))] {
        settings.update(cx, |_, window, _| window.resize(expected))?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while !settings.update(cx, |_, window, _| window.viewport_size() == expected)? {
            ensure!(
                Instant::now() < deadline,
                "Settings resize to {expected:?} timed out"
            );
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
        }
        for (index, section) in Section::ALL.iter().copied().enumerate() {
            // A short window scrolls the category list; bring this one into view.
            AnyWindowHandle::from(settings)
                .update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
            settings.update(cx, |view, _, cx| {
                view.navigation_scroll.scroll_to_item(section.nav_item());
                cx.notify();
            })?;
            let (target, bounds) =
                AnyWindowHandle::from(settings).update(cx, |root, window, cx| -> Result<_> {
                    window.draw(cx).clear(cx);
                    let bounds = cx.global::<Layout>().0[index]
                        .context("missing Settings category paint")?;
                    let list = root
                        .downcast::<SettingsWindow>()
                        .map_err(|_| anyhow::anyhow!("unexpected Settings root"))?
                        .read(cx)
                        .navigation_scroll
                        .bounds();
                    ensure!(
                        bounds.top() >= list.top() - px(1.)
                            && bounds.bottom() <= list.bottom() + px(1.),
                        "Settings category {index} not scrolled into view: {bounds:?} in {list:?}"
                    );
                    Ok((Target::acquire(window)?, bounds))
                })??;
            target.click(
                f64::from(f32::from(bounds.center().x)),
                f64::from(f32::from(bounds.center().y)),
            )?;
            let deadline = Instant::now() + Duration::from_secs(2);
            while !settings.update(cx, |view, _, _| view.section == section)? {
                ensure!(
                    Instant::now() < deadline,
                    "native category click {section:?} timed out"
                );
                cx.background_executor()
                    .timer(Duration::from_millis(10))
                    .await;
            }
            AnyWindowHandle::from(settings).update(cx, |root, window, cx| -> Result<()> {
                window.draw(cx).clear(cx);
                let view = root
                    .downcast::<SettingsWindow>()
                    .map_err(|_| anyhow::anyhow!("unexpected Settings root"))?;
                let view = view.read(cx);
                let body = view.body_scroll.bounds();
                ensure!(
                    (body.left() - px(184.)).abs() < px(1.)
                        && (body.right() - expected.width).abs() < px(1.),
                    "Settings body width at {expected:?}/{section:?}: {body:?}"
                );
                ensure!(
                    body.top() >= px(crate::titlebar::HEIGHT)
                        && body.bottom() <= expected.height - px(36.)
                        && body.size.height > px(400.),
                    "Settings body height: {body:?}"
                );
                // Categories may scroll out of a short window's list, but never
                // overlap, leave the list's column, or shrink.
                let list = view.navigation_scroll.bounds();
                ensure!(
                    list.top() >= px(crate::titlebar::HEIGHT) && list.bottom() <= body.bottom(),
                    "Settings category list escapes the window: {list:?}"
                );
                let mut bottom = None;
                for (index, bounds) in cx.global::<Layout>().0[..Section::ALL.len()]
                    .iter()
                    .enumerate()
                {
                    let bounds = bounds.context("unpainted sidebar category")?;
                    ensure!(
                        bounds.left() >= px(0.)
                            && bounds.right() <= body.left()
                            && bottom.is_none_or(|bottom| bounds.top() >= bottom)
                            && bounds.size.height >= px(28.),
                        "Settings category {index} clipped/overlapped: {bounds:?}"
                    );
                    bottom = Some(bounds.bottom());
                }
                ensure!(
                    !view.persistence.saving(),
                    "navigation started a settings write"
                );
                Ok(())
            })??;
            if section == Section::Fonts {
                verify_fonts(settings, source, expected, cx).await?;
            }
            #[cfg(feature = "integration-test")]
            if std::env::var_os("HERDR_TEST_SETTINGS_CAPTURE").is_some()
                && matches!(section, Section::Sidebar | Section::General)
            {
                let extension = match (section, expected.width == px(960.)) {
                    (Section::Sidebar, true) => Some("sidebar.png"),
                    (Section::Sidebar, false) => Some("sidebar-narrow.png"),
                    (_, true) => Some("general.png"),
                    _ => None,
                };
                if let Some(extension) = extension {
                    // Example hosts so the shot shows swatch rows: a draft
                    // only, discarded below, so the sandbox file is untouched.
                    let seeded = section == Section::Sidebar;
                    settings.update(cx, |view, _, cx| {
                        if seeded {
                            let mut intent = SidebarIntent::of(&view.config);
                            intent.style.hosts.insert("Personal".into(), 0x3a4a6b); // i18n: data
                            intent.style.hosts.insert("Work".into(), 0x5a3a3a); // i18n: data
                            view.preview_sidebar(intent, cx);
                        }
                        view.body_scroll.set_offset(Point::default());
                        cx.notify();
                    })?;
                    let captured = capture_settings(settings, extension, cx).await;
                    if seeded {
                        settings.update(cx, |view, _, cx| view.discard_sidebar_draft(cx))?;
                    }
                    captured?;
                }
            }
            if section == Section::Theme {
                let columns = if expected.width == px(960.) { 4 } else { 2 };
                if columns == 2 {
                    settings.update(cx, |view, _, cx| {
                        view.body_scroll.set_offset(point(px(0.), px(-250.)));
                        cx.notify();
                    })?;
                }
                let deadline = Instant::now() + Duration::from_secs(3);
                loop {
                    let ready = AnyWindowHandle::from(settings).update(
                        cx,
                        |root, window, cx| -> Result<_> {
                            window.draw(cx).clear(cx);
                            let view = root
                                .downcast::<SettingsWindow>()
                                .map_err(|_| anyhow::anyhow!("unexpected Settings root"))?;
                            let view = view.read(cx);
                            let cards = view.native_theme_cards(cx);
                            // The unfiltered catalog scrolls to the saved theme.
                            let first = cards
                                .iter()
                                .map(|card| card.0)
                                .filter(|index| index % columns == 0)
                                .min()
                                .unwrap_or(0);
                            let bounds: Option<Vec<_>> = (first..=first + columns)
                                .map(|index| {
                                    cards.iter().find(|card| card.0 == index).map(|card| card.1)
                                })
                                .collect();
                            let Some(bounds) = bounds.filter(|_| !view.busy()) else {
                                return Ok(false);
                            };
                            // The outer body may clip the grid at the narrow size.
                            // Check row geometry, not containment in that viewport.
                            for pair in bounds[..columns].windows(2) {
                                ensure!(
                                    (pair[0].top() - pair[1].top()).abs() < px(1.)
                                        && pair[0].right() < pair[1].left()
                                        && pair[0].size.width > px(0.),
                                    "Settings grid is not {columns} columns at {expected:?}: {bounds:?}"
                                );
                            }
                            ensure!(
                                (bounds[columns].left() - bounds[0].left()).abs() < px(1.)
                                    && bounds[columns].top() >= bounds[0].bottom(),
                                "Settings grid card {columns} did not wrap at {expected:?}: {bounds:?}"
                            );
                            Ok(true)
                        },
                    )??;
                    if ready {
                        break;
                    }
                    ensure!(
                        Instant::now() < deadline,
                        "Settings grid geometry did not settle at {expected:?}"
                    );
                    cx.background_executor()
                        .timer(Duration::from_millis(10))
                        .await;
                }
                #[cfg(feature = "integration-test")]
                if columns == 4 && std::env::var_os("HERDR_TEST_SETTINGS_CAPTURE").is_some() {
                    let deadline = Instant::now() + Duration::from_secs(5);
                    while !settings.update(cx, |view, _, _| view.grid_ready())? {
                        ensure!(
                            Instant::now() < deadline,
                            "Settings theme palettes did not load before capture"
                        );
                        cx.background_executor()
                            .timer(Duration::from_millis(10))
                            .await;
                    }
                    settings.update(cx, |view, _, cx| {
                        view.body_scroll.set_offset(Point::default());
                        cx.notify();
                    })?;
                    capture_settings(settings, "theme.png", cx).await?;
                }
            }
        }
    }
    let (filtered, unfiltered) = verify_themes(
        settings,
        source,
        #[cfg(feature = "integration-test")]
        capture,
        cx,
    )
    .await?;
    source.update(cx, |view, window, _| -> Result<()> {
        let after = view.input_probe;
        if view.menu.page.is_some()
            || !view.focus.is_focused(window)
            || before.text != after.text
            || before.keys != after.keys
            || source_actions != after.actions
        {
            bail!("Settings affected source input/focus or started a save");
        }
        Ok(())
    })??;
    eprintln!(
        // i18n: data
        "SIDEBAR native standalone settings PASS: all {} category clicks and bounds at 680x560/960x780, 2/4-column theme grid, native Nord search {filtered}/{unfiltered} and clear, native Nord card click, singleton Cmd-comma, isolated Cmd-W; theme draft live across windows without config writes; final theme persisted on close in sandbox",
        Section::ALL.len()
    );
    Ok(())
}
