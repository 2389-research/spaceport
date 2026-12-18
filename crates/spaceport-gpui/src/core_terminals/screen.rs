// ABOUTME: Assemble terminal frames and validated overlays on the terminal worker.
// ABOUTME: Share the latest screen with the native view and its passive previews.
//! What one attached terminal shows, built from its backend's updates.

use crate::terminal_painter::{ImageTarget, PlacedImages};
use spaceport_backend::{Exit, FrameData, KeyReporting, Refusal, SurfaceUpdate};
use spaceport_client::{
    SurfaceImages,
    protocol::{
        SurfaceGraphicsAsset, SurfaceGraphicsAssetKey, SurfaceGraphicsFormat,
        SurfaceGraphicsPlacement, SurfaceGraphicsSource, SurfaceGraphicsTarget,
    },
};
use std::{
    hash::{DefaultHasher, Hasher},
    sync::Arc,
};

/// The latest screen of one terminal. The worker applies updates to it and
/// the window takes a copy when it changed; `Arc` keeps that copy cheap and
/// lets the worker patch rows without disturbing a frame being painted.
#[derive(Clone, Debug, Default)]
pub(crate) struct Screen {
    pub(crate) bells: u32,
    pub(crate) ended: Option<Exit>,
    /// Why the terminal could not be shown, for its tab to say.
    pub(crate) failure: Option<String>,
    pub(crate) frame: Option<Arc<FrameData>>,
    pub(crate) graphics: Option<Arc<Graphics>>,
    /// Whether the last scroll asked for history further back than this pane
    /// holds, which the attachment answered by landing on its oldest row. The
    /// history compared is this pane's own, so the rows behind it are either
    /// ones the server forgot or ones this client's snapshot budget dropped.
    /// A pane's next scroll clears it: the note describes where the pane came
    /// back to, not what its history holds now.
    pub(crate) history_expired: bool,
    /// The key events the program asked for beyond typed text.
    pub(crate) keys: KeyReporting,
    /// Whether the program reads the mouse, so presses go to it.
    pub(crate) mouse_reporting: bool,
    /// What the host refused to resize, while the terminal stays attached.
    pub(crate) refused: Option<Refusal>,
    pub(crate) scroll: Option<spaceport_backend::PaneSurfaceScrollMetrics>,
    pub(crate) title: Option<String>,
}

impl Screen {
    pub(crate) fn apply(&mut self, update: SurfaceUpdate) {
        match update {
            SurfaceUpdate::Bell => self.bells = self.bells.saturating_add(1),
            SurfaceUpdate::Ended(exit) => self.ended = Some(exit),
            SurfaceUpdate::Frame(frame) => {
                if self
                    .frame
                    .as_ref()
                    .is_some_and(|old| (old.width, old.height) != (frame.width, frame.height))
                {
                    self.graphics = None;
                }
                self.frame = Some(Arc::new(frame));
            }
            SurfaceUpdate::Graphics {
                width,
                height,
                rgba,
            } => {
                self.graphics = self
                    .frame
                    .as_ref()
                    .and_then(|frame| Graphics::new(frame, width, height, rgba))
                    .map(Arc::new);
            }
            SurfaceUpdate::KeyReporting(keys) => self.keys = keys,
            SurfaceUpdate::MouseReporting(reporting) => self.mouse_reporting = reporting,
            SurfaceUpdate::Rows { cursor, rows } => {
                // Rows only patch a frame already shown.
                let Some(frame) = self.frame.as_mut() else {
                    return;
                };
                let frame = Arc::make_mut(frame);
                let width = usize::from(frame.width);
                for row in rows {
                    if row.y >= frame.height {
                        continue;
                    }
                    let start = usize::from(row.y) * width + usize::from(row.x);
                    let room = width.saturating_sub(usize::from(row.x));
                    for (slot, cell) in frame.cells[start..]
                        .iter_mut()
                        .zip(row.cells.into_iter().take(room))
                    {
                        *slot = cell;
                    }
                }
                frame.cursor = cursor;
            }
            SurfaceUpdate::Title(title) => {
                self.title = Some(title).filter(|title| !title.is_empty())
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct Graphics {
    placement: SurfaceGraphicsPlacement,
    images: SurfaceImages,
}

impl Graphics {
    fn new(frame: &FrameData, width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        if rgba.is_empty() || rgba.len() > 32 * 1024 * 1024 {
            return None;
        }
        let mut hash = DefaultHasher::new();
        hash.write(&rgba);
        let key = SurfaceGraphicsAssetKey {
            source: SurfaceGraphicsSource::Terminal {
                target: SurfaceGraphicsTarget::Pane {
                    pane_id: "grid".into(),
                },
                image_id: 1,
            },
            image_width: width,
            image_height: height,
            format: SurfaceGraphicsFormat::Rgba,
            data_len: rgba.len() as u64,
            data_fingerprint: hash.finish(),
        };
        let images: SurfaceImages = [SurfaceGraphicsAsset {
            key: key.clone(),
            data: rgba,
        }]
        .into_iter()
        .collect();
        if images.is_empty() {
            return None;
        }
        let placement = SurfaceGraphicsPlacement {
            asset: key,
            logical_placement_id: 1,
            x: 0,
            y: 0,
            cols: frame.width.into(),
            rows: frame.height.into(),
            source_x: 0,
            source_y: 0,
            source_width: width,
            source_height: height,
            x_offset: 0,
            y_offset: 0,
            z: 1,
            scrollback_offset: 0,
        };
        Some(Self { placement, images })
    }

    pub(crate) fn dimensions(&self) -> (u32, u32) {
        let asset = &self.placement.asset;
        (asset.image_width, asset.image_height)
    }

    pub(crate) fn cell_aspect(&self) -> f32 {
        let p = &self.placement;
        (p.asset.image_width as f32 * p.rows as f32) / (p.asset.image_height as f32 * p.cols as f32)
    }

    pub(crate) fn placed(&self) -> PlacedImages<'_> {
        PlacedImages {
            placements: std::slice::from_ref(&self.placement),
            images: &self.images,
            target: ImageTarget::Main,
        }
    }
}
