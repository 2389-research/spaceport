use super::*;
use crate::config::Theme;
use crate::contrast::Contrast;

/// A load resolves its theme on a worker, reading the system contrast there.
/// When the contrast asked for has risen by the time the load lands, the
/// window paints the loaded config's level, not the one it resolved against.
#[gpui::test]
fn a_load_that_resolved_lower_contrast_repaints_at_the_loaded_level(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let Some(nord) = Theme::builtin("Nord") else {
        panic!("missing built-in Nord theme");
    };
    let config = crate::config::Config {
        contrast: Contrast::High,
        theme: "Nord".into(),
        ..Default::default()
    };
    let resolved = nord.clone();
    view.update(cx, |view, cx| {
        view.load_gui_config_with(
            move || {
                let keymap = crate::config::keymap(&config)?;
                Ok((config, keymap, resolved))
            },
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.theme, nord.with_contrast(Contrast::High));
        assert!(view.notices.is_none());
    });
}
