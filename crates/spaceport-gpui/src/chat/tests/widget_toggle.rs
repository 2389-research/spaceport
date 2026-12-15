//! A card's toggle is the app's switch, and a click on it flips only the
//! card's local value.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::SpaceportWindow;
use crate::chat::{prepared as prepared_body, widgets::Value};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use spaceport_client::ConnectTarget;
use spaceport_widgets::direction::{Direction, current, set};

/// The card's only control, a switch it can flip on its own.
const TOGGLE: &str = "```herdr-ui\n{\"components\":[\
        {\"type\":\"toggle\",\"id\":\"dry\",\"label\":\"Dry run\",\"value\":false}\
    ]}\n```";

/// The switch's stable id, which is also its debug selector.
const SWITCH: &str = "widget-w1:p1-1-0-0";

/// The card's local value for its toggle, or `None` until it is edited.
fn edited(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<Value> {
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("w1:p1").unwrap();
        let body = pane.prepared.body(EntryId(1)).unwrap();
        let prepared_body::Body::Message(parts) = body.as_ref() else {
            panic!("message");
        };
        let prepared_body::Part::Widget(document) = &parts[0] else {
            panic!("widget");
        };
        pane.widgets
            .form((EntryId(1), 0), document)
            .map(|form| form.values["dry"].clone())
    })
}

/// What the pane holds back for the next prompt; a card edit adds nothing.
fn resends(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> usize {
    view.update(cx, |view, _| {
        view.chats.pane_mut("w1:p1").unwrap().session.resend().len()
    })
}

#[gpui::test]
fn clicking_a_toggle_switch_flips_its_value_without_sending(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, TOGGLE)]),
        cx,
    );
    // The switch is the shared track alone: 20 px high and its 1.64 ratio
    // wide, with the field's label above it taking no clicks.
    let switch = cx.debug_bounds(SWITCH).expect("the toggle's switch");
    assert_eq!((switch.size.width, switch.size.height), (px(33.), px(20.)));
    // Skip the field's 7 px gap and click inside the 12 px “Dry run” label.
    cx.simulate_click(
        point(switch.center().x, switch.top() - px(7. + 6.)),
        Modifiers::default(),
    );
    poll(&view, &program, cx);
    assert_eq!(edited(&view, cx), None);
    for expected in [true, false] {
        let switch = cx.debug_bounds(SWITCH).expect("the toggle's switch");
        cx.simulate_click(switch.center(), Modifiers::default());
        poll(&view, &program, cx);
        assert_eq!(edited(&view, cx), Some(Value::Toggle(expected)));
    }
    assert_eq!(resends(&view, cx), 0);
}

#[gpui::test]
fn a_read_only_card_toggle_still_flips_only_its_local_value(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut message = snapshot(cursor(1, 0), vec![agent(1, TOGGLE)]);
    if let ServerMessage::Snapshot { transcript, .. } = &mut message {
        transcript.read_only = true;
    }
    let _stream = attach_with(&view, &program, message, cx);
    let switch = cx.debug_bounds(SWITCH).expect("the toggle's switch");
    cx.simulate_click(switch.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert_eq!(edited(&view, cx), Some(Value::Toggle(true)));
    assert_eq!(resends(&view, cx), 0);
}

/// The shared track draws and answers at the same scale right to left; the
/// card adds no positional style of its own, so a mirror needs nothing new.
#[gpui::test]
fn a_right_to_left_card_toggle_is_the_same_track_and_click(cx: &mut TestAppContext) {
    let previous = current();
    set(Direction::Rtl);
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, TOGGLE)]),
        cx,
    );
    let switch = cx.debug_bounds(SWITCH).expect("the toggle's switch");
    assert_eq!((switch.size.width, switch.size.height), (px(33.), px(20.)));
    cx.simulate_click(switch.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert_eq!(edited(&view, cx), Some(Value::Toggle(true)));
    assert_eq!(resends(&view, cx), 0);
    set(previous);
}
