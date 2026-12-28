// ABOUTME: Exercises the pending question block in a chosen Briefing detail.
// ABOUTME: Pins verbatim text, single selection without delivery, guards and clearing.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::surface::{draw, open_surface, surface_snapshot};
use super::*;
use crate::{
    SpaceportWindow,
    briefing::{
        question::{Block, Choice, Look, Pick, render as render_question},
        selection::Key,
    },
    chat::{Route, Source, Surface as ChatSurface, Target},
    config::{Config, Theme},
    endpoint::Endpoint,
    i18n::fl,
    notifications::safe_text,
    sidebar::layout_tests::fixture_window,
    state::ConnectionStatus,
};
use gpui::{
    Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, prelude::*,
    px, size,
};
use spaceport_chat_protocol::{
    Cursor, EndpointId, Question, QuestionField, QuestionId, QuestionKind, QuestionOption,
    ServerMessage, SessionInfo, Status, Transcript,
};
use spaceport_client::{ConnectTarget, protocol::AgentStatus};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// One choice of a question's select field, with its optional explanation.
fn choice(id: &str, label: &str, description: Option<&str>) -> QuestionOption {
    QuestionOption {
        description: description.map(str::to_owned),
        id: id.into(),
        label: label.into(),
    }
}

/// One required single-choice field asking how to run.
fn single_question(message: &str) -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "speed".into(),
            kind: QuestionKind::Select {
                options: vec![
                    choice("fast", "Fast", Some("Run it quickly.")),
                    choice("thorough", "Thorough", Some("Check every step.")),
                ],
            },
            label: "How should it run?".into(),
            required: true,
        }],
        id: QuestionId(1),
        message: message.into(),
    }
}

/// A transcript naming a session and asking `questions`.
fn transcript(questions: Vec<Question>) -> Transcript {
    let mut transcript = Transcript::new("Claude");
    transcript.session = Some(SessionInfo {
        cwd: None,
        id: "c0ffee".into(),
        title: None,
    });
    transcript.status = Status::Working;
    transcript.questions = questions;
    transcript
}

/// The chat target of Herdr pane `pane` reached by `route`.
fn chat_target(pane: &str, route: Route) -> Target {
    Target {
        pane_id: pane.into(),
        route,
        source: Source::Program(
            "0123456789abcdef0123456789abcdef"
                .parse::<EndpointId>()
                .expect("a valid endpoint id"),
        ),
        surface: ChatSurface::Herdr,
    }
}

/// The session key of `pane` in the fixture's daemon boot, for a component
/// harness that draws a question block on its own.
fn key_of(pane: &str) -> Key {
    Key::new(
        spaceport_client::session_key::Location::herdr(local(), "boot-v1", pane)
            .expect("a boot and a pane name a place"),
        None,
    )
    .expect("a pane names a session")
}

/// The window these tests drive: one connected local endpoint whose Briefing
/// roster holds `listing`, with chats enabled and the saved entry choice on
/// Briefing.
fn local_briefing_window(
    listing: ClientShellSnapshot,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> SpaceportWindow {
    crate::bind_keys(cx);
    let mut view = fixture_window(window, cx);
    view.config.features.acp_chats = true;
    view.endpoints[0].connection.target = ConnectTarget::Local;
    view.live.local_daemon_peer = true;
    view.endpoints[0]
        .read_snapshot_for_test(listing.clone())
        .expect("the endpoint's Briefing roster read the snapshot");
    view.live.snapshot = Some(Arc::new(listing));
    view.live.status = ConnectionStatus::Connected;
    view.config.agent_entry = AgentEntry::Briefing;
    view
}

/// Opens the Briefing surface over pane `pane` of a connected local endpoint
/// whose roster lists `listing`'s agents, before any frame is drawn.
fn open_view<'a>(
    cx: &'a mut TestAppContext,
    listing: ClientShellSnapshot,
    pane: &str,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| local_briefing_window(listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, pane, cx);
    (view, cx)
}

