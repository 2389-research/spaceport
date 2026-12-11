//! Pins how many of a prompt's pictures pi is sent: the oldest left out once
//! the ones it sends pass the bytes a provider takes.
use super::*;
use crate::pi::pictures::MAX_PICTURE_BYTES;

/// The `prompt` command for pictures of the given byte sizes.
fn pictured(bridge: &mut Bridge, sizes: &[usize]) -> Value {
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
    harness(&outs[0]).clone()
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
    let command = pictured(&mut bridge, &[1024, 2048]);
    assert_eq!(sent(&command), [1024, 2048]);
    assert_eq!(command["images"][0]["mimeType"], "image/png");
}

#[test]
fn a_prompt_with_no_pictures_carries_none() {
    let mut bridge = opened();
    let command = pictured(&mut bridge, &[]);
    assert!(command.get("images").is_none());
    assert_eq!(command["message"], "Look");
}

#[test]
fn a_prompt_over_the_bound_leaves_its_oldest_pictures_out() {
    let mut bridge = opened();
    let big = 6 * 1024 * 1024;
    let command = pictured(&mut bridge, &[big, big, big]);
    assert_eq!(
        sent(&command),
        [big, big],
        "the newest pictures are the ones sent"
    );
}

#[test]
fn a_picture_too_big_on_its_own_is_left_out_of_the_prompt() {
    let mut bridge = opened();
    let command = pictured(&mut bridge, &[MAX_PICTURE_BYTES + 1]);
    assert!(
        command.get("images").is_none(),
        "a prompt sends text rather than a request pi's provider refuses"
    );
    assert_eq!(command["message"], "Look");
}
