//! The page's rhythm: air says how blocks relate, so a heading binds to what
//! follows it, a rule separates, and a list reads as one block.

use super::rhythm::*;
use super::*;

fn paragraph(kind: Kind) -> Block {
    Block::Paragraph {
        kind,
        indent: 0,
        content: vec![Inline::Text("text".into(), Style::default())],
    }
}

fn prose() -> Block {
    paragraph(Kind::Paragraph)
}

fn heading(level: HeadingLevel) -> Block {
    paragraph(Kind::Heading(level))
}

fn rule() -> Block {
    paragraph(Kind::Rule)
}

fn code() -> Block {
    Block::Code {
        id: VisualId::of("test"),
        language: String::new(),
        source: "fn main() {}".into(),
    }
}

#[core::prelude::v1::test]
fn nothing_sits_above_the_first_block() {
    for block in [
        prose(),
        heading(HeadingLevel::H1),
        rule(),
        code(),
        paragraph(Kind::Bullet),
    ] {
        assert_eq!(space_before(None, &block), 0.);
    }
}

#[core::prelude::v1::test]
fn a_larger_heading_is_given_more_air_above_it() {
    let above = |level| space_before(Some(&prose()), &heading(level));
    assert!(above(HeadingLevel::H1) > above(HeadingLevel::H2));
    assert!(above(HeadingLevel::H2) > above(HeadingLevel::H3));
    assert!(above(HeadingLevel::H3) >= above(HeadingLevel::H4));
}

#[core::prelude::v1::test]
fn a_heading_keeps_more_air_above_than_below_and_binds_to_its_text() {
    let h2 = heading(HeadingLevel::H2);
    let above = space_before(Some(&prose()), &h2);
    let below = space_before(Some(&h2), &prose());
    assert!(above > below, "a heading belongs to what follows it");
    // The air above is measured in the heading's own size, which is larger
    // than the text's: at H2 the air in the text's ems is scaled up.
    assert!(
        above > space_before(Some(&prose()), &prose()),
        "a heading is set apart from what came before"
    );
}

#[core::prelude::v1::test]
fn a_rule_takes_the_same_room_on_both_sides() {
    let above = space_before(Some(&prose()), &rule());
    let below = space_before(Some(&rule()), &prose());
    assert_eq!(above, below);
    assert!(
        above > space_before(Some(&prose()), &prose()),
        "a rule separates rather than joining"
    );
}

#[core::prelude::v1::test]
fn a_heading_after_a_rule_keeps_its_own_air() {
    assert_eq!(
        space_before(Some(&rule()), &heading(HeadingLevel::H1)),
        space_before(Some(&prose()), &heading(HeadingLevel::H1)),
        "the heading's air is the heading's to set"
    );
}

#[core::prelude::v1::test]
fn items_of_one_list_read_as_one_block() {
    let items = [
        paragraph(Kind::Bullet),
        paragraph(Kind::Numbered(2)),
        paragraph(Kind::Bullet),
    ];
    let tightest = items
        .iter()
        .flat_map(|previous| items.iter().map(move |next| (previous, next)))
        .map(|(previous, next)| space_before(Some(previous), next))
        .fold(f32::INFINITY, f32::min);
    assert!(
        tightest < space_before(Some(&prose()), &prose()),
        "list items sit closer than paragraphs"
    );
    assert_eq!(
        space_before(Some(&items[0]), &items[1]),
        space_before(Some(&items[1]), &items[2])
    );
}

#[core::prelude::v1::test]
fn a_marker_does_not_draw_a_list_item_away_from_the_text_above() {
    // A list after a paragraph is a new block, not another item.
    assert_eq!(
        space_before(Some(&prose()), &paragraph(Kind::Bullet)),
        space_before(Some(&prose()), &prose())
    );
}

#[core::prelude::v1::test]
fn prose_keeps_the_measure_and_a_rule_and_a_picture_do_not() {
    assert!(is_prose(&prose()));
    assert!(is_prose(&heading(HeadingLevel::H3)));
    assert!(is_prose(&paragraph(Kind::Bullet)));
    assert!(is_prose(&paragraph(Kind::Quote)));
    assert!(!is_prose(&rule()));
    assert!(!is_prose(&code()));
    assert!(!is_prose(&Block::Table {
        align: Vec::new(),
        rows: Vec::new(),
    }));
    // A line longer than this is hard to track back from; a shorter one
    // breaks the prose up without need.
    const {
        assert!(
            MEASURE >= 30. && MEASURE <= 40.,
            "prose keeps a book's measure"
        )
    };
}

#[core::prelude::v1::test]
fn prose_is_set_on_a_readable_leading_and_headings_are_set_tighter() {
    // Reading is comfortable on a leading of about 1.5 to 1.7.
    const {
        assert!(
            LINE_HEIGHT >= 1.4 && LINE_HEIGHT <= 1.8,
            "prose leading reads easily"
        )
    };
    const {
        assert!(
            HEADING_LINE_HEIGHT < LINE_HEIGHT,
            "a heading's lines read as one heading"
        )
    };
    const {
        assert!(
            MARKER_GAP > 0. && INDENT > MARKER_GAP && QUOTE_INSET > 0.,
            "a marker, an indent and a quote's inset all take room"
        )
    };
}
