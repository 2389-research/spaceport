// ABOUTME: Exercises freedesktop notifications and clicks on an isolated D-Bus bus.
// ABOUTME: Stubs the desktop daemon and drives the real zbus listener and poster.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_arguments)]
use super::*;
use crate::{
    test_bus,
    window::system_notifications::{Registry, install_registry},
};
use futures_lite::StreamExt;
use gpui::{SystemNotification, TestAppContext};
use oo7::zbus::zvariant::OwnedValue;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
    time::Instant,
};

#[derive(Debug, Clone)]
struct NotifyCall {
    app_name: String,
    replaces_id: u32,
    app_icon: String,
    summary: String,
    body: String,
    actions: Vec<String>,
    suppress_sound: Option<bool>,
    expire_timeout: i32,
}

#[derive(Debug, Clone, Default)]
struct Calls {
    capability_queries: usize,
    offered: Option<Vec<String>>,
    notify: Vec<NotifyCall>,
}

struct Notifications {
    calls: Arc<Mutex<Calls>>,
    capabilities: Vec<String>,
}

#[oo7::zbus::interface(crate = "oo7::zbus", name = "org.freedesktop.Notifications")]
impl Notifications {
    fn get_capabilities(&self) -> Vec<String> {
        let mut calls = self.calls.lock().unwrap();
        calls.capability_queries += 1;
        calls.offered = Some(self.capabilities.clone());
        self.capabilities.clone()
    }

    fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let suppress_sound = hints
            .get("suppress-sound")
            .and_then(|value| bool::try_from(value).ok());
        let mut calls = self.calls.lock().unwrap();
        let id = 7000 + u32::try_from(calls.notify.len()).unwrap();
        calls.notify.push(NotifyCall {
            app_name,
            replaces_id,
            app_icon,
            summary,
            body,
            actions,
            suppress_sound,
            expire_timeout,
        });
        id
    }
}

enum Command {
    Click(u32),
}

