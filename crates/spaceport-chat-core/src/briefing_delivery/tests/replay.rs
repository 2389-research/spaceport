//! Which answers a reconnect ends, and which question a new review answers.

use super::*;
use spaceport_chat_protocol::Change;

/// Hands the fixture answer to `session`, and answers with the command the
/// session correlated it with.
fn hand_over(answers: &mut Answers, session: &mut Session) -> CommandId {
    let message =
        hand(answers, session, answered()).expect("the session waits on the confirmed question");
    command_id(&message)
}

/// Opens `session` again on the epoch it began in, reading `transcript`.
fn reconnect(session: &mut Session, transcript: Transcript) {
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(snapshot(transcript))
        .expect("the same epoch starts again");
}

/// The program taking the fixture question back, at `seq`.
fn question_resolved(seq: u64) -> ServerMessage {
    ServerMessage::Change {
        change: Change::QuestionResolved { id: QuestionId(7) },
        cursor: Cursor {
            epoch: epoch(),
            seq,
        },
    }
}

/// The program asking `question` at `seq`, as it does under an id it reused.
fn question_asked(question: Question, seq: u64) -> ServerMessage {
    ServerMessage::Change {
        change: Change::QuestionAsked { question },
        cursor: Cursor {
            epoch: epoch(),
            seq,
        },
    }
}

#[test]
fn an_answer_no_writer_took_settles_unsent_and_the_reconnect_writes_nothing() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    session.lost(&SessionError::Closed);
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::NotSent)],
        "nothing took the answer, so it never ran"
    );
    reconnect(&mut session, chat_transcript(survey()));
    assert!(
        session.resend().is_empty(),
        "the reconnect writes the answer nowhere"
    );
    assert_eq!(
        answers.settle(id, Delivery::NotSent),
        Some((QuestionId(7), Delivery::NotSent)),
        "the question is left for a person to review again"
    );
}

#[test]
fn an_answer_a_lost_write_may_have_carried_is_reviewed_again_rather_than_waited_on() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    assert_eq!(session.resend().len(), 1, "the answer is written once");
    session.lost(&SessionError::Closed);
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Uncertain)]);
    reconnect(&mut session, chat_transcript(survey()));
    assert!(
        session.resend().is_empty(),
        "the reconnect hands nothing back to the writer"
    );
    assert_eq!(
        answers.settle(id, Delivery::Uncertain),
        Some((QuestionId(7), Delivery::Uncertain))
    );
    // The question is free for the next review, and the older answer's
    // acknowledgement settles nothing of it.
    let second = hand_over(&mut answers, &mut session);
    assert_ne!(second, id, "a new review is a new command");
    assert_eq!(answers.answering(QuestionId(7)), Some(second));
    assert_eq!(answers.settle(id, Delivery::Accepted), None);
    assert_eq!(
        answers.settle(second, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted))
    );
}

#[test]
fn a_question_taken_back_and_asked_again_under_its_id_waits_for_the_old_answer() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let first = hand_over(&mut answers, &mut session);
    session
        .receive(question_resolved(1))
        .expect("the question was waiting");
    session
        .receive(question_asked(survey(), 2))
        .expect("the same id is free once its question was taken back");
    assert!(
        matches!(
            hand(&mut answers, &mut session, answered()),
            Err(Refusal::Waiting { id }) if id == first
        ),
        "the unsent answer still holds the question it was composed for"
    );
    session.lost(&SessionError::Closed);
    assert_eq!(session.take_concluded(), vec![(first, Delivery::NotSent)]);
    reconnect(&mut session, chat_transcript(survey()));
    assert!(session.resend().is_empty());
    assert_eq!(
        answers.settle(first, Delivery::NotSent),
        Some((QuestionId(7), Delivery::NotSent))
    );
    // Only now does the question the program asked again take an answer, with
    // a command of its own.
    let second = hand_over(&mut answers, &mut session);
    assert_ne!(second, first, "the newer answer is a newer command");
    assert_eq!(session.resend().len(), 1, "and it is written once");
    assert_eq!(
        answers.settle(second, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted))
    );
    assert_eq!(answers.settle(first, Delivery::Accepted), None);
}
