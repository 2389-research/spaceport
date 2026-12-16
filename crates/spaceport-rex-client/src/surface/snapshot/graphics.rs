// ABOUTME: Restore direct RGBA tiles pinned to a full-screen alternate grid.
// ABOUTME: Validate all lengths and coordinates before publishing one composited frame.
use super::{Error, PIXELS, Records, Result, Size, expect_tag, field, number, word};
use std::collections::HashMap;
mod direct;

pub(in crate::surface) struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    backgrounds: HashMap<u32, Background>,
    dirty: bool,
    pending: Option<direct::Transfer>,
}

// A browser tile replaces its previous pixels, including transparency.
// Save only the covered rows for snapshot tiles. Their summed byte lengths
// are bounded by the original graphics records. Live IDs never grow this map.
struct Background {
    rect: [u32; 4],
    pixels: Vec<u8>,
}

impl Canvas {
    pub(in crate::surface) fn incomplete(&self) -> bool {
        self.pending.is_some()
    }
    #[cfg(any(test, target_os = "macos", target_os = "linux"))]
    pub(in crate::surface) fn take(&mut self) -> Option<spaceport_backend::SurfaceUpdate> {
        std::mem::take(&mut self.dirty).then(|| spaceport_backend::SurfaceUpdate::Graphics {
            width: self.width,
            height: self.height,
            rgba: self.pixels.clone(),
        })
    }

    fn paint(
        &mut self,
        x: u32,
        y: u32,
        tile: &Tile,
        id: Option<u32>,
        snapshot: bool,
    ) -> Result<()> {
        if tile.width > self.width
            || tile.height > self.height
            || x > self.width - tile.width
            || y > self.height - tile.height
        {
            return Err(Error::Invalid);
        }
        let stride = self.width as usize * 4;
        let rect = [x, y, tile.width, tile.height];
        let saved = id
            .and_then(|id| self.backgrounds.get(&id))
            .filter(|b| b.rect == rect);
        let mut background = Vec::new();
        for (i, row) in tile.data.chunks_exact(tile.width as usize * 4).enumerate() {
            let offset = (y as usize + i) * stride + x as usize * 4;
            let dst = &mut self.pixels[offset..offset + row.len()];
            if snapshot && id.is_some() {
                background.extend_from_slice(dst);
            }
            if row.as_chunks::<4>().0.iter().all(|p| p[3] == 255) {
                dst.copy_from_slice(row);
            } else {
                if let Some(saved) = saved {
                    dst.copy_from_slice(&saved.pixels[i * row.len()..(i + 1) * row.len()]);
                }
                for (d, s) in dst
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(row.as_chunks::<4>().0)
                {
                    blend(d, s);
                }
            }
        }
        if snapshot && let Some(id) = id {
            self.backgrounds.insert(
                id,
                Background {
                    rect,
                    pixels: background,
                },
            );
        }
        self.dirty = true;
        Ok(())
    }
}

fn blend(d: &mut [u8], s: &[u8]) {
    let a = u32::from(s[3]) * 255;
    let b = u32::from(d[3]) * (255 - u32::from(s[3]));
    if a + b == 0 {
        return;
    }
    for c in 0..3 {
        d[c] = ((u32::from(s[c]) * a + u32::from(d[c]) * b) / (a + b)) as u8;
    }
    d[3] = ((a + b) / 255) as u8;
}

struct Tile<'a> {
    width: u32,
    height: u32,
    data: &'a [u8],
}

fn bytes(width: u32, height: u32) -> Result<usize> {
    if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
        return Err(Error::Limit);
    }
    let n = width as usize * height as usize * 4;
    if n > PIXELS {
        return Err(Error::Limit);
    }
    Ok(n)
}

fn tiles<'a>(
    storage: &[u8],
    records: Records<'a, '_>,
    screen: u16,
) -> Result<(HashMap<u32, Tile<'a>>, usize)> {
    let count = number(storage, 10)? as usize;
    if !(1..=128).contains(&count)
        || number(storage, 14)? as usize != count
        || storage.len() != 19 + count * (27 + 52)
        || word(storage, 0)? != screen
        || storage[18] != 0
    {
        return Err(Error::Unsupported);
    }
    let end = 19 + count * 27;
    let mut tiles = HashMap::new();
    for entry in storage[19..end].as_chunks::<27>().0 {
        let width = number(entry, 8)?;
        let height = number(entry, 12)?;
        if entry[16] != 1
            || entry[26] != 0
            || u64::from_le_bytes(field(entry, 18)?) != bytes(width, height)? as u64
        {
            return Err(Error::Unsupported);
        }
        if tiles
            .insert(
                number(entry, 0)?,
                Tile {
                    width,
                    height,
                    data: &[],
                },
            )
            .is_some()
        {
            return Err(Error::Invalid);
        }
    }
    for _ in 0..count {
        let p = expect_tag(records, 9)?;
        let tile = tiles.get_mut(&number(p, 2)?).ok_or(Error::Invalid)?;
        let len = bytes(tile.width, tile.height)?;
        if !tile.data.is_empty()
            || word(p, 0)? != screen
            || number(p, 6)? != 1
            || u64::from_le_bytes(field(p, 10)?) != len as u64
            || p.len() != 18 + len
        {
            return Err(Error::Invalid);
        }
        tile.data = &p[18..];
    }
    Ok((tiles, end))
}

// Pixel uses one active alternate page. Do not restore hidden primary text
// into the visible screen, execute graphics requests, or follow file references.
pub(super) fn restore(
    header: &[u8],
    size: Size,
    storage: &[u8],
    records: Records<'_, '_>,
) -> Result<Canvas> {
    let width = number(header, 4)?;
    let height = number(header, 8)?;
    let len = bytes(width, height)?;
    if width % u32::from(size.cols()) != 0 || height % u32::from(size.rows()) != 0 {
        return Err(Error::Unsupported);
    }
    let (mut tiles, start) = tiles(storage, records, 1)?;
    let mut canvas = Canvas {
        width,
        height,
        pixels: vec![0; len],
        backgrounds: HashMap::new(),
        dirty: false,
        pending: None,
    };
    let mut layers = storage[start..]
        .as_chunks::<52>()
        .0
        .iter()
        .collect::<Vec<_>>();
    layers.sort_by_key(|p| i32::from_le_bytes([p[48], p[49], p[50], p[51]]));
    let cw = width / u32::from(size.cols());
    let ch = height / u32::from(size.rows());
    for (index, p) in layers.into_iter().enumerate() {
        let id = number(p, 0)?;
        let tile = tiles.remove(&id).ok_or(Error::Invalid)?;
        let x = u32::from(word(p, 14)?) * cw;
        let y = u32::from(word(p, 12)?) * ch;
        let dx = number(p, 16)?;
        let dy = number(p, 20)?;
        if p[4] > 1
            || p[9] != 0
            || word(p, 10)? != 0
            || p[24..48].iter().any(|b| *b != 0)
            || dx >= cw
            || dy >= ch
            || tile.width > width
            || tile.height > height
        {
            return Err(Error::Unsupported);
        }
        if index == 0 && (tile.width != width || tile.height != height) {
            return Err(Error::Unsupported);
        }
        let overlay = (index > 0 && number(p, 48)? == 1).then_some(id);
        canvas.paint(x + dx, y + dy, &tile, overlay, true)?;
    }
    Ok(canvas)
}
