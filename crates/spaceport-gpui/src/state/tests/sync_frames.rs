// ABOUTME: Holds an image catalog across a synchronized-output frame that closes with no new pixels.
// ABOUTME: The frame an ended DEC2026 update shows keeps the pixels already on screen.
use super::*;
use spaceport_client::{
    SurfaceImage,
    protocol::{
        SurfaceGraphicsAsset, SurfaceGraphicsAssetKey, SurfaceGraphicsFormat,
        SurfaceGraphicsPlacement, SurfaceGraphicsSource, SurfaceGraphicsTarget,
    },
};

/// One image's identity, as the worker's image store publishes it.
fn asset_key(fingerprint: u64) -> SurfaceGraphicsAssetKey {
    SurfaceGraphicsAssetKey {
        source: SurfaceGraphicsSource::Terminal {
            target: SurfaceGraphicsTarget::Pane {
                pane_id: "p1".into(),
            },
            image_id: 1,
        },
        image_width: 1,
        image_height: 1,
        format: SurfaceGraphicsFormat::Rgba,
        data_len: 4,
        data_fingerprint: fingerprint,
    }
}

/// The pixels for `key`, which the worker publishes ahead of the surface that
/// places them.
fn pixels(key: &SurfaceGraphicsAssetKey) -> Arc<SurfaceImages> {
    Arc::new(
        [SurfaceGraphicsAsset {
            key: key.clone(),
            data: vec![0; 4],
        }]
        .into_iter()
        .collect(),
    )
}

/// A frame at `snapshot`'s revision that places `key` and carries no asset
/// bytes: what a synchronized-output update's close delivers for an image the
/// worker already published.
fn placing(
    snapshot: &ClientShellSnapshot,
    surface_revision: u64,
    key: &SurfaceGraphicsAssetKey,
) -> Arc<PaneSurfaceFrame> {
    let mut frame = (*surface(snapshot)).clone();
    frame.surface_revision = surface_revision;
    frame.graphics.placements = vec![SurfaceGraphicsPlacement {
        asset: key.clone(),
        logical_placement_id: 1,
        x: 0,
        y: 0,
        cols: 1,
        rows: 1,
        source_x: 0,
        source_y: 0,
        source_width: 1,
        source_height: 1,
        x_offset: 0,
        y_offset: 0,
        z: 0,
        scrollback_offset: 0,
    }];
    Arc::new(frame)
}

#[test]
fn a_synchronized_output_close_keeps_the_pixels_already_on_screen() {
    let key = asset_key(1);
    let shown_pixels = pixels(&key);
    let mut state = LiveState::default();
    let first = snapshot();
    state.apply(ClientEvent::Snapshot(first.clone()), describe, localize);
    state.apply(
        ClientEvent::SurfaceImages(shown_pixels.clone()),
        describe,
        localize,
    );
    state.apply(
        ClientEvent::Surface(placing(&first, 1, &key)),
        describe,
        localize,
    );
    assert!(state.surface_ready());
    let shown = state.surface_images.get(&key).map(SurfaceImage::serial);
    assert_eq!(shown, shown_pixels.get(&key).map(SurfaceImage::serial));

    // DECSET 2026 holds the frame its program drew until the update ends, and
    // the close places the image the pixels above already carried: no image
    // set follows the frame.
    let mut next = (*first).clone();
    next.revision += 1;
    let next = Arc::new(next);
    state.apply(ClientEvent::Snapshot(next.clone()), describe, localize);
    assert!(state.pending_snapshot.is_some());
    state.apply(
        ClientEvent::Surface(placing(&next, 2, &key)),
        describe,
        localize,
    );

    assert_eq!(
        state.surface.as_ref().unwrap().projection_revision,
        next.revision
    );
    assert!(Arc::ptr_eq(&state.surface_images, &shown_pixels));
    assert_eq!(
        state.surface_images.get(&key).map(SurfaceImage::serial),
        shown
    );
    assert!(state.pending_surface_images.is_none());
}

#[test]
fn a_frame_whose_own_pixels_arrive_replaces_the_catalog() {
    let key = asset_key(1);
    let mut state = LiveState::default();
    let first = snapshot();
    state.apply(ClientEvent::Snapshot(first.clone()), describe, localize);
    state.apply(ClientEvent::SurfaceImages(pixels(&key)), describe, localize);
    state.apply(
        ClientEvent::Surface(placing(&first, 1, &key)),
        describe,
        localize,
    );
    assert!(state.surface_images.get(&key).is_some());

    // The carried-over catalog belongs to the frame that published no pixels,
    // not to every frame: a replacement's own image set takes its place.
    let replacement_key = asset_key(2);
    let replacement = pixels(&replacement_key);
    let mut next = (*first).clone();
    next.revision += 1;
    let next = Arc::new(next);
    state.apply(ClientEvent::Snapshot(next.clone()), describe, localize);
    state.apply(
        ClientEvent::SurfaceImages(replacement.clone()),
        describe,
        localize,
    );
    state.apply(
        ClientEvent::Surface(placing(&next, 2, &replacement_key)),
        describe,
        localize,
    );

    assert!(Arc::ptr_eq(&state.surface_images, &replacement));
    assert!(state.surface_images.get(&key).is_none());
    assert!(state.pending_surface_images.is_none());
}
