// ABOUTME: Record one committed capture through the real client, then replay what was recorded.
// ABOUTME: A recording only earns its place if it is a capture: it must replay.

use super::*;
use crate::replay::fixture::{Direction, Frame};
use crate::replay::peer::ReplayStream;

/// One capture, replayed with the client's own stream recorded.
fn recorded(fixture: &Fixture) -> crate::Result<Recorded> {
    let (stream, _journal) = ReplayStream::connect(fixture, &Plan::Clean)?;
    let (recording, recorded) = Recording::new(stream);
    crate::control::observe(recording, &serde_json::to_vec(&fixture.target)?, |_| {
        Ok(false)
    })?;
    Ok(recorded)
}

/// The frames' direction and message, which is what a capture holds. Each
/// text is compared as JSON: the client writes its fields in its own order.
fn crossed(frames: &[Frame]) -> Vec<(Direction, serde_json::Value)> {
    frames
        .iter()
        .map(|frame| {
            let message = serde_json::from_str(&frame.text)
                .unwrap_or_else(|error| panic!("a frame is not JSON: {error}"));
            (frame.direction, message)
        })
        .collect()
}

/// Name the checkpoint just before the one frame whose text holds `needle`.
fn name(frames: &mut [Frame], needle: &str, checkpoint: &str) {
    let index = frames
        .iter()
        .position(|frame| frame.text.contains(needle))
        .unwrap_or_else(|| panic!("no recorded frame holds {needle}"));
    frames[index].at = Some(checkpoint.to_owned());
}

/// A capture built from what one recording took, with the checkpoints a
/// regression needs named on it.
fn committed(fixture: &Fixture, mut frames: Vec<Frame>) -> Result<Fixture, Error> {
    name(&mut frames, "\"type\":\"welcome\"", "welcome");
    name(&mut frames, "\"listeners\"", "status-reply");
    let mut value: serde_json::Value = serde_json::from_slice(&fixture.encode()?)?;
    value["frames"] = serde_json::to_value(&frames)?;
    Fixture::decode(&serde_json::to_vec(&value)?)
}

#[::std::prelude::v1::test]
fn a_recording_holds_the_frames_that_crossed_the_stream() -> crate::Result<()> {
    let fixture = capture("one-session");
    let recorded = recorded(&fixture)?;
    assert_eq!(crossed(&recorded.frames()), crossed(&fixture.frames));
    Ok(())
}

#[::std::prelude::v1::test]
fn what_a_recording_took_replays_as_a_capture() -> crate::Result<()> {
    let fixture = capture("one-session");
    let frames = recorded(&fixture)?.frames();
    let recaptured = committed(&fixture, frames)?;
    assert_eq!(recaptured.checkpoints(), ["welcome", "status-reply"]);
    // The frames are the exchange: the capture replays it unbroken, writing
    // each request the capture holds exactly once.
    let report = replay(&recaptured, &Plan::Clean)?;
    let requests = recaptured
        .frames
        .iter()
        .filter(|frame| frame.direction == Direction::Out)
        .count();
    assert!(report.converged(), "{:?}", report.outcome);
    assert_eq!(report.writes, requests);
    // And a checkpoint it names is one a fault can fire at.
    let broken = replay(&recaptured, &Plan::at("status-reply", Fault::Restart))?;
    assert!(!broken.converged(), "{:?}", broken.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_recording_of_an_unfinished_epoch_holds_what_crossed_before_it() -> crate::Result<()> {
    let fixture = capture("epoch-empty");
    let (stream, _journal) =
        ReplayStream::connect(&fixture, &Plan::at("status-reply", Fault::HalfOpen))?;
    let (mut recording, recorded) = Recording::new(stream);
    // The stream stays open and silent, so the client ends its own epoch; what
    // it wrote before that is what a capture of this failure holds.
    let ended = crate::control::observe(
        &mut recording,
        &serde_json::to_vec(&fixture.target)?,
        |_| Ok(false),
    );
    assert!(ended.is_err());
    let frames = recorded.frames();
    assert_eq!(frames.len(), 3, "{:?}", crossed(&frames));
    assert!(frames[0].text.contains("\"type\":\"hello\""));
    assert!(frames[1].text.contains("\"type\":\"welcome\""));
    // The status request went out; the silence began before its reply came back.
    assert_eq!(frames[2].direction, Direction::Out);
    assert!(frames[2].text.contains("\"method\":\"server.status\""));
    Ok(())
}
