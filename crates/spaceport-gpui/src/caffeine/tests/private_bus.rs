// ABOUTME: Checks keepawake's Linux D-Bus inhibitors on an isolated private bus.
// ABOUTME: Stubs ScreenSaver and logind to observe holds, scopes, and release.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::test_bus;
use oo7::zbus;
use std::{
    io::Read,
    os::unix::net::UnixStream,
    sync::{Arc, Mutex, mpsc},
};

/// What the stub D-Bus services received from keepawake.
#[derive(Default)]
struct Received {
    screensaver_inhibit: Vec<(String, String)>,
    screensaver_uninhibit: Vec<u32>,
    logind_inhibit: Vec<(String, String, String, String)>,
    /// The stub's end of the socket whose other end is the client's inhibitor fd.
    inhibitor: Option<UnixStream>,
    /// Whether the client closed its inhibitor fd.
    inhibitor_closed: bool,
}

impl Received {
    /// Polls the stub's end of the inhibitor socket for the client's close.
    fn check_closed(&mut self) -> bool {
        if self.inhibitor_closed {
            return true;
        }
        let Some(stream) = self.inhibitor.as_mut() else {
            return false;
        };
        let mut byte = [0_u8; 1];
        if matches!(stream.read(&mut byte), Ok(0)) {
            self.inhibitor_closed = true;
        }
        self.inhibitor_closed
    }
}

struct ScreenSaver {
    received: Arc<Mutex<Received>>,
}

#[oo7::zbus::interface(crate = "oo7::zbus", name = "org.freedesktop.ScreenSaver")]
impl ScreenSaver {
    fn inhibit(&self, application_name: String, reason_for_inhibit: String) -> u32 {
        self.received
            .lock()
            .unwrap()
            .screensaver_inhibit
            .push((application_name, reason_for_inhibit));
        41
    }

    fn un_inhibit(&self, cookie: u32) {
        self.received
            .lock()
            .unwrap()
            .screensaver_uninhibit
            .push(cookie);
    }
}

struct Login1 {
    received: Arc<Mutex<Received>>,
}

#[oo7::zbus::interface(crate = "oo7::zbus", name = "org.freedesktop.login1.Manager")]
impl Login1 {
    fn inhibit(
        &self,
        what: String,
        who: String,
        why: String,
        mode: String,
    ) -> zbus::zvariant::OwnedFd {
        let (ours, theirs) = UnixStream::pair().unwrap();
        ours.set_nonblocking(true).unwrap();
        {
            let mut received = self.received.lock().unwrap();
            received.logind_inhibit.push((what, who, why, mode));
            received.inhibitor = Some(ours);
            received.inhibitor_closed = false;
        }
        zbus::zvariant::OwnedFd::from(std::os::fd::OwnedFd::from(theirs))
    }
}

