// ABOUTME: Refuse to paint a stalled screen export's last frame as live cells.
use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::{px, size};

fn frame(width: u16, height: u16) -> spaceport_backend::FrameData {
    let cell = spaceport_client::protocol::CellData {
        symbol: " ".into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    };
    spaceport_backend::FrameData {
        cells: vec![cell; usize::from(width) * usize::from(height)],
        width,
        height,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    }
}

#[gpui::test]
fn a_stalled_screen_export_shows_stale_instead_of_its_last_frame(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor {
            device: Some("fixture".into()),
            ..Monitor::default()
        };
        monitor.publish(spaces::workspace_sample());
        let (revision, key) = {
            let space = monitor
                .space()
                .unwrap_or_else(|| panic!("the fixture has a space"));
            let tab = space
                .tab()
                .unwrap_or_else(|| panic!("the fixture has a tab"));
            (space.revision, tab.key().clone())
        };
        monitor.screens.health = Some(Health::Live);
        monitor.screens.revision = revision;
        monitor.screens.frames.insert(key, Arc::new(frame(4, 2)));
        cx.set_global(monitor);
        fixture_window(window, cx)
    });
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("rex-pane-0").is_some(),
        "the Rex surface drew no pane"
    );
    assert!(
        cx.debug_bounds("rex-pane-reason").is_none(),
        "a live frame is drawn as cells, not as a reason"
    );
    cx.update(|_, cx| {
        cx.global_mut::<Monitor>().screens.health = Some(Health::Stale);
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("rex-pane-reason").is_some(),
        "a stalled export's last frame was painted as live cells"
    );
}
