// ABOUTME: Pins how many pictures a prompt sends once they pass the bound.
// ABOUTME: Pins where in the prompt the ones left out came, for the report.
use super::*;

fn picture(bytes: usize) -> wire::ImageContent {
    wire::ImageContent::new("A".repeat(bytes), "image/png")
}

/// The sizes of the pictures `bounded` keeps, and where the ones it leaves
/// out came, in order.
fn trim(images: &[wire::ImageContent]) -> (Vec<usize>, Vec<usize>) {
    let sent: Vec<&wire::ImageContent> = images.iter().collect();
    let trimmed = bounded(&sent);
    (
        trimmed.kept.iter().map(|image| image.data.len()).collect(),
        trimmed.omitted,
    )
}

/// The sizes of the pictures `bounded` keeps, in order.
fn kept(images: &[wire::ImageContent]) -> Vec<usize> {
    trim(images).0
}

/// Where in `images` the pictures `bounded` leaves out came, in order.
fn omitted(images: &[wire::ImageContent]) -> Vec<usize> {
    trim(images).1
}

#[test]
fn a_prompt_under_the_bound_sends_every_picture() {
    let images = [picture(1024), picture(2048), picture(4096)];
    assert_eq!(kept(&images), [1024, 2048, 4096]);
    assert!(omitted(&images).is_empty());
}

#[test]
fn a_prompt_with_no_pictures_sends_none() {
    assert!(kept(&[]).is_empty());
    assert!(omitted(&[]).is_empty());
}

#[test]
fn pictures_exactly_at_the_bound_are_all_sent() {
    // Two pictures of 8 MiB each land on the bound, which still sends.
    let images = [picture(8 * 1024 * 1024), picture(8 * 1024 * 1024)];
    assert_eq!(kept(&images), [8 * 1024 * 1024, 8 * 1024 * 1024]);
    assert!(omitted(&images).is_empty());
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
    assert_eq!(
        omitted(&images),
        [0],
        "the report names where the left-out picture came"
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
    assert_eq!(omitted(&images), [0]);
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
    assert_eq!(
        omitted(&images),
        [0, 1],
        "each one left out is named, oldest first"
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
    assert_eq!(omitted(&images), [0]);
    let too_big = [picture(MAX_PICTURE_BYTES + 1)];
    assert!(kept(&too_big).is_empty());
    assert_eq!(
        omitted(&too_big),
        [0],
        "a prompt left with no picture still says which it left out"
    );
}

#[test]
fn every_picture_can_be_left_out() {
    // Three pictures of 6 MiB: two fit, and one over the bound on its own
    // would leave the prompt with nothing.
    let images = [
        picture(MAX_PICTURE_BYTES + 1),
        picture(MAX_PICTURE_BYTES + 1),
    ];
    assert!(kept(&images).is_empty());
    assert_eq!(omitted(&images), [0, 1]);
}

#[test]
fn a_prompt_keeps_its_newest_pictures_across_the_bound() {
    // The bound is on the pictures the request sends, so the last picture
    // always goes whatever the ones before it weigh.
    let images = [
        picture(MAX_PICTURE_BYTES),
        picture(MAX_PICTURE_BYTES),
        picture(1024),
    ];
    assert_eq!(
        kept(&images),
        [1024],
        "the newest picture is sent even when it is the smallest"
    );
    assert_eq!(omitted(&images), [0, 1]);
}
