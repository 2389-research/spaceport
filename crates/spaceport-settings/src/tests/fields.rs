//! Each number field reads the steps its setting stores.
//!
//! A field that takes a decimal its setting cannot keep writes a value the
//! person who typed it never chose: `30.5` seconds of toast delay saves as 30,
//! and `1.5` of 100 in volume as 1. The type each setting is stored as decides,
//! so the table below lists every field once with what it accepts.
use super::*;
use crate::fields::{NumberField, Spacing, Steps};

#[test]
fn each_number_field_reads_the_steps_its_setting_stores() {
    for (field, steps) in [
        // Counts: a `u16` of columns, a `u64` of seconds and a `u8` of volume.
        (NumberField::ChatMaxWidth, Steps::Whole),
        (NumberField::ToastDelay, Steps::Whole),
        (NumberField::SoundVolume, Steps::Whole),
        // Lengths: each stored as an `f32` in its band.
        (NumberField::FontSize(FontFace::Sidebar), Steps::Fractional),
        (NumberField::FontSize(FontFace::Tabs), Steps::Fractional),
        (NumberField::FontSize(FontFace::Terminal), Steps::Fractional),
        (NumberField::FontSize(FontFace::Ui), Steps::Fractional),
        (NumberField::Spacing(Spacing::Indent), Steps::Fractional),
        (NumberField::Spacing(Spacing::RowPadding), Steps::Fractional),
        (NumberField::Spacing(Spacing::RowGap), Steps::Fractional),
        (NumberField::Spacing(Spacing::HostGap), Steps::Fractional),
        (
            NumberField::TerminalPadding(Axis::X, Side::Start),
            Steps::Fractional,
        ),
        (
            NumberField::TerminalPadding(Axis::X, Side::End),
            Steps::Fractional,
        ),
        (
            NumberField::TerminalPadding(Axis::Y, Side::Start),
            Steps::Fractional,
        ),
        (
            NumberField::TerminalPadding(Axis::Y, Side::End),
            Steps::Fractional,
        ),
    ] {
        assert_eq!(field.steps(), steps, "{field:?}");
    }
}
