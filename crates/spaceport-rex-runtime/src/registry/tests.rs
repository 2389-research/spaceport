// ABOUTME: Check the fleet holds one record per device and routes by the device key.
// ABOUTME: Keep records found by saved target, never by a native ID or a label.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-19: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::{
    device::DeviceKey,
    session::{Health, Session},
    subscription::{Delivered, open},
};

/// One view of a device, as a window or a reader holds it: the connection
/// record the runtime owns and the native IDs it shows.
struct View {
    device: Option<DeviceKey>,
    session: Session,
    rows: Vec<(String, String)>,
}

impl View {
    fn new(target: &str) -> Self {
        let device = DeviceKey::new(target);
        Self {
            session: Session::new(device.clone()),
            device: Some(device),
            rows: Vec::new(),
        }
    }

    fn detached() -> Self {
        Self {
            device: None,
            session: Session::default(),
            rows: Vec::new(),
        }
    }
}

impl HasSession for View {
    fn session(&self) -> &Session {
        &self.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    fn device(&self) -> Option<&DeviceKey> {
        self.device.as_ref()
    }
}

#[test]
fn a_device_started_without_a_window_becomes_live() {
    let mut registry = Registry::<View>::default();
    let device = DeviceKey::new("local://");
    let (epoch, publish, feed) = open::<u32, &'static str>(device);
    let mut view = View::new("local://");
    view.session_mut().connect(epoch);
    registry.insert(view);
    publish.publish(Delivered::Roster(7)).unwrap();
    let held = registry.find_mut(Some("local://")).unwrap();
    let Some(Delivered::Roster(roster)) = feed.first() else {
        panic!("the first roster reaches the reader")
    };
    assert_eq!(roster, 7);
    assert!(held.session_mut().accept(&feed));
    held.session_mut().verified();
    assert_eq!(held.session().health(), Health::Live);
}

#[test]
fn two_devices_with_the_same_native_ids_stay_two_records() {
    let mut registry = Registry::<View>::default();
    let mut feeds = Vec::new();
    for target in ["lab", "office"] {
        let (epoch, publish, feed) = open::<u32, &'static str>(DeviceKey::new(target));
        let mut view = View::new(target);
        // Both hosts answer with the same session and block IDs.
        view.rows.push(("s".into(), "b".into()));
        view.session_mut().connect(epoch);
        publish.publish(Delivered::Roster(1)).unwrap();
        assert!(view.session_mut().accept(&feed));
        view.session_mut().verified();
        registry.insert(view);
        feeds.push((target, feed));
    }
    assert_eq!(registry.all().len(), 2, "two devices, two records");
    for target in ["lab", "office"] {
        let view = registry.find(Some(target)).unwrap();
        assert_eq!(view.device().map(DeviceKey::as_str), Some(target));
        assert_eq!(view.session().device().as_str(), target);
        assert_eq!(view.rows, vec![("s".to_string(), "b".to_string())]);
    }
    // A delivery from the lab's connection belongs to the lab alone, even
    // though both devices show the same session and block IDs.
    let (lab, lab_feed) = feeds.first().unwrap();
    assert_eq!(*lab, "lab");
    let office = registry.find_mut(Some("office")).unwrap();
    assert!(
        !office.session_mut().accept(lab_feed),
        "another device's connection never lands here"
    );
    assert_eq!(office.session().health(), Health::Live);
}

#[test]
fn a_second_record_for_one_device_replaces_the_one_standing() {
    let mut registry = Registry::<View>::default();
    let mut first = View::new("lab");
    first.rows.push(("s".into(), "a".into()));
    registry.insert(first);
    let mut second = View::new("lab");
    second.rows.push(("s".into(), "b".into()));
    registry.insert(second);
    assert_eq!(registry.all().len(), 1);
    assert_eq!(registry.current().unwrap().rows[0].1, "b");
}

#[test]
fn the_first_record_stands_in_front_and_foreground_moves_it() {
    let mut registry = Registry::<View>::default();
    registry.insert(View::new("lab"));
    registry.insert(View::new("office"));
    assert_eq!(
        registry.current().unwrap().device().map(DeviceKey::as_str),
        Some("lab")
    );
    assert!(registry.foreground(Some("office")));
    assert_eq!(
        registry.current().unwrap().device().map(DeviceKey::as_str),
        Some("office")
    );
    assert!(
        !registry.foreground(Some("studio")),
        "an unknown device is not brought in front"
    );
    assert_eq!(registry.all().len(), 2, "both records keep their place");
}

#[test]
fn a_view_with_no_device_is_found_as_the_none_key() {
    let mut registry = Registry::<View>::default();
    registry.insert(View::detached());
    assert!(registry.find(None).is_some());
    assert!(registry.find(Some("lab")).is_none());
    registry.insert(View::new("lab"));
    assert!(registry.find(None).is_some());
    assert!(registry.find(Some("lab")).is_some());
}

#[test]
fn removing_a_device_leaves_no_record_to_land_on_or_retry() {
    let mut registry = Registry::<View>::default();
    let (epoch, publish, feed) = open::<u32, &'static str>(DeviceKey::new("local://"));
    let mut view = View::new("local://");
    view.session_mut().connect(epoch);
    registry.insert(view);
    publish.publish(Delivered::Roster(1)).unwrap();
    let held = registry.find_mut(Some("local://")).unwrap();
    assert!(held.session_mut().accept(&feed));
    held.session_mut().verified();
    let gone = registry.remove(Some("local://")).unwrap();
    // A delivery that arrives after the device left finds no record to land
    // on, so nothing re-inserts it.
    publish.publish(Delivered::Roster(2)).unwrap();
    assert!(registry.find_mut(Some("local://")).is_none());
    assert!(registry.all().is_empty());
    // The record that left is over: it holds nothing that would wait on the
    // curve or bring the device back, and the fleet stays empty.
    assert!(!gone.session().schedule().waiting());
    assert!(registry.find(Some("local://")).is_none());
    assert!(registry.current().is_none());
}

#[test]
fn removing_the_record_in_front_leaves_a_peer_in_front() {
    let mut registry = Registry::<View>::default();
    registry.insert(View::new("lab"));
    registry.insert(View::new("office"));
    assert!(registry.remove(Some("lab")).is_some());
    assert_eq!(
        registry.current().unwrap().device().map(DeviceKey::as_str),
        Some("office")
    );
    assert!(registry.remove(Some("office")).is_some());
    assert!(registry.current().is_none());
    assert!(registry.remove(Some("office")).is_none());
}

#[test]
fn keeping_only_some_records_leaves_the_front_one_standing() {
    let mut registry = Registry::<View>::default();
    registry.insert(View::new("lab"));
    registry.insert(View::new("office"));
    assert!(registry.foreground(Some("office")));
    registry.retain(|view| view.device().map(DeviceKey::as_str) != Some("lab"));
    assert_eq!(
        registry.current().unwrap().device().map(DeviceKey::as_str),
        Some("office")
    );
    // The record in front left, so the last one kept stands in front.
    registry.retain(|view| view.device().map(DeviceKey::as_str) != Some("office"));
    assert!(registry.current().is_none());
    assert!(registry.all().is_empty());
}
