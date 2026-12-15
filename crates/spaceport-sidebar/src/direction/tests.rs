use super::*;
use gpui::{StyleRefinement, Styled, TextAlign, px};

/// The style a refinement builds, as the element would carry it.
fn style(build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> StyleRefinement {
    build(StyleRefinement::default())
}

/// A row reaches the one set of rules `spaceport-icons` declares through this
/// path, rather than a second copy: the sides mirror right to left here and the
/// tables answer with that crate's pairs, so a row and a control cannot drift.
#[test]
fn a_row_reaches_the_rules_the_artwork_crate_declares() {
    assert_eq!(style(|s| s.ps(true, px(4.))), style(|s| s.pr(px(4.))));
    assert_eq!(
        style(|s| s.row(true)),
        style(|s| s.flex().flex_row_reverse())
    );
    assert_eq!(text_start(true), TextAlign::Right);
    for (shown, mirror) in DIRECTIONAL_ICONS {
        assert_eq!(icon(shown, true), *mirror);
    }
    for (shown, mirror) in DIRECTIONAL_GLYPHS {
        assert_eq!(glyph(shown, true), *mirror);
    }
}