/// Replaces the transcript of the seeded chat in `pane`, as a later reading
/// from its program does.
fn replace_transcript(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    pane: &str,
    transcript: Transcript,
) {
    view.update(cx, |view, _| {
        let chat = view.chats.pane_mut(pane).expect("the seeded chat");
        chat.session.begin();
        chat.session
            .receive(ServerMessage::Welcome {
                agent: transcript.agent.clone(),
                pane: Some(pane.to_owned()),
                questions: None,
                version: spaceport_chat_protocol::VERSION,
            })
            .expect("the chat welcomes");
        chat.session
            .receive(ServerMessage::Snapshot {
                cursor: Cursor::new_epoch(),
                transcript: Box::new(transcript),
            })
            .expect("the chat takes the snapshot");
    });
}

/// The option Briefing's own state marks for the question's select field.
fn picked(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    field: &str,
) -> Option<String> {
    view.read_with(cx, |view, _| {
        view.briefing_surface
            .as_ref()
            .and_then(|surface| surface.question_choice_for_test(field))
    })
}

/// Asserts the frame draws no question block and still draws the detail below
/// it.
fn assert_no_question(cx: &mut VisualTestContext, what: &str) {
    assert!(
        cx.debug_bounds("briefing-question").is_none(),
        "{what} draws no question block"
    );
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "{what} still draws the chosen row's detail"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        announced(&tree, &fl!("briefing-question-label")),
        0,
        "{what} announces no question group"
    );
}

#[gpui::test]
fn a_waiting_row_shows_its_original_question_before_the_catch_up_facts(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    let group = named(&tree, &fl!("briefing-question-label"));
    assert_eq!(group["aria"]["role"], "Group");
    named(&tree, &fl!("briefing-question-heading"));
    let message = named(&tree, "Choose a speed.");
    assert_eq!(message["aria"]["role"], "Label");
    named(
        &tree,
        &fl!("briefing-question-required", field = "How should it run?"),
    );
    let fast = named(&tree, "Fast");
    assert_eq!(fast["aria"]["role"], "RadioButton");
    assert_eq!(fast["aria"]["selected"].as_bool(), Some(false));
    assert_eq!(fast["aria"]["description"], "Run it quickly.");
    let thorough = named(&tree, "Thorough");
    assert_eq!(thorough["aria"]["role"], "RadioButton");
    assert_eq!(thorough["aria"]["selected"].as_bool(), Some(false));
    assert_eq!(thorough["aria"]["description"], "Check every step.");

    // The original question follows the heading and precedes every catch-up
    // fact this client prepared.
    let heading = cx
        .debug_bounds("briefing-detail-heading")
        .expect("the heading is drawn");
    let question = cx
        .debug_bounds("briefing-question")
        .expect("the question block is drawn");
    let observed = cx
        .debug_bounds("briefing-detail-observed")
        .expect("the observed age is drawn");
    assert!(
        heading.origin.y < question.origin.y,
        "the question follows the heading"
    );
    assert!(
        question.origin.y < observed.origin.y,
        "the question precedes the observed age"
    );
    if let Some(changes) = cx.debug_bounds("briefing-detail-changes") {
        assert!(
            question.origin.y < changes.origin.y,
            "the question precedes the changes since the last check"
        );
    }

    // The link stops refreshing: the retained banner still precedes the
    // question.
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().status = ConnectionStatus::AwaitingSnapshot;
    });
    draw(cx);
    draw(cx);
    let retained = cx
        .debug_bounds("briefing-detail-retained")
        .expect("the retained banner is drawn");
    let question = cx
        .debug_bounds("briefing-question")
        .expect("the question stays drawn beside a retained reading");
    assert!(
        retained.origin.y < question.origin.y,
        "the question follows the retained banner"
    );
}

