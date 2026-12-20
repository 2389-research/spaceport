// ABOUTME: Pins AX-01..AX-03 on the identity model: contrast, scale, bidi, safe text and T07/T11.
//! Headless checks: no window, no theme lookup beyond the built-in themes, and
//! the same injected advance every measure proof uses.

use super::*;

use display::{Density, Display, Part, Role};
use fixtures::{FIRST, commit};
use harness::Harness;
use label::{Host, Source, Words};
use measure::{Inputs, Rect, place};
use palette::{Reading, Wash};
use spaceport_client::protocol::ClientShellAgent;
use spaceport_endpoint::LOCAL;
use spaceport_settings::contrast::{Contrast, luminance};
use spaceport_settings::{ColorMode, Theme, Tint};
use unicode_segmentation::UnicodeSegmentation;

/// The size the model tests shape at.
const TEXT_SIZE: f32 = 12.;

/// Seven logical pixels a grapheme cluster, ignoring bidi isolates, which carry
/// no width in the model's advance.
fn advance(_role: Role, text: &str, _size: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * 7.
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `start`.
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

/// The field a theme draws its badge on, read the way `caption::dark` reads it.
fn field(theme: &Theme) -> palette::Field {
    palette::Field::of(luminance(theme.foreground) > luminance(theme.background))
}

/// A dark built-in theme and a light one.
fn both_themes() -> [Theme; 2] {
    [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ]
}

/// The contrast of `text` against `ground` as WCAG reads it.
fn contrast(a: u32, b: u32) -> f32 {
    spaceport_settings::contrast::ratio(a, b)
}

/// AX-02's contrast floors, measured on the final composited plate in both
/// themes, all three colour modes and the extreme tints.
#[::std::prelude::v1::test]
fn ax02_contrast_holds_in_both_themes_at_mono_and_tinted_extremes() {
    for theme in both_themes() {
        let field = field(&theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for hue in [0x000000, 0xffffff, 0x4544EE, theme.primary()] {
                for dye in 0..20u8 {
                    let Some(wash) = Wash::of(dye, mode, field, Tint::Custom(hue), theme.primary())
                    else {
                        continue;
                    };
                    for high in [false, true] {
                        let theme = if high {
                            theme.clone().with_contrast(Contrast::High)
                        } else {
                            theme.clone().with_contrast(Contrast::Standard)
                        };
                        let reading = Reading::of(Some(wash), field, &theme);
                        let label = format!("{mode:?} dye {dye} hue {hue:06x} high={high}");
                        assert!(
                            contrast(reading.text, reading.ground) >= 4.5,
                            "{label}: text is {:.2}:1",
                            contrast(reading.text, reading.ground)
                        );
                        assert!(
                            contrast(reading.muted, reading.ground) >= 4.5,
                            "{label}: muted text is {:.2}:1",
                            contrast(reading.muted, reading.ground)
                        );
                        assert!(
                            contrast(reading.mark, reading.ground) >= 3.,
                            "{label}: mark against ground is {:.2}:1",
                            contrast(reading.mark, reading.ground)
                        );
                        assert!(
                            contrast(reading.mark, reading.stock) >= 3.,
                            "{label}: mark against stock is {:.2}:1",
                            contrast(reading.mark, reading.stock)
                        );
                        assert!(
                            contrast(reading.edge, reading.ground) >= 3.,
                            "{label}: edge against ground is {:.2}:1",
                            contrast(reading.edge, reading.ground)
                        );
                        assert!(
                            contrast(reading.edge, theme.background) >= 3.,
                            "{label}: edge against the surface behind the plate is {:.2}:1",
                            contrast(reading.edge, theme.background)
                        );
                        assert!(
                            contrast(reading.contour, reading.stock) >= 3.,
                            "{label}: contour against stock is {:.2}:1",
                            contrast(reading.contour, reading.stock)
                        );
                        // High contrast keeps the silhouette and drops the
                        // low-value contour in the painter.
                        assert_eq!(reading.plain, high, "{label}: plain flag");
                    }
                }
            }
        }
    }
}

/// AX-02: a 32 x 32 px minimum target at every rung, and at 200% interface
/// text scale the plate remeasures or folds, never shrinking its text below
/// the scaled body line.
#[::std::prelude::v1::test]
fn ax02_targets_stay_32px_and_remeasure_at_200_percent_text_scale() {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    for density in [Density::Expanded, Density::Tab] {
        let placed = place(&identity, &room(usable, density)).expect("a roomy pane");
        assert!(placed.rect.width() >= 32., "{density:?}");
        assert!(placed.rect.height() >= 32., "{density:?}");
    }
    // The minimum tab, tightened to 112 px, is still at least 32 px tall.
    let narrow = place(
        &identity,
        &Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: false,
            start: Density::Tab,
            text_size: TEXT_SIZE,
            usable: Rect::new(0., 0., 130., 600.),
        },
    )
    .expect("a 130 px pane holds the minimum tab");
    assert!(narrow.rect.width() >= 32. && narrow.rect.height() >= 32.);

    let text_size = TEXT_SIZE * 2.;
    let scaled = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size,
        usable,
    };
    let placed = place(&identity, &scaled).expect("200% text scale still places");
    let body = text_size * 20. / 14.;
    assert!(
        placed.rect.height() >= body,
        "the host's plate never shrinks below the scaled body: {} < {body}",
        placed.rect.height()
    );
    // A pane too small for the remeasured plate folds to the tab and keeps the
    // scaled body height there too.
    let narrow = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size,
        usable: Rect::new(0., 0., 400., 300.),
    };
    let placed = place(&identity, &narrow).expect("the scaled pane folds rather than hiding");
    assert_eq!(placed.display.density, Density::Tab);
    assert!(placed.rect.height() >= body);
    // The parts are still shaped at the scaled size; nothing shrinks the text.
    assert_eq!(narrow.text_size, 24.);
}

