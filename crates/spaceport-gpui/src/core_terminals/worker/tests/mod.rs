// ABOUTME: Keep native drawing responsive during a large frame update.
// ABOUTME: Require the next tick to retrieve the pending change.
use super::*;

#[test]
fn a_busy_mailbox_defers_the_screen_without_blocking_the_window() {
    let mailbox = Arc::new(Mailbox::default());
    mailbox.update(|screen| screen.bells = 1);
    let guard = mailbox
        .screen
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let reader = mailbox.clone();
    let (send, receive) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || send.send(reader.take()).is_ok());
    let result = receive.recv_timeout(Duration::from_secs(1));
    drop(guard);
    assert!(matches!(thread.join(), Ok(true)));
    assert!(matches!(result, Ok(None)));
    assert!(mailbox.take().is_some_and(|s| s.bells == 1));
}

fn text(value: &str) -> Command {
    Command::Input(ClientPaneInputEvent::TextCommit(value.into()))
}

#[test]
fn queued_text_writes_once_and_leaves_the_next_command_in_order() {
    for boundary in [
        Command::Input(ClientPaneInputEvent::Paste("paste".into())),
        Command::Focus(false),
        text("\r"),
    ] {
        let (link, queue) = Link::test_queue(MAX_COMMANDS);
        for command in [
            text("a"),
            text("é"),
            text("文"),
            boundary.clone(),
            text("z"),
        ] {
            assert!(link.send(command));
        }
        let mut commands = Commands {
            queue,
            pending: None,
            writes: Writes::GroupText,
        };
        assert_eq!(commands.next_write(), Some((text("aé文"), 3)));
        assert_eq!(commands.next_write(), Some((boundary, 1)));
        assert_eq!(commands.next_write(), Some((text("z"), 1)));
        assert_eq!(commands.next_write(), None);
    }
}

#[test]
fn text_grouping_is_bounded_and_only_applies_when_requested() {
    for writes in [Writes::Individual, Writes::GroupText] {
        let (link, queue) = Link::test_queue(MAX_COMMANDS);
        for _ in 0..=MAX_TEXT_EVENTS {
            assert!(link.send(text("x")));
        }
        let mut commands = Commands {
            queue,
            pending: None,
            writes,
        };
        let count = if writes == Writes::Individual {
            1
        } else {
            MAX_TEXT_EVENTS
        };
        assert_eq!(
            commands.next_write(),
            Some((text(&"x".repeat(count)), count))
        );
        assert_eq!(commands.next_write(), Some((text("x"), 1)));
    }
    let (link, queue) = Link::test_queue(MAX_COMMANDS);
    let big = text(&"x".repeat(MAX_TEXT_BYTES - 1));
    assert!(link.send(big.clone()));
    assert!(link.send(text("é")));
    let mut commands = Commands {
        queue,
        pending: None,
        writes: Writes::GroupText,
    };
    assert_eq!(commands.next_write(), Some((big, 1)));
    assert_eq!(commands.next_write(), Some((text("é"), 1)));
}
