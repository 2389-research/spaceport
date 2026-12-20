// ABOUTME: Pins AX-01/AX-02/AX-03 in the window: one native button, name updates, safe text.
// ABOUTME: A GPUI test: the model's contrast, scale and text proofs live in identity/tests/.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::identity::display::Density;
use crate::identity::gesture::DWELL;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames, snapshot};
use crate::window::chrome_focus::Region;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::{
    ClientShellSnapshot, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use spaceport_settings::contrast::Contrast;
use spaceport_settings::{ColorMode, Motion, StartingSize, Theme};
use std::sync::Arc;
use std::time::Duration;

/// A window drawing one focused agent pane that fills a `cols` × `rows` frame,
/// with the identity switch on.
fn window(
    cols: u16,
    rows: u16,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, &["p0"], cols, rows)));
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    draw(cx);
    (view, cx)
}

/// The frame of `panes`, each filling a `cols` × `rows` frame.
fn surface(
    snapshot: &ClientShellSnapshot,
    panes: &[&str],
    cols: u16,
    rows: u16,
) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width: cols,
            height: rows,
            cells: Vec::new(),
            cursor: None,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        },
        panes: panes
            .iter()
            .enumerate()
            .map(|(index, pane_id)| PaneSurfacePane {
                pane_id: (*pane_id).into(),
                content_revision: 1,
                rect,
                inner_rect: rect,
                scrollbar_rect: None,
                scroll: None,
                focused: index == 0,
                mouse_reporting: false,
                sgr_pixel_mouse: false,
                alternate_screen_active: false,
                pixel_width: 0,
                pixel_height: 0,
            })
            .collect(),
        splits: Vec::new(),
        popup: None,
        graphics: Default::default(),
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Presses `key` down and up as the platform sends it, then draws what it set.
fn press(view: &Entity<SpaceportWindow>, key: &str, cx: &mut VisualTestContext) {
    let _ = view;
    let keystroke = spaceport_keymap::parse_keystroke(key).expect("a keystroke");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    draw(cx);
    draw(cx);
}

/// The accessibility tree drawn with accessibility active.
fn tree(cx: &mut VisualTestContext) -> String {
    draw(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// Every node of `tree`.
fn nodes(tree: &str) -> Vec<serde_json::Value> {
    let value: serde_json::Value = serde_json::from_str(tree).expect("the tree is JSON");
    value["nodes"]
        .as_object()
        .expect("nodes")
        .values()
        .cloned()
        .collect()
}

/// The one identity button node in `tree`, asserting there is exactly one.
fn identity_button(tree: &str) -> serde_json::Value {
    let found: Vec<serde_json::Value> = nodes(tree)
        .into_iter()
        .filter(|node| {
            node["element_id"]
                .as_str()
                .is_some_and(|id| id.contains("identity-badge"))
        })
        .collect();
    assert_eq!(found.len(), 1, "exactly one identity node: {found:?}");
    found[0].clone()
}

/// The node's accessible label.
fn label_of(node: &serde_json::Value) -> String {
    node["aria"]["label"]
        .as_str()
        .expect("the controls have labels")
        .to_owned()
}

/// `text` without the bidi isolates Fluent adds around placeables.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}

/// AX-01: exactly one native button, its role, expanded state and full action
/// label, and no decorative identity layer in the accessibility tree.
#[gpui::test]
fn the_badge_is_one_native_button_with_expanded_state_and_action_label(cx: &mut TestAppContext) {
    let (_view, cx) = window(100, 30, cx);
    cx.simulate_accessibility_activation();
    let tree = tree(cx);
    let button = identity_button(&tree);
    assert_eq!(button["aria"]["role"], "Button");
    assert_eq!(button["aria"]["expanded"], true);
    let raw = label_of(&button);
    // Host and ordinal keep their own direction (AX-02): Fluent isolates each
    // placeable, so the host and tab each sit inside an isolate pair.
    assert!(raw.contains("\u{2068}Local\u{2069}"), "{raw:?}");
    assert!(raw.contains("\u{2068}1\u{2069}"), "{raw:?}");
    let label = plain(&raw);
    assert!(
        label.starts_with("Minimize session identity, Claude Code, host Local, tab 1, working."),
        "{label:?}"
    );
    // The only node identity's painter contributes is the button: the plate's
    // shaped text and mark are decorative and stay out of the tree.
    let painted: Vec<_> = nodes(&tree)
        .into_iter()
        .filter(|node| {
            // Windows reports the location with backslashes.
            node["source_location"]
                .as_str()
                .is_some_and(|source| source.replace('\\', "/").contains("identity/paint.rs"))
        })
        .collect();
    assert_eq!(
        painted.len(),
        1,
        "no duplicate identity semantics: {painted:?}"
    );
}

/// AX-01: the accessible name updates once per verified switch and never per
/// frame.
#[gpui::test]
fn the_accessible_name_updates_once_per_switch_and_never_per_frame(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        shown.agents[0].display_agent = Some("alpha".into());
        shown.agents[0].name = None;
        shown.agents[0].agent = None;
        shown.agents[0].title = Some("alpha".into());
        shown.agents[1].display_agent = Some("beta".into());
        shown.agents[1].name = None;
        shown.agents[1].agent = None;
        shown.agents[1].title = Some("beta".into());
        shown.agents[1].workspace_id = "w0".into();
        shown.agents[1].tab_id = "t0".into();
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, &["p0", "p1"], 100, 30)));
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    cx.simulate_accessibility_activation();
    draw(cx);
    let mut names = Vec::new();
    for _ in 0..4 {
        names.push(plain(&label_of(&identity_button(&tree(cx)))));
    }
    assert!(names[0].contains("alpha"), "{:?}", names[0]);
    assert!(names.windows(2).all(|pair| pair[0] == pair[1]));
    // Focus moves to the second pane, whose frame is the proved destination.
    view.update(cx, |view, _| {
        let mut shown = (*view.live.snapshot.clone().expect("a snapshot")).clone();
        shown.focused_pane_id = Some("p1".into());
        view.live.snapshot = Some(Arc::new(shown));
    });
    draw(cx);
    let mut swapped = Vec::new();
    for _ in 0..4 {
        swapped.push(plain(&label_of(&identity_button(&tree(cx)))));
    }
    assert!(swapped[0].contains("beta"), "{:?}", swapped[0]);
    assert!(!swapped[0].contains("alpha"), "no stale name on the switch");
    assert!(swapped.windows(2).all(|pair| pair[0] == pair[1]));
    let mut unique = names.clone();
    unique.extend(swapped.clone());
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 2, "one update per switch: {unique:?}");
}

