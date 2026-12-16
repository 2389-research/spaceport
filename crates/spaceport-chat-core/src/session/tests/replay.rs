// ABOUTME: Checks a command written once against the one connection that carried it.
// ABOUTME: Covers an unsent, a writing and a lost-write command across reconnects.
use super::*;

/// The id of the command `submit_once` recorded, from the message it returns.
fn once(session: &mut Session, command: Command) -> CommandId {
    let ClientMessage::Command { id, .. } = session.submit_once(command).unwrap() else {
        panic!("a command")
    };
    id
}

/// A snapshot of the same epoch the fixture session began in, which is what a
/// reconnect to a program that kept its conversation brings.
fn same_epoch() -> ServerMessage {
    snapshot(cursor(1, 0), Vec::new())
}

#[test]
fn a_command_written_once_is_dispatched_once_on_the_connection_that_carried_it() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    assert!(
        matches!(&session.resend()[..], [ClientMessage::Command { id: sent, .. }] if *sent == id),
        "the first dispatch is the one write"
    );
    assert!(
        session.resend().is_empty(),
        "a dispatched command is not queued behind itself"
    );
    // A receipt of the write is not an answer, so nothing has settled yet.
    assert!(!session.delivered(WriteOutcome::Written(id)));
    assert!(session.take_concluded().is_empty());
}

#[test]
fn a_queued_command_written_once_settles_unsent_and_no_connection_writes_it() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    session.lost(&Error::Closed);
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::NotSent)],
        "no writer took it, so it never ran"
    );
    assert_eq!(
        session.rejection(),
        None,
        "nothing claims a command that may have run"
    );
    session.begin();
    session.receive(welcome()).unwrap();
    session.receive(same_epoch()).unwrap();
    assert!(
        session.resend().is_empty(),
        "the reconnect writes nothing in its place"
    );
}

#[test]
fn a_write_a_connection_lost_settles_uncertain_and_is_not_written_again() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    assert_eq!(session.resend().len(), 1);
    session.lost(&Error::Closed);
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Uncertain)]);
    assert_eq!(session.rejection(), Some(Refusal::DeliveryUnconfirmed));
    session.begin();
    session.receive(welcome()).unwrap();
    session.receive(same_epoch()).unwrap();
    assert!(
        session.resend().is_empty(),
        "the write may have reached the program, so it is not repeated"
    );
}

#[test]
fn a_connection_that_ends_unreported_still_ends_its_own_written_once_command() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    assert_eq!(session.resend().len(), 1);
    // A link that ended without the session hearing of it leaves the command
    // awaiting the next connection, which proves nothing about the write.
    session.begin();
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::Uncertain)],
        "the command does not wait across connections"
    );
    session.receive(welcome()).unwrap();
    session.receive(same_epoch()).unwrap();
    assert!(session.resend().is_empty());
    assert!(
        !session
            .receive(ServerMessage::Ack { id, rejected: None })
            .unwrap()
    );
    assert!(
        session.take_concluded().is_empty(),
        "the command settled once, and only once"
    );
}

#[test]
fn a_late_acknowledgement_settles_no_command_already_settled() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    assert_eq!(session.resend().len(), 1);
    session.delivered(WriteOutcome::Written(id));
    session.lost(&Error::Closed);
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Uncertain)]);
    session.begin();
    session.receive(welcome()).unwrap();
    session.receive(same_epoch()).unwrap();
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert!(
        session.take_concluded().is_empty(),
        "an acknowledgement for a command no longer held settles nothing"
    );
}

#[test]
fn an_ordinary_reconnect_keeps_a_prompt_and_ends_a_command_written_once() {
    let mut session = live(cursor(1, 0), Vec::new());
    let prompt = session
        .submit(Command::Prompt {
            text: "Composed before the link dropped".into(),
            attachments: Vec::new(),
        })
        .unwrap();
    let id = once(&mut session, Command::Cancel);
    session.lost(&Error::Closed);
    session.begin();
    session.receive(welcome()).unwrap();
    session.receive(same_epoch()).unwrap();
    assert_eq!(
        session.resend(),
        vec![prompt],
        "the prompt still goes out, as it always has"
    );
    assert_eq!(session.take_concluded(), vec![(id, Delivery::NotSent)]);
}

#[test]
fn another_conversation_refuses_a_command_written_once() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = once(&mut session, Command::Cancel);
    assert_eq!(session.resend().len(), 1);
    session.delivered(WriteOutcome::Written(id));
    session.receive(snapshot(cursor(2, 0), Vec::new())).unwrap();
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::Refused(Refusal::SessionChanged))]
    );
    assert!(
        session.resend().is_empty(),
        "a question another conversation waits on is not answered by this command"
    );
}

#[test]
fn a_command_written_once_obeys_the_refusals_a_prompt_obeys() {
    let mut session = live(cursor(1, 0), Vec::new());
    let mut transcript = session.transcript().clone();
    transcript.read_only = true;
    session
        .receive(ServerMessage::Snapshot {
            cursor: cursor(1, 1),
            transcript: Box::new(transcript),
        })
        .unwrap();
    assert!(matches!(
        session.submit_once(Command::Cancel),
        Err(Error::ReadOnly)
    ));
    let mut session = live(cursor(1, 0), Vec::new());
    for _ in 0..MAX_PENDING {
        once(&mut session, Command::Cancel);
    }
    assert!(matches!(
        session.submit_once(Command::Cancel),
        Err(Error::Busy)
    ));
}
