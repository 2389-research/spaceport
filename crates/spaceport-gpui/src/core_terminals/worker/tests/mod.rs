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

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn an_output_flood_keeps_one_screen_and_one_bounded_image() {
    use spaceport_backend::{FrameData, SurfaceUpdate};
    let mailbox = Mailbox::default();
    let frame = FrameData {
        cells: Vec::new(),
        width: 2,
        height: 1,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    };
    // An image with no grid to place it on is dropped.
    mailbox.update(|screen| {
        screen.apply(SurfaceUpdate::Graphics {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        })
    });
    assert!(mailbox.take().and_then(|screen| screen.graphics).is_none());
    mailbox.update(|screen| screen.apply(SurfaceUpdate::Frame(frame.clone())));
    mailbox.update(|screen| {
        screen.apply(SurfaceUpdate::Graphics {
            width: 1,
            height: 1,
            rgba: vec![1, 2, 3, 255],
        })
    });
    let image = mailbox
        .take()
        .and_then(|screen| screen.graphics.as_ref().map(|image| image.dimensions()));
    assert_eq!(image, Some((1, 1)));
    // A flood of updates replaces the one pending screen instead of queueing them.
    for n in 0..1_000u32 {
        mailbox.update(|screen| screen.apply(SurfaceUpdate::Title(format!("flood-{n}"))));
    }
    let flooded = mailbox.take();
    assert_eq!(
        flooded.as_ref().and_then(|screen| screen.title.as_deref()),
        Some("flood-999")
    );
    assert!(
        mailbox.take().is_none(),
        "a flood left more than one screen"
    );
    // One screen keeps at most one image, and an image over its 32 MiB cap is dropped.
    mailbox.update(|screen| screen.apply(SurfaceUpdate::Frame(frame)));
    let oversized = 4096 * 2049 * 4;
    mailbox.update(|screen| {
        screen.apply(SurfaceUpdate::Graphics {
            width: 4096,
            height: 2049,
            rgba: vec![0; oversized],
        })
    });
    let screen = mailbox.take();
    assert!(screen.as_ref().is_some_and(|screen| screen.frame.is_some()));
    assert!(screen.and_then(|screen| screen.graphics).is_none());
}

