// ABOUTME: Previews Sprite's treatment 04 plate and folded tab in the Session identity Settings page.
// ABOUTME: Draws without writing the file or moving the source window.
use super::*;

/// Stepping the treatment to 04 previews Sprite's 368 × 103 stepped chassis
/// and its creature at the expanded size, without writing the file or changing
/// the source window's own treatment.
#[gpui::test]
fn stepping_the_treatment_previews_sprite(cx: &mut TestAppContext) {
    let store = Store::new();
    let source = source_with_focused_pane(cx);
    let weak = cx_update_weak(cx, &source);
    let io = store.io();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.session_identity_io = Some(io);
        view.section = Section::SessionIdentity;
        window.focus(&view.focus, cx);
        view
    });
    cx.simulate_resize(size(px(960.), px(1400.)));
    draw(cx);
    report(
        &view,
        cx,
        Report::Preview(SessionIdentityChange::Treatment(
            Treatment::new(crate::identity::sprite::TREATMENT).unwrap(),
        )),
    );
    draw(cx);
    let sprite = cx
        .debug_bounds("identity-preview-expanded")
        .unwrap_or_else(|| panic!("Sprite's preview is painted"));
    assert_eq!(sprite.size.width, px(368.));
    assert_eq!(sprite.size.height, px(103.));
    assert!(
        cx.debug_bounds("identity-sprite-chassis").is_some(),
        "the preview draws Sprite's stepped chassis"
    );
    assert!(
        cx.debug_bounds("identity-sprite").is_some(),
        "the preview draws Sprite's creature"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Sprite draws no Waybill stub"
    );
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