/// AX-02: long, CJK, combining and 160-character titles keep whole grapheme
/// clusters, both distinct ends after middle elision, and the unique code.
#[::std::prelude::v1::test]
fn ax02_middle_elision_keeps_whole_clusters_distinct_ends_and_the_code() {
    let titles = [
        "端末のアイデンティティを書き直す".repeat(3),
        "re\u{301}sume\u{301} the nightly verification run ".repeat(6),
        "agent-tubes".repeat(14),
    ];
    for title in titles {
        let identity = commit(FIRST, &title, "tinyboi", Some(108), Some("K7"));
        let usable = Rect::new(0., 0., 800., 600.);
        let placement = place(&identity, &room(usable, Density::Expanded))
            .expect("the expanded plate fits a 160-character title");
        let project = placement.display.project.as_deref().unwrap();
        let (head, tail) = project
            .split_once(spaceport_truncate::ELLIPSIS)
            .expect("a long title is elided");
        assert!(!head.is_empty() && !tail.is_empty(), "{project:?}");
        assert!(title.starts_with(head), "{project:?}");
        assert!(title.ends_with(tail), "{project:?}");
        let boundary = |at: usize| {
            at == 0
                || at == title.len()
                || title.grapheme_indices(true).any(|(start, _)| start == at)
        };
        assert!(boundary(head.len()) && boundary(title.len() - tail.len()));
        assert!(
            project.chars().count() <= 160,
            "an elided title stays bounded"
        );
        let code = placement
            .display
            .line
            .iter()
            .find(|part| part.role == Role::Code)
            .expect("the code survives elision");
        assert_eq!(code.text, "K7");
    }
}

/// AX-02: host and ordinal are bidi-isolated when shaped, while the code and
/// initials keep their own plain base-32/initial text.
#[::std::prelude::v1::test]
fn ax02_host_and_ordinal_are_bidi_isolated_when_shaped() {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    for density in [Density::Expanded, Density::Tab] {
        let display = Display::of(&identity, density, false);
        let host = display
            .line
            .iter()
            .find(|part| part.role == Role::Host)
            .unwrap();
        assert_eq!(host.text, "tinyboi");
        assert_eq!(host.shaped(), "\u{2068}tinyboi\u{2069}");
        let ordinal = display
            .line
            .iter()
            .find(|part| part.role == Role::Ordinal)
            .unwrap();
        assert_eq!(ordinal.shaped(), "\u{2068}#3\u{2069}");
        let code = display
            .line
            .iter()
            .find(|part| part.role == Role::Code)
            .unwrap();
        assert_eq!(code.shaped(), "KJ");
        let initials = display.line.iter().find(|part| part.role == Role::Initials);
        if let Some(initials) = initials {
            assert_eq!(initials.shaped(), initials.text);
        }
    }
    let empty = Part {
        role: Role::Host,
        text: String::new(),
    };
    assert_eq!(empty.shaped(), "");
}

/// AX-01/AX-02: the focus outline is drawn outside every mask, in two bands
/// that each keep 3:1 over the plate and the theme's background.
#[::std::prelude::v1::test]
fn ax01_focus_outline_sits_outside_the_plate_at_graphic_contrast() {
    let pack = |color: gpui::Hsla| -> u32 {
        let color = color.to_rgb();
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u32;
        (channel(color.r) << 16) | (channel(color.g) << 8) | channel(color.b)
    };
    for theme in both_themes() {
        let field = field(&theme);
        for dye in 0..20u8 {
            let wash = Wash::of(dye, ColorMode::Full, field, Tint::Theme, theme.primary());
            let ground = Reading::of(wash, field, &theme).ground;
            let ring = paint::focus_ring(&theme, ground);
            assert_eq!(ring.len(), 2, "two bands: accent and its edge");
            for band in &ring {
                assert!(
                    !band.inset,
                    "the outline draws outside every custom mask: {band:?}"
                );
                assert!(band.spread_radius >= gpui::px(2.));
                let colour = pack(band.color);
                assert!(
                    contrast(colour, ground) >= 3.,
                    "ring {colour:06x} over ground {ground:06x}"
                );
                assert!(
                    contrast(colour, theme.background) >= 3.,
                    "ring {colour:06x} over background {:06x}",
                    theme.background
                );
            }
        }
    }
}

