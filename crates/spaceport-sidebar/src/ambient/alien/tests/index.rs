use super::*;

/// An index past the alien ten's span table is not a study: the stage lays out
/// at the first span rather than panicking on a caller's arithmetic, and a frame
/// asks for such a stage before it guards the study itself.
#[test]
fn an_index_past_the_span_table_lays_out_at_the_first_one() {
    let first = stage::stage(0, 232., 640., &[], false);
    for i in [studies().count(), studies().count() + 1, 64] {
        let past = stage::stage(i, 232., 640., &[], false);
        assert_eq!(past.span, first.span, "{i}");
        assert_eq!(past.scale_x, first.scale_x, "{i}");
        assert_eq!(past.scale_y, first.scale_y, "{i}");
        assert_eq!(past.room, first.room, "{i}");
        assert!(past.animate, "{i}");
    }
    let drawn = frame(studies().count(), 232., 640., 3., &[], 0.5, false);
    assert_eq!(drawn.stage.span, first.span);
    assert!(drawn.draws.len() > 1);
}