#[gpui::test]
fn a_click_marks_only_briefings_own_choice_and_sends_nothing(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let seeded = transcript(vec![single_question("Choose a speed.")]);
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(chat_target("p0", Route::Local), seeded.clone())
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    let before = view.read_with(cx, |view, _| {
        view.chats
            .pane("p0")
            .expect("the chat")
            .session
            .transcript()
            .clone()
    });

    let second = cx
        .debug_bounds("briefing-question-option-0-1")
        .expect("the second option is drawn");
    cx.simulate_click(second.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);

    assert_eq!(
        picked(&view, cx, "speed").as_deref(),
        Some("thorough"),
        "the click marks Briefing's own pick"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        named(&tree, "Thorough")["aria"]["selected"].as_bool(),
        Some(true)
    );
    assert_eq!(
        named(&tree, "Fast")["aria"]["selected"].as_bool(),
        Some(false)
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "marking an option opens no terminal"
        );
    });
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the chat");
        assert_eq!(
            pane.session.transcript(),
            &before,
            "the chat transcript is untouched"
        );
        assert!(
            pane.questions.cards().is_empty(),
            "no chat form draft was created or changed"
        );
        assert!(
            pane.answers.answering(QuestionId(1)).is_none(),
            "no answer is in flight"
        );
        assert_eq!(
            pane.outbox.held().count(),
            0,
            "no command payload was queued"
        );
        assert!(
            pane.session.resend().is_empty(),
            "nothing was queued to send"
        );
    });

    // The review marker was not advanced by the pick: an explicit review of the
    // unchanged detail still advances it.
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-review-done", name = "Mira"));
}

#[gpui::test]
fn the_surface_selects_an_option_by_keyboard_and_sends_nothing(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let seeded = transcript(vec![single_question("Choose a speed.")]);
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(chat_target("p0", Route::Local), seeded.clone())
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    // The header's Terminal, Mark reviewed and Close controls and the chosen
    // row come first in the surface's tab order; the two radio options follow.
    for _ in 0..5 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    draw(cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    draw(cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("thorough"));
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the chat");
        assert_eq!(pane.session.transcript(), &seeded);
        assert!(pane.questions.cards().is_empty());
        assert!(pane.outbox.held().next().is_none());
    });
}

#[gpui::test]
fn a_no_pending_question_draws_no_question_block(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(chat_target("p0", Route::Local), transcript(Vec::new()))
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a chat with no pending question");
}

#[gpui::test]
fn a_chosen_row_with_no_chat_pane_draws_no_question_block(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (_view, cx) = open_view(cx, listing, "p0");
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a row with no chat pane");
}

#[gpui::test]
fn an_unattached_chat_draws_no_question_block(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_unattached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "an unattached chat");
}

#[gpui::test]
fn an_unavailable_chat_draws_no_question_block(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_unavailable_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "an unavailable chat");
}

#[gpui::test]
fn a_question_on_another_row_or_boot_or_route_draws_no_question_block(cx: &mut TestAppContext) {
    // Another row is chosen while the chat with the question belongs to p0.
    let listing = surface_snapshot(&[
        ("p0", "Mira", AgentStatus::Working, 4),
        ("p1", "Sol", AgentStatus::Blocked, 11),
    ]);
    let (view, cx) = open_view(cx, listing.clone(), "p1");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a question on another row");

    // The same chosen row now reads another daemon boot than the chat's boot.
    let (view, cx) = open_view(cx, listing.clone(), "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
        let mut other_boot = listing.clone();
        other_boot.boot_id = "boot-other".into();
        view.live.snapshot = Some(Arc::new(other_boot));
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a question on another daemon boot");

    // The chat reaches the same pane on another route than the endpoint's.
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Ssh("studio".into())),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a question on another route");
}

#[gpui::test]
fn a_question_on_a_surface_showing_another_endpoint_draws_no_question_block(
    cx: &mut TestAppContext,
) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing.clone(), "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
        // Another device's surface is opened while the selected local device
        // still holds the chats.
        let mut endpoint =
            Endpoint::new("other".into(), "Other".into(), ConnectTarget::Local, true);
        endpoint.never_connect();
        endpoint.live_mut().snapshot = Some(Arc::new(listing));
        endpoint.sync_live();
        view.endpoints.push(endpoint);
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.visit_agent("other", "p0", window, cx);
        });
    });
    draw(cx);
    draw(cx);
    assert_no_question(cx, "a surface showing another endpoint");
}

