//! What the sound never reaches: a frame is drawn from the clock and the look,
//! and nothing else.

use super::*;

/// The picture is the clock's and the look's, never the sound's: the same
/// instant draws the same frame with the music on and off, so the score strip
/// and every other pixel are a periodic accent of the scene rather than an
/// amplitude meter of what the reader hears.
#[test]
fn the_picture_never_reads_the_sound() {
    let mut session = opened();
    session.music_off = true;
    let quiet = FrameInput::of(&session, 4.25);
    session.music_off = false;
    let loud = FrameInput::of(&session, 4.25);
    assert_eq!(quiet, loud, "the sound moved the picture");
    // And the instant the sound drives is the only thing that does move it.
    session.music_off = true;
    assert_ne!(FrameInput::of(&session, 4.5), quiet);
}
