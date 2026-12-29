//! What an answer that settled leaves behind for a surface to read, and for how
//! long it is kept.

use super::*;
use crate::session::Refusal as DeliveryRefusal;

/// Hands the fixture answer to `session`, and answers with the command the
/// session correlated it with.
fn hand_over(answers: &mut Answers, session: &mut Session) -> CommandId {
    let message =
        hand(answers, session, answered()).expect("the session waits on the confirmed question");
    command_id(&message)
}

#[test]
fn an_outcome_is_taken_by_the_command_that_carried_it_once() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let first = hand_over(&mut answers, &mut session);
    assert_eq!(
        answers.settle(first, Delivery::NotSent),
        Some((QuestionId(7), Delivery::NotSent))
    );
    let second = hand_over(&mut answers, &mut session);
    assert!(
        answers.in_flight(second),
        "the second answer is in flight and unsettled"
    );
    assert_eq!(
        answers.take_settled_for(second),
        None,
        "an answer still in flight has no outcome to take"
    );
    assert!(
        !answers.in_flight(first),
        "a settled answer is no longer in flight"
    );
    assert_eq!(
        answers.take_settled_for(first),
        Some((QuestionId(7), Delivery::NotSent)),
        "the outcome belongs to the command that carried the answer"
    );
    assert_eq!(
        answers.take_settled_for(first),
        None,
        "an outcome taken for one command is not handed out again"
    );
    assert!(
        answers.take_settled().is_empty(),
        "taking one command's outcome leaves no other record behind"
    );
}

#[test]
fn what_became_of_an_answer_is_kept_beside_its_question_until_taken() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    assert!(
        answers.take_settled().is_empty(),
        "an answer in flight has no outcome yet"
    );
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted))
    );
    assert_eq!(
        answers.take_settled(),
        vec![(QuestionId(7), Delivery::Accepted)],
        "a surface reads what the program concluded, against the question answered"
    );
    assert!(
        answers.take_settled().is_empty(),
        "an outcome is said once, and is not kept back for a second notice"
    );
}

#[test]
fn an_answer_no_writer_took_is_kept_apart_from_one_that_may_have_run() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let unsent = hand_over(&mut answers, &mut session);
    assert_eq!(
        answers.settle(unsent, Delivery::NotSent),
        Some((QuestionId(7), Delivery::NotSent))
    );
    // The same question is reviewed again, and this answer's write may have
    // reached the program.
    let maybe_ran = hand_over(&mut answers, &mut session);
    assert_ne!(maybe_ran, unsent, "a new review is a new command");
    assert_eq!(
        answers.settle(maybe_ran, Delivery::Uncertain),
        Some((QuestionId(7), Delivery::Uncertain))
    );
    let settled = answers.take_settled();
    assert_eq!(
        settled,
        vec![
            (QuestionId(7), Delivery::NotSent),
            (QuestionId(7), Delivery::Uncertain)
        ],
        "oldest first, with one answer's loss never read as the other's"
    );
}

#[test]
fn a_conclusion_reported_twice_keeps_the_outcome_the_answer_settled_with() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let id = hand_over(&mut answers, &mut session);
    let refused = Delivery::Refused(DeliveryRefusal::SessionChanged);
    assert_eq!(answers.settle(id, refused), Some((QuestionId(7), refused)));
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        None,
        "a late acknowledgement settles nothing"
    );
    assert_eq!(
        answers.take_settled(),
        vec![(QuestionId(7), refused)],
        "the outcome the answer settled with is the one a surface reads"
    );
}

#[test]
fn a_command_another_surface_submitted_leaves_no_outcome() {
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
        None
    );
    assert!(
        answers.take_settled().is_empty(),
        "only an answer this adapter handed over leaves an outcome"
    );
}

#[test]
fn the_oldest_outcome_goes_past_the_bound() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let first = hand_over(&mut answers, &mut session);
    assert_eq!(
        answers.settle(first, Delivery::NotSent),
        Some((QuestionId(7), Delivery::NotSent))
    );
    for _ in 0..MAX_SETTLED {
        let id = hand_over(&mut answers, &mut session);
        assert_eq!(
            answers.settle(id, Delivery::Accepted),
            Some((QuestionId(7), Delivery::Accepted))
        );
    }
    assert_eq!(
        answers.take_settled(),
        vec![(QuestionId(7), Delivery::Accepted); MAX_SETTLED],
        "the record holds the last few outcomes and cannot grow past them"
    );
}
