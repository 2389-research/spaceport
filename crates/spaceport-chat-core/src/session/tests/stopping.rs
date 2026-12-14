//! A stop this client asked for, and how long it counts.

use super::*;

#[test]
fn a_stop_counts_until_the_program_acknowledges_it() {
    let mut session = live(cursor(1, 0), vec![agent(1, "Working.")]);
    assert!(!session.stopping());
    let ClientMessage::Command { id, .. } = session.submit(Command::Cancel).unwrap() else {
        panic!("a command");
    };
    assert!(session.stopping(), "a queued stop counts");
    // A receipt of the write is not an answer.
    session.delivered(WriteOutcome::Written(id));
    assert!(session.stopping());
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert!(!session.stopping(), "the answer ends it");
}

#[test]
fn only_a_stop_counts() {
    let mut session = live(cursor(1, 0), vec![agent(1, "Working.")]);
    let ClientMessage::Command { id, .. } = session
        .submit(Command::Prompt {
            text: "next".into(),
            attachments: Vec::new(),
        })
        .unwrap()
    else {
        panic!("a command");
    };
    assert!(!session.stopping(), "a prompt is not a stop");
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert!(!session.stopping());
}

#[test]
fn a_stop_that_keeps_the_queue_counts_too() {
    let mut session = live(cursor(1, 0), vec![agent(1, "Working.")]);
    let ClientMessage::Command { id, .. } = session.submit(Command::Stop).unwrap() else {
        panic!("a command");
    };
    assert!(session.stopping(), "a queued stop counts");
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert!(!session.stopping(), "the answer ends it");
}

#[test]
fn a_stop_still_counts_across_a_lost_connection() {
    let mut session = live(cursor(1, 0), vec![agent(1, "Working.")]);
    let ClientMessage::Command { id, .. } = session.submit(Command::Cancel).unwrap() else {
        panic!("a command");
    };
    session.lost(&Error::Bye(ByeReason::Exiting));
    assert!(session.stopping(), "the stop waits to be sent again");
    // The next connection sends it again once a snapshot makes it current.
    assert!(session.resend().is_empty(), "before the greeting");
    session.begin();
    assert!(session.receive(welcome()).unwrap());
    assert!(
        session
            .receive(snapshot(cursor(1, 1), vec![agent(1, "Working.")]))
            .unwrap()
    );
    assert_eq!(session.resend().len(), 1);
    assert!(session.stopping());
    session
        .receive(ServerMessage::Ack { id, rejected: None })
        .unwrap();
    assert!(!session.stopping());
}