#[test]
fn a_key_flood_stops_at_the_queue_bound_and_keeps_order() {
    let (link, queue) = Link::test_queue(4);
    for value in ["a", "b", "c", "d"] {
        assert!(link.send(text(value)));
    }
    assert!(!link.send(text("over")), "a full queue accepted a command");
    for value in ["a", "b", "c", "d"] {
        assert_eq!(queue.try_recv(), Ok(text(value)));
    }
    assert!(queue.try_recv().is_err());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn rex_hover_flood_leaves_room_for_clicks_and_tracks_only_unsent_writes() {
    use spaceport_backend::{ClientMouseButton, ClientMouseKind as Kind, ClientMousePosition};
    let (link, queue) = Link::queue(5, Writes::GroupText);
    let mouse = |kind, x| {
        Command::Input(ClientPaneInputEvent::Mouse {
            kind,
            position: ClientMousePosition::Pixels {
                x,
                y: 1,
                column: 1,
                row: 1,
            },
            modifiers: 0,
            lines: 1,
            geometry: None,
        })
    };
    let down = mouse(Kind::Down(ClientMouseButton::Left), 500);
    let up = mouse(Kind::Up(ClientMouseButton::Left), 501);
    for x in 0..500 {
        assert!(link.send(mouse(Kind::Moved, x)));
    }
    assert!(link.send(down.clone()));
    assert!(link.send(up.clone()));
    for x in 502..1000 {
        assert!(link.send(mouse(Kind::Moved, x)));
    }
    assert!(link.send(text("x")));
    assert_eq!(link.mailbox.pending_writes.load(Ordering::Acquire), 5);
    assert_eq!(
        queue.try_iter().collect::<Vec<_>>(),
        [
            mouse(Kind::Moved, 499),
            down,
            up,
            mouse(Kind::Moved, 999),
            text("x")
        ]
    );
    assert!(link.send(mouse(Kind::Moved, 1000)));
    assert_eq!(queue.try_recv(), Ok(mouse(Kind::Moved, 1000)));
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn a_pending_size_check_cannot_be_parked() -> spaceport_backend::Result<()> {
    let (link, _queue) = Link::test_queue(1);
    assert!(link.send(Command::Resize(Size::new(64, 24)?)));
    assert!(!link.mailbox.park());
    Ok(())
}

#[test]
fn rex_combines_only_adjacent_sizes_while_dragging() -> spaceport_backend::Result<()> {
    let (link, queue) = Link::queue(4, Writes::GroupText);
    let resize = |cols| Size::new(cols, 24).map(Command::Resize);
    for command in [resize(70)?, resize(71)?, text("x"), resize(72)?] {
        assert!(link.send(command));
    }
    let mut commands = Commands {
        pending: None,
        queue,
        writes: Writes::GroupText,
    };
    assert_eq!(commands.next_write(), Some((resize(71)?, 2)));
    assert_eq!(commands.next_write(), Some((text("x"), 1)));
    assert_eq!(commands.next_write(), Some((resize(72)?, 1)));
    Ok(())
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

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn visible_sibling_accepts_fit_but_never_keys_or_hidden_resizes() -> spaceport_backend::Result<()> {
    let (link, queue) = Link::test_queue(3);
    let size = Command::Resize(Size::new(9, 34)?);
    assert!(link.mailbox.park());
    assert!(!link.send(size.clone()));
    link.mailbox.show_sibling();
    assert!(!link.send(text("x")));
    assert!(link.send(size.clone()));
    assert_eq!(queue.try_recv(), Ok(size.clone()));
    assert!(
        !link.mailbox.park(),
        "a pending size request must release the stream"
    );
    assert!(!link.send(size));
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn publishing_an_exit_stops_the_mailbox_with_its_final_screen() {
    let mailbox = Mailbox::default();
    let exit = spaceport_backend::Exit { code: Some(0) };
    mailbox.update(|screen| screen.apply(SurfaceUpdate::Ended(exit)));
    assert!(mailbox.stopped());
    assert_eq!(mailbox.take().and_then(|screen| screen.ended), Some(exit));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn only_a_clean_rex_read_loss_can_resume() {
    use spaceport_rex_client::Error;
    let mailbox = Mailbox::default();
    mailbox.record_read_failure(&Error::Identity);
    assert!(mailbox.read_loss().is_none());
    mailbox.pending_writes.store(1, Ordering::Release);
    mailbox.record_read_failure(&Error::Disconnected);
    assert!(mailbox.read_loss().is_none());
    mailbox.finish_writes(1);
    mailbox.record_read_failure(&Error::Disconnected);
    assert!(mailbox.read_loss().is_some());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_replacement_can_retry_a_failed_dial_but_not_a_closed_shell() {
    use spaceport_rex_client::Error;
    let mailbox = Mailbox::default();
    mailbox.record_setup_failure(&Error::Disconnected);
    mailbox.record_setup_failure(&Error::Identity);
    assert!(mailbox.read_loss().is_none());
    mailbox.record_setup_failure(&Error::Stream(std::io::ErrorKind::ConnectionReset.into()));
    assert!(mailbox.read_loss().is_some());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_rex_attachment_error_keeps_its_client_failure() {
    use spaceport_rex_client::Error;
    use spaceport_rex_runtime::{device::DeviceKey, subscription::open, terminal};
    let (epoch, _publish, _feed) = open::<(), ()>(DeviceKey::new("local://"));
    let stale = terminal::Error::Stale {
        expected: epoch,
        current: None,
    };
    let mailbox = Mailbox::default();
    mailbox.record_setup_failure(&stale);
    assert!(
        mailbox.read_loss().is_none(),
        "a stale generation is not a lost read"
    );
    mailbox.record_setup_failure(&terminal::Error::Client(Error::Disconnected));
    assert!(mailbox.read_loss().is_none());
    let mailbox = Mailbox::default();
    mailbox.record_setup_failure(&terminal::Error::Client(Error::Stream(
        std::io::ErrorKind::ConnectionReset.into(),
    )));
    assert!(
        mailbox.read_loss().is_some(),
        "a wrapped transport failure is still a lost read"
    );
    let mailbox = Mailbox::default();
    mailbox.record_read_failure(&terminal::Error::Client(Error::Disconnected));
    assert!(
        mailbox.read_loss().is_some(),
        "a wrapped read loss keeps its client source"
    );
}
