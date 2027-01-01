// ABOUTME: Pins EN-01's measure step: the anchor, the insets, the ceilings, the fit and Absent.
// ABOUTME: Every case is the model alone, measuring with a fake advance that needs no window.
use super::*;

use display::{Density, Role};
use fixtures::{FIRST, commit, commit_at};
use measure::{Inputs, Rect, place};
use state::{Connection, Corner, Shown, Signals, State};
use unicode_segmentation::UnicodeSegmentation;

/// The size every part of these lists is shaped at.
const TEXT_SIZE: f32 = 12.;

/// Seven logical pixels a character: every measured width here is a count of
/// the characters that survived, and two text runs so wide they must be cut.
fn advance(_role: Role, text: &str, _size: f32) -> f32 {
    // Bidi isolates carry no width in the model, so the fake advance ignores
    // the pair the painter wraps around a host or ordinal.
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * 7.
}

/// The room other surfaces leave for a `usable`-sized pane, `start`ing at one
/// size and reading left to right.
fn room(usable: Rect, start: Density) -> Inputs<'static> {
    Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// The same room, with `obstacles` holding part of it.
fn busy(usable: Rect, start: Density, obstacles: &[Rect]) -> Inputs<'_> {
    Inputs {
        advance: &advance,
        obstacles,
        rtl: false,
        start,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// Whether `shown` is `source` cut between grapheme clusters, with the app's
/// ellipsis in the middle when anything was dropped: the property no elision
/// may break, and both surviving ends are whole clusters of the source.
fn whole_graphemes(shown: &str, source: &str) -> bool {
    let Some((head, tail)) = shown.split_once(spaceport_truncate::ELLIPSIS) else {
        return shown == source;
    };
    if !source.starts_with(head) || !source.ends_with(tail) {
        return false;
    }
    let tail_start = source.len() - tail.len();
    let head_end = head.len();
    if head_end > tail_start {
        return false;
    }
    let boundary = |at: usize| {
        at == 0 || at == source.len() || source.grapheme_indices(true).any(|(start, _)| start == at)
    };
    boundary(head_end) && boundary(tail_start)
}

/// The measured width of one line of `placement`, the way the measure step
/// measures it.
fn line_width(placement: &measure::Placement) -> f32 {
    let mut parts = 0usize;
    let mut text = 0f32;
    for part in &placement.display.line {
        parts += 1;
        text += advance(part.role, &part.text, TEXT_SIZE);
    }
    text + placement.display.density.metrics().gap * parts.saturating_sub(1) as f32
}

/// Eleven logical pixels a project character and seven a terminal one: the two
/// faces disagree, as they do when the sidebar names another face.
fn mixed_advance(role: Role, text: &str, _size: f32) -> f32 {
    let per = if role == Role::Project { 11. } else { 7. };
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * per
}

/// The identity one owner shows: a project, a machine, the tab the sidebar
/// numbers it and the code ID-02 gave it.
fn prepared() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"))
}

#[test]
fn both_densities_measure_for_one_owner_at_the_published_sizes() {
    let identity = prepared();
    let usable = Rect::new(0., 0., 800., 600.);
    let expanded = place(&identity, &room(usable, Density::Expanded)).unwrap();
    assert_eq!(expanded.display.density, Density::Expanded);
    assert_eq!(expanded.rect, Rect::new(505., 12., 283., 78.));
    assert_eq!(expanded.mask, Rect::new(519., 26.5, 49., 49.));
    let folded = place(&identity, &room(usable, Density::Tab)).unwrap();
    assert_eq!(folded.display.density, Density::Tab);
    assert_eq!(folded.rect, Rect::new(640., 12., 148., 32.));
    assert_eq!(folded.mask, Rect::new(646., 18.5, 19., 19.));
}

#[test]
fn the_anchor_insets_tighten_under_406_pixels_of_usable_width() {
    let identity = prepared();
    let wide = place(
        &identity,
        &room(Rect::new(0., 0., 406., 600.), Density::Tab),
    )
    .unwrap();
    assert_eq!(wide.rect.right, 406. - 12.);
    let narrow = place(
        &identity,
        &room(Rect::new(0., 0., 405., 600.), Density::Tab),
    )
    .unwrap();
    assert_eq!(narrow.rect.right, 405. - 8.);
}

