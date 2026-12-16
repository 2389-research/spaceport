//! Which request a session's conclusion settles, and which it must not.

use super::*;
use crate::link::WriteOutcome;
use crate::session::Refusal as DeliveryRefusal;

/// Hands the fixture answer to `session`, and answers with the command the
/// session correlated it with.
fn hand_over(answers: &mut Answers, session: &mut Session) -> CommandId {
    let message =
        hand(answers, session, answered()).expect("the session waits on the confirmed question");
    command_id(&message)
}

#[test]
fn a_handed_answer_settles_to_the_question_it_answered() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted))
    );
}

#[test]
fn an_answer_that_may_have_run_settles_uncertain_and_is_never_sent_again() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    assert_eq!(session.resend().len(), 1, "the answer is written once");
    assert!(session.delivered(WriteOutcome::Uncertain(id)));
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::Uncertain)],
        "the write may have reached the program and nothing proves either way"
    );
    assert_eq!(
        answers.settle(id, Delivery::Uncertain),
        Some((QuestionId(7), Delivery::Uncertain))
    );
    assert!(
        session.resend().is_empty(),
        "an answer that may have run is not written again"
    );
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        None,
        "nothing settles that answer twice"
    );
}

#[test]
fn a_lost_acknowledgement_is_not_replayed_after_a_reconnect() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    assert_eq!(session.resend().len(), 1, "the answer is written once");
    // `delivered` reports a change in rejection, not write success.
    assert!(!session.delivered(WriteOutcome::Written(id)));
    assert!(
        session.take_concluded().is_empty(),
        "still awaiting the ack"
    );
    session.lost(&SessionError::Closed);
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::Uncertain)],
        "a written answer whose acknowledgement was lost may have run"
    );
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(snapshot(chat_transcript(survey())))
        .expect("the same epoch starts again");
    assert!(
        session.resend().is_empty(),
        "the reconnect hands nothing back to the writer"
    );
    assert_eq!(
        answers.settle(id, Delivery::Uncertain),
        Some((QuestionId(7), Delivery::Uncertain))
    );
    assert!(
        session
            .receive(ServerMessage::Ack { id, rejected: None })
            .is_ok(),
        "a late acknowledgement is still a protocol message"
    );
    assert!(
        session.take_concluded().is_empty(),
        "the session settles no command it no longer holds"
    );
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        None,
        "an acknowledgement that arrived after the answer settled settles nothing"
    );
}

#[test]
fn a_late_acknowledgement_never_settles_a_newer_answer() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let first = hand_over(&mut answers, &mut session);
    assert!(session.delivered(WriteOutcome::Uncertain(first)));
    assert_eq!(
        answers.settle(first, Delivery::Uncertain),
        Some((QuestionId(7), Delivery::Uncertain))
    );
    let second = hand_over(&mut answers, &mut session);
    assert_ne!(second, first, "a new review is a new command");
    assert_eq!(
        answers.settle(first, Delivery::Accepted),
        None,
        "the first command's late acknowledgement settles nothing"
    );
    assert_eq!(
        answers.settle(second, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted)),
        "the newer answer settles only for itself"
    );
}

#[test]
fn a_command_another_surface_submitted_settles_nothing() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let prompt = session
        .submit(Command::Prompt {
            attachments: Vec::new(),
            text: "hello".into(),
        })
        .expect("a live transcript takes a prompt");
    assert_eq!(
        answers.settle(command_id(&prompt), Delivery::Accepted),
        None,
        "the window's own prompts are not answers this adapter handed over"
    );
}

#[test]
fn a_refused_answer_settles_with_the_refusal_it_was_given() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    let refused = Delivery::Refused(DeliveryRefusal::SessionChanged);
    assert_eq!(answers.settle(id, refused), Some((QuestionId(7), refused)));
}
