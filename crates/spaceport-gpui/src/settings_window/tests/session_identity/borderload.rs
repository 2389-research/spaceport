// ABOUTME: Previews Border Load's treatment 47 plate and folded title strip in the Session identity Settings page.
// ABOUTME: Draws in a dark and a light theme without writing the file or moving the source window.
use super::*;

/// Stepping the treatment to 47 previews Border Load's Atlas `vintageArt`
/// plate: the 366 × 104 ZX Spectrum plate with its black loading border, white
/// display paper, black project header, diagonal rainbow corner, PET glyph,
/// oversized host, `TAB ` line and folded strip with its reversed pet, reserved
/// rainbow corner and shared line, in both a dark and a light theme, without
/// writing the file or changing the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_borderload_in_both_themes(cx: &mut TestAppContext) {
    let mut expanded = Vec::new();
    for name in ["Default", "Catppuccin Latte"] {
        let store = Store::new();
        let source = source_with_focused_pane(cx);
        let weak = cx_update_weak(cx, &source);
        let io = store.io();
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let (view, cx) = cx.add_window_view(move |window, cx| {
            let mut view = SettingsWindow::new(weak, cx);
            view.session_identity_io = Some(io);
            view.section = Section::SessionIdentity;
            view.theme = theme;
            window.focus(&view.focus, cx);
            view
        });
        cx.simulate_resize(size(px(960.), px(1400.)));
        draw(cx);
        report(
            &view,
            cx,
            Report::Preview(SessionIdentityChange::Treatment(
                Treatment::new(crate::identity::borderload::TREATMENT).unwrap(),
            )),
        );
        draw(cx);
        let plate = cx
            .debug_bounds("identity-preview-expanded")
            .unwrap_or_else(|| panic!("{name}: Border Load's plate is painted"));
        assert_eq!(plate.size.width, px(366.), "{name}");
        assert_eq!(plate.size.height, px(104.), "{name}");
        assert!(
            cx.debug_bounds("identity-borderload").is_some(),
            "{name}: the preview draws the loading border canvas"
        );
        assert!(
            cx.debug_bounds("identity-project").is_some(),
            "{name}: the preview draws the project"
        );
        assert!(
            cx.debug_bounds("identity-host").is_some(),
            "{name}: the preview draws the host line"
        );
        assert!(
            cx.debug_bounds("identity-ordinal").is_some(),
            "{name}: the preview draws the ordinal on the TAB line"
        );
        let tab = cx
            .debug_bounds("identity-preview-tab")
            .unwrap_or_else(|| panic!("{name}: the folded tab is painted"));
        assert!(tab.size.height >= px(32.), "{name}");
        assert!(
            tab.size.width >= px(148.) && tab.size.width <= px(240.),
            "{name}: {}",
            tab.size.width
        );
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{name}: the folded tab draws its pet box"));
        assert_eq!(mark.size.width, px(26.), "{name}");
        assert_eq!(mark.size.height, px(26.), "{name}");
        assert!(
            cx.debug_bounds("identity-borderload-tab").is_some(),
            "{name}: the folded tab draws its strip"
        );
        assert!(
            cx.debug_bounds("identity-borderload-icon").is_some(),
            "{name}: the folded tab draws its reversed pet"
        );
        assert!(
            cx.debug_bounds("identity-borderload-corner").is_some(),
            "{name}: the folded tab draws its rainbow corner"
        );
        expanded.push(plate);
        assert!(
            store.writes.lock().unwrap().is_empty(),
            "a preview writes nothing"
        );
        assert_eq!(
            source
                .read_with(cx, |source, _| source.config.session_identity.treatment)
                .unwrap_or_else(|_| panic!("the source window is alive")),
            Treatment::CALLSIGN,
            "the source window keeps its saved treatment"
        );
    }
    assert_eq!(expanded[0], expanded[1], "both themes draw the same plate");
}