#[test]
fn the_expanded_plate_never_exceeds_its_height_or_area_ceilings() {
    let identity = prepared();
    for (width, height) in [(300., 200.), (400., 300.), (620., 360.), (1_200., 720.)] {
        let usable = Rect::new(0., 0., width, height);
        let placement = place(&identity, &room(usable, Density::Expanded)).unwrap();
        assert!(
            placement.rect.height() <= usable.height() * 0.4,
            "{width} × {height} is taller than 40% of the pane"
        );
        assert!(
            placement.rect.width() * placement.rect.height() <= usable.area() * 0.12,
            "{width} × {height} takes more than 12% of the usable area"
        );
        // The expanded plate fits when it is inside both ceilings; the oracle
        // is that rule, not a magic area.
        let expanded = Density::Expanded.metrics();
        let wanted = if height * 0.4 >= expanded.height
            && width * height * 0.12 >= expanded.width * expanded.height
        {
            Density::Expanded
        } else {
            Density::Tab
        };
        assert_eq!(placement.display.density, wanted, "{width} × {height}");
    }
}

#[test]
fn the_chrome_other_surfaces_hold_is_taken_off_the_room_first() {
    let identity = prepared();
    let usable = Rect::new(0., 0., 800., 600.);
    // The 12 px inset already clears a 10 px scrollbar standing at the edge.
    let scrollbar = Rect::new(790., 0., 10., 600.);
    let placed = place(&identity, &busy(usable, Density::Tab, &[scrollbar])).unwrap();
    assert_eq!(placed.rect.right, 788.);
    // A wider bar reaches past the inset and pulls the plate left of it.
    let bar = Rect::new(770., 0., 30., 600.);
    let placed = place(&identity, &busy(usable, Density::Tab, &[bar])).unwrap();
    assert_eq!(placed.rect.right, 770.);
    // The find bar's plate lies across the anchor and lifts the badge below it.
    let find = Rect::new(480., 0., 320., 34.);
    let placed = place(&identity, &busy(usable, Density::Expanded, &[find])).unwrap();
    assert_eq!(placed.rect.top, 34.);
}

/// A control standing inside the room, away from both edges of the anchor,
/// still takes its ground: the plate is never painted over it.
#[test]
fn an_occluding_control_inside_the_room_is_taken_off() {
    let identity = prepared();
    let usable = Rect::new(0., 0., 800., 600.);
    let control = Rect::new(600., 20., 100., 60.);
    let placed = place(&identity, &busy(usable, Density::Expanded, &[control])).unwrap();
    let plate = placed.rect;
    let clear = plate.right <= control.left
        || control.right <= plate.left
        || plate.bottom <= control.top
        || control.bottom <= plate.top;
    assert!(
        clear,
        "{plate:?} is painted over the control at {control:?}"
    );
    assert_eq!(plate.right, 788., "the anchor stays at the upper right");
}

#[test]
fn a_zero_sized_occluded_or_parked_pane_is_placed_nowhere() {
    let identity = prepared();
    assert_eq!(
        place(
            &identity,
            &room(Rect::new(0., 0., 0., 0.), Density::Expanded)
        ),
        None
    );
    assert_eq!(
        place(&identity, &room(Rect::new(0., 0., 0., 600.), Density::Tab)),
        None
    );
    let covered = [Rect::new(0., 0., 800., 600.)];
    for start in [Density::Expanded, Density::Tab] {
        assert_eq!(
            place(
                &identity,
                &busy(Rect::new(0., 0., 800., 600.), start, &covered)
            ),
            None
        );
    }
    // A negative or unmeasurable room is no room.
    for size in [
        Rect::new(0., 0., -10., 600.),
        Rect::new(0., 0., 800., -10.),
        Rect::new(0., 0., f32::NAN, 600.),
        Rect::new(0., 0., 800., f32::NAN),
    ] {
        for start in [Density::Expanded, Density::Tab] {
            assert_eq!(
                place(&identity, &room(size, start)),
                None,
                "{size:?} {start:?}"
            );
        }
    }
    // A parked group and an unsupported view arrive as ID-03's Absent, which
    // paints nothing, so the window has no room to measure at all.
    let claim = state::claim(&parked());
    assert_eq!(claim.state, State::Absent);
    assert_eq!(claim.shown, Shown::Nothing);
}

