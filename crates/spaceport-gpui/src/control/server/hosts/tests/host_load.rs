use super::super::load::list;
use super::*;
use crate::host_load::{Load, Memory};

#[gpui::test]
fn load_lists_every_host_and_says_why_it_is_empty(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints.push(crate::endpoint::Endpoint::new(
                "ssh:devbox".into(),
                "Devbox".into(),
                spaceport_client::ConnectTarget::Ssh {
                    target: "me@devbox".into(),
                    session: "default".into(),
                },
                true,
            ));
            view.host_load.seed(
                spaceport_remote::Host::Local,
                Load {
                    cpu: Some(12.),
                    memory: Memory::Percent(34.),
                },
            );
            view.host_load.seed(
                spaceport_remote::Host::Ssh("me@devbox".into()),
                Load {
                    cpu: None,
                    memory: Memory::Pressure(
                        crate::control::protocol::hosts::MemoryPressure::Critical,
                    ),
                },
            );
            let Response::Host {
                reply: Reply::Load { hosts, note },
            } = list(view)
            else {
                panic!("expected load");
            };
            let summary: Vec<_> = hosts
                .iter()
                .map(|host| {
                    (
                        host.label.as_str(),
                        host.cpu_percent,
                        host.memory_percent,
                        host.memory_pressure,
                    )
                })
                .collect();
            assert_eq!(
                summary,
                [
                    ("Local", Some(12.), Some(34.), None),
                    (
                        "Devbox",
                        None,
                        None,
                        Some(crate::control::protocol::hosts::MemoryPressure::Critical)
                    ),
                ]
            );
            assert_eq!(note, None);
            // A window that does not sample says so rather than reporting
            // every host as idle.
            view.config.show_host_load = false;
            let Response::Host {
                reply: Reply::Load { note, .. },
            } = list(view)
            else {
                panic!("expected load");
            };
            let note = note.unwrap_or_default();
            assert!(note.contains("show_host_load"), "{note}");
        })
    });
}

#[gpui::test]
fn a_host_that_has_not_reported_has_no_readings(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            let Response::Host {
                reply: Reply::Load { hosts, .. },
            } = list(view)
            else {
                panic!("expected load");
            };
            let [host] = hosts.as_slice() else {
                panic!("the fixture has one host");
            };
            assert_eq!(host.cpu_percent, None);
            assert_eq!(host.memory_percent, None);
            assert_eq!(host.memory_pressure, None);
        })
    });
}
