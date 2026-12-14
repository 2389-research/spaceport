// ABOUTME: Exercises what a link that stopped answering leaves on the screen.
// ABOUTME: The last frame stays readable while its input target is refused, never replayed.
use crate::MobileError;
use crate::MobileView;
use crate::tests::park_peer::peer;

fn screen(view: &MobileView) -> Option<String> {
    view.terminal.as_ref().map(|terminal| {
        terminal
            .cells
            .iter()
            .map(|cell| cell.symbol.as_str())
            .collect()
    })
}

#[test]
fn a_dead_link_keeps_the_last_screen_and_refuses_its_old_target() {
    let (session, _socket) = peer();
    let last = session.poll(0).expect("the accepted surface is readable");
    let target = last.input_target.clone().expect("the surface owns input");
    let last_screen = screen(&last).expect("the last frame is visible");
    assert!(!last.disconnected);

    // What a probe that misses its deadline ends in.
    session.disconnect();

    let retained = session.poll(0).expect("the last screen stays readable");
    assert!(retained.disconnected);
    assert_eq!(screen(&retained), Some(last_screen));
    assert!(
        retained.input_target.is_none(),
        "a dead link has no live input owner"
    );
    assert!(matches!(
        session.send_text(target, "replayed".into()),
        Err(MobileError::Disconnected)
    ));
}
