//! Reading and checking one M.K. module.
//!
//! A module is a header, an order list, patterns of four-byte cells, and the
//! instrument bytes those cells read. Every offset the mixer later walks is
//! computed here and refused here when it does not fit, so mixing indexes
//! without a second thought.

use super::error::Error;

/// The fixed part of a module: name, instrument headers, order list and tag.
const HEADER: usize = 1084;
/// The tempo byte the reference player reads, three bytes into the first
/// pattern. Every supplied module writes the same tempo here as its `F` command.
const BPM: usize = 1087;
/// Where the four-byte tag sits, past the 128-byte order list.
const TAG: usize = 1080;
const TAG_NAME: &[u8; 4] = b"M.K.";
/// The song's length in orders, and the order list the length names a part of.
const LENGTH: usize = 950;
const ORDERS: usize = 952;
/// The order bytes a module carries, which is the most a song may play.
const ORDERS_BYTES: usize = 128;
/// The instrument headers, the size of each, and where they start.
const INSTRUMENTS: usize = 31;
const INSTRUMENT_BYTES: usize = 30;
const INSTRUMENT_START: usize = 20;
/// One instrument header: its samples' length in words, its volume, and the
/// repeat's start and length, also in words.
const INSTRUMENT_LENGTH: usize = 22;
const INSTRUMENT_VOLUME: usize = 25;
const INSTRUMENT_REPEAT_START: usize = 26;
const INSTRUMENT_REPEAT: usize = 28;
/// The bytes a pattern takes and a row takes, and the channels a row holds.
const PATTERN: usize = 1024;
pub(super) const ROW: usize = 16;
pub(super) const CHANNELS: usize = 4;
/// The rows a pattern holds, which is also the rows an order plays.
pub(super) const ROWS: usize = 64;
/// The top of a volume, in the module's own range.
pub(super) const VOLUME_TOP: u8 = 64;
/// The repeat length, in bytes, at or below which the kit treats a sample as a
/// one-shot: two bytes is what its own modules write for a kick or a crash.
pub(super) const ONE_SHOT: usize = 2;
/// The highest instrument number an `M.K.` module carries.
const INSTRUMENT_TOP: u8 = 31;
/// The lowest tempo a module may play at, above the `F` parameters MOD reads
/// as a speed rather than a tempo.
const TEMPO_FLOOR: u8 = 32;

/// What one instrument header says: where its samples begin in the module's
/// sample bytes, how many there are, and the repeat a periodic tone loops by.
pub(super) struct Instrument {
    /// How many bytes into the sample block this instrument's samples begin.
    pub(super) start: usize,
    /// How many sample bytes it has.
    pub(super) size: usize,
    /// The repeat, in bytes, counted from `start`: two for a one-shot, which
    /// never loops.
    pub(super) repeat: usize,
    /// The level a note starts an instrument at, before any `C` or `A`.
    pub(super) volume: u8,
}

/// The effect a cell carries. The player implements these and refuses every
/// other, so a module it does not follow cannot play wrongly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    /// Nothing on this cell.
    None,
    /// `A`: slide the volume on nonzero ticks, `xy` going up `x` and down `y`.
    Slide,
    /// `F`: the tempo the whole song plays at.
    Tempo,
    /// `C`: the volume the cell's channel holds from here.
    Volume,
}

/// One cell of a pattern, as the mixer reads it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    /// The instrument a note starts, or zero for none.
    pub(super) instrument: u8,
    /// The period a note sounds at, or zero for none.
    pub(super) period: u16,
    pub(super) effect: Effect,
    /// The effect's parameter byte.
    pub(super) param: u8,
}

/// One module, checked, and still borrowing the bytes it read.
pub(super) struct Module<'a> {
    /// The song's cells in playing order: every row of every order, four
    /// channels each.
    pub(super) cells: Vec<Cell>,
    /// The instrument headers, with a placeholder at the zero a cell uses for
    /// no instrument.
    pub(super) instruments: Vec<Instrument>,
    /// The module's sample bytes, which an instrument's `start` counts into.
    pub(super) samples: &'a [u8],
    /// The one tempo the song plays at.
    pub(super) tempo: u8,
}

impl<'a> Module<'a> {
    /// Read a module, checking everything the mixer will read.
    pub(super) fn read(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() < HEADER {
            return Err(Error::Header { len: bytes.len() });
        }
        if &bytes[TAG..HEADER] != TAG_NAME {
            return Err(Error::Magic);
        }
        let length = usize::from(bytes[LENGTH]);
        if length == 0 || length > ORDERS_BYTES {
            return Err(Error::SongLength { length });
        }
        let orders = &bytes[ORDERS..ORDERS + length];
        let patterns = orders.iter().max().map_or(1, |last| usize::from(*last) + 1);
        let patterns_end = HEADER + PATTERN * patterns;
        if bytes.len() < patterns_end {
            return Err(Error::Truncated {
                patterns,
                len: bytes.len(),
            });
        }
        let samples = &bytes[patterns_end..];
        let instruments = read_instruments(bytes, samples.len())?;
        let cells = read_cells(bytes, orders)?;
        let tempo = read_tempo(&cells, bytes[BPM])?;
        Ok(Self {
            cells,
            instruments,
            samples,
            tempo,
        })
    }
}

