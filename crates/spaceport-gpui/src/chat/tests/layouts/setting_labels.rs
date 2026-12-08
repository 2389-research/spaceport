use super::*;
use crate::i18n::leak_tests::{draw, under_en_xa};
use gpui::px;
use spaceport_chat_protocol::{Choice, ConfigOption, OptionCategory, OptionKind};

/// A model a daemon reports, past the width a footer label used to take and
/// short enough for the default width to hold whole.
const LONG: &str = "openaipro/GPT-5.6 Luna Preview";
/// A model no footer row holds, and longer than the bound the value is cut
/// to before it is shaped: the row has to bound what shows of it.
const LONGEST: &str = concat!(
    "openaipro/GPT-5.6 Luna with a long model name, ",
    "a suffix a daemon appends, and words past the character bound",
);
const EFFORT: &str = "High";

fn select(id: &str, category: OptionCategory, name: &str) -> ConfigOption {
    ConfigOption {
        id: id.into(),
        category,
        name: id.into(),
        description: None,
        kind: OptionKind::Select {
            choices: vec![Choice {
                id: "selected".into(),
                name: name.into(),
                description: None,
                group: None,
            }],
            current: "selected".into(),
        },
    }
}

/// A transcript whose footer offers a model and a thinking level.
fn footer_settings(model: &str) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.options = vec![
        select("model", OptionCategory::Model, model),
        select("effort", OptionCategory::ThoughtLevel, EFFORT),
    ];
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

/// Whether `shown` holds a footer label cut short of `name`.
fn cut_short_of<'a>(shown: &'a [String], name: &str) -> Option<&'a String> {
    shown.iter().find(|line| {
        line.strip_suffix('…')
            .is_some_and(|stem| !stem.is_empty() && name.starts_with(stem))
    })
}

#[::std::prelude::v1::test]
fn the_footer_labels_fit_at_default_width() {
    under_en_xa("chat footer labels", |cx, recorder| {
        let (view, _peer, cx) = open(cx, ConnectTarget::Local);
        let program = Program::new();
        draw(cx);
        recorder.take();
        let _stream = attach_with(&view, &program, footer_settings(LONG), cx);
        let drawn = recorder.take();
        let footer = cx.debug_bounds("chat-settings").unwrap();
        let attach = cx.debug_bounds("chat-attach").unwrap();
        let model = cx.debug_bounds("chat-setting-model").unwrap();
        let effort = cx.debug_bounds("chat-setting-effort").unwrap();
        let send = cx.debug_bounds("chat-send").unwrap();
        for (selector, control, value) in [
            ("chat-setting-model", model, LONG),
            ("chat-setting-effort", effort, EFFORT),
        ] {
            assert!(
                (control.center().y - attach.center().y).abs() <= px(1.),
                "{selector} sits on the footer's one line"
            );
            assert!(
                control.right() <= footer.right(),
                "{selector} stays inside the row ({control:?} vs {footer:?})"
            );
            assert_eq!(
                cut_short_of(&drawn, value),
                None,
                "{selector} draws its whole value"
            );
        }
        assert!(
            (send.center().y - attach.center().y).abs() <= px(1.),
            "send sits on the footer's one line"
        );
        assert!(
            drawn.iter().any(|line| line == LONG),
            "the chosen model shows whole: {drawn:#?}"
        );
        assert!(
            drawn.iter().any(|line| line == EFFORT),
            "the chosen thinking level shows whole: {drawn:#?}"
        );
    });
}

#[::std::prelude::v1::test]
fn a_long_model_name_keeps_to_the_footer_row() {
    under_en_xa("chat footer long model", |cx, recorder| {
        let (view, _peer, cx) = open(cx, ConnectTarget::Local);
        let program = Program::new();
        draw(cx);
        recorder.take();
        let _stream = attach_with(&view, &program, footer_settings(LONGEST), cx);
        let drawn = recorder.take();
        let footer = cx.debug_bounds("chat-settings").unwrap();
        let attach = cx.debug_bounds("chat-attach").unwrap();
        let model = cx.debug_bounds("chat-setting-model").unwrap();
        let effort = cx.debug_bounds("chat-setting-effort").unwrap();
        for (selector, control) in [
            ("chat-setting-model", model),
            ("chat-setting-effort", effort),
        ] {
            assert!(
                (control.center().y - attach.center().y).abs() <= px(1.),
                "{selector} sits on the footer's one line"
            );
            assert!(
                control.right() <= footer.right(),
                "{selector} stays inside the row ({control:?} vs {footer:?})"
            );
        }
        assert!(
            model.size.width < footer.size.width,
            "the model takes a share of the row, not all of it ({model:?} vs {footer:?})"
        );
        let cut = cut_short_of(&drawn, LONGEST)
            .unwrap_or_else(|| panic!("a model no row holds shows cut, and says so: {drawn:#?}"));
        // The first words show whole, past where the label's fixed width used
        // to stop it inside them: only the last word the row has room for is
        // a fragment.
        let first_words = LONGEST
            .split_whitespace()
            .take(3)
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            cut.starts_with(&first_words),
            "the model's first words show whole: {cut:?}"
        );
        assert!(
            cut.chars().count() < 80,
            "the row, not a count of characters, decides what shows: {cut:?}"
        );
        assert_eq!(
            cut_short_of(&drawn, EFFORT),
            None,
            "the short value beside it still shows whole"
        );
    });
}
