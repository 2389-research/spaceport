//! A press in a split chat gives its composer or reader the keyboard and
//! activates its pane on that same press while Herdr still names the left
//! pane focused.

use super::*;
use crate::{SpaceportWindow, sidebar::layout_tests::full_draw, window::MockPeer};
use gpui::{
    Bounds, Context, Entity, EntityInputHandler as _, Modifiers, TestAppContext, VisualTestContext,
    Window,
};
use spaceport_client::{
    ConnectTarget,
    protocol::{PaneSurfaceFrame, SurfaceRect},
};

/// Two Herdr chats side by side, with Herdr's focus on the left one.
fn attached(
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    MockPeer,
    Vec<Peer>,
    Program,
    &mut VisualTestContext,
) {
    let (view, mock, cx) = overlay::open(cx, ConnectTarget::Local);
    let program = Program::new();
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.focused_pane_id = Some("w1:p1".into());
        let mut second_agent = snapshot.agents[0].clone();
        second_agent.pane_id = "w1:p2".into();
        second_agent.focused = false;
        snapshot.agents.push(second_agent);
        let mut second_pane = snapshot.panes[0].clone();
        second_pane.pane_id = "w1:p2".into();
        second_pane.focused = false;
        snapshot.panes.push(second_pane);
    });
    // Draw once so the window settles its cell grid, then split the mock
    // daemon's surface at that size.
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    view.update(cx, |view, _| {
        let surface = Arc::make_mut(view.live.surface.as_mut().unwrap());
        surface.frame.width = view.options.surface_size.cols;
        surface.frame.height = view.options.surface_size.rows;
        let width = surface.frame.width;
        let height = surface.frame.height;
        let left = SurfaceRect {
            x: 0,
            y: 0,
            width: width / 2,
            height,
        };
        let right = SurfaceRect {
            x: width / 2,
            y: 0,
            width: width - width / 2,
            height,
        };
        let mut first = surface.panes[0].clone();
        first.rect = left;
        first.inner_rect = left;
        first.focused = true;
        let mut second = first.clone();
        second.pane_id = "w1:p2".into();
        second.rect = right;
        second.inner_rect = right;
        second.focused = false;
        surface.panes = vec![first, second];
    });
    let path = program.path.clone();
    let poll = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.poll_chats_with(
                    &mut |_, since| {
                        crate::chat::link::Link::start(path.clone(), since).map_err(Error::from)
                    },
                    window,
                    cx,
                );
            });
            full_draw(window, cx).clear(cx);
        });
    };
    poll(cx);
    let mut peers = Vec::new();
    for _ in 0..2 {
        let (mut stream, _) = program.accept();
        send(&mut stream, &welcome());
        send(
            &mut stream,
            &snapshot(cursor(1, 0), vec![agent(1, "Reply")]),
        );
        peers.push(stream);
    }
    wait_until(|| {
        poll(cx);
        view.read_with(cx, |view, _| {
            ["w1:p1", "w1:p2"].into_iter().all(|pane| {
                view.chats
                    .pane(pane)
                    .is_some_and(|chat| chat.available() && chat.composer.is_some())
            })
        })
    });
    (view, mock, peers, program, cx)
}

fn activation(view: &SpaceportWindow, pane: &str) -> crate::state::SurfaceActivation {
    crate::state::SurfaceActivation {
        request: "focus".into(),
        boot: view.live.snapshot.as_ref().unwrap().boot_id.clone(),
        focus: Some(crate::NavigationTarget::Pane(pane.into())),
        active: true,
    }
}

/// The keyboard on `pane`'s transcript, and a focus change to it in flight.
fn read_in(
    view: &mut SpaceportWindow,
    pane: &str,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) {
    let focus = view.chats.pane(pane).unwrap().text_focus.clone().unwrap();
    window.focus(&focus, cx);
    let fence = crate::state::activation::Fence::for_test(activation(view, pane), None);
    view.live.activation = fence;
}

fn reading(view: &SpaceportWindow, pane: &str, window: &Window) -> bool {
    view.chats
        .pane(pane)
        .is_some_and(|chat| chat.reading(window))
}

/// Once the daemon has landed the change, the snapshot and a coherent surface
/// name the right pane focused and the activation fence settles.
fn land(view: &mut SpaceportWindow, surface: &Arc<PaneSurfaceFrame>, pane: &str) {
    let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
    snapshot.focused_pane_id = Some(pane.into());
    for entry in &mut snapshot.panes {
        entry.focused = entry.pane_id == pane;
    }
    let mut next = (**surface).clone();
    for entry in &mut next.panes {
        entry.focused = entry.pane_id == pane;
    }
    view.live.surface = Some(Arc::new(next));
    view.live
        .activation
        .transition(crate::state::activation::Transition::Reset(None));
}

