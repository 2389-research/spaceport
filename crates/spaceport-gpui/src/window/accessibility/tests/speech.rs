// ABOUTME: Checks what the window announces for a screen reader, and when.
// ABOUTME: Drives the quiet period with the simulated clock, never a wall clock.
use super::*;
use crate::terminal::QUIET;
use spaceport_client::protocol::{CellData, FrameData};

const WIDTH: u16 = 80;
const HEIGHT: u16 = 24;

fn cell(symbol: &str) -> CellData {
    CellData {
        symbol: symbol.into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    }
}

/// Gives the fixture's surface `line` on its first row, at `revision`, as
/// output arriving would: the rows below it are blank.
fn write_line(view: &mut SpaceportWindow, line: &str, revision: u64) {
    let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
    surface.surface_revision = revision;
    let mut symbols: Vec<String> = line.chars().map(String::from).collect();
    symbols.resize(usize::from(WIDTH), " ".into());
    let mut cells: Vec<CellData> = symbols.iter().map(|symbol| cell(symbol)).collect();
    cells.resize(usize::from(WIDTH) * usize::from(HEIGHT), cell(" "));
    surface.frame = FrameData {
        width: WIDTH,
        height: HEIGHT,
        cells,
        cursor: None,
        hyperlinks: vec![],
        graphics: vec![],
    };
}

#[gpui::test]
fn nothing_is_announced_while_the_setting_is_off(cx: &mut TestAppContext) {
    let peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare(&peer, view, window, cx);
            assert!(!view.config.features.announce_output);
            write_line(view, "ready", 2);
            view.bell.queue(1);
            view.poll_speech(cx);
            assert_eq!(view.speech.current(), None);
            assert!(
                view.speech_wait.is_none(),
                "no wait is armed for a setting that is off"
            );
        })
    });
    cx.executor().advance_clock(QUIET);
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert_eq!(view.speech.current(), None, "quiet output stays silent");
            assert!(view.speech_wait.is_none());
        })
    });
}

#[gpui::test]
fn a_bell_is_announced_once_the_setting_is_on(cx: &mut TestAppContext) {
    let peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare(&peer, view, window, cx);
            view.config.features.announce_output = true;
            view.bell.queue(1);
            assert!(view.bell.arrived(), "the bell the daemon forwarded");
            view.poll_speech(cx);
            assert_eq!(
                view.speech.current().map(|spoken| spoken.text.as_str()),
                Some("Terminal bell")
            );
        })
    });
}

#[gpui::test]
fn output_is_announced_once_it_has_been_quiet(cx: &mut TestAppContext) {
    let peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare(&peer, view, window, cx);
            view.config.features.announce_output = true;
            write_line(view, "  build finished  ", 2);
            view.poll_speech(cx);
            assert_eq!(view.speech.current(), None, "output too fresh to speak");
            assert!(view.speech_wait.is_some(), "a wait is armed for the quiet");
        })
    });
    cx.executor().advance_clock(QUIET);
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert_eq!(
                view.speech.current().map(|spoken| spoken.text.as_str()),
                Some("build finished")
            );
            assert!(view.speech_wait.is_none());
        })
    });
}

#[gpui::test]
fn output_that_keeps_arriving_is_announced_once_it_stops(cx: &mut TestAppContext) {
    let peer = MockPeer::new();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare(&peer, view, window, cx);
            view.config.features.announce_output = true;
            write_line(view, "first", 2);
            view.poll_speech(cx);
        })
    });
    // Output changes again inside the quiet wait, so neither row is spoken
    // when the first wait ends.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            write_line(view, "second", 3);
            view.poll_speech(cx);
            assert_eq!(view.speech.current(), None);
        })
    });
    cx.executor().advance_clock(QUIET);
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert_eq!(
                view.speech.current().map(|spoken| spoken.text.as_str()),
                Some("second")
            );
        })
    });
}
