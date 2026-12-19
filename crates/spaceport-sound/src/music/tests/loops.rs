//! Every score the box ships, played twice through the source a device pulls.

use super::*;
use crate::playback::MAX_VOLUME;
use crate::tracker;

/// Every one of the ten scores plays two whole loops on the fake sink, and the
/// sample it presents is the score's own at the frame it says it is on.
#[test]
fn every_score_plays_two_loops() {
    let rate = f64::from(tracker::RATE);
    for (file, bytes) in bundled() {
        let score = Arc::new(tracker::decode(bytes).unwrap_or_else(|error| {
            panic!("{file} does not decode: {error}");
        }));
        let frames = score.frames();
        let mut music = Music::new();
        let song = music
            .play(Arc::clone(&score), 0., MAX_VOLUME)
            .unwrap_or_else(|| panic!("{file} is no song"));
        let mut track = Track::new(Arc::clone(&score), &song, RAMP);
        // Read every frame of the first loop and of the second, and the samples
        // a stride apart: the score's own, with no gain on them past the ramp.
        for frame in 0..2 * frames {
            let (left, right) = (track.next(), track.next());
            let (Some(left), Some(right)) = (left, right) else {
                panic!("{file} ended at frame {frame} of {}", 2 * frames);
            };
            if frame % 4_096 == 0 {
                assert_eq!(left, score.left[frame % frames], "{file} at {frame}");
                assert_eq!(right, score.right[frame % frames], "{file} at {frame}");
            }
        }
        assert_eq!(song.seconds(), 2. * frames as f64 / rate, "{file}");
    }
}

/// Nothing plays before the box asks, and what it asks for is one song: a
/// handle with no song has asked for nothing and holds no score.
#[test]
fn every_score_is_asked_for_once() {
    for (file, bytes) in bundled() {
        let score = Arc::new(tracker::decode(bytes).unwrap());
        let mut music = Music::new();
        assert!(music.asked().is_empty(), "{file} was asked for unasked");
        music.play(Arc::clone(&score), 0., START_VOLUME).unwrap();
        assert_eq!(music.asked().len(), 1, "{file}");
        assert_eq!(music.asked()[0].frames, score.frames(), "{file}");
    }
}