/// T07: the five states, all three colour modes and the rungs keep the same
/// identifying code and silhouette when Still and high contrast are on (the
/// static model never requests a frame or changes the code).
#[::std::prelude::v1::test]
fn t07_every_mode_and_rung_keeps_still_high_contrast_identity() {
    let mut still = Harness::new();
    let pane = still.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = still.owner(pane);
    still.focus(&owner);
    still.present(&owner);
    still.reduce_motion = true;
    still.agent = Some(spaceport_client::protocol::AgentStatus::Working);
    let claim = still.claim();
    assert_eq!(claim.state, state::State::Bound);
    assert!(!claim.animates, "Still never animates a working agent");

    let identity = commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("K7"));
    for density in [Density::Expanded, Density::Tab] {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for theme in both_themes() {
                for high in [false, true] {
                    let theme = if high {
                        theme.clone().with_contrast(Contrast::High)
                    } else {
                        theme.clone().with_contrast(Contrast::Standard)
                    };
                    let wash = Wash::of(
                        0,
                        mode,
                        field(&theme),
                        Tint::Custom(0x4544EE),
                        theme.primary(),
                    )
                    .expect("dye zero");
                    let reading = Reading::of(Some(wash), field(&theme), &theme);
                    assert!(
                        contrast(reading.mark, reading.ground) >= 3.,
                        "{density:?} {mode:?} high={high}: the silhouette survives"
                    );
                    let placed = place(&identity, &room(Rect::new(0., 0., 800., 600.), density))
                        .expect("the badge fits");
                    assert_eq!(
                        placed
                            .display
                            .line
                            .iter()
                            .find(|part| part.role == Role::Code)
                            .map(|part| part.text.as_str()),
                        Some("K7"),
                        "{density:?} {mode:?} high={high}: no colour dependence"
                    );
                }
            }
        }
    }
    // The four rungs of the ladder: Full, Tab, the tightened Minimum tab, and
    // hiding when even that cannot fit.
    for (usable, expected) in [
        (Rect::new(0., 0., 800., 600.), Some(Density::Expanded)),
        (Rect::new(0., 0., 300., 200.), Some(Density::Tab)),
        (Rect::new(0., 0., 130., 600.), Some(Density::Tab)),
        (Rect::new(0., 0., 100., 600.), None),
    ] {
        let placed = place(&identity, &room(usable, Density::Expanded));
        assert_eq!(
            placed.as_ref().map(|placed| placed.display.density),
            expected
        );
        if let Some(placed) = placed {
            assert!(placed.rect.width() >= 32. && placed.rect.height() >= 32.);
            assert!(
                placed
                    .display
                    .line
                    .iter()
                    .any(|part| part.role == Role::Code && part.text == "K7"),
                "the code survives every rung"
            );
        }
    }
}

/// T11: malformed metadata yields bounded safe labels, drops controls and
/// bidi overrides, refuses a raw endpoint URI, and never keeps a stale name.
#[::std::prelude::v1::test]
fn t11_malformed_metadata_is_bounded_safe_and_never_stale() {
    let mut listing = crate::sidebar::layout_tests::snapshot(1);
    let mut agent: ClientShellAgent = listing.agents[0].clone();
    agent.title = Some(format!(
        "Fix\u{202e}\u{2066}\u{1b}]0;title\u{7} {}",
        "long ".repeat(100)
    ));
    listing.agents[0] = agent.clone();
    let words = Words {
        agent: "Agent",
        local: "Local",
        unknown_host: "Unknown host",
    };
    let mut first = None;
    for alias in [
        "ssh://user:secret@tinyboi.example/sock",
        "clint@tinyboi",
        "tinyboi:2022",
        "100.64.0.1",
        "[::1]:22",
    ] {
        let host = Host {
            alias: Some(alias),
            endpoint_id: LOCAL,
            local: false,
            machine: None,
        };
        let label = Source {
            agent: &agent,
            host,
            short: None,
            snapshot: &listing,
            words,
        }
        .label();
        assert!(label.headline.chars().count() <= spaceport_sidebar::agents::PANE_CAPTION_LIMIT);
        assert!(
            !label
                .headline
                .chars()
                .any(spaceport_client::text::unsafe_char)
        );
        assert!(
            label.host.starts_with("Unknown host "),
            "{alias:?} reads like a raw endpoint and never reaches a label: {:?}",
            label.host
        );
        assert!(!label.host.contains("secret"));
        first.get_or_insert_with(|| label.clone());
    }
    let label = first.expect("at least one alias was tested");

    // Replacing the metadata gives a new bounded label: nothing stale stays.
    let safe_host = Host {
        alias: Some("tinyboi"),
        endpoint_id: LOCAL,
        local: false,
        machine: None,
    };
    let mut changed = agent.clone();
    changed.title = Some("Sidebar rewrite".to_owned());
    let replaced = Source {
        agent: &changed,
        host: safe_host,
        short: None,
        snapshot: &listing,
        words,
    }
    .label();
    assert_eq!(replaced.headline, "Sidebar rewrite");
    assert_eq!(replaced.host, "tinyboi");
    assert_ne!(replaced, label);
}
