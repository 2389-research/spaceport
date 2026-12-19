//! The gain a song starts and ends with: a ramp at each edge, never a click.

use super::*;

/// How long a ramp takes is between twelve and thirty-five milliseconds: long
/// enough not to click, short enough to be a change of song.
#[test]
fn a_ramp_is_a_few_milliseconds() {
    let millis = RAMP.as_secs_f64() * 1000.;
    assert!((12. ..=35.).contains(&millis), "the ramp takes {millis} ms");
}

/// A song fades in over its ramp and then plays every frame at the level it was
/// asked for.
#[test]
fn a_song_fades_in_over_its_ramp() {
    let (_music, _song, mut track) = playing(flat(4_096, 1.));
    let frames = pull(&mut track, ramp_frames() + 8);
    let ramp = ramp_frames();
    for (at, (left, right)) in frames.iter().enumerate().take(ramp - 1) {
        assert_eq!(left, right, "the two channels ramp together");
        assert!(
            *left > 0. && *left < 1.,
            "frame {at} of the ramp plays at {left}"
        );
        if at > 0 {
            assert!(*left > frames[at - 1].0, "the ramp does not rise at {at}");
        }
    }
    for (at, (left, _)) in frames.iter().enumerate().skip(ramp) {
        assert_eq!(*left, 1., "frame {at} is past the ramp and quiet");
    }
}

/// A song the box stops ramps its gain down, ends, and counts no further frame:
/// the song after it begins where this one leaves off.
#[test]
fn a_stopped_song_fades_out_and_ends() {
    let (_music, song, mut track) = playing(flat(4_096, 1.));
    let heard = pull(&mut track, 100);
    assert_eq!(heard.len(), 100);
    let presented = song.seconds();
    song.stop();
    let fade = pull(&mut track, ramp_frames() + 8);
    assert_eq!(fade.len(), ramp_frames(), "the fade is not one ramp long");
    for (at, (left, _)) in fade.iter().enumerate() {
        assert!(*left <= 1. && *left >= 0., "frame {at} plays at {left}");
    }
    assert!(fade.last().unwrap().0 < fade[0].0, "the fade does not fall");
    assert!(track.next().is_none(), "the song plays past its fade");
    assert_eq!(
        song.seconds(),
        presented + ramp_frames() as f64 / f64::from(crate::tracker::RATE),
        "the count moves after the fade"
    );
}
