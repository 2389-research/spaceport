// ABOUTME: Checks which terminal images reach the phone and where they sit in the pane.
// ABOUTME: Runs the direct attach path against a disposable Herdr daemon for live positions.
use super::*;

mod live;

fn key(pane: &str, id: u32) -> SurfaceGraphicsAssetKey {
    SurfaceGraphicsAssetKey {
        source: SurfaceGraphicsSource::Terminal {
            target: SurfaceGraphicsTarget::Pane {
                pane_id: pane.into(),
            },
            image_id: id,
        },
        image_width: 4,
        image_height: 2,
        format: SurfaceGraphicsFormat::Rgb,
        data_len: 24,
        data_fingerprint: u64::from(id),
    }
}

fn placement(asset: SurfaceGraphicsAssetKey) -> SurfaceGraphicsPlacement {
    SurfaceGraphicsPlacement {
        asset,
        logical_placement_id: 1,
        x: 1,
        y: 1,
        cols: 2,
        rows: 1,
        source_x: 0,
        source_y: 0,
        source_width: 0,
        source_height: 0,
        x_offset: 0,
        y_offset: 0,
        z: 0,
        scrollback_offset: 0,
    }
}

fn state(placements: Vec<SurfaceGraphicsPlacement>) -> Projection {
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    state.snapshot(Arc::new(snapshot()));
    state.images = Arc::new(
        placements
            .iter()
            .map(|placement| SurfaceGraphicsAsset {
                key: placement.asset.clone(),
                data: vec![7; 24],
            })
            .collect(),
    );
    let mut frame = surface();
    frame.graphics.placements = placements;
    state.surface(Arc::new(frame));
    state
}

#[test]
fn an_image_is_placed_from_its_panes_corner() {
    let state = state(vec![placement(key("w1:p1", 1))]);
    let scene = state.image_scene("w1:p1").unwrap();
    let [image] = scene.placements.as_slice() else {
        panic!("{scene:?}")
    };
    // The fixture pane starts at column 1, row 0.
    assert_eq!((image.x, image.y), (0., 1.));
    assert_eq!((image.width, image.height), (2., 1.));
    assert_eq!((image.crop_width, image.crop_height), (1., 1.));
    let bytes = state.image(image.serial).unwrap()();
    assert_eq!((bytes.width, bytes.height), (4, 2));
    assert_eq!(bytes.data, vec![7; 24]);
    assert!(state.image(image.serial + 1_000_000).is_none());
}

#[test]
fn offsets_and_crops_become_fractions() {
    let state = state(vec![SurfaceGraphicsPlacement {
        source_x: 1,
        source_width: 2,
        source_y: 1,
        x_offset: 4,
        y_offset: 4,
        ..placement(key("w1:p1", 1))
    }]);
    let scene = state.image_scene("w1:p1").unwrap();
    let image = &scene.placements[0];
    assert_eq!((image.x, image.width), (0.5, 1.5));
    assert_eq!((image.y, image.height), (1.25, 0.75));
    assert_eq!((image.crop_x, image.crop_width), (0.25, 0.5));
    assert_eq!((image.crop_y, image.crop_height), (0.5, 0.5));
}

#[test]
fn malformed_and_foreign_placements_are_left_out() {
    let good = placement(key("w1:p1", 1));
    let state = state(vec![
        placement(key("other", 2)),
        SurfaceGraphicsPlacement {
            source_x: 4,
            ..good.clone()
        },
        SurfaceGraphicsPlacement {
            x: 0,
            ..good.clone()
        },
        SurfaceGraphicsPlacement {
            x_offset: 16,
            ..good.clone()
        },
        SurfaceGraphicsPlacement {
            cols: 0,
            ..good.clone()
        },
        SurfaceGraphicsPlacement {
            source_width: u32::MAX,
            ..good
        },
    ]);
    let scene = state.image_scene("w1:p1").unwrap();
    assert_eq!(scene.placements.len(), 1, "{scene:?}");
    assert_eq!(scene.placements[0].crop_width, 1.);
}

#[test]
fn stacking_order_is_stable() {
    let layer = |id, z| SurfaceGraphicsPlacement {
        z,
        ..placement(key("w1:p1", id))
    };
    let state = state(vec![layer(1, 3), layer(2, -1), layer(3, 3)]);
    let ids: Vec<_> = state.image_scene("w1:p1").unwrap().placements;
    let serial = |id| state.images.get(&key("w1:p1", id)).unwrap().serial();
    assert_eq!(
        ids.iter().map(|p| p.serial).collect::<Vec<_>>(),
        [serial(2), serial(1), serial(3)]
    );
}

#[test]
fn a_stale_or_parked_view_has_no_scene() {
    let mut state = state(vec![placement(key("w1:p1", 1))]);
    assert!(state.image_scene("w1:p2").is_none());
    // Only the placement counts: missing pixels leave the gap blank.
    let images = std::mem::take(&mut state.images);
    assert!(state.image_scene("w1:p1").unwrap().placements.is_empty());
    state.images = images;
    state.park();
    assert!(state.image_scene("w1:p1").is_none());
}

#[test]
fn a_drawn_frame_carries_its_own_images() {
    let state = state(vec![placement(key("w1:p1", 1)), placement(key("other", 2))]);
    let terminal = state.view().terminal.unwrap();
    assert_eq!(
        terminal.images,
        state.image_scene("w1:p1").unwrap().placements
    );
    assert_eq!(terminal.images.len(), 1);
    assert_eq!(terminal.images[0].encoded_bytes, 24);
}

#[test]
fn a_popup_shows_only_its_own_images_from_its_own_corner() {
    let popup = |id: &str, image| SurfaceGraphicsAssetKey {
        source: SurfaceGraphicsSource::Terminal {
            target: SurfaceGraphicsTarget::Popup {
                terminal_id: id.into(),
            },
            image_id: image,
        },
        ..key("w1:p1", image)
    };
    let placements = vec![
        placement(key("w1:p1", 1)),
        placement(popup("popup1", 2)),
        placement(popup("closed", 3)),
    ];
    let mut state = state(placements.clone());
    let mut frame = surface();
    frame.graphics.placements = placements;
    frame.popup = Some(Box::new(ClientShellPopupSurface {
        terminal_id: "popup1".into(),
        title: String::new(),
        width: None,
        height: None,
        frame: frame.frame.clone(),
        mouse_reporting: false,
        sgr_pixel_mouse: false,
        pixel_width: 24,
        pixel_height: 32,
    }));
    state.surface(Arc::new(frame));
    let images = state.view().terminal.unwrap().images;
    let serial = state.images.get(&popup("popup1", 2)).unwrap().serial();
    assert_eq!(images.len(), 1, "{images:?}");
    assert_eq!(images[0].serial, serial);
    // The pane starts at column 1, but a popup counts from its own corner.
    assert_eq!((images[0].x, images[0].y), (1., 1.));
}