#[gpui::test]
fn a_choice_clears_when_the_question_changes_or_disappears(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question("Choose a speed.")]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);
    let first = cx
        .debug_bounds("briefing-question-option-0-0")
        .expect("the first option is drawn");
    cx.simulate_click(first.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));

    // The source replaces the question under the same id.
    replace_transcript(
        &view,
        cx,
        "p0",
        transcript(vec![single_question("Choose another speed.")]),
    );
    draw(cx);
    draw(cx);
    assert_eq!(
        picked(&view, cx, "speed"),
        None,
        "a changed question clears the pick"
    );
    let tree = drawn_tree(cx);
    named(&tree, "Choose another speed.");
    assert_eq!(
        named(&tree, "Fast")["aria"]["selected"].as_bool(),
        Some(false)
    );

    // Pick again, then the question stops waiting.
    let first = cx
        .debug_bounds("briefing-question-option-0-0")
        .expect("the first option is drawn");
    cx.simulate_click(first.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));
    replace_transcript(&view, cx, "p0", transcript(Vec::new()));
    draw(cx);
    draw(cx);
    assert_eq!(
        picked(&view, cx, "speed"),
        None,
        "a question that stops waiting clears the pick"
    );
    assert_no_question(cx, "a question that stopped waiting");
}

#[gpui::test]
fn a_choice_clears_when_the_row_changes(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", AgentStatus::Working, 4),
        ("p1", "Sol", AgentStatus::Blocked, 11),
    ]);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        for pane in ["p0", "p1"] {
            view.chats
                .seed_attached_for_test(
                    chat_target(pane, Route::Local),
                    transcript(vec![single_question("Choose a speed.")]),
                )
                .expect("the seeded chat");
        }
    });
    draw(cx);
    draw(cx);
    let first = cx
        .debug_bounds("briefing-question-option-0-0")
        .expect("the first option is drawn");
    cx.simulate_click(first.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));

    let second_row = cx
        .debug_bounds("briefing-roster-row-1")
        .expect("the second row is drawn");
    cx.simulate_click(second_row.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    draw(cx);
    assert_eq!(
        picked(&view, cx, "speed"),
        None,
        "the same question on another row does not keep the pick"
    );
    let tree = drawn_tree(cx);
    named(&tree, "Choose a speed.");
    assert_eq!(
        named(&tree, "Fast")["aria"]["selected"].as_bool(),
        Some(false)
    );
}

#[gpui::test]
fn a_non_select_field_degrades_honestly(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let question = Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "checks".into(),
                kind: QuestionKind::MultiSelect {
                    options: vec![choice("lint", "Lint", None), choice("test", "Test", None)],
                    max: None,
                },
                label: "Which checks should run?".into(),
                required: false,
            },
            QuestionField {
                id: "notes".into(),
                kind: QuestionKind::Text { max_length: None },
                label: "Notes for the reviewer".into(),
                required: true,
            },
            QuestionField {
                id: "colour".into(),
                kind: QuestionKind::Unsupported {
                    kind: "color".into(),
                },
                label: "Pick a colour".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "Tell me what to do.".into(),
    };
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(chat_target("p0", Route::Local), transcript(vec![question]))
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    named(&tree, "Tell me what to do.");
    named(&tree, "Which checks should run?");
    named(
        &tree,
        &fl!(
            "briefing-question-required",
            field = "Notes for the reviewer"
        ),
    );
    named(&tree, "Pick a colour");
    assert_eq!(
        announced(&tree, &fl!("briefing-question-not-select")),
        2,
        "each non-select field states that only a single choice is marked"
    );
    named(&tree, &fl!("briefing-question-unsupported", kind = "color"));
    assert_eq!(
        nodes(&tree)
            .filter(|node| node["aria"]["role"] == "RadioButton")
            .count(),
        0,
        "a non-select question offers no radio row"
    );
    assert!(cx.debug_bounds("briefing-question-option-0-0").is_none());
}

