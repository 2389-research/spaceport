//! The one still the case's screen shows: 480 × 270, the reference preview's
//! own frame for scene 01, "Last Exit", at `t = 1.25` s.
//!
//! **How it was captured.** `disk.c` — the renderer the preview embeds, built
//! for the preview as `disk.wasm` — compiled with `cc -std=c99 -O3`, called as
//! `render(0, 1.25f)`, and its 518,400 opaque RGBA8 bytes written out as
//! `assets/about/disk-still.png` verbatim, top-left origin, stride 1,920. The
//! wordmark pass is left off: whether the box carries the reference's stencil
//! or our own mark is decision 4 (PRD #1318 §5.2), and the pass is not this
//! slice's. The frame is the one PRD §13 pins for that scene and time: its
//! FNV-1a checksum over the framebuffer is `ea7e2139`, the "01 clean" pair.
//!
//! The still is a build-time asset, not a render: slice 2 chooses how the box
//! draws a moving scene, and nothing here touches that.
//!
//! **A gap slice 2 inherits.** GPUI 0.3.0 samples images linearly and offers
//! no nearest-neighbour filter, so the design's `image-rendering: pixelated`
//! (shell.html) is not honored yet and the 2×2 edges soften at draw time.
//! What this slice pins instead: the source's exact geometry (480 × 270), the
//! 2×2 scale at the cap, the aspect, and `ObjectFit::Contain` clipping rather
//! than stretching. If slice 2's moving scene needs hard pixel edges, it needs
//! a nearest-neighbour sampling path first.

use gpui::{Image, ImageFormat, ImageSource};
use std::{sync::Arc, sync::LazyLock};

/// The scene the box opens on, counted from one as the reference counts.
pub(in crate::about) const SCENE: usize = 1;
/// The framebuffer's own size, and the size every drawing scale is counted
/// against.
pub(in crate::about) const SOURCE_WIDTH: f32 = 480.;
pub(in crate::about) const SOURCE_HEIGHT: f32 = 270.;

/// The image the box embeds.
static BYTES: &[u8] = include_bytes!("../../assets/about/disk-still.png");

/// The still, as the source an `img` element draws.
///
/// One decoded asset for the window's life, keyed on the bytes' own hash, so
/// a redraw asks for the picture it already has and no frame adds a cache
/// entry (PRD §6.2's rule for the moving scenes, applied to the still).
pub(in crate::about) fn image() -> ImageSource {
    static STILL: LazyLock<Arc<Image>> =
        LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Png, BYTES.to_vec())));
    ImageSource::Image(STILL.clone())
}

/// The embedded asset, for a test that pins the picture's own size.
#[cfg(test)]
pub(in crate::about) fn bytes() -> &'static [u8] {
    BYTES
}
