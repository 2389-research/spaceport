//! What About's music leaves alone: the notification service and its volume.

use super::*;
use crate::Service;
use crate::playback::MAX_VOLUME;
use spaceport_protocol::SemanticNotificationSound as Sound;

/// A box that plays music leaves the notification service and the volume it
/// plays at exactly as they were: the two share no worker, no level and no
/// device.
#[test]
fn the_notification_volume_and_service_are_untouched() {
    let (service, volumes) = Service::recording_volume();
    service.set_volume(30);
    let mut music = Music::new();
    let score = Arc::new(counting(64));
    let song = music.play(Arc::clone(&score), 0., MAX_VOLUME).unwrap();
    music.set_volume(100);
    let mut track = Track::new(score, &song, RAMP);
    pull(&mut track, 8);
    song.stop();
    // The notification worker still plays its own sounds at its own level.
    assert!(service.play(Sound::Done));
    assert_eq!(volumes.recv().unwrap(), 30);
    assert!(music.take_fault().is_none());
}

/// A handle that plays no sound asks for songs and records them; it never
/// leaves a fault for the box to read, because no device was ever opened.
#[test]
fn a_silent_handle_reports_no_fault() {
    let mut music = Music::new();
    for _ in 0..4 {
        let score = Arc::new(counting(64));
        music.play(Arc::clone(&score), 0., START_VOLUME).unwrap();
        assert!(music.take_fault().is_none());
    }
    assert_eq!(music.asked().len(), 4);
}
