//! The count the box's animation clock is read from: the frames the stream has
//! presented, unwrapped across the score's loops.

use super::*;

/// A song counts every frame it presents, from the second it started at and
/// across the loop: the box's clock reads it as seconds.
#[test]
fn a_song_counts_the_frames_it_presents() {
    let rate = f64::from(crate::tracker::RATE);
    let (_music, song, mut track) = playing(counting(32));
    assert_eq!(song.seconds(), 0.);
    // Two loops and a little: the count does not restart at the score's seam.
    let mut frames = 0;
    while frames < 70 {
        pull(&mut track, 1);
        frames += 1;
        assert_eq!(song.seconds(), frames as f64 / rate, "after {frames}");
    }
}

/// A song asked for at a second of the score plays that second's frame first and
/// counts from there, so the picture the box was showing and the sample the
/// device plays are one phase.
#[test]
fn a_song_counts_from_the_second_it_was_asked_for() {
    let rate = f64::from(crate::tracker::RATE);
    let frames = 1_024;
    let mut music = Music::new();
    let score = Arc::new(counting(frames));
    let song = music.play(Arc::clone(&score), 0.5, START_VOLUME).unwrap();
    let mut track = Track::new(score, &song, RAMP);
    assert_eq!(song.seconds(), 0.5);
    // The frame the half second before the score's start lands on, which is
    // where the song begins; the ramp is behind us by the time the level is up.
    let first = (0.5 * rate) as usize % frames;
    let ramp = ramp_frames();
    pull(&mut track, ramp);
    let heard = pull(&mut track, 1);
    let at = (first + ramp) % frames;
    assert_eq!(heard[0].0, at as f32, "the score starts at another frame");
    assert_eq!(heard[0].1, 1_000. - at as f32);
    assert_eq!(song.seconds(), 0.5 + (ramp + 1) as f64 / rate);
}

/// A stopped song keeps the count it had: a song the box has replaced can never
/// move the clock of the one that replaced it.
#[test]
fn a_stopped_song_counts_nothing_more() {
    let (_music, song, mut track) = playing(flat(4_096, 1.));
    pull(&mut track, 40);
    let stopped = song.seconds();
    song.stop();
    let fade = pull(&mut track, 4_096);
    assert!(!fade.is_empty());
    assert_eq!(song.seconds(), stopped + fade.len() as f64 / 32_000.);
    assert!(track.next().is_none());
    assert_eq!(song.seconds(), stopped + fade.len() as f64 / 32_000.);
}
