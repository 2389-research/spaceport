// ABOUTME: Checks the ambient correlation a record is captured with.
// ABOUTME: Holds one lock across the app-wide selection so tests never see each other's.
use super::*;

/// The app-wide selection is process state: a test that reads or writes it holds
/// this for its whole body, so no other test's publish is visible in between.
static EXCLUSIVE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn exclusive() -> std::sync::MutexGuard<'static, ()> {
    let guard = EXCLUSIVE.lock().unwrap();
    publish(None);
    guard
}

fn attempt(epoch: u64) -> Connection {
    Connection::attempt(epoch)
}

#[test]
fn thread_scope_names_records_and_restores_what_came_before() {
    let _guard = exclusive();
    assert!(current().is_empty(), "a fresh thread names nothing");
    {
        let _outer = enter(attempt(3));
        assert_eq!(current().connection, Some(attempt(3)));
        {
            let _inner = enter(attempt(4));
            assert_eq!(current().connection, Some(attempt(4)));
        }
        assert_eq!(
            current().connection,
            Some(attempt(3)),
            "the inner scope puts back the outer one"
        );
    }
    assert!(current().is_empty(), "the outer scope puts back nothing");
}

#[test]
fn operation_scope_names_one_dispatch_and_restores() {
    let _guard = exclusive();
    assert_eq!(current().operation, None);
    {
        let _outer = operation("gpui-7");
        assert_eq!(current().operation.as_deref(), Some("gpui-7"));
        {
            let _inner = operation(String::from("gpui-8"));
            assert_eq!(current().operation.as_deref(), Some("gpui-8"));
        }
        assert_eq!(current().operation.as_deref(), Some("gpui-7"));
    }
    assert_eq!(current().operation, None);
}

#[test]
fn a_threads_own_connection_wins_over_the_apps_selection() {
    let _guard = exclusive();
    publish(Some(Connection {
        endpoint: Some("ssh:build".into()),
        epoch: 11,
        boot: Some("boot-a".into()),
    }));
    assert_eq!(
        current().connection,
        Some(Connection {
            endpoint: Some("ssh:build".into()),
            epoch: 11,
            boot: Some("boot-a".into()),
        }),
        "a thread naming no connection takes the app's selection"
    );
    {
        let _scope = enter(attempt(12));
        assert_eq!(current().connection, Some(attempt(12)));
    }
    assert_eq!(
        current().connection.map(|connection| connection.epoch),
        Some(11),
        "the selection is back once the thread's own scope ends"
    );
    publish(None);
    assert!(current().is_empty(), "clearing the selection names nothing");
}

#[test]
fn a_selection_keeps_the_threads_operation() {
    let _guard = exclusive();
    publish(Some(attempt(5)));
    let _operation = operation("gpui-1");
    let current = current();
    assert_eq!(current.connection, Some(attempt(5)));
    assert_eq!(current.operation.as_deref(), Some("gpui-1"));
    publish(None);
}

#[test]
fn set_boot_names_the_threads_connection_only() {
    let _guard = exclusive();
    set_boot("ignored");
    assert!(current().connection.is_none(), "no connection to name");
    let _scope = enter(attempt(6));
    set_boot("boot-b");
    assert_eq!(
        current().connection,
        Some(Connection {
            endpoint: None,
            epoch: 6,
            boot: Some("boot-b".into()),
        })
    );
}

#[test]
fn epochs_are_one_per_attempt() {
    let first = next_epoch();
    let second = next_epoch();
    assert!(second > first, "{second} follows {first}");
}

/// A connection whose transport is one end of a socket pair: the worker fails at
/// its first read, which is all this test needs the transport for.
///
/// Both connections name the same target, as they do when one daemon drops and
/// the window dials it again: SP-021's reconnect case, kept apart by the epoch.
#[cfg(unix)]
#[test]
fn two_connections_to_one_target_take_different_epochs() {
    let connect = || {
        crate::connect_with_connector(
            crate::ConnectTarget::Socket("/unused-correlation-test.sock".into()),
            crate::ConnectOptions::default(),
            true,
            |_, _| {
                let (client, server) = crate::transport::Stream::pair()?;
                // The worker fails at its first read; the epoch is what this checks.
                drop(server);
                Ok(client)
            },
        )
        .unwrap()
    };
    let first = connect();
    let second = connect();
    assert!(first.handle.epoch() > 0);
    assert!(
        second.handle.epoch() != first.handle.epoch(),
        "one epoch per connection, never one per daemon: {} twice",
        first.handle.epoch()
    );
}

#[test]
fn an_empty_correlation_serializes_to_nothing_and_a_full_one_round_trips() {
    assert_eq!(
        serde_json::to_string(&Correlation::default()).unwrap(),
        "{}"
    );
    let full = Correlation {
        connection: Some(Connection {
            endpoint: Some("local".into()),
            epoch: 3,
            boot: Some("1f2c".into()),
        }),
        operation: Some("gpui-7".into()),
    };
    assert_eq!(
        serde_json::to_string(&full).unwrap(),
        r#"{"connection":{"endpoint":"local","epoch":3,"boot":"1f2c"},"operation":"gpui-7"}"#
    );
    assert_eq!(
        serde_json::from_str::<Correlation>(&serde_json::to_string(&full).unwrap()).unwrap(),
        full
    );
    assert!(!full.is_empty());
}