#[test]
fn a_long_title_is_elided_by_measurement_and_keeps_its_digits() {
    let title = "abcdefghij".repeat(16);
    assert_eq!(title.chars().count(), 160);
    let identity = commit(FIRST, &title, "tinyboi", Some(108), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    for start in [Density::Expanded, Density::Tab] {
        let placement = place(&identity, &room(usable, start)).unwrap();
        if start == Density::Expanded {
            let project = placement
                .display
                .project
                .as_deref()
                .expect("the expanded plate carries the project line");
            assert!(
                project.contains(spaceport_truncate::ELLIPSIS),
                "{project:?}"
            );
            assert!(whole_graphemes(project, &title), "{project:?}");
            let metrics = start.metrics();
            let column =
                placement.rect.width() - 2. * metrics.inset - metrics.mark - metrics.mark_gap;
            assert!(
                advance(Role::Project, project, TEXT_SIZE) <= column,
                "{project:?} does not fit its {column} px column"
            );
        }
        let digits = placement
            .display
            .line
            .iter()
            .find(|part| part.role == Role::Ordinal)
            .expect("the ordinal survives every elision");
        assert_eq!(digits.text, "#108");
        assert!(line_width(&placement) <= placement.rect.width() - 2. * start.metrics().inset);
    }
}

#[test]
fn the_project_line_is_elided_in_its_own_face() {
    let title = "abcdefghij".repeat(16);
    let identity = commit(FIRST, &title, "tinyboi", Some(3), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    let placement = place(
        &identity,
        &Inputs {
            advance: &mixed_advance,
            obstacles: &[],
            rtl: false,
            start: Density::Expanded,
            text_size: TEXT_SIZE,
            usable,
        },
    )
    .unwrap();
    let project = placement
        .display
        .project
        .as_deref()
        .expect("the expanded plate carries the project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(whole_graphemes(project, &title), "{project:?}");
    let metrics = Density::Expanded.metrics();
    let column = metrics.width - 2. * metrics.inset - metrics.mark - metrics.mark_gap;
    let drawn = mixed_advance(Role::Project, project, TEXT_SIZE);
    let terminal = mixed_advance(Role::Host, project, TEXT_SIZE);
    assert!(
        drawn <= column,
        "{project:?} is {drawn} px in its own face, past the {column} px column"
    );
    assert!(terminal < drawn, "{project:?}");
}

#[test]
fn a_cjk_and_a_combining_title_are_cut_between_graphemes() {
    for title in [
        "端末のアイデンティティを書き直す".repeat(2),
        "re\u{301}sume\u{301} the nightly verification run ".repeat(6),
    ] {
        let identity = commit(FIRST, &title, "tinyboi", Some(108), Some("KJ"));
        let usable = Rect::new(0., 0., 800., 600.);
        let placement = place(&identity, &room(usable, Density::Expanded)).unwrap();
        let project = placement.display.project.as_deref().unwrap();
        assert!(
            project.contains(spaceport_truncate::ELLIPSIS),
            "{project:?}"
        );
        assert!(whole_graphemes(project, &title), "{project:?}");
        assert!(
            !project.starts_with('\u{301}') && !project.ends_with('\u{301}'),
            "a combining mark is never cut off its letter: {project:?}"
        );
    }
}

#[test]
fn a_right_to_left_interface_keeps_the_physical_upper_right_anchor() {
    let identity = prepared();
    let usable = Rect::new(0., 0., 800., 600.);
    let left = place(&identity, &room(usable, Density::Tab)).unwrap();
    let right = place(
        &identity,
        &Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: true,
            start: Density::Tab,
            text_size: TEXT_SIZE,
            usable,
        },
    )
    .unwrap();
    assert_eq!(left.rect, right.rect);
    assert_eq!(left.mask.top, right.mask.top);
    assert_eq!(left.mask.width(), right.mask.width());
    // The mark leads from the side the interface reads from.
    assert_eq!(left.mask.left, left.rect.left + 6.);
    assert_eq!(right.mask.right, right.rect.right - 6.);
}

#[test]
fn the_tab_tightens_the_initials_then_the_host_and_never_the_code() {
    let host = "build-box-for-the-nightly-verification";
    let identity = commit(FIRST, "Sidebar rewrite", host, Some(3), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    let placement = place(&identity, &room(usable, Density::Tab)).unwrap();
    assert_eq!(placement.rect.width(), 236.);
    let roles: Vec<Role> = placement
        .display
        .line
        .iter()
        .map(|part| part.role)
        .collect();
    assert!(!roles.contains(&Role::Initials), "the initials go first");
    let folded = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .unwrap();
    assert!(folded.text.contains(spaceport_truncate::ELLIPSIS));
    assert!(whole_graphemes(&folded.text, host));
    let code = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Code)
        .unwrap();
    assert_eq!(code.text, "KJ", "the unique code survives every elision");
    assert!(line_width(&placement) <= 240. - 2. * Density::Tab.metrics().inset);
}

#[test]
fn the_host_goes_when_even_a_fragment_of_it_cannot_fit() {
    let identity = commit(
        FIRST,
        "Sidebar rewrite",
        "build-box-for-the-nightly",
        Some(108),
        Some("KJ7X2"),
    );
    let usable = Rect::new(0., 0., 124., 600.);
    let placement = place(&identity, &room(usable, Density::Tab)).unwrap();
    let roles: Vec<Role> = placement
        .display
        .line
        .iter()
        .map(|part| part.role)
        .collect();
    assert!(!roles.contains(&Role::Host), "{roles:?}");
    assert!(roles.contains(&Role::Code), "{roles:?}");
    assert!(roles.contains(&Role::Ordinal), "{roles:?}");
}

/// A folded tab reserves a trailing control or margin (`TAB_TRAIL`) the painter
/// leaves empty: the fitted line must stay inside the title column the painter
/// actually draws, which is the room minus that reservation.
#[test]
fn a_narrow_folded_tab_fits_its_line_inside_the_painted_title_column() {
    let treatments = [
        crate::identity::windowshade::TREATMENT,
        crate::identity::workbench::TREATMENT,
        crate::identity::tracker::TREATMENT,
        crate::identity::photon::TREATMENT,
        crate::identity::pinstripe::TREATMENT,
        crate::identity::workplace::TREATMENT,
        crate::identity::inspector::TREATMENT,
    ];
    for treatment in treatments {
        let mut placed = 0;
        let identity = commit_at(
            FIRST,
            "Sidebar rewrite",
            "build-box-for-the-nightly",
            Some(108),
            Some("KJ7X2"),
            spaceport_settings::Treatment::new(treatment).expect("a drawn treatment"),
        );
        for width in [148., 160., 172., 200., 240.] {
            let usable = Rect::new(0., 0., width, 600.);
            let Some(placement) = place(&identity, &room(usable, Density::Tab)) else {
                // A narrow tab whose reserved control leaves less room than the
                // code and ordinal shows no identity rather than overrunning it.
                continue;
            };
            placed += 1;
            let painted = placement.rect.width();
            let (_, column) = match treatment {
                crate::identity::windowshade::TREATMENT => {
                    crate::identity::windowshade::tab_title_box(painted)
                }
                crate::identity::workbench::TREATMENT => {
                    crate::identity::workbench::tab_title_box(painted)
                }
                crate::identity::tracker::TREATMENT => {
                    crate::identity::tracker::tab_title_box(painted)
                }
                crate::identity::photon::TREATMENT => {
                    crate::identity::photon::tab_title_box(painted)
                }
                crate::identity::pinstripe::TREATMENT => {
                    crate::identity::pinstripe::tab_title_box(painted)
                }
                crate::identity::workplace::TREATMENT => {
                    crate::identity::workplace::tab_title_box(painted)
                }
                _ => crate::identity::inspector::tab_title_box(painted),
            };
            let line = line_width(&placement);
            assert!(
                line <= column,
                "treatment {treatment} at {width} px: the line is {line} px wide, \
                 past its {column} px title column"
            );
        }
        assert!(
            placed > 0,
            "treatment {treatment} holds no folded tab at all"
        );
    }
}

#[test]
fn a_pane_narrower_than_the_narrowest_tab_is_placed_nowhere() {
    let identity = prepared();
    for width in [0., 40., 111.] {
        assert_eq!(
            place(
                &identity,
                &room(Rect::new(0., 0., width, 600.), Density::Tab)
            ),
            None,
            "{width} px"
        );
    }
    assert!(
        place(
            &identity,
            &room(Rect::new(0., 0., 120., 600.), Density::Tab)
        )
        .is_some()
    );
}

#[test]
fn hit_geometry_is_the_plate_and_the_mark_box_sits_inside_it() {
    let identity = prepared();
    let usable = Rect::new(0., 0., 800., 600.);
    for start in [Density::Expanded, Density::Tab] {
        let placement = place(&identity, &room(usable, start)).unwrap();
        let metrics = start.metrics();
        assert!(
            (metrics.narrowest..=metrics.widest).contains(&placement.rect.width()),
            "{start:?} is {} wide",
            placement.rect.width()
        );
        assert_eq!(placement.rect.height(), metrics.height);
        assert!(placement.rect.left >= usable.left, "{start:?}");
        assert!(placement.rect.right <= usable.right, "{start:?}");
        assert!(placement.rect.top >= usable.top, "{start:?}");
        assert!(placement.rect.bottom <= usable.bottom, "{start:?}");
        // Nothing is painted outside the plate: the mark's box and every part
        // stay inside the inset the list was measured against.
        assert!(placement.mask.left >= placement.rect.left + metrics.inset);
        assert!(placement.mask.right <= placement.rect.right - metrics.inset);
        assert!(placement.mask.top >= placement.rect.top);
        assert!(placement.mask.bottom <= placement.rect.bottom);
        assert!(line_width(&placement) <= placement.rect.width() - 2. * metrics.inset);
    }
}

/// A corner whose switch is off: ID-03's `Absent`, so nothing is painted, hit
/// or scheduled for it.
fn parked() -> Signals<'static> {
    Signals {
        active: true,
        agent: None,
        bound: None,
        connection: Connection {
            boot_id: None,
            connected: true,
            stale: false,
        },
        corner: Corner::Free,
        enabled: false,
        prepared: None,
        proof: None,
        requested: None,
        settled: true,
        reduce_motion: false,
    }
}