struct Stub {
    received: Arc<Mutex<Received>>,
    stop: Option<mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Stub {
    fn start() -> Self {
        let received = Arc::new(Mutex::new(Received::default()));
        let (ready, ready_rx) = mpsc::channel::<Result<(), String>>();
        let (stop, stop_rx) = mpsc::channel::<()>();
        let thread_received = received.clone();
        let thread = std::thread::spawn(move || {
            let session = match zbus::blocking::connection::Builder::session()
                .and_then(|builder| builder.name("org.freedesktop.ScreenSaver"))
                .and_then(|builder| {
                    builder.serve_at(
                        "/org/freedesktop/ScreenSaver",
                        ScreenSaver {
                            received: thread_received.clone(),
                        },
                    )
                })
                .and_then(|builder| builder.build())
            {
                Ok(session) => session,
                Err(error) => {
                    let _ = ready.send(Err(error.to_string()));
                    return;
                }
            };
            let system = match zbus::blocking::connection::Builder::system()
                .and_then(|builder| builder.name("org.freedesktop.login1"))
                .and_then(|builder| {
                    builder.serve_at(
                        "/org/freedesktop/login1",
                        Login1 {
                            received: thread_received.clone(),
                        },
                    )
                })
                .and_then(|builder| builder.build())
            {
                Ok(system) => system,
                Err(error) => {
                    let _ = ready.send(Err(error.to_string()));
                    return;
                }
            };
            ready.send(Ok(())).unwrap();
            let _ = stop_rx.recv();
            drop((session, system));
        });
        ready_rx
            .recv_timeout(test_bus::WAIT)
            .expect("the keepawake stub did not start")
            .expect("the keepawake stub could not own its bus names");
        Self {
            received,
            stop: Some(stop),
            thread: Some(thread),
        }
    }

    fn inspect<T>(&self, read: impl FnOnce(&mut Received) -> T) -> T {
        let mut received = self.received.lock().unwrap();
        received.check_closed();
        read(&mut received)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[gpui::test]
#[ignore = "needs SPACEPORT_TEST_PRIVATE_BUS=1 with both DBUS_*_ADDRESS on one dbus-run-session private bus; never on a real session bus"]
fn keepawake_holds_display_and_system_scopes_on_a_private_bus(cx: &mut gpui::TestAppContext) {
    test_bus::require_private_bus();
    let _bus = test_bus::lock();
    let stub = Stub::start();
    let reports = Reports::default();

    // Display scope: both the session ScreenSaver and system logind inhibitors.
    cx.update(|cx| {
        set_scope(AwakeScope::Display, cx);
        toggle(cx, reports.sink());
    });
    assert_eq!(cup_of(cx), Cup::Pending);
    cx.run_until_parked();
    assert_eq!(cup_of(cx), Cup::On(Mode::Indefinite));
    assert!(reports.take().is_empty());

    let display_reason = format!("{} keeps the display awake", crate::constants::WINDOW_TITLE);
    stub.inspect(|received| {
        assert_eq!(
            received.screensaver_inhibit,
            [(
                crate::constants::LINUX_APP_ID.to_owned(),
                display_reason.clone()
            )]
        );
        assert_eq!(
            received.logind_inhibit,
            [(
                "idle".to_owned(),
                crate::constants::WINDOW_TITLE.to_owned(),
                display_reason.clone(),
                "block".to_owned(),
            )]
        );
        assert!(received.inhibitor.is_some());
        assert!(!received.inhibitor_closed);
    });

    cx.update(|cx| toggle(cx, reports.sink()));
    assert_eq!(cup_of(cx), Cup::Pending);
    cx.run_until_parked();
    assert_eq!(cup_of(cx), Cup::Off);
    assert!(reports.take().is_empty());
    test_bus::wait_for("the logind inhibitor fd to close", || {
        stub.inspect(|received| received.inhibitor_closed)
    });
    stub.inspect(|received| {
        assert_eq!(received.screensaver_uninhibit, [41]);
        assert_eq!(received.logind_inhibit.len(), 1);
        assert_eq!(received.screensaver_inhibit.len(), 1);
    });

    // System scope: logind alone; the display is allowed to sleep.
    cx.update(|cx| {
        set_scope(AwakeScope::System, cx);
        toggle(cx, reports.sink());
    });
    cx.run_until_parked();
    assert_eq!(cup_of(cx), Cup::On(Mode::Indefinite));
    assert!(reports.take().is_empty());

    let system_reason = format!("{} keeps the system awake", crate::constants::WINDOW_TITLE);
    stub.inspect(|received| {
        assert_eq!(received.screensaver_inhibit.len(), 1);
        assert_eq!(received.screensaver_uninhibit, [41]);
        assert_eq!(
            received.logind_inhibit.last().cloned(),
            Some((
                "idle".to_owned(),
                crate::constants::WINDOW_TITLE.to_owned(),
                system_reason,
                "block".to_owned(),
            ))
        );
        assert!(!received.inhibitor_closed);
    });

    cx.update(|cx| toggle(cx, reports.sink()));
    cx.run_until_parked();
    assert_eq!(cup_of(cx), Cup::Off);
    assert!(reports.take().is_empty());
    test_bus::wait_for("the second logind inhibitor fd to close", || {
        stub.inspect(|received| received.inhibitor_closed)
    });
    stub.inspect(|received| {
        // Releasing a system-only hold never touches ScreenSaver.
        assert_eq!(received.screensaver_uninhibit, [41]);
        assert_eq!(received.logind_inhibit.len(), 2);
    });
}
