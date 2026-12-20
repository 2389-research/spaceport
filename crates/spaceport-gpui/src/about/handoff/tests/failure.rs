//! A frame that cannot draw stops the handoff, and asking for a picture the
//! stage already shows does not ask the window to paint.

use super::*;

/// A failure stops the handoff: nothing is asked for again, the job slot and
/// the waiting request go, and the picture on the stage is given back.
#[test]
fn a_failed_handoff_asks_for_nothing_more() {
    let session = opened();
    let mut handoff = Handoff::default();
    let first = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the frame draws");
    handoff.accept(finished(first, destination()), Scratch::default());
    assert!(
        handoff
            .want(FrameInput::of(&session, 0.5), destination())
            .is_some(),
        "the fixture must have a job in flight"
    );
    handoff.fail();
    assert!(handoff.failed);
    assert!(
        handoff
            .want(FrameInput::of(&session, 1.), destination())
            .is_none(),
        "a failed handoff asked for another picture"
    );
    assert!(handoff.next().is_none(), "a failed handoff started a job");
    assert!(handoff.shown.is_none(), "a failed stage kept its picture");
    assert!(handoff.retired.len() == 1, "the picture was not retired");
}

/// A panic while drawing comes back as a typed failure rather than running
/// through the executor, and a failure the draw returns itself is kept.
#[test]
fn a_panicking_draw_is_a_failure() {
    assert!(matches!(
        draw::guarded(|| panic!("the scene panicked")),
        Err(Error::Panicked)
    ));
    assert!(matches!(
        draw::guarded(|| Err(Error::Picture)),
        Err(Error::Picture)
    ));
}

/// `request` answers whether the stage now shows something else: the first
/// frame's ground and a new look are changes the window must paint, while a
/// tick that keeps the look is not.
#[gpui::test]
fn request_answers_whether_the_stage_changed(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| FrameView::new());
    cx.update(|window, _| window.set_scale_factor(1.));
    let mut session = opened();
    let changed = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.request(&session, 0., stage(), window, cx)
        })
    });
    assert!(changed, "the first frame's ground is a change on the stage");
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let changed = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.request(&session, 0.5, stage(), window, cx)
        })
    });
    assert!(
        !changed,
        "a tick that keeps the look asked the window to paint"
    );
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    session.style = Style::Pixel;
    let changed = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.request(&session, 1., stage(), window, cx)
        })
    });
    assert!(changed, "a new look's ground did not ask for a paint");
}
