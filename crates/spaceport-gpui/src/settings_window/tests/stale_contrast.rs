use super::*;
use crate::config::Theme;
use crate::contrast::Contrast;

/// Settings paints the appearance a load brought. A load that resolved its
/// theme before the config's contrast rose must not keep the lower level.
#[gpui::test]
fn a_reload_repaints_at_the_contrast_its_config_names(cx: &mut TestAppContext) {
    let main = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| main.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    let (view, cx) = cx.add_window_view(|_, cx| SettingsWindow::new(weak, cx));
    let Some(nord) = Theme::builtin("Nord") else {
        panic!("missing built-in Nord theme");
    };
    view.update(cx, |view, cx| {
        let mut loaded = fixture();
        loaded.config.contrast = Contrast::High;
        loaded.config.theme = "Nord".into();
        loaded.theme = nord.clone();
        view.apply_loaded(Ok(loaded), cx);
        assert_eq!(view.theme, nord.with_contrast(Contrast::High));
    });
}
