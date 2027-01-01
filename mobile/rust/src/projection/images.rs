// ABOUTME: Projects the focused pane's terminal images for a native layer over its text.
// ABOUTME: Reports positions in pane cells and serves each image's untrusted bytes by serial.
use super::Projection;
use spaceport_client::ConnectOptions;
use spaceport_client::protocol::{
    SurfaceGraphicsFormat, SurfaceGraphicsPlacement, SurfaceGraphicsSource, SurfaceGraphicsTarget,
    SurfaceRect,
};

/// Images drawn at once in one pane. The phone gives each its own layer.
const MAX_SHOWN: usize = 256;

/// One visible image. Position and size are in terminal cells from the pane's
/// top left corner. The crop is a fraction of the whole image.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MobileImagePlacement {
    /// Names the bytes to pass to `MobileSession::terminal_image`.
    pub serial: u64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub crop_x: f64,
    pub crop_y: f64,
    pub crop_width: f64,
    pub crop_height: f64,
    /// Kitty's stacking order. Later placements win a tie.
    pub z: i32,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MobileImageScene {
    pub version: u64,
    pub placements: Vec<MobileImagePlacement>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MobileImageFormat {
    Rgb,
    Rgba,
    Png,
}

/// Encoded bytes from the remote program. Decode them under a size limit.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct MobileImage {
    pub format: MobileImageFormat,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Projection {
    /// The images on `pane`, or `None` while its surface is not current.
    pub(crate) fn image_scene(&self, pane: &str) -> Option<MobileImageScene> {
        if !self.is_active() {
            return None;
        }
        let (snapshot, surface) = self.coherent()?;
        if snapshot.focused_pane_id.as_deref() != Some(pane) {
            return None;
        }
        let area = surface
            .panes
            .iter()
            .find(|candidate| candidate.pane_id == pane)?
            .inner_rect;
        let mut placements: Vec<_> = surface
            .graphics
            .placements
            .iter()
            .filter(|placement| belongs(&placement.asset.source, pane))
            .filter_map(|placement| {
                let serial = self.images.get(&placement.asset)?.serial();
                position(placement, serial, area, &self.options)
            })
            .take(MAX_SHOWN)
            .collect();
        placements.sort_by_key(|placement| placement.z);
        Some(MobileImageScene {
            version: self.version,
            placements,
        })
    }

    pub(crate) fn image(&self, serial: u64) -> Option<MobileImage> {
        let (_, surface) = self.coherent()?;
        surface.graphics.placements.iter().find_map(|placement| {
            let image = self.images.get(&placement.asset)?;
            (image.serial() == serial).then(|| MobileImage {
                format: match placement.asset.format {
                    SurfaceGraphicsFormat::Rgb => MobileImageFormat::Rgb,
                    SurfaceGraphicsFormat::Rgba => MobileImageFormat::Rgba,
                    SurfaceGraphicsFormat::Png => MobileImageFormat::Png,
                },
                width: placement.asset.image_width,
                height: placement.asset.image_height,
                data: image.data().to_vec(),
            })
        })
    }
}

fn belongs(source: &SurfaceGraphicsSource, pane: &str) -> bool {
    match source {
        SurfaceGraphicsSource::Terminal {
            target: SurfaceGraphicsTarget::Pane { pane_id },
            ..
        }
        | SurfaceGraphicsSource::PaneLayer { pane_id, .. } => pane_id == pane,
        SurfaceGraphicsSource::Terminal {
            target: SurfaceGraphicsTarget::Popup { .. },
            ..
        } => false,
    }
}

fn position(
    placement: &SurfaceGraphicsPlacement,
    serial: u64,
    area: SurfaceRect,
    options: &ConnectOptions,
) -> Option<MobileImagePlacement> {
    // The leading pixel offset shrinks the image inside its cells.
    let span = |start: u16, origin: u16, cells: u32, offset: u32, cell: u32| {
        let start = f64::from(start.checked_sub(origin)?);
        let offset = f64::from(offset) / f64::from(cell.max(1));
        let length = f64::from(cells) - offset;
        (length > 0.).then_some((start + offset, length))
    };
    // A zero length means the rest of the image.
    let crop = |start: u32, length: u32, image: u32| {
        let rest = image.checked_sub(start).filter(|rest| *rest > 0)?;
        let length = if length == 0 { rest } else { length.min(rest) };
        Some((
            f64::from(start) / f64::from(image),
            f64::from(length) / f64::from(image),
        ))
    };
    let key = &placement.asset;
    let (x, width) = span(
        placement.x,
        area.x,
        placement.cols,
        placement.x_offset,
        options.cell_width_px,
    )?;
    let (y, height) = span(
        placement.y,
        area.y,
        placement.rows,
        placement.y_offset,
        options.cell_height_px,
    )?;
    let (crop_x, crop_width) = crop(placement.source_x, placement.source_width, key.image_width)?;
    let (crop_y, crop_height) = crop(
        placement.source_y,
        placement.source_height,
        key.image_height,
    )?;
    Some(MobileImagePlacement {
        serial,
        x,
        y,
        width,
        height,
        crop_x,
        crop_y,
        crop_width,
        crop_height,
        z: placement.z,
    })
}
