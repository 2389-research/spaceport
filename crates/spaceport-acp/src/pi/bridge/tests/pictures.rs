//! Pins how many of a prompt's pictures pi is sent: the oldest left out once
//! the ones it sends pass the bytes a provider takes, each left-out picture
//! reported to the session so the transcript does not show it as sent.
use super::*;
use crate::harness::omitted::{METHOD, Omitted};
use crate::pi::pictures::MAX_PICTURE_BYTES;

/// Where in the prompt's pictures the bridge told the session it left some
/// out, when it said anything.
fn reported(outs: &[Out]) -> Option<Vec<usize>> {
    outs.iter().find_map(|out| match out {
        Out::Session(Inbound::Notification { method, params }) if method == METHOD => {
            assert_eq!(params["sessionId"], SESSION);
            let omitted = serde_json::from_value::<Omitted>(params.clone()).expect("an omission");
            assert_eq!(omitted.session_id, SESSION);
            Some(omitted.pictures)
        }
        _ => None,
    })
}

/// The `prompt` command for pictures of the given byte sizes, and where in
/// its pictures the bridge said it left some out.
fn pictured(bridge: &mut Bridge, sizes: &[usize]) -> (Value, Option<Vec<usize>>) {
    let images = sizes
        .iter()
        .map(|size| json!({"type": "image", "mimeType": "image/png", "data": "A".repeat(*size)}));
    let prompt: Vec<Value> = std::iter::once(json!({"type": "text", "text": "Look"}))
        .chain(images)
        .collect();
    let outs = bridge.on_session(request(
        2,
        "session/prompt",
        json!({"sessionId": SESSION, "prompt": prompt}),
    ));
    let report = reported(&outs);
    let command = outs
        .iter()
        .find_map(|out| match out {
            Out::Harness(command) => Some(command.clone()),
            Out::Session(_) => None,
        })
        .expect("a prompt for pi");
    (command, report)
}

/// The byte sizes of the pictures a `prompt` command carries, in order.
fn sent(command: &Value) -> Vec<usize> {
    command["images"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|image| image["data"].as_str().unwrap_or_default().len())
        .collect()
}

#[test]
fn a_prompt_under_the_bound_sends_every_picture() {
    let mut bridge = opened();
    let (command, report) = pictured(&mut bridge, &[1024, 2048]);
    assert_eq!(sent(&command), [1024, 2048]);
    assert_eq!(command["images"][0]["mimeType"], "image/png");
    assert_eq!(report, None, "the session has nothing to say");
}

#[test]
fn a_prompt_with_no_pictures_carries_none() {
    let mut bridge = opened();
    let (command, report) = pictured(&mut bridge, &[]);
    assert!(command.get("images").is_none());
    assert_eq!(command["message"], "Look");
    assert_eq!(report, None);
}

#[test]
fn a_prompt_over_the_bound_leaves_its_oldest_pictures_out() {
    let mut bridge = opened();
    let big = 6 * 1024 * 1024;
    let (command, report) = pictured(&mut bridge, &[big, big, big]);
    assert_eq!(
        sent(&command),
        [big, big],
        "the newest pictures are the ones sent"
    );
    assert_eq!(
        report,
        Some(vec![0]),
        "the session is told which picture pi was not given"
    );
}

#[test]
fn every_picture_left_out_is_reported() {
    let mut bridge = opened();
    let big = 6 * 1024 * 1024;
    let (command, report) = pictured(&mut bridge, &[big, big, big, big]);
    assert_eq!(sent(&command), [big, big]);
    assert_eq!(
        report,
        Some(vec![0, 1]),
        "each one left out is named, oldest first"
    );
}

#[test]
fn a_picture_too_big_on_its_own_is_left_out_of_the_prompt() {
    let mut bridge = opened();
    let (command, report) = pictured(&mut bridge, &[MAX_PICTURE_BYTES + 1]);
    assert!(
        command.get("images").is_none(),
        "a prompt sends text rather than a request pi's provider refuses"
    );
    assert_eq!(command["message"], "Look");
    assert_eq!(report, Some(vec![0]));
}
