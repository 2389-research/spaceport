//! One structured question an agent asks, as the ACP form the chat shows, and
//! the answer it settles with.
//!
//! A bridge translates the agent's own question schema into the shared
//! model's [`QuestionField`]s, and this is the one place those fields become
//! an `elicitation/create` request and the settled [`Reply`] is read back. No
//! bridge answers a question itself: the session offers the form to the
//! clients that show questions, and a question no client can show is refused
//! rather than answered with a guess or an empty answer.

use std::collections::BTreeMap;

use acp::v1 as wire;
use serde_json::Value;
use spaceport_chat_protocol::{QuestionField, QuestionKind, QuestionOption};

/// The `elicitation/create` request that raises `fields` as one form, tied to
/// `session` and to the tool call it is about. A bridge refuses a field the
/// shared model does not show before it asks this.
pub(crate) fn elicitation(
    session: &str,
    call: Option<&str>,
    message: String,
    fields: &[QuestionField],
) -> wire::CreateElicitationRequest {
    let mut schema = wire::ElicitationSchema::new();
    for field in fields {
        schema = schema.property(field.id.clone(), property(field), field.required);
    }
    let scope = wire::ElicitationSessionScope::new(wire::SessionId::new(session))
        .tool_call_id(call.map(wire::ToolCallId::new));
    wire::CreateElicitationRequest::new(wire::ElicitationFormMode::new(scope, schema), message)
}

/// One field as the agent's schema asks for it: a titled choice, several
/// titled choices, or one line of text.
fn property(field: &QuestionField) -> wire::ElicitationPropertySchema {
    let title = field.label.clone();
    match &field.kind {
        QuestionKind::Select { options } => wire::ElicitationPropertySchema::String(
            wire::StringPropertySchema::new()
                .title(title)
                .one_of(options.iter().map(choice).collect::<Vec<_>>()),
        ),
        QuestionKind::MultiSelect { options, max } => {
            let schema = wire::MultiSelectPropertySchema::titled(
                options.iter().map(choice).collect::<Vec<_>>(),
            )
            .title(title);
            let schema = match max {
                Some(max) => schema.max_items(u64::try_from(*max).unwrap_or(u64::MAX)),
                None => schema,
            };
            wire::ElicitationPropertySchema::Array(schema)
        }
        // Free text, which the session shows as one line: a field of any other
        // kind is one a bridge has already refused.
        QuestionKind::Text { .. }
        | QuestionKind::Editor { .. }
        | QuestionKind::Unsupported { .. } => {
            wire::ElicitationPropertySchema::String(wire::StringPropertySchema::new().title(title))
        }
    }
}

fn choice(option: &QuestionOption) -> wire::EnumOption {
    wire::EnumOption::new(option.id.clone(), option.label.clone())
        .description(option.description.clone())
}

/// Why an agent's own question cannot become the shared model: a shape this
/// program cannot read, or a kind of field it does not show. A bridge refuses
/// such a question instead of asking it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Unread {
    /// Not a shape this program reads: no questions, a repeat, or a question
    /// missing what it names itself by.
    Malformed,
    /// A kind of question this chat does not show, as the agent names it.
    Kind(String),
}

impl Unread {
    /// What the agent is told instead of an answer.
    pub(crate) fn refusal(&self) -> String {
        match self {
            Self::Malformed => "This chat could not read the question.".to_owned(),
            Self::Kind(kind) => format!("This chat cannot show a {kind} question."),
        }
    }
}

/// What the chat said about a question it was asked to show.
#[derive(Debug)]
pub(crate) enum Reply {
    /// The user answered: each field's content, by the field's id.
    Answered(BTreeMap<String, wire::ElicitationContentValue>),
    /// The user declined to answer.
    Declined,
    /// The user dismissed the question, or it was withdrawn.
    Cancelled,
    /// The chat would not show the question: no attached window shows
    /// questions, or the form is one it does not keep.
    Refused,
}

impl Reply {
    /// The answers for every one of `fields`, in the kind each field takes. A
    /// field left unanswered, or answered with a kind it does not take, leaves
    /// nothing to submit and so has no answers at all.
    pub(crate) fn answers<'a>(
        &'a self,
        fields: &'a [QuestionField],
    ) -> Option<Vec<AnswerField<'a>>> {
        let Self::Answered(content) = self else {
            return None;
        };
        let mut answers = Vec::with_capacity(fields.len());
        for field in fields {
            let answered = match (content.get(&field.id)?, &field.kind) {
                (wire::ElicitationContentValue::String(text), QuestionKind::Text { .. })
                | (wire::ElicitationContentValue::String(text), QuestionKind::Editor { .. })
                    if !text.is_empty() =>
                {
                    Answered::One(text)
                }
                (wire::ElicitationContentValue::String(id), QuestionKind::Select { .. })
                    if !id.is_empty() =>
                {
                    Answered::One(id)
                }
                (
                    wire::ElicitationContentValue::StringArray(ids),
                    QuestionKind::MultiSelect { .. },
                ) if !ids.is_empty() => Answered::Many(ids.as_slice()),
                _ => return None,
            };
            answers.push(AnswerField {
                id: &field.id,
                answered,
            });
        }
        Some(answers)
    }
}

/// One field's answer, ready to send: the string the agent reads, or the ids
/// of the several choices the user made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Answered<'a> {
    One(&'a str),
    Many(&'a [String]),
}

/// One field's answer, by the id the agent names the field with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct AnswerField<'a> {
    pub id: &'a str,
    pub answered: Answered<'a>,
}

/// What the session said about the question it was asked, as a reply.
pub(crate) fn reply(result: &Result<Value, wire::Error>) -> Reply {
    let Ok(value) = result else {
        // The session refused the form: no window shows questions, or the
        // form is larger or of a kind this chat does not keep.
        return Reply::Refused;
    };
    let Ok(response) = serde_json::from_value::<wire::CreateElicitationResponse>(value.clone())
    else {
        return Reply::Cancelled;
    };
    match response.action {
        wire::ElicitationAction::Accept(accept) => {
            Reply::Answered(accept.content.unwrap_or_default())
        }
        wire::ElicitationAction::Decline => Reply::Declined,
        _ => Reply::Cancelled,
    }
}

#[cfg(test)]
mod tests;
