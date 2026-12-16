//! Which session and which reading one confirmed answer may reach.

use super::*;
use crate::briefing_confirmation::Refusal as ConfirmationRefusal;
use spaceport_client::session_key::Match;

/// The facts one handoff starts from, so each case changes one and leaves the
/// rest agreeing with the fixture confirmation.
struct Handoff {
    answer: Answer,
    key: Key,
    request: BriefingRequest,
}

impl Handoff {
    /// The fixture answer, its request and the key of the session it was
    /// reviewed in.
    fn new() -> Self {
        Self {
            answer: answered(),
            key: session_key(),
            request: request(),
        }
    }

    /// The review a case hands over for the fixture answer.
    fn confirmed(&self) -> Held {
        held(self.request.clone(), self.answer.clone())
    }

    /// The target reading that agrees with the fixture confirmation.
    fn target(&self) -> Target<'_, &'static str, u32, &'static str, Incarnation, Action> {
        target(&self.key, Some(&self.request), &self.answer)
    }
}

#[test]
fn an_answer_cannot_reach_another_session_with_the_same_question_id() {
    let handoff = Handoff::new();
    let mut other = chat_naming(survey(), Some("beef"));
    let refused = Answers::default()
        .answer(&mut other, handoff.confirmed(), handoff.target(), 10)
        .unwrap_err();
    assert!(
        matches!(refused, Refusal::Identity(Match::Stale)),
        "another provider session is another conversation, whatever its question id"
    );
    assert!(nothing_queued(&mut other));
}

#[test]
fn an_answer_cannot_reach_another_host_or_pane() {
    let handoff = Handoff {
        key: session_key_on("host-2", "pane-1"),
        ..Handoff::new()
    };
    let mut session = chat(survey());
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), handoff.target(), 10)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Confirmation(ConfirmationRefusal::Session(Match::Stale))
        ),
        "the key the review was made in cannot move to another host or pane"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn an_answer_cannot_reach_a_replacement_conversation_in_the_same_terminal() {
    let handoff = Handoff {
        key: session_key_naming("beef"),
        ..Handoff::new()
    };
    let mut session = chat(survey());
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), handoff.target(), 10)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Confirmation(ConfirmationRefusal::Session(Match::Terminal))
        ),
        "the same pane holding another conversation is not the review"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_session_that_names_no_conversation_is_refused() {
    for session in [None, Some(" ")] {
        let handoff = Handoff::new();
        let mut other = chat_naming(survey(), session);
        let refused = Answers::default()
            .answer(&mut other, handoff.confirmed(), handoff.target(), 10)
            .unwrap_err();
        assert!(matches!(refused, Refusal::Identity(Match::Terminal)));
        assert!(nothing_queued(&mut other));
    }
}

#[test]
fn a_provider_identity_with_no_session_names_nothing() {
    for session in ["", " "] {
        assert!(
            ProviderIdentity::new(session, epoch(), INCARNATION).is_none(),
            "an absent provider session id proves only a terminal"
        );
    }
    assert!(ProviderIdentity::new(SESSION_ID, epoch(), INCARNATION).is_some());
}

#[test]
fn an_answer_cannot_reach_a_conversation_the_review_did_not_name() {
    // The caller's reading agrees with the session itself: the same live
    // question, the same place and the same provider process, and the key names
    // the conversation the session holds. Only the review names another one,
    // and that is the one fact that decides where the answer would land.
    let request = request();
    let answer = answered();
    let key = session_key_naming("beef");
    let mut session = chat_naming(survey(), Some("beef"));
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            target(&key, Some(&request), &answer),
            10,
        )
        .unwrap_err();
    assert!(
        matches!(refused, Refusal::Identity(Match::Stale)),
        "the reviewed provider session is another conversation, whatever the live reading agrees on"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn an_answer_cannot_reach_a_session_restarted_after_the_review() {
    // The live reading agrees with the session on every fact it states; the
    // review was made in another stream epoch, so the program started or
    // reloaded the session under the words the person read.
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let restart = uuid::Uuid::from_u128(2);
    let reviewed = held_in(
        identity_at(restart),
        REVISION,
        handoff.request.clone(),
        handoff.answer.clone(),
    );
    let refused = Answers::default()
        .answer(&mut session, reviewed, handoff.target(), 10)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Epoch { live, reviewed }
                if live == epoch() && reviewed == restart
        ),
        "the stream epoch the review was made in is the one that decides"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_reconnected_connection_ends_the_review() {
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let mut target = handoff.target();
    target.generation = ConnectionGeneration::new(5);
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Generation)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_replacement_question_with_the_same_id_is_refused() {
    let mut session = chat(Question {
        message: "Fixture survey, revised".into(),
        ..survey()
    });
    let handoff = Handoff::new();
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), handoff.target(), 10)
        .unwrap_err();
    assert!(
        matches!(refused, Refusal::Confirmation(ConfirmationRefusal::Edited)),
        "the words the person read are not the words waiting now"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_deadline_that_moved_ends_the_review() {
    let handoff = Handoff::new();
    let live = BriefingRequest::new(survey(), 4, Some(20)).expect("the fixture survey fits");
    let mut session = chat(survey());
    let mut target = handoff.target();
    target.request = Some(&live);
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Edited)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn another_provider_process_ends_the_review() {
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let other = Incarnation(10);
    let mut target = handoff.target();
    target.incarnation = other;
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Incarnation)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn an_action_the_detail_no_longer_offers_is_refused() {
    const OTHER_ACTION: Action = Action::Other;
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let mut target = handoff.target();
    target.action = &OTHER_ACTION;
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Action)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_payload_the_detail_no_longer_holds_is_refused() {
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let other = Answer::Decline;
    let mut target = handoff.target();
    target.payload = &other;
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Payload)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_request_the_source_no_longer_carries_is_withdrawn() {
    let handoff = Handoff::new();
    let mut session = chat(survey());
    let mut target = handoff.target();
    target.request = None;
    let refused = Answers::default()
        .answer(&mut session, handoff.confirmed(), target, 10)
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Withdrawn { request } if request == QuestionId(7)
    ));
    assert!(nothing_queued(&mut session));
}
