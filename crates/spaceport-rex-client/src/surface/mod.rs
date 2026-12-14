// ABOUTME: Restore an isolated Rex terminal and feed live bytes into Spaceport's emulator.
// ABOUTME: Strip stream controls and apply sizes only from the negotiated channel.
//! Diagnostic subset of revision 31. A decoder belongs to one fresh data connection.
//! Hand it uncompressed stream payloads after the binary welcome, never the ticket.
mod error;
mod grid;
mod snapshot;
#[cfg(test)]
pub(crate) mod tests;

pub use error::{Error, Result};
use serde::Deserialize;
use spaceport_terminal::{Emulator, Size};

const MAX_CONTROL: usize = 8192;
const ESC: u8 = 0x1b;

fn terminal_size(cols: u16, rows: u16) -> Result<Size> {
    // Alacritty needs two columns for a full-width glyph and its spacer.
    if cols < 2 {
        return Err(Error::Invalid);
    }
    Size::new(cols, rows).map_err(|_| Error::Invalid)
}

enum Stage {
    Initial(snapshot::Decoder),
    AwaitResize(Emulator),
    Live(Emulator),
    Closed,
}

pub struct Stream {
    clear_graphics: bool,
    control: Option<Vec<u8>>,
    escape: bool,
    canvas: Option<snapshot::Canvas>,
    pub(crate) exit_code: Option<i32>,
    prefix: Vec<u8>,
    stage: Stage,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Command {
    ChildExited {
        exit_code: i32,
    },
    Resize {
        cols: u16,
        rows: u16,
    },
    #[serde(other)]
    Other,
}

impl Stream {
    pub fn new(nonce: u64) -> Result<Self> {
        if nonce == 0 {
            return Err(Error::Invalid);
        }
        Ok(Self {
            clear_graphics: false,
            control: None,
            escape: false,
            canvas: None,
            exit_code: None,
            prefix: format!("rex1;{nonce};").into_bytes(),
            stage: Stage::Initial(snapshot::Decoder::default()),
        })
    }

    /// Expose only a validated snapshot with an authenticated initial size.
    pub fn emulator(&mut self) -> Option<&mut Emulator> {
        if let Stage::Live(term) = &mut self.stage {
            Some(term)
        } else {
            None
        }
    }

    /// A decoding failure permanently invalidates this attachment.
    pub fn feed(&mut self, bytes: &[u8]) -> Result<()> {
        let result = self.advance(bytes);
        if result.is_err() {
            self.stage = Stage::Closed
        }
        result
    }

    fn advance(&mut self, mut bytes: &[u8]) -> Result<()> {
        if matches!(self.stage, Stage::Closed) {
            return Err(Error::Closed);
        }
        if let Stage::Initial(decoder) = &mut self.stage {
            let Some((term, canvas, tail)) = decoder.push(bytes)? else {
                return Ok(());
            };
            self.canvas = canvas;
            self.stage = Stage::AwaitResize(term);
            bytes = tail;
        }
        while let Some((&byte, rest)) = bytes.split_first() {
            bytes = rest;
            if let Some(body) = &mut self.control {
                if byte == b'\\' && body.last() == Some(&ESC) {
                    body.pop();
                    let payload = self.control.take().ok_or(Error::Invalid)?;
                    self.command(&payload)?;
                } else {
                    if body.len() >= MAX_CONTROL {
                        return Err(Error::Limit);
                    }
                    body.push(byte);
                }
            } else if std::mem::take(&mut self.escape) {
                if byte == b'_' {
                    self.control = Some(Vec::new())
                } else {
                    let term = self.emulator().ok_or(Error::Invalid)?;
                    term.feed(&[ESC]);
                    if byte == ESC {
                        self.escape = true
                    } else {
                        term.feed(&[byte])
                    }
                }
            } else if byte == ESC {
                self.escape = true
            } else {
                let len = bytes.iter().position(|b| *b == ESC).unwrap_or(bytes.len());
                let term = self.emulator().ok_or(Error::Invalid)?;
                term.feed(&[byte]);
                term.feed(&bytes[..len]);
                bytes = &bytes[len..];
            }
            if self.canvas.is_some()
                && let Stage::Live(term) = &self.stage
                && !term.modes().alt_screen
            {
                self.canvas = None;
                self.clear_graphics = true;
            }
        }
        Ok(())
    }

    fn command(&mut self, body: &[u8]) -> Result<()> {
        if let Some(command) = body.strip_prefix(b"G")
            && let Some(canvas) = &mut self.canvas
        {
            let Stage::Live(term) = &self.stage else {
                return Err(Error::Invalid);
            };
            return canvas.direct(term, command);
        }
        let Some(payload) = body.strip_prefix(self.prefix.as_slice()) else {
            return Ok(());
        };
        let command: Command = serde_json::from_slice(payload).map_err(|_| Error::Invalid)?;
        if let Command::ChildExited { exit_code } = command {
            if !matches!(self.stage, Stage::Live(_)) || self.exit_code.is_some() {
                return Err(Error::Invalid);
            }
            self.exit_code = Some(exit_code);
        }
        if let Command::Resize { cols, rows } = command {
            let size = terminal_size(cols, rows)?;
            let mut term = match std::mem::replace(&mut self.stage, Stage::Closed) {
                Stage::AwaitResize(term) if term.size() == size => term,
                Stage::Live(term) => term,
                _ => return Err(Error::Invalid),
            };
            if size != term.size() && self.canvas.take().is_some() {
                self.clear_graphics = true;
            }
            term.resize(size);
            self.stage = Stage::Live(term);
        }
        Ok(())
    }

    #[cfg(any(test, target_os = "macos", target_os = "linux"))]
    pub(crate) fn take_graphics(&mut self) -> Option<spaceport_backend::SurfaceUpdate> {
        if !matches!(self.stage, Stage::Live(_)) {
            return None;
        }
        if std::mem::take(&mut self.clear_graphics) {
            return Some(spaceport_backend::SurfaceUpdate::Graphics {
                width: 0,
                height: 0,
                rgba: Vec::new(),
            });
        }
        self.canvas.as_mut()?.take()
    }

    pub fn finish(self) -> Result<()> {
        if self
            .canvas
            .as_ref()
            .is_some_and(snapshot::Canvas::incomplete)
            || self.escape
            || self.control.is_some()
            || !matches!(self.stage, Stage::Live(_))
        {
            return Err(Error::Truncated);
        }
        Ok(())
    }
}