/// The instrument headers, in number order, behind the placeholder a cell's
/// zero reads.
fn read_instruments(bytes: &[u8], sample_bytes: usize) -> Result<Vec<Instrument>, Error> {
    let mut instruments = vec![Instrument {
        start: 0,
        size: 0,
        repeat: 0,
        volume: 0,
    }];
    let mut start = 0;
    for number in 1..=INSTRUMENTS {
        let at = INSTRUMENT_START + INSTRUMENT_BYTES * (number - 1);
        let size = word(bytes, at + INSTRUMENT_LENGTH) * 2;
        let repeat = word(bytes, at + INSTRUMENT_REPEAT) * 2;
        let volume = bytes[at + INSTRUMENT_VOLUME];
        if volume > VOLUME_TOP {
            return Err(Error::Volume { volume });
        }
        if repeat > ONE_SHOT {
            let repeat_start = word(bytes, at + INSTRUMENT_REPEAT_START) * 2;
            if repeat_start != 0 {
                return Err(Error::RepeatStart {
                    instrument: number,
                    start: repeat_start,
                });
            }
            if repeat > size {
                return Err(Error::RepeatLength {
                    instrument: number,
                    repeat,
                    size,
                });
            }
        }
        let end = start + size;
        if end > sample_bytes {
            return Err(Error::SampleRange {
                instrument: number,
                len: bytes.len(),
            });
        }
        instruments.push(Instrument {
            start,
            size,
            repeat,
            volume,
        });
        start = end;
    }
    Ok(instruments)
}

/// The song's cells, order by order, as the mixer walks them.
fn read_cells(bytes: &[u8], orders: &[u8]) -> Result<Vec<Cell>, Error> {
    let mut cells = Vec::with_capacity(orders.len() * ROWS * CHANNELS);
    for order in orders {
        let pattern = HEADER + PATTERN * usize::from(*order);
        for row in 0..ROWS {
            for channel in 0..CHANNELS {
                let at = pattern + ROW * row + CHANNELS * channel;
                cells.push(read_cell(&bytes[at..at + CHANNELS])?);
            }
        }
    }
    Ok(cells)
}

/// One four-byte cell: a note in its top three nibbles, an instrument in the
/// two around them, and an effect with its parameter in the last two bytes.
fn read_cell(bytes: &[u8]) -> Result<Cell, Error> {
    let instrument = (bytes[0] & 0xF0) | (bytes[2] >> 4);
    if instrument > INSTRUMENT_TOP {
        return Err(Error::Instrument { instrument });
    }
    let param = bytes[3];
    Ok(Cell {
        instrument,
        period: (u16::from(bytes[0]) << 8 | u16::from(bytes[1])) & 0x0FFF,
        effect: effect(bytes[2] & 0x0F, param)?,
        param,
    })
}

/// The effect a cell's two last bytes ask for, or the reason this player does
/// not follow it.
fn effect(effect: u8, param: u8) -> Result<Effect, Error> {
    match (effect, param) {
        // Effect zero with a parameter is arpeggio, which the kit's player
        // leaves out rather than plays.
        (0, 0) => Ok(Effect::None),
        (0, _) => Err(Error::Effect { effect, param }),
        (10, _) => Ok(Effect::Slide),
        (12, _) if param > VOLUME_TOP => Err(Error::Volume { volume: param }),
        (12, _) => Ok(Effect::Volume),
        (15, _) if param < TEMPO_FLOOR => Err(Error::Tempo),
        (15, _) => Ok(Effect::Tempo),
        _ => Err(Error::Effect { effect, param }),
    }
}

/// The one tempo a song's `F` commands ask for. Speed six is the player's, so a
/// song that asks for another tempo, or for none, is not one it follows.
fn read_tempo(cells: &[Cell], header: u8) -> Result<u8, Error> {
    let mut tempo = None;
    for cell in cells.iter().filter(|cell| cell.effect == Effect::Tempo) {
        match tempo {
            None => tempo = Some(cell.param),
            Some(first) if first != cell.param => return Err(Error::Tempo),
            Some(_) => {}
        }
    }
    // The reference player reads this byte, so a module whose `F` commands and
    // header disagree would play at a different rate here than in the kit.
    match tempo {
        Some(param) if param == header => Ok(param),
        _ => Err(Error::Tempo),
    }
}

/// The big-endian word a module writes at `at`.
fn word(bytes: &[u8], at: usize) -> usize {
    (usize::from(bytes[at]) << 8) | usize::from(bytes[at + 1])
}
