// ABOUTME: Bounds the pictures one pi prompt carries by their base64 bytes.
//! pi compacts by tokens while pictures weigh in bytes, so a conversation of
//! screenshots can sit inside pi's token budget and still make a request the
//! provider refuses with `413 request_too_large`. A prompt's oldest pictures
//! are left out once the ones it sends pass [`MAX_PICTURE_BYTES`]: the copy pi
//! is sent, never the transcript's own record.

use acp::v1 as wire;

/// Base64 bytes of pictures one prompt may send. A request past this is
/// refused before the model reads it, which costs the whole turn.
pub(super) const MAX_PICTURE_BYTES: usize = 16 * 1024 * 1024;
// The same bound, spelled in the pi extension: `pi/extension/trim_pictures.js`
// declares its own; change both together or the two trims diverge.

/// The newest of `images` whose base64 fits [`MAX_PICTURE_BYTES`], oldest
/// left out first, in the order they came.
pub(super) fn bounded<'a>(images: &'a [&'a wire::ImageContent]) -> &'a [&'a wire::ImageContent] {
    let mut total: usize = images.iter().map(|image| image.data.len()).sum();
    let mut skipped = 0;
    while total > MAX_PICTURE_BYTES && skipped < images.len() {
        total -= images[skipped].data.len();
        skipped += 1;
    }
    &images[skipped..]
}

#[cfg(test)]
mod tests;