/// AX-01: F6 reaches the badge even with the sidebar folded; Tab and Shift-Tab
/// keep the chrome's focus, Enter and Space toggle, and Escape returns to the
/// original terminal.
#[gpui::test]
fn chrome_navigation_reaches_the_badge_with_the_sidebar_folded(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    cx.simulate_accessibility_activation();
    view.update(cx, |view, _| view.sidebar_visible = false);
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.regions().contains(&Region::Identity)),
        "the folded sidebar leaves the badge a region"
    );
    cx.update(|window, _| window.activate_window());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.chrome_region = None;
            for _ in 0..3 {
                view.cycle_region(true, window, cx);
            }
            assert_eq!(view.chrome_region, Some(Region::Identity));
        });
    });
    // Entering a region focuses its first control two frames later.
    run_frames(cx, 4, Duration::from_millis(16));

    cx.update(|window, cx| {
        assert!(window.focused(cx).is_some(), "the badge took focus");
        assert_eq!(
            view.read_with(cx, |view, _| view.focused_region(window)),
            Some(Region::Identity)
        );
    });
    // Enter toggles the size and Space toggles it back.
    assert!(cx.debug_bounds("identity-full").is_some());
    press(&view, "enter", cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_size()),
        Some(Density::Tab),
        "Enter activates the focused badge"
    );
    assert!(cx.debug_bounds("identity-tab").is_some());
    press(&view, "space", cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.identity_size()),
        Some(Density::Expanded)
    );
    // Tab and Shift-Tab traverse chrome controls only, never the terminal.
    for key in ["tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        draw(cx);
        cx.update(|window, cx| {
            assert!(
                window.focused(cx).is_some(),
                "{key} kept a chrome control focused"
            );
            assert_eq!(
                view.read_with(cx, |view, _| view.focused_region(window)),
                Some(Region::Identity),
                "{key} stayed in the identity region"
            );
            assert!(!view.read(cx).focus.is_focused(window));
        });
    }
    // Escape returns focus to the original terminal.
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|window, cx| {
        assert_eq!(view.read_with(cx, |view, _| view.chrome_region), None);
        assert!(view.read(cx).focus.is_focused(window));
    });
}

