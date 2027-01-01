// ABOUTME: Projects the terminal images of the focused pane or its popup for native drawing.
// ABOUTME: Reports positions in terminal cells and serves each image's untrusted bytes by serial.
use super::Projection;
use spaceport_client::ConnectOptions;
use spaceport_client::protocol::{
    ClientShellSnapshot, PaneSurfaceFrame, SurfaceGraphicsFormat, SurfaceGraphicsPlacement,
    SurfaceGraphicsSource, SurfaceGraphicsTarget, SurfaceRect,
};

/// Images drawn at once in one terminal. The iPhone gives each its own layer.
const MAX_SHOWN: usize = 256;

/// One visible image. Position and size are in terminal cells from the top left
/// corner of its pane or popup. The crop is a fraction of the whole image.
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
    /// Kitty's stacking order. Later placements win a tie. Negative goes behind text.
    pub z: i32,
    /// Size of the bytes `MobileSession::terminal_image` would copy.
    #[uniffi(default = 0)]
    pub encoded_bytes: u64,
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

/// The terminal whose images are wanted.
#[derive(Clone, Copy)]
enum Owner<'a> {
    Pane(&'a str),
    Popup(&'a str),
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
        Some(MobileImageScene {
            version: self.version,
            placements: self.placements(surface, Owner::Pane(pane), area),
        })
    }

    /// The images in the terminal that `view` draws from the same frame.
    pub(super) fn drawn_images(
        &self,
        snapshot: &ClientShellSnapshot,
        surface: &PaneSurfaceFrame,
    ) -> Vec<MobileImagePlacement> {
        if let Some(popup) = &surface.popup {
            let area = SurfaceRect {
                x: 0,
                y: 0,
                width: popup.frame.width,
                height: popup.frame.height,
            };
            return self.placements(surface, Owner::Popup(&popup.terminal_id), area);
        }
        snapshot
            .focused_pane_id
            .as_deref()
            .and_then(|focused| surface.panes.iter().find(|pane| pane.pane_id == focused))
            .map(|pane| self.placements(surface, Owner::Pane(&pane.pane_id), pane.inner_rect))
            .unwrap_or_default()
    }

    fn placements(
        &self,
        surface: &PaneSurfaceFrame,
        owner: Owner<'_>,
        area: SurfaceRect,
    ) -> Vec<MobileImagePlacement> {
        let mut placements: Vec<_> = surface
            .graphics
            .placements
            .iter()
            .filter(|placement| belongs(&placement.asset.source, owner))
            .filter_map(|placement| {
                let serial = self.images.get(&placement.asset)?.serial();
                position(placement, serial, area, &self.options)
            })
            .take(MAX_SHOWN)
            .collect();
        placements.sort_by_key(|placement| placement.z);
        placements
    }

    /// Finds an image now and copies its bytes when called, so the caller can
    /// release the projection before a copy of many megabytes.
    pub(crate) fn image(&self, serial: u64) -> Option<impl FnOnce() -> MobileImage + use<>> {
        let (_, surface) = self.coherent()?;
        surface.graphics.placements.iter().find_map(|placement| {
            let image = self.images.get(&placement.asset)?;
            (image.serial() == serial).then(|| {
                let format = match placement.asset.format {
                    SurfaceGraphicsFormat::Rgb => MobileImageFormat::Rgb,
                    SurfaceGraphicsFormat::Rgba => MobileImageFormat::Rgba,
                    SurfaceGraphicsFormat::Png => MobileImageFormat::Png,
                };
                let (width, height) = (placement.asset.image_width, placement.asset.image_height);
                let data = image.data().clone();
                move || MobileImage {
                    format,
                    width,
                    height,
                    data: data.to_vec(),
                }
            })
        })
    }
}

fn belongs(source: &SurfaceGraphicsSource, owner: Owner<'_>) -> bool {
    match (source, owner) {
        (
            SurfaceGraphicsSource::Terminal {
                target: SurfaceGraphicsTarget::Pane { pane_id },
                ..
            }
            | SurfaceGraphicsSource::PaneLayer { pane_id, .. },
            Owner::Pane(pane),
        ) => pane_id == pane,
        (
            SurfaceGraphicsSource::Terminal {
                target: SurfaceGraphicsTarget::Popup { terminal_id },
                ..
            },
            Owner::Popup(popup),
        ) => terminal_id == popup,
        _ => false,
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
        encoded_bytes: key.data_len,
    })
}
