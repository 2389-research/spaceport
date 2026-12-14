// ABOUTME: Verifies real Core and Rex preference writes and restart-only native Settings behavior.
// ABOUTME: Captures private fixture windows without connecting to or starting Core.
use super::*;
use crate::config::preferences::Preference;

async fn settle(settings: WindowHandle<SettingsWindow>, cx: &mut AsyncApp) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if settings.update(cx, |view, _, _| !view.busy())? {
            return settings.update(cx, |view, _, _| {
                ensure!(
                    view.error.is_none(),
                    "Runtime preference save failed: {:?}",
                    view.error
                );
                Ok(())
            })?;
        }
        ensure!(
            Instant::now() < deadline,
            "Runtime preference write did not settle"
        );
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

async fn verify_rex(settings: WindowHandle<SettingsWindow>, cx: &mut AsyncApp) -> Result<()> {
    let frozen = cx.update(|cx| crate::rex_feature::enabled(cx));
    for saved in [!frozen, frozen] {
        settings.update(cx, |view, _, cx| {
            view.save_preference(Preference::RexEnabled(saved), cx)
        })?;
        settle(settings, cx).await?;
        let persisted = cx
            .background_spawn(async { Config::load_startup() })
            .await?;
        ensure!(
            persisted.rex_enabled == saved,
            "Rex preference was not persisted"
        );
        settings.update(cx, |view, _, cx| -> Result<()> {
            ensure!(
                view.config.rex_enabled == saved,
                "Settings did not reload Rex"
            );
            ensure!(
                crate::rex_feature::enabled(cx) == frozen,
                "Rex changed before restart"
            );
            Ok(())
        })??;
    }
    Ok(())
}

#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 107 lines")]
pub(crate) async fn verify(source: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    // The value the app session froze before Settings opens; saving a
    // preference may change the file, never the running session.
    let frozen = cx.update(|cx| crate::core_feature::enabled(cx));
    let theme = if std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_LIGHT").is_some() {
        "Catppuccin Latte" // i18n: data
    } else {
        "Catppuccin Mocha" // i18n: data
    };
    let config = source.update(cx, |view, _, _| {
        view.config.theme = theme.into();
        view.config.clone()
    })?;
    cx.background_spawn(async move { config.save_theme(theme) })
        .await?;
    let settings = open_settings(source, cx)
        .await
        .context("Core opt-in Settings window did not open")?;
    settings.update(cx, |view, _, _| view.section = Section::General)?;
    verify_rex(settings, cx).await?;
    for saved in [false, true, false] {
        settings.update(cx, |view, _, cx| {
            view.save_preference(Preference::HerdrCoreEnabled(saved), cx)
        })?;
        settle(settings, cx).await?;
        let persisted = cx
            .background_spawn(async { Config::load_startup() })
            .await?;
        ensure!(
            persisted.herdr_core_enabled == saved,
            "Core preference was not persisted"
        );
        settings.update(cx, |view, _, cx| -> Result<()> {
            ensure!(
                view.config.herdr_core_enabled == saved,
                "Settings did not reload its saved Core preference"
            );
            // D79 ships Core on by default, so what must hold is that saving
            // does not change the value this session froze, whichever it is.
            ensure!(
                crate::core_feature::enabled(cx) == frozen,
                "saving Core preference changed the running app"
            );
            // The hint shows exactly while the saved value differs from the
            // one this session froze, whichever way the difference goes.
            ensure!(
                crate::core_feature::restart_required(saved, cx) == (saved != frozen),
                "Core restart hint disagrees with startup"
            );
            Ok(())
        })??;
        if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
            let root = std::path::PathBuf::from(root);
            let theme = if std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_LIGHT").is_some() {
                "light"
            } else {
                "dark"
            };
            for width in [1280., 390., 960., 680.] {
                settings.update(cx, |_, window, _| window.resize(size(px(width), px(780.))))?;
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                settings.update(cx, |view, _, cx| {
                    if width == 390. {
                        view.scroll_to_row(catalog::GENERAL_HERDR_CORE.id, cx);
                    } else {
                        view.body_scroll.set_offset(Point::default());
                    }
                })?;
                let image = AnyWindowHandle::from(settings).update(cx, |_, window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                    window.render_to_image()
                })??;
                let path = root.join(format!(
                    "core-{theme}-{width:.0}-{}.png",
                    if saved { "pending" } else { "off" }
                ));
                cx.background_spawn(async move {
                    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
                    let mut png = Vec::new();
                    image.write_with_encoder(PngEncoder::new_with_quality(
                        &mut png,
                        CompressionType::Fast,
                        FilterType::Sub,
                    ))?;
                    std::fs::write(path, png)?;
                    anyhow::Ok(())
                })
                .await?;
            }
        }
    }
    source.update(cx, |view, window, cx| -> Result<()> {
        // Saving moves the file, never this session: the window still runs
        // whatever Core setting it started with (D79 ships it on).
        ensure!(
            view.core_enabled() == frozen,
            "source window changed runtime after saving"
        );
        if !frozen {
            view.config.herdr_2_terminals = true;
            view.live.missing_installation = true;
            view.poll_core_terminals(window, cx);
            ensure!(
                matches!(
                    view.core_terminals.hub.state(),
                    crate::core_terminals::State::Idle
                ),
                "disabled Core attempted a join or fallback"
            );
        }
        Ok(())
    })??;
    settings.update(cx, |_, window, _| window.remove_window())?;
    // i18n: data
    eprintln!("CORE OPT-IN native PASS: persisted edits, restart boundary and disabled fallback");
    Ok(())
}
