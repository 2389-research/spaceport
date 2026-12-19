//! Modules that are not the ones the box ships: each refusal names what it
//! found, and the bytes are broken one at a time so a failure says which check
//! caught it.

use super::*;

/// One of the ten modules' bytes, to break.
fn module() -> Vec<u8> {
    bundled()[0].1.to_vec()
}

/// The byte a module writes its big-endian word at.
fn write_word(bytes: &mut [u8], at: usize, word: usize) {
    bytes[at] = (word >> 8) as u8;
    bytes[at + 1] = word as u8;
}

#[test]
fn a_file_short_of_its_header_is_refused() {
    let whole = module();
    let bytes = &whole[..100];
    assert!(matches!(decode(bytes), Err(Error::Header { len: 100 })));
}

#[test]
fn a_module_without_the_kit_tag_is_refused() {
    let mut bytes = module();
    bytes[1080] = b'X';
    assert!(matches!(decode(&bytes), Err(Error::Magic)));
}

#[test]
fn a_song_length_past_the_order_list_is_refused() {
    let mut bytes = module();
    bytes[950] = 200;
    assert!(matches!(
        decode(&bytes),
        Err(Error::SongLength { length: 200 })
    ));
}

#[test]
fn a_song_of_no_orders_is_refused() {
    let mut bytes = module();
    bytes[950] = 0;
    assert!(matches!(
        decode(&bytes),
        Err(Error::SongLength { length: 0 })
    ));
}

#[test]
fn a_pattern_past_the_module_is_refused() {
    // Four patterns of a thousand and twenty-four bytes follow the header, and
    // the sample bytes after them: a module cut before them disagrees with its
    // own order list.
    let whole = module();
    let bytes = &whole[..5000];
    assert!(matches!(
        decode(bytes),
        Err(Error::Truncated { patterns: 4, .. })
    ));
}

#[test]
fn an_instrument_past_the_module_is_refused() {
    // The eighth instrument is the last the scores fill, and it ends the sample
    // bytes exactly; one more word of it runs past the module.
    let mut bytes = module();
    let length = 20 + 30 * 7 + 22;
    let words = usize::from(bytes[length]) << 8 | usize::from(bytes[length + 1]);
    write_word(&mut bytes, length, words + 1);
    assert!(matches!(
        decode(&bytes),
        Err(Error::SampleRange { instrument: 8, .. })
    ));
}

#[test]
fn a_note_naming_no_instrument_is_refused() {
    let mut bytes = module();
    // The instrument number is the high nibble of the note byte beside the high
    // nibble of the effect byte, so the note byte alone can name a number the
    // module does not carry: thirty-two, one past its thirty-one headers.
    bytes[1084] |= 0x20;
    bytes[1086] &= 0x0F;
    assert!(matches!(
        decode(&bytes),
        Err(Error::Instrument { instrument: 32 })
    ));
}

#[test]
fn an_unsupported_effect_is_refused() {
    let mut bytes = module();
    // The first row's second channel, which no score writes an effect on: the
    // nibble is set to nine, the sample offset this player does not follow.
    bytes[1084 + 4 + 2] = (bytes[1084 + 4 + 2] & 0xF0) | 0x09;
    assert!(matches!(
        decode(&bytes),
        Err(Error::Effect { effect: 9, .. })
    ));
}

#[test]
fn an_arpeggio_is_refused() {
    let mut bytes = module();
    // Effect zero with a parameter is arpeggio, which the kit's player leaves
    // out rather than plays.
    bytes[1084 + 4 + 2] &= 0xF0;
    bytes[1084 + 4 + 3] = 0x47;
    assert!(matches!(
        decode(&bytes),
        Err(Error::Effect {
            effect: 0,
            param: 0x47
        })
    ));
}

#[test]
fn a_volume_above_the_range_is_refused() {
    let mut bytes = module();
    // `C41` is one past the top of the range.
    bytes[1084 + 4 + 2] = (bytes[1084 + 4 + 2] & 0xF0) | 0x0C;
    bytes[1084 + 4 + 3] = 65;
    assert!(matches!(decode(&bytes), Err(Error::Volume { volume: 65 })));
}

#[test]
fn a_second_tempo_is_refused() {
    let mut bytes = module();
    // Every score sets its one tempo at the first row; a second, different one
    // later is a song this player cannot follow.
    bytes[1084 + 4 + 2] = (bytes[1084 + 4 + 2] & 0xF0) | 0x0F;
    bytes[1084 + 4 + 3] = 90;
    assert!(matches!(decode(&bytes), Err(Error::Tempo)));
}

#[test]
fn a_tempo_mod_reads_as_a_speed_is_refused() {
    let mut bytes = module();
    write_word(&mut bytes, 1084 + 2, 15 << 8);
    assert!(matches!(decode(&bytes), Err(Error::Tempo)));
}

#[test]
fn an_instrument_repeating_from_its_middle_is_refused() {
    // The fourth instrument is a periodic tone whose repeat is its whole
    // thirty-two bytes; a repeat starting inside it is one this player does not
    // follow, and the kit's player would loop from the sample's start anyway.
    let mut bytes = module();
    let repeat_start = 20 + 30 * 3 + 26;
    write_word(&mut bytes, repeat_start, 2);
    assert!(matches!(
        decode(&bytes),
        Err(Error::RepeatStart {
            instrument: 4,
            start: 4
        })
    ));
}

#[test]
fn an_instrument_repeating_past_itself_is_refused() {
    let mut bytes = module();
    let repeat = 20 + 30 * 3 + 28;
    write_word(&mut bytes, repeat, 17);
    assert!(matches!(
        decode(&bytes),
        Err(Error::RepeatLength {
            instrument: 4,
            repeat: 34,
            size: 32
        })
    ));
}

#[test]
fn an_instrument_volume_above_the_range_is_refused() {
    let mut bytes = module();
    bytes[20 + 25] = 65;
    assert!(matches!(decode(&bytes), Err(Error::Volume { volume: 65 })));
}

#[test]
fn a_header_tempo_that_disagrees_with_the_f_command_is_refused() {
    let mut bytes = module();
    // The reference player reads this byte; a module whose header tempo and
    // `F` command disagree would play at a different rate here than in the kit.
    bytes[1087] = bytes[1087].wrapping_add(1);
    assert!(matches!(decode(&bytes), Err(Error::Tempo)));
}
