// ABOUTME: Accept direct, chunked RGBA updates on an existing full-screen canvas.
// ABOUTME: Decode into bounded memory and never open paths, shared memory or network resources.
use super::{Canvas, Error, PIXELS, Result, Tile, bytes};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use flate2::{Decompress, FlushDecompress, Status};
use spaceport_terminal::Emulator;

pub(super) struct Transfer {
    compressed: bool,
    overlay: Option<u32>,
    data: Vec<u8>,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
}

impl Transfer {
    fn finish(self, canvas: &mut Canvas) -> Result<()> {
        let len = bytes(self.width, self.height)?;
        let data = if self.compressed {
            let mut output = vec![0; len];
            let mut zlib = Decompress::new(true);
            let status = zlib
                .decompress(&self.data, &mut output, FlushDecompress::Finish)
                .map_err(|_| Error::Invalid)?;
            if status != Status::StreamEnd
                || zlib.total_in() != self.data.len() as u64
                || zlib.total_out() != len as u64
            {
                return Err(Error::Invalid);
            }
            output
        } else {
            if self.data.len() != len {
                return Err(Error::Invalid);
            }
            self.data
        };
        canvas.paint(
            self.x,
            self.y,
            &Tile {
                width: self.width,
                height: self.height,
                data: &data,
            },
            self.overlay,
            false,
        )
    }
}

impl Canvas {
    pub(in crate::surface) fn direct(&mut self, term: &Emulator, command: &[u8]) -> Result<()> {
        let command = std::str::from_utf8(command).map_err(|_| Error::Invalid)?;
        let (options, payload) = command.split_once(';').unwrap_or((command, ""));
        // Queries belong to the server. Leave even a partial tile untouched.
        let mut actions = options.split(',').filter_map(|s| s.strip_prefix("a="));
        if actions.next() == Some("q") && actions.next().is_none() {
            return Ok(());
        }
        let mut more = false;
        let mut transmit = false;
        let mut compressed = false;
        let mut image = None;
        let mut overlay = false;
        let (mut width, mut height, mut dx, mut dy) = (0, 0, 0, 0);
        let mut seen = [false; 256];
        for option in options.split(',') {
            let (key, value) = option.split_once('=').ok_or(Error::Invalid)?;
            if key.len() != 1 || std::mem::replace(&mut seen[key.as_bytes()[0] as usize], true) {
                return Err(Error::Invalid);
            }
            let number = || value.parse::<u32>().map_err(|_| Error::Invalid);
            match (key, value) {
                ("m", "1") => more = true,
                ("m", "0") | ("q", "0" | "1" | "2") => {}
                _ if self.pending.is_some() => return Err(Error::Invalid),
                ("a", "T") => transmit = true,
                ("t", "d") | ("f", "32") | ("C", "1") | ("z", "0") => {}
                ("z", "1") => overlay = true,
                ("i", _) => image = Some(number()?),
                ("p", _) => {
                    number()?;
                }
                ("o", "z") => compressed = true,
                ("s", _) => width = number()?,
                ("v", _) => height = number()?,
                ("X", _) => dx = number()?,
                ("Y", _) => dy = number()?,
                _ => return Err(Error::Unsupported),
            }
        }
        let mut transfer = if let Some(previous) = self.pending.take() {
            previous
        } else {
            if !transmit || width > self.width || height > self.height {
                return Err(Error::Unsupported);
            }
            bytes(width, height)?;
            let (col, row) = term.cursor_position().ok_or(Error::Invalid)?;
            let cw = self.width / u32::from(term.size().cols());
            let ch = self.height / u32::from(term.size().rows());
            if dx >= cw || dy >= ch {
                return Err(Error::Invalid);
            }
            Transfer {
                compressed,
                overlay: image.filter(|_| overlay),
                data: Vec::new(),
                width,
                height,
                x: u32::from(col) * cw + dx,
                y: u32::from(row) * ch + dy,
            }
        };
        if payload.is_empty() || payload.len() > 4096 {
            return Err(Error::Limit);
        }
        let chunk = STANDARD.decode(payload).map_err(|_| Error::Invalid)?;
        let limit = if transfer.compressed {
            PIXELS
        } else {
            bytes(transfer.width, transfer.height)?
        };
        if transfer.data.len() + chunk.len() > limit {
            return Err(Error::Limit);
        }
        transfer.data.extend(chunk);
        if more {
            self.pending = Some(transfer);
            Ok(())
        } else {
            transfer.finish(self)
        }
    }
}
