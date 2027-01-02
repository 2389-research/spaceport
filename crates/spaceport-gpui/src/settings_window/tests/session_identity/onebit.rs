// ABOUTME: Previews One Bit's treatment 50 plate and folded title strip in the Session identity Settings page.
// ABOUTME: Draws in a dark and a light theme without writing the file or moving the source window.
use super::*;

/// Stepping the treatment to 50 previews One Bit's Atlas `vintageArt` plate:
/// the 327 × 96 Macintosh System 1 white plate over its dotted three-unit
/// shadow, with its 2 px black outline, title hatch and clearing, centred pixel
/// project, bank-0 desktop object in its two-value case, host, `#n` tag,
/// arrows and watch, and the folded strip with its 23 × 20 title well and
/// object at 0.84×, in both a dark and a light theme, without writing the file
/// or changing the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_onebit_in_both_themes(cx: &mut TestAppContext) {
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
                Treatment::new(crate::identity::onebit::TREATMENT).unwrap(),
            )),
        );
        draw(cx);
        let plate = cx
            .debug_bounds("identity-preview-expanded")
            .unwrap_or_else(|| panic!("{name}: One Bit's plate is painted"));
        assert_eq!(plate.size.width, px(327.), "{name}");
        assert_eq!(plate.size.height, px(96.), "{name}");
        assert!(
            cx.debug_bounds("identity-onebit").is_some(),
            "{name}: the preview draws the plate canvas"
        );
        assert!(
            cx.debug_bounds("identity-project").is_some(),
            "{name}: the preview draws the project"
        );
        assert!(
            cx.debug_bounds("identity-host").is_some(),
            "{name}: the preview draws the host"
        );
        assert!(
            cx.debug_bounds("identity-ordinal").is_some(),
            "{name}: the preview draws the tag"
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
            .unwrap_or_else(|| panic!("{name}: the folded tab draws its title well"));
        assert_eq!(mark.size.width, px(23.), "{name}");
        assert_eq!(mark.size.height, px(20.), "{name}");
        assert!(
            cx.debug_bounds("identity-onebit-tab").is_some(),
            "{name}: the folded tab draws its strip"
        );
        assert!(
            cx.debug_bounds("identity-onebit-icon").is_some(),
            "{name}: the folded tab draws its object"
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