struct Stub {
    calls: Arc<Mutex<Calls>>,
    commands: Option<mpsc::Sender<Command>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Stub {
    fn start(capabilities: &[&str]) -> Self {
        let calls = Arc::new(Mutex::new(Calls::default()));
        let (commands, command_rx) = mpsc::channel::<Command>();
        let (ready, ready_rx) = mpsc::channel::<Result<(), String>>();
        let capabilities: Vec<String> = capabilities.iter().map(|c| (*c).to_owned()).collect();
        let thread_calls = calls.clone();
        let thread = std::thread::spawn(move || {
            let connection = zbus::blocking::connection::Builder::session()
                .and_then(|builder| builder.name(NAME))
                .and_then(|builder| {
                    builder.serve_at(
                        PATH,
                        Notifications {
                            calls: thread_calls,
                            capabilities,
                        },
                    )
                })
                .and_then(|builder| builder.build());
            let connection = match connection {
                Ok(connection) => {
                    ready.send(Ok(())).unwrap();
                    connection
                }
                Err(error) => {
                    let _ = ready.send(Err(error.to_string()));
                    return;
                }
            };
            while let Ok(command) = command_rx.recv() {
                match command {
                    Command::Click(id) => connection
                        .emit_signal(
                            None::<&str>,
                            PATH,
                            NAME,
                            "ActionInvoked",
                            &(id, DEFAULT_ACTION),
                        )
                        .unwrap(),
                }
            }
        });
        ready_rx
            .recv_timeout(test_bus::WAIT)
            .expect("the notification stub did not start")
            .expect("the notification stub could not own the notification name");
        Self {
            calls,
            commands: Some(commands),
            thread: Some(thread),
        }
    }

    fn calls(&self) -> Calls {
        self.calls.lock().unwrap().clone()
    }

    fn click(&self, id: u32) {
        self.commands
            .as_ref()
            .unwrap()
            .send(Command::Click(id))
            .unwrap();
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.commands.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Runs Spaceport's real freedesktop listener and poster off the GPUI thread.
///
/// zbus wakes its tasks from its own executor thread, which GPUI's
/// deterministic test scheduler rejects. The bus half therefore runs here and
/// reports through std channels; the window half stays on the test thread.
struct Bus {
    requests: Option<mpsc::SyncSender<SystemNotification>>,
    shown: mpsc::Receiver<Result<u32, String>>,
    clicks: mpsc::Receiver<Option<u32>>,
    ready: mpsc::Receiver<Result<(), String>>,
    completed: bool,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Bus {
    fn start() -> Self {
        let (requests, request_rx) = mpsc::sync_channel::<SystemNotification>(1);
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        let (shown_tx, shown_rx) = mpsc::channel::<Result<u32, String>>();
        let (clicked_tx, clicked_rx) = mpsc::channel::<Option<u32>>();
        let thread = std::thread::spawn(move || {
            let (session, mut clicks) = match futures_lite::future::block_on(listen()) {
                Ok(listening) => {
                    let _ = ready_tx.send(Ok(()));
                    listening
                }
                Err(error) => {
                    let _ = ready_tx.send(Err(error.to_string()));
                    return;
                }
            };
            let Ok(notification) = request_rx.recv() else {
                return;
            };
            let shown = futures_lite::future::block_on(show(&session, &notification, 0));
            if shown_tx
                .send(shown.map_err(|error| error.to_string()))
                .is_err()
            {
                return;
            }
            let id = match futures_lite::future::block_on(clicks.next()) {
                Some(Ok(message)) => clicked(&message),
                _ => None,
            };
            let _ = clicked_tx.send(id);
        });
        Self {
            requests: Some(requests),
            shown: shown_rx,
            clicks: clicked_rx,
            ready: ready_rx,
            completed: false,
            thread: Some(thread),
        }
    }

    fn ready(&mut self) {
        self.ready
            .recv_timeout(test_bus::WAIT)
            .expect("the freedesktop listener did not start")
            .expect("the freedesktop listener could not connect");
    }

    fn show(&mut self, notification: SystemNotification) -> u32 {
        self.requests.as_ref().unwrap().send(notification).unwrap();
        self.shown
            .recv_timeout(test_bus::WAIT)
            .expect("no Notify reply")
            .expect("Notify failed on the private bus")
    }

    fn clicked(&mut self) -> Option<u32> {
        let id = self
            .clicks
            .recv_timeout(test_bus::WAIT)
            .expect("no ActionInvoked click arrived");
        self.completed = true;
        id
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        if self.completed
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
    }
}

/// The tag `take_system` derives for the notice posted by this fixture.
const TAG: &str = "herdr:ssh:notify:boot-v1:w1:p1";
/// The first notification id the stub hands out.
const BUS_ID: u32 = 7000;

#[gpui::test]
#[ignore = "needs SPACEPORT_TEST_PRIVATE_BUS=1 with both DBUS_*_ADDRESS on one dbus-run-session private bus; never on a real session bus"]
fn freedesktop_notification_click_opens_its_pane_on_a_private_bus(cx: &mut TestAppContext) {
    test_bus::require_private_bus();
    let _bus_lock = test_bus::lock();
    let stub = Stub::start(&["body"]);

    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let (mut remote, _server) = crate::endpoint::lifecycle_tests::connected_endpoint("ssh:notify");
    let mut wire = crate::notifications::tests::notification("Agent needs attention");
    wire.workspace_id = Some("w1".into());
    wire.pane_id = Some("w1:p1".into());
    let notice = crate::notifications::Notice::new(wire, Instant::now())
        .with_snapshot(remote.live().snapshot.as_deref(), crate::state::describe);
    view.update(cx, |view, _| {
        view.config.notifications = crate::config::NotificationConfig {
            enabled: false,
            system: true,
            delay_seconds: 0,
            ..Default::default()
        };
        // Keep the click in its queued state, as the daemon-less fixture does.
        view.options.surface_size.cols = 81;
        view.endpoints[0].detach_for_test();
        remote.toasts.receive([notice]);
        view.endpoints.push(remote);
    });

    cx.update(|_, cx| install_registry(cx));
    view.update_in(cx, |view, window, cx| {
        view.tick_toasts(false, Instant::now(), cx);
        view.post_system_notifications(window, cx);
    });
    let shown = cx.shown_system_notifications();
    let [notification] = shown.as_slice() else {
        panic!("expected one app notification, got {shown:?}");
    };
    assert_eq!(notification.tag, TAG);
    assert_eq!(notification.title, "Agent needs attention");
    assert_eq!(notification.body, "Review\nssh:notify · main");
    assert!(notification.actions.is_empty());
    let notification = notification.clone();
    cx.update(|_, cx| {
        assert!(cx.global::<Registry>().find(TAG).is_some());
    });

    let mut bus = Bus::start();
    bus.ready();
    let calls = stub.calls();
    assert_eq!(calls.capability_queries, 1);
    assert_eq!(calls.offered, Some(vec!["body".into()]));

    let id = bus.show(notification);
    assert_eq!(id, BUS_ID);
    let calls = stub.calls();
    let [call] = calls.notify.as_slice() else {
        panic!("expected one Notify, got {calls:?}");
    };
    assert_eq!(call.app_name, "Spaceport");
    assert_eq!(call.app_name, crate::constants::WINDOW_TITLE);
    assert_eq!(call.replaces_id, 0);
    assert_eq!(call.app_icon, "");
    assert_eq!(call.summary, "Agent needs attention");
    assert_eq!(call.body, "Review\nssh:notify · main");
    assert_eq!(call.actions, ["default", "default"]);
    assert_eq!(call.suppress_sound, Some(true));
    assert_eq!(call.expire_timeout, -1);

    // What the outbox does with Notify's reply before a click can route.
    cx.update(|_, cx| cx.global_mut::<Registry>().set_bus_id(TAG, id));
    stub.click(id);
    assert_eq!(bus.clicked(), Some(id));
    let tag = cx.update(|_, cx| {
        cx.global::<Registry>()
            .find_bus_id(id)
            .map(|posted| posted.tag.to_string())
    });
    assert_eq!(tag.as_deref(), Some(TAG));

    cx.simulate_system_notification_response(gpui::SystemNotificationResponse {
        tag: tag.unwrap().into(),
        action_id: None,
    });
    test_bus::wait_for("the notification click to select its pane", || {
        cx.run_until_parked();
        view.read_with(cx, |view, _| {
            view.selected_endpoint == 1
                && view.pending_navigation == Some(crate::NavigationTarget::Pane("w1:p1".into()))
        })
    });
    view.read_with(cx, |view, _| {
        let (_, notice) = view.endpoints[1].toasts.entries.back().unwrap();
        assert!(notice.is_posted() && !notice.is_visible());
        assert_eq!(notice.pane_id.as_deref(), Some("w1:p1"));
    });
}