/// AX-02: reduced motion honours Still and the OS setting together, and high
/// contrast keeps the identifying silhouette while dropping the contour.
#[gpui::test]
fn reduced_motion_and_high_contrast_leave_a_static_readable_badge(cx: &mut TestAppContext) {
    for still in [false, true] {
        for reduced in [false, true] {
            let (view, cx) = window(100, 30, cx);
            cx.update(|_, cx| cx.set_reduce_motion(reduced));
            view.update(cx, |view, _| {
                view.config.session_identity.motion =
                    if still { Motion::Still } else { Motion::System };
            });
            draw(cx);
            // A working agent only animates when neither setting reduces motion.
            let animates = !still && !reduced;
            let drawn = view.read_with(cx, |view, _| view.identity_animates());
            assert_eq!(drawn, animates, "still={still} reduced={reduced}");
            // Reducing motion makes a restored plate immediate: resizing down
            // and back up draws the expanded plate on the frame it fits.
            if still || reduced {
                view.update(cx, |view, _| {
                    view.live.surface = Some(Arc::new(surface(
                        view.live.snapshot.as_ref().unwrap(),
                        &["p0"],
                        30,
                        8,
                    )));
                });
                draw(cx);
                assert!(cx.debug_bounds("identity-tab").is_some());
                view.update(cx, |view, _| {
                    view.live.surface = Some(Arc::new(surface(
                        view.live.snapshot.as_ref().unwrap(),
                        &["p0"],
                        100,
                        30,
                    )));
                });
                draw(cx);
                assert!(
                    cx.debug_bounds("identity-full").is_some(),
                    "reduced motion swaps immediately"
                );
            }
        }
    }
    // High contrast drops the low-value contour while the sign silhouette stays.
    let (view, cx) = window(100, 30, cx);
    view.update(cx, |view, _| {
        let theme = Theme::builtin("Default").expect("the default theme");
        view.theme = theme.with_contrast(Contrast::High);
    });
    draw(cx);
    assert!(cx.debug_bounds("identity-sign").is_some());
    view.read_with(cx, |view, _| {
        assert_eq!(view.theme.contrast, Contrast::High);
    });
}

/// AX-02: all colour modes, rungs and themes keep one identity node, the code
/// and a 32 px target; Still asks for no animation frame.
#[gpui::test]
fn t07_cycles_modes_rungs_themes_and_still_with_one_semantic_node(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    cx.simulate_accessibility_activation();
    for theme_name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(theme_name).expect("a built-in theme");
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for start in [StartingSize::Expanded, StartingSize::Tab] {
                view.update(cx, |view, _| {
                    view.theme = theme.clone();
                    view.config.session_identity.color_mode = mode;
                    view.config.session_identity.starting_size = start;
                    view.config.session_identity.motion = Motion::Still;
                });
                draw(cx);
                let tree = tree(cx);
                let button = identity_button(&tree);
                assert_eq!(button["aria"]["role"], "Button");
                let plate = cx.debug_bounds("identity-badge").expect("the badge");
                assert!(plate.size.width >= px(32.) && plate.size.height >= px(32.));
                if start == StartingSize::Tab {
                    assert_eq!(button["aria"]["expanded"], false);
                }
            }
        }
    }
    // Still with a working agent allows no animation of the badge.
    assert!(!view.read_with(cx, |view, _| view.identity_animates()));
}

/// T11 with AX-03: malformed metadata, a URI endpoint alias and a default
/// status label stay bounded and safe in the name and tooltip, and no stale
/// picture survives the replacement.
#[gpui::test]
fn t11_malformed_metadata_yields_bounded_safe_labels_and_no_stale_picture(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    cx.simulate_accessibility_activation();
    view.update(cx, |view, _| {
        view.endpoints[0].label = "ssh://user:secret@tinyboi.example/sock".into();
        let mut shown = (*view.live.snapshot.clone().expect("a snapshot")).clone();
        shown.agents[0].title = Some(format!(
            "Fix\u{202e}\u{2066}\u{1b}]0;title\u{7} {}",
            "long ".repeat(100)
        ));
        shown.agents[0].state_labels = vec![(
            "working".into(),
            format!("busy\u{202e}\u{7}{}", "x".repeat(200)),
        )];
        shown.agents[0].display_agent = None;
        shown.agents[0].name = None;
        shown.agents[0].agent = None;
        view.live.snapshot = Some(Arc::new(shown));
    });
    draw(cx);
    // The endpoint label "Local" was the configured alias in the fixture; a
    // raw URI alias now falls back to an unknown-host alias, never the URI.
    let drawn = tree(cx);
    let label = plain(&label_of(&identity_button(&drawn)));
    assert!(label.contains("Fix") && label.contains("title"));
    assert!(
        !label.contains("secret") && !label.contains("://"),
        "{label:?}"
    );
    assert!(
        !label.contains('\u{202e}') && !label.contains('\u{7}'),
        "{label:?}"
    );
    assert!(
        label.chars().count() <= 512,
        "bounded: {}",
        label.chars().count()
    );
    assert!(
        label.matches('x').count() <= 80,
        "the status word is bounded: {} x",
        label.matches('x').count()
    );
    // The tooltip states the same safe facts after its dwell.
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the badge")
        .center();
    cx.simulate_mouse_move(plate, None::<gpui::MouseButton>, gpui::Modifiers::default());
    draw(cx);
    let now = view.read_with(cx, |view, _| view.identity_now()) + DWELL;
    view.update(cx, |view, _| view.identity_advance_to(now));
    draw(cx);
    assert!(
        cx.debug_bounds("identity-tooltip").is_some(),
        "the one tooltip"
    );
    cx.simulate_keystrokes("escape");
    draw(cx);
    // Replacing the bad metadata removes every word of it.
    view.update(cx, |view, _| {
        let mut shown = (*view.live.snapshot.clone().expect("a snapshot")).clone();
        shown.agents[0].display_agent = Some("Sidebar rewrite".into());
        shown.agents[0].title = None;
        shown.agents[0].state_labels.clear();
        view.live.snapshot = Some(Arc::new(shown));
    });
    draw(cx);
    let replaced = plain(&label_of(&identity_button(&tree(cx))));
    assert!(replaced.contains("Sidebar rewrite"), "{replaced:?}");
    assert!(
        !replaced.contains("Fix") && !replaced.contains("busy"),
        "{replaced:?}"
    );
}

