// ABOUTME: Check the lines one device's abilities read as, including the grouped reasons.
// ABOUTME: Prove the panel and the doctor agree, and that a snapshot never implies typing.
use super::*;
use crate::rex::doctor::{abilities_of, proof};
use crate::rex::{Monitor, tests::sample};
use spaceport_control_protocol::protocol::rex::State;

/// One device's abilities, as the doctor reports them.
fn abilities(table: [(Action, Option<Refusal>); 6]) -> Vec<Ability> {
    table
        .into_iter()
        .map(|(action, refusal)| Ability { action, refusal })
        .collect()
}

#[test]
fn an_attached_device_offers_every_action_in_one_sentence() {
    let lines = lines(&abilities([
        (Action::Observe, None),
        (Action::Screens, None),
        (Action::Input, None),
        (Action::Resize, None),
        (Action::History, None),
        (Action::Create, None),
    ]));
    assert_eq!(
        lines.can,
        vec![
            fl!("rex-abilities-action-observe"),
            fl!("rex-abilities-action-screens"),
            fl!("rex-abilities-action-input"),
            fl!("rex-abilities-action-resize"),
            fl!("rex-abilities-action-history"),
            fl!("rex-abilities-action-create"),
        ]
    );
    assert!(lines.refused.is_empty());
}

#[test]
fn actions_that_share_a_missing_proof_are_named_once() {
    // A roster stands and a screen was sampled, but nothing is attached: the
    // three actions an attachment carries are refused together.
    let lines = lines(&abilities([
        (Action::Observe, None),
        (Action::Screens, None),
        (Action::Input, Some(Refusal::NoAttachment)),
        (Action::Resize, Some(Refusal::NoAttachment)),
        (Action::History, Some(Refusal::NoAttachment)),
        (Action::Create, None),
    ]));
    let separator = fl!("rex-abilities-list");
    assert_eq!(
        lines.can,
        vec![
            fl!("rex-abilities-action-observe"),
            fl!("rex-abilities-action-screens"),
            fl!("rex-abilities-action-create"),
        ]
    );
    assert_eq!(
        lines.refused,
        vec![fl!(
            "rex-abilities-refused",
            actions = [
                fl!("rex-abilities-action-input"),
                fl!("rex-abilities-action-resize"),
                fl!("rex-abilities-action-history"),
            ]
            .join(&separator),
            reason = fl!("rex-abilities-why-no-attachment")
        )]
    );
}

#[test]
fn a_stale_roster_refuses_creation_and_the_channels_it_ended() {
    // One line per missing proof, in the order its first action appears.
    let lines = lines(&abilities([
        (Action::Observe, None),
        (Action::Screens, Some(Refusal::NoSample)),
        (Action::Input, Some(Refusal::NoAttachment)),
        (Action::Resize, Some(Refusal::NoAttachment)),
        (Action::History, Some(Refusal::NoAttachment)),
        (Action::Create, Some(Refusal::StaleRoster)),
    ]));
    let separator = fl!("rex-abilities-list");
    assert_eq!(lines.can, vec![fl!("rex-abilities-action-observe")]);
    assert_eq!(
        lines.refused,
        vec![
            fl!(
                "rex-abilities-refused",
                actions = fl!("rex-abilities-action-screens"),
                reason = fl!("rex-abilities-why-no-sample")
            ),
            fl!(
                "rex-abilities-refused",
                actions = [
                    fl!("rex-abilities-action-input"),
                    fl!("rex-abilities-action-resize"),
                    fl!("rex-abilities-action-history"),
                ]
                .join(&separator),
                reason = fl!("rex-abilities-why-no-attachment")
            ),
            fl!(
                "rex-abilities-refused",
                actions = fl!("rex-abilities-action-create"),
                reason = fl!("rex-abilities-why-stale-roster")
            ),
        ]
    );
}

#[test]
fn a_device_that_offers_nothing_shows_the_reason_alone() {
    // Every action reports the same missing roster, so the reason stands
    // instead of naming the whole catalog in front of it.
    let lines = lines(&abilities([
        (Action::Observe, Some(Refusal::NoRoster)),
        (Action::Screens, Some(Refusal::NoRoster)),
        (Action::Input, Some(Refusal::NoRoster)),
        (Action::Resize, Some(Refusal::NoRoster)),
        (Action::History, Some(Refusal::NoRoster)),
        (Action::Create, Some(Refusal::NoRoster)),
    ]));
    assert!(lines.can.is_empty());
    assert_eq!(lines.refused, vec![fl!("rex-abilities-why-no-roster")]);
}

#[test]
fn typing_without_screens_is_offered_and_reading_them_is_not() {
    // The case a connected dot cannot show: keys reach a shell while the
    // screen exporter has painted nothing.
    let lines = lines(&abilities([
        (Action::Observe, None),
        (Action::Screens, Some(Refusal::NoSample)),
        (Action::Input, None),
        (Action::Resize, None),
        (Action::History, None),
        (Action::Create, None),
    ]));
    assert_eq!(
        lines.can,
        vec![
            fl!("rex-abilities-action-observe"),
            fl!("rex-abilities-action-input"),
            fl!("rex-abilities-action-resize"),
            fl!("rex-abilities-action-history"),
            fl!("rex-abilities-action-create"),
        ]
    );
    assert_eq!(
        lines.refused,
        vec![fl!(
            "rex-abilities-refused",
            actions = fl!("rex-abilities-action-screens"),
            reason = fl!("rex-abilities-why-no-sample")
        )]
    );
}

#[test]
fn every_action_and_refusal_has_a_name() {
    // A new variant cannot be added without landing in one of these.
    for each in [
        Action::Observe,
        Action::Screens,
        Action::Input,
        Action::Resize,
        Action::History,
        Action::Create,
    ] {
        assert!(!action(each).is_empty());
    }
    for each in [
        Refusal::NoRoster,
        Refusal::StaleRoster,
        Refusal::NoSample,
        Refusal::NoAttachment,
    ] {
        assert!(!reason(each).is_empty());
    }
}

#[gpui::test]
fn a_published_roster_proves_observation_and_never_typing(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let mut abilities = Vec::new();
    let mut unopened = None;
    cx.update(|cx| {
        abilities = abilities_of(Some(&monitor), cx);
        unopened = Some(proof(None, cx));
    });
    let refusal = |action| {
        abilities
            .iter()
            .find(|ability| ability.action == action)
            .and_then(|ability| ability.refusal)
    };
    // A verified live roster carries observation and creation, and neither
    // carries typing or a screen sample.
    assert_eq!(refusal(Action::Observe), None);
    assert_eq!(refusal(Action::Create), None);
    assert_eq!(refusal(Action::Input), Some(Refusal::NoAttachment));
    assert_eq!(refusal(Action::Resize), Some(Refusal::NoAttachment));
    assert_eq!(refusal(Action::Screens), Some(Refusal::NoSample));
    // A saved device this app run never opened has no channel at all.
    let Some(unopened) = unopened else {
        panic!("no proof for a device with no monitor")
    };
    assert!(!unopened.standing);
    assert_eq!(unopened.roster, State::Disconnected);
    assert_eq!((unopened.screens, unopened.input), (None, None));
    // The panel lists them in the order the doctor reports them.
    assert_eq!(
        abilities
            .iter()
            .map(|ability| ability.action)
            .collect::<Vec<_>>(),
        vec![
            Action::Observe,
            Action::Screens,
            Action::Input,
            Action::Resize,
            Action::History,
            Action::Create,
        ]
    );
}
