// ABOUTME: Checks what a session says settled about each command it submitted.
// ABOUTME: Covers acknowledgement, refusal, an unknown write, and a lost epoch.
use super::*;
use spaceport_chat_protocol::Rejection;

fn prompt() -> Command {
    Command::Prompt {
        text: "Keep this prompt".into(),
        attachments: Vec::new(),
    }
}

/// The id of the one command submitted, from the message that sends it.
fn submitted(session: &mut Session, command: Command) -> CommandId {
    let ClientMessage::Command { id, .. } = session.submit(command).unwrap() else {
        panic!("a command")
    };
    id
}

#[test]
fn nothing_settles_before_the_program_answers() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    assert_eq!(session.resend().len(), 1);
    session.delivered(WriteOutcome::Written(id));
    // A receipt of the write is not an answer, so nothing has settled yet.
    assert!(session.take_concluded().is_empty());
    // Taken once: what settled stays taken.
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Accepted)]);
    assert!(session.take_concluded().is_empty());
}

#[test]
fn an_acknowledged_command_settles_as_accepted() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Accepted)]);
}

#[test]
fn a_refused_command_settles_with_the_programs_own_refusal() {
    for rejected in [Rejection::NotReady, Rejection::UnknownPermission] {
        let mut session = live(cursor(1, 0), Vec::new());
        let id = submitted(&mut session, prompt());
        session
            .receive(ServerMessage::Ack {
                id,
                rejected: Some(rejected),
            })
            .unwrap();
        assert_eq!(
            session.take_concluded(),
            vec![(id, Delivery::Refused(Refusal::Remote(rejected)))]
        );
    }
}

#[test]
fn another_clients_acknowledgement_settles_nothing() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    session
        .receive(ServerMessage::Ack {
            id: CommandId::random(),
            rejected: None,
        })
        .unwrap();
    assert!(session.take_concluded().is_empty());
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Accepted)]);
}

#[test]
fn a_write_with_an_unknown_outcome_settles_as_uncertain() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    assert_eq!(session.resend().len(), 1);
    assert!(session.delivered(WriteOutcome::Uncertain(id)));
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Uncertain)]);
    assert_eq!(session.rejection(), Some(Refusal::DeliveryUnconfirmed));
}

#[test]
fn a_connection_lost_after_a_write_settles_that_command_as_uncertain() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    assert_eq!(session.resend().len(), 1);
    session.delivered(WriteOutcome::Written(id));
    session.lost(&Error::Closed);
    assert_eq!(session.take_concluded(), vec![(id, Delivery::Uncertain)]);
}

#[test]
fn an_unsent_command_settles_nothing_when_the_connection_is_lost() {
    let mut session = live(cursor(1, 0), Vec::new());
    submitted(&mut session, prompt());
    session.lost(&Error::Closed);
    assert!(session.take_concluded().is_empty());
}

#[test]
fn a_replaced_conversation_settles_its_commands_as_refused() {
    let mut session = live(cursor(1, 0), Vec::new());
    let id = submitted(&mut session, prompt());
    assert_eq!(session.resend().len(), 1);
    session.delivered(WriteOutcome::Written(id));
    session.receive(snapshot(cursor(2, 0), Vec::new())).unwrap();
    assert_eq!(
        session.take_concluded(),
        vec![(id, Delivery::Refused(Refusal::SessionChanged))]
    );
}

#[test]
fn each_command_settles_under_its_own_id() {
    let mut session = live(cursor(1, 0), Vec::new());
    let first = submitted(&mut session, prompt());
    let second = submitted(&mut session, Command::Cancel);
    session
        .receive(ServerMessage::Ack {
            id: second,
            rejected: Some(Rejection::NotReady),
        })
        .unwrap();
    assert_eq!(
        session.take_concluded(),
        vec![(
            second,
            Delivery::Refused(Refusal::Remote(Rejection::NotReady))
        )]
    );
    session
        .receive(ServerMessage::Ack {
            id: first,
            rejected: None,
        })
        .unwrap();
    assert_eq!(session.take_concluded(), vec![(first, Delivery::Accepted)]);
}