#[gpui::test]
fn clicking_the_field_activates_its_pane_and_keeps_the_caret(cx: &mut TestAppContext) {
    for terminal in [false, true] {
        let (view, _mock, _peers, _program, cx) = attached(cx);
        if terminal {
            // The left pane shows its terminal with the keyboard on it.
            cx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.set_chat_raw("w1:p1", true, window, cx);
                });
                let focus = view.read_with(cx, |view, _| view.focus.clone());
                window.focus(&focus, cx);
            });
        }
        let composer = view.read_with(cx, |view, _| {
            view.chats.pane("w1:p2").unwrap().composer.clone().unwrap()
        });
        composer.update(cx, |input, cx| input.set_text_at("drft", 0, cx));
        let left = view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").unwrap().composer.clone().unwrap()
        });
        let surface = view.read_with(cx, |view, _| view.live.surface.clone().unwrap());
        // Queue focus changes behind the same barrier as a live daemon.
        view.update(cx, |view, _| {
            view.live.supports_surface = true;
            *view.endpoints[0].connection.inbox.lock().unwrap() = view.live.clone();
            assert!(view.input_ready());
        });
        let caret = cx.update(|window, cx| {
            full_draw(window, cx).clear(cx);
            if terminal {
                assert!(view.read(cx).focus.is_focused(window));
            } else {
                assert!(
                    left.read(cx).focus.is_focused(window),
                    "the left chat held the keyboard before the press"
                );
            }
            composer.update(cx, |input, cx| {
                input
                    .bounds_for_range(2..2, Bounds::default(), window, cx)
                    .unwrap()
            })
        });
        cx.simulate_click(caret.center(), Modifiers::default());
        cx.update(|window, cx| {
            assert_eq!(
                view.read(cx)
                    .live
                    .activation
                    .request()
                    .and_then(|activation| activation.focus.clone()),
                Some(crate::NavigationTarget::Pane("w1:p2".into()))
            );
            view.update(cx, |view, cx| view.poll_chats(window, cx));
            assert!(
                composer.read(cx).focus.is_focused(window),
                "Herdr has not answered yet: the composer keeps the keyboard"
            );
            assert!(!left.read(cx).focus.is_focused(window));
        });
        cx.simulate_input("a");
        assert_eq!(
            composer.read_with(cx, |input, _| input.text().to_owned()),
            "draft"
        );
        // Once the daemon lands the focus change, typing stays in the composer.
        view.update(cx, |view, _| land(view, &surface, "w1:p2"));
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.poll_chats(window, cx));
            assert!(composer.read(cx).focus.is_focused(window));
            assert!(!left.read(cx).focus.is_focused(window));
        });
    }
}

#[gpui::test]
fn a_selection_in_another_chat_keeps_the_keyboard_while_its_focus_lands(cx: &mut TestAppContext) {
    let (view, _mock, _peers, _program, cx) = attached(cx);
    let surface = view.read_with(cx, |view, _| view.live.surface.clone().unwrap());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            read_in(view, "w1:p2", window, cx);
            view.poll_chats(window, cx);
            assert!(
                reading(view, "w1:p2", window),
                "Herdr has not answered yet: the reader keeps the keyboard"
            );
            land(view, &surface, "w1:p2");
            view.poll_chats(window, cx);
            assert!(
                reading(view, "w1:p2", window),
                "Herdr landed the change on the pane holding the keyboard"
            );
        })
    });
}

#[gpui::test]
fn a_failed_or_other_focus_change_takes_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, _mock, _peers, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            read_in(view, "w1:p2", window, cx);
            let mut failed =
                crate::state::activation::Fence::for_test(activation(view, "w1:p2"), None);
            failed.transition(crate::state::activation::Transition::Rejected("focus"));
            view.live.activation = failed;
            view.poll_chats(window, cx);
            assert!(!reading(view, "w1:p2", window), "the change failed");

            read_in(view, "w1:p2", window, cx);
            let elsewhere =
                crate::state::activation::Fence::for_test(activation(view, "w1:p1"), None);
            view.live.activation = elsewhere;
            view.poll_chats(window, cx);
            assert!(!reading(view, "w1:p2", window), "headed elsewhere");

            read_in(view, "w1:p2", window, cx);
            view.live.activation = crate::state::activation::Fence::default();
            view.poll_chats(window, cx);
            assert!(!reading(view, "w1:p2", window), "nothing in flight");
        })
    });
}

