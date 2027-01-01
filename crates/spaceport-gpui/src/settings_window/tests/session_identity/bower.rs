// ABOUTME: Previews Bower's treatment 28 plate and folded tab in the Session identity Settings page.
// ABOUTME: Draws in a dark and a light theme without writing the file or moving the source window.
use super::*;

/// Stepping the treatment to 28 previews Bower's Atlas `volumeArt` `ix = 12`
/// (k = 27, Atlas class `t27`) plate: the 393 × 116 Arts and Crafts board with
/// its 60-tile botanical field, paper label and double gold border, and its
/// 28-unit mini `case 12` flower in the 26 px folded-tab art box, in both a
/// dark and a light theme, without writing the file or changing the source
/// window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_bower_in_both_themes(cx: &mut TestAppContext) {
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
                Treatment::new(crate::identity::bower::TREATMENT).unwrap(),
            )),
        );
        draw(cx);
        let plate = cx
            .debug_bounds("identity-preview-expanded")
            .unwrap_or_else(|| panic!("{name}: Bower's plate is painted"));
        assert_eq!(plate.size.width, px(393.), "{name}");
        assert_eq!(plate.size.height, px(116.), "{name}");
        assert!(
            cx.debug_bounds("identity-bower").is_some(),
            "{name}: the preview draws the tile and the label"
        );
        assert!(
            cx.debug_bounds("identity-bower-plate").is_some(),
            "{name}: the preview draws Bower's clipped plate"
        );
        assert!(
            cx.debug_bounds("identity-project").is_some(),
            "{name}: the preview draws the project line"
        );
        let tab = cx
            .debug_bounds("identity-preview-tab")
            .unwrap_or_else(|| panic!("{name}: the folded tab is painted"));
        assert!(tab.size.height >= px(32.), "{name}");
        assert!(
            tab.size.width >= px(148.) && tab.size.width <= px(240.),
            "{name}"
        );
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{name}: the folded tab draws its flower box"));
        assert_eq!(mark.size.width, px(26.), "{name}");
        assert_eq!(mark.size.height, px(26.), "{name}");
        assert!(
            cx.debug_bounds("identity-bower-tab").is_some(),
            "{name}: the folded tab draws its mini flower"
        );
        assert!(
            cx.debug_bounds("identity-bower-ring").is_some(),
            "{name}: the folded tab draws its gold ring"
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
