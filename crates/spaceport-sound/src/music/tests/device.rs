//! What the handle does before any consent: nothing at all.

use super::*;

/// A box that has not asked for a song has opened nothing: no worker, no stream
/// and no device, and there is nothing to read.
#[test]
fn a_new_handle_opens_nothing() {
    let music = Music::new();
    assert!(music.asked().is_empty());
    assert!(music.take_fault().is_none());
}

/// A song is asked for once, at the second and level the box named, and the song
/// the box is answered with reads the second it started at.
#[test]
fn a_song_is_asked_for_at_the_second_the_box_names() {
    let mut music = Music::new();
    let score = Arc::new(counting(64));
    let song = music.play(Arc::clone(&score), 1.5, START_VOLUME).unwrap();
    assert_eq!(
        music.asked(),
        &[Asked {
            frames: 64,
            start: 1.5,
            volume: START_VOLUME,
        }]
    );
    assert_eq!(song.seconds(), 1.5);
    assert_eq!(music.asked().len(), 1, "the box asked for two songs");
}

/// A level above the loudest this process plays is played at the loudest it
/// plays, on the one curve every sound of this process follows.
#[test]
fn a_level_above_the_hosts_cap_is_clamped() {
    let mut music = Music::new();
    let score = Arc::new(counting(64));
    music.play(Arc::clone(&score), 0., u8::MAX).unwrap();
    assert_eq!(music.asked()[0].volume, MAX_VOLUME);
}

/// The level a song is set to is the level a song plays at: the handle records
/// what it was asked for, clamped to the loudest this process plays, and a song
/// already playing is told the same.
#[test]
fn a_level_is_the_level_the_song_plays_at() {
    let mut music = Music::new();
    let score = Arc::new(counting(64));
    music.play(Arc::clone(&score), 0., START_VOLUME).unwrap();
    music.set_volume(60);
    music.set_volume(u8::MAX);
    assert_eq!(music.levels(), vec![60, MAX_VOLUME]);
    assert_eq!(music.asked()[0].volume, START_VOLUME);
}

/// A score with no frames is no song: the box is answered with nothing and
/// nothing is asked for.
#[test]
fn a_score_with_no_frames_plays_nothing() {
    let mut music = Music::new();
    assert!(
        music
            .play(Arc::new(counting(0)), 0., START_VOLUME)
            .is_none()
    );
    assert!(music.asked().is_empty());
}

/// A fault the device reports is read once, and clearing it is the box's own
/// decision: nothing here retries a device that failed.
#[test]
fn a_fault_is_read_once() {
    let music = Music::new();
    music.fail(Fault::Lost);
    assert_eq!(music.take_fault(), Some(Fault::Lost));
    assert_eq!(music.take_fault(), None);
    music.fail(Fault::Open);
    assert_eq!(music.take_fault(), Some(Fault::Open));
}

/// The second a song is asked for is never negative: a box showing a negative
/// instant starts at the score's beginning.
#[test]
fn a_song_never_starts_before_its_score() {
    let mut music = Music::new();
    let score = Arc::new(counting(64));
    let song = music.play(Arc::clone(&score), -2., START_VOLUME).unwrap();
    assert_eq!(song.seconds(), 0.);
    assert_eq!(music.asked()[0].start, 0.);
}