/// A chat that ends while its focus change is still in flight does not keep
/// the keyboard: its composer is no longer on screen to type into, so the
/// tick hands the keys back as it did before the landing guard.
#[gpui::test]
fn an_ended_chat_does_not_hold_the_keyboard_while_its_focus_lands(cx: &mut TestAppContext) {
    let (view, _mock, mut peers, program, cx) = attached(cx);
    let path = program.path.clone();
    let poll = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.poll_chats_with(
                    &mut |_, since| {
                        crate::chat::link::Link::start(path.clone(), since).map_err(Error::from)
                    },
                    window,
                    cx,
                );
            });
            full_draw(window, cx).clear(cx);
        });
    };
    let composer = view.read_with(cx, |view, _| {
        view.chats.pane("w1:p2").unwrap().composer.clone().unwrap()
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| read_in(view, "w1:p2", window, cx));
    });
    // The chat's program ends for good while its focus change is in flight.
    // Both peers are told: the order the window links them is its own.
    for peer in &mut peers {
        send(
            peer,
            &ServerMessage::Bye {
                reason: ByeReason::Version { supported: 0 },
            },
        );
    }
    wait_until(|| {
        poll(cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p2")
                .is_none_or(|pane| !pane.available())
        })
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.poll_chats(window, cx));
        assert!(
            !composer.read(cx).focus.is_focused(window),
            "the ended chat's composer does not keep the keyboard"
        );
    });
}

/// A barrier the full queue refused is still on its way to the pane the user
/// put the keyboard on: it is sent again, so the keyboard stays until it lands.
#[gpui::test]
fn a_queue_refused_focus_change_still_keeps_the_keyboard(cx: &mut TestAppContext) {
    let (view, _mock, _peers, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            read_in(view, "w1:p2", window, cx);
            let boot = view.live.snapshot.as_ref().unwrap().boot_id.clone();
            view.live.activation = crate::state::activation::Fence::Retry {
                boot,
                focus: Some(crate::NavigationTarget::Pane("w1:p2".into())),
            };
            view.poll_chats(window, cx);
            assert!(
                reading(view, "w1:p2", window),
                "the refused barrier names this pane and is sent again"
            );
        })
    });
}

/// A barrier the daemon acknowledged but has not yet projected onto the
/// surface still keeps the keyboard on the pane the user put it on.
#[gpui::test]
fn an_acknowledged_focus_change_still_keeps_the_keyboard(cx: &mut TestAppContext) {
    let (view, _mock, _peers, _program, cx) = attached(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let focus = view
                .chats
                .pane("w1:p2")
                .unwrap()
                .text_focus
                .clone()
                .unwrap();
            window.focus(&focus, cx);
            view.live.activation =
                crate::state::activation::Fence::for_test(activation(view, "w1:p2"), Some(7));
            assert!(
                matches!(
                    view.live.activation,
                    crate::state::activation::Fence::Acknowledged { .. }
                ),
                "the fence is acknowledged and not opened"
            );
            view.poll_chats(window, cx);
            assert!(
                reading(view, "w1:p2", window),
                "acknowledged is not landed: the reader keeps the keyboard"
            );
        })
    });
}

/// The bar's field holds the keyboard while Herdr focuses another pane: the
/// keyboard follows the daemon's focus rather than staying in a bar drawn over
/// a pane nobody is looking at, as it does for a composer or a reader.
#[gpui::test]
fn a_search_field_gives_the_keyboard_back_when_herdr_focus_moves(cx: &mut TestAppContext) {
    let (view, _mock, _peers, _program, cx) = attached(cx);
    let surface = view.read_with(cx, |view, _| view.live.surface.clone().unwrap());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_chat_search("w1:p1", window, cx);
            assert!(
                view.chats.pane("w1:p1").unwrap().search.focused(window, cx),
                "the bar's field took the keyboard"
            );
            land(view, &surface, "w1:p2");
            view.poll_chats(window, cx);
            assert!(
                !view.chats.pane("w1:p1").unwrap().search.focused(window, cx),
                "the bar gave the keyboard back"
            );
            assert!(
                view.chats
                    .pane("w1:p2")
                    .unwrap()
                    .focus_handles(cx)
                    .any(|focus| focus.is_focused(window)),
                "the pane Herdr now focuses has it"
            );
        })
    });
}