/// AX-02: when elision makes two whole labels read alike, the window rechecks
/// the visible text and gives the pane a stable code.
#[gpui::test]
fn ax02_elision_rechecks_collisions_and_adds_a_code(cx: &mut TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        let outer = format!("{}-", "outer-".repeat(20));
        let tail = format!("-{}", "tail".repeat(20));
        shown.agents[0].display_agent = None;
        shown.agents[0].name = None;
        shown.agents[0].agent = None;
        shown.agents[0].title = Some(format!("{outer}first{tail}"));
        shown.agents[1].display_agent = None;
        shown.agents[1].name = None;
        shown.agents[1].agent = None;
        shown.agents[1].title = Some(format!("{outer}third{tail}"));
        shown.agents[1].workspace_id = "w0".into();
        shown.agents[1].tab_id = "t0".into();
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, &["p0", "p1"], 100, 30)));
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    cx.simulate_accessibility_activation();
    let drawn = tree(cx);
    let label = plain(&label_of(&identity_button(&drawn)));
    let code = label
        .split("pane ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .expect("the elided collision takes a stable code");
    assert!(code.chars().count() >= 2, "a base-32 code: {label:?}");
    // The code is held, so a later frame keeps it.
    let again = plain(&label_of(&identity_button(&tree(cx))));
    assert_eq!(again, label);
}

/// AX-02: a pane that already carries a code is still rechecked after elision.
/// Two alike-label groups can hold the same short code; when their long names
/// elide alike, the focused pane's code extends instead of leaving two panes
/// reading the same.
#[gpui::test]
fn ax02_elision_recheck_extends_an_existing_code_shared_across_groups(cx: &mut TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let endpoint = view.endpoints[0].id.clone();
        let scope = crate::identity::hash::json_array(&["herdr1", &endpoint, "w0"]);
        let code2 = |id: &str| {
            crate::identity::collision::code(
                crate::identity::hash::owner_hash(&scope, id),
                crate::identity::collision::SHORTEST,
            )
        };
        let first = "p0".to_owned();
        let want = code2(&first);
        let other = |prefix: &str, avoid: &str| {
            (0..10_000u32)
                .map(|n| format!("{prefix}{n}"))
                .find(|id| code2(id) == avoid && id != &first)
                .expect("a two-character code match")
        };
        let second = other("peer", &want);
        let differs = |prefix: &str, avoid: &str| {
            (0..10_000u32)
                .map(|n| format!("{prefix}{n}"))
                .find(|id| code2(id) != avoid && id != &first && id != &second)
                .expect("a distinct two-character code")
        };
        let third = differs("third", &want);
        let fourth = differs("fourth", &want);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some(first.clone());
        let outer = format!("{}-", "outer-".repeat(20));
        let tail = format!("-{}", "tail".repeat(20));
        let template = shown.agents[0].clone();
        let agent = |pane: &str, title: String| {
            let mut agent = template.clone();
            agent.pane_id = pane.to_owned();
            agent.workspace_id = "w0".into();
            agent.tab_id = "t0".into();
            agent.display_agent = None;
            agent.name = None;
            agent.agent = None;
            agent.title = Some(title);
            agent
        };
        shown.agents = vec![
            agent(&first, format!("{outer}first{tail}")),
            agent(&second, format!("{outer}third{tail}")),
            agent(&third, format!("{outer}first{tail}")),
            agent(&fourth, format!("{outer}third{tail}")),
        ];
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(
            &shown,
            &[&first, &second, &third, &fourth],
            100,
            30,
        )));
        view.config.session_identity.enabled = true;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    cx.simulate_accessibility_activation();
    let label = plain(&label_of(&identity_button(&tree(cx))));
    let code = label
        .split("pane ")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .expect("the shared code was extended");
    assert!(
        code.chars().count() >= 3,
        "two groups sharing a short code need an extended one after elision: {label:?}"
    );
}
