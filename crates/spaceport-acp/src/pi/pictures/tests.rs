// ABOUTME: Pins how many pictures a prompt sends once they pass the bound.
use super::*;

fn picture(bytes: usize) -> wire::ImageContent {
    wire::ImageContent::new("A".repeat(bytes), "image/png")
}

/// The sizes of the pictures `bounded` keeps, in order.
fn kept(images: &[wire::ImageContent]) -> Vec<usize> {
    let sent: Vec<&wire::ImageContent> = images.iter().collect();
    bounded(&sent)
        .iter()
        .map(|image| image.data.len())
        .collect()
}

#[test]
fn a_prompt_under_the_bound_sends_every_picture() {
    let images = [picture(1024), picture(2048), picture(4096)];
    assert_eq!(kept(&images), [1024, 2048, 4096]);
}

#[test]
fn a_prompt_with_no_pictures_sends_none() {
    assert!(kept(&[]).is_empty());
}

#[test]
fn pictures_exactly_at_the_bound_are_all_sent() {
    // Two pictures of 8 MiB each land on the bound, which still sends.
    let images = [picture(8 * 1024 * 1024), picture(8 * 1024 * 1024)];
    assert_eq!(kept(&images), [8 * 1024 * 1024, 8 * 1024 * 1024]);
}

#[test]
fn the_oldest_picture_goes_first_once_a_byte_past_the_bound() {
    let images = [
        picture(8 * 1024 * 1024),
        picture(8 * 1024 * 1024),
        picture(1),
    ];
    assert_eq!(
        kept(&images),
        [8 * 1024 * 1024, 1],
        "the oldest picture is the one left out"
    );
}

#[test]
fn pictures_are_left_out_until_the_rest_fit() {
    let images = [
        picture(6 * 1024 * 1024),
        picture(6 * 1024 * 1024),
        picture(6 * 1024 * 1024),
    ];
    assert_eq!(
        kept(&images),
        [6 * 1024 * 1024, 6 * 1024 * 1024],
        "the two newest fit, the oldest does not"
    );
    let images = [
        picture(6 * 1024 * 1024),
        picture(6 * 1024 * 1024),
        picture(6 * 1024 * 1024),
        picture(6 * 1024 * 1024),
    ];
    assert_eq!(
        kept(&images),
        [6 * 1024 * 1024, 6 * 1024 * 1024],
        "every picture past the bound goes, not only the first"
    );
}

#[test]
fn one_picture_past_the_bound_on_its_own_is_left_out() {
    let images = [picture(MAX_PICTURE_BYTES + 1), picture(16)];
    assert_eq!(
        kept(&images),
        [16],
        "a picture that cannot fit is dropped rather than sent alone"
    );
    assert!(kept(&[picture(MAX_PICTURE_BYTES + 1)]).is_empty());
}