#[gpui::test]
fn a_long_or_control_filled_message_is_bounded_as_the_native_form_bounds_it(
    cx: &mut TestAppContext,
) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let raw = format!("\0{}", "a question ".repeat(80));
    let bounded = safe_text(&raw, 400);
    let (view, cx) = open_view(cx, listing, "p0");
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(
                chat_target("p0", Route::Local),
                transcript(vec![single_question(&raw)]),
            )
            .expect("the seeded chat");
    });
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    assert_eq!(announced(&tree, &bounded), 1);
    for node in nodes(&tree) {
        if let Some(label) = node["aria"]["label"].as_str() {
            assert!(!label.contains('\0'), "{label} keeps a control character");
        }
    }
}

/// A component harness drawing only the question block, so the keyboard has
/// one tab stop per option.
struct BlockHarness {
    block: Block,
    choice: Choice,
    picks: Vec<Pick>,
}

impl Render for BlockHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let ui = Config::default().ui;
        let look = Look {
            theme: &theme,
            ui: &ui,
        };
        div().size_full().child(render_question(
            &self.block,
            &self.choice,
            &look,
            |harness: &mut BlockHarness, pick, _: &mut Window, cx: &mut Context<BlockHarness>| {
                assert!(harness.choice.pick(&pick));
                harness.picks.push(pick);
                cx.notify();
            },
            cx,
        ))
    }
}

#[gpui::test]
fn a_question_block_radio_rows_select_by_space_and_enter(cx: &mut TestAppContext) {
    let block = Block {
        row: key_of("p0"),
        question: single_question("Choose a speed."),
    };
    let mut choice = Choice::default();
    choice.show(Some(&block));
    let (view, cx) = cx.add_window_view(|_, _| BlockHarness {
        block,
        choice,
        picks: Vec::new(),
    });
    cx.simulate_resize(size(px(420.), px(320.)));
    cx.update(|window, cx| {
        window.activate_window();
        window.blur(cx);
        window.focus_next(cx);
    });
    draw(cx);
    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(
        view.read_with(cx, |harness, _| harness.picks.clone()),
        [Pick {
            row: key_of("p0"),
            question: QuestionId(1),
            field: "speed".into(),
            option: "fast".into(),
        }]
    );
    cx.update(|window, cx| window.focus_next(cx));
    draw(cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(
        view.read_with(cx, |harness, _| harness
            .choice
            .picked("speed")
            .map(str::to_owned)),
        Some("thorough".to_owned())
    );
}

#[test]
fn a_pick_is_forgotten_when_its_row_or_question_changes() {
    let block = Block {
        row: key_of("p0"),
        question: single_question("Choose a speed."),
    };
    let pick = Pick {
        row: block.row.clone(),
        question: block.question.id,
        field: "speed".into(),
        option: "fast".into(),
    };
    let mut choice = Choice::default();
    choice.show(Some(&block));
    assert!(choice.pick(&pick));
    assert_eq!(choice.picked("speed"), Some("fast"));

    let unknown = Pick {
        option: "teleport".into(),
        ..pick.clone()
    };
    assert!(
        !choice.pick(&unknown),
        "an option the field does not offer is refused"
    );

    let same = Block {
        row: key_of("p0"),
        question: single_question("Choose a speed."),
    };
    choice.show(Some(&same));
    assert_eq!(
        choice.picked("speed"),
        Some("fast"),
        "the same row and question keep the pick"
    );

    let changed = Block {
        row: key_of("p0"),
        question: single_question("Choose another speed."),
    };
    choice.show(Some(&changed));
    assert_eq!(
        choice.picked("speed"),
        None,
        "a changed question clears the pick"
    );

    assert!(choice.pick(&pick));
    let other_row = Block {
        row: key_of("p1"),
        question: single_question("Choose a speed."),
    };
    choice.show(Some(&other_row));
    assert_eq!(choice.picked("speed"), None, "another row clears the pick");
    choice.show(None);
    assert_eq!(
        choice.picked("speed"),
        None,
        "a question that stops waiting clears the pick"
    );
}
