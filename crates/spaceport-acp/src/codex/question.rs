//! Codex's `item/tool/requestUserInput` request as the chat's shared question,
//! and the answers Codex's app server reads back.
//!
//! Codex asks one to three short questions, each with two or three choices.
//! Every question becomes one field of its choices, and the answer goes back as
//! Codex's own response shape: `{"answers": {"<question id>": {"answers":
//! [...]}}}`. A question the user did not answer returns an error rather than an
//! empty answer. A secret question, and a question with no choices at all, are
//! refused: the shared model has no field for either.

use acp::v1 as wire;
use serde_json::{Map, Value, json};
use spaceport_chat_protocol::{QuestionField, QuestionKind, QuestionOption};

use crate::question::{AnswerField, Answered, Reply, Unread, elicitation, reply};

/// The method Codex asks a question with.
pub(super) const METHOD: &str = "item/tool/requestUserInput";

/// The code Codex reads a question it is not answered as an error with. JSON-RPC
/// leaves -32000 to -32099 to the implementation, so this one is ours.
pub(super) const UNANSWERED: i64 = -32000;

/// A question waiting for its answer: Codex's request and its questions.
#[derive(Debug)]
pub(super) struct Asked {
    fields: Vec<QuestionField>,
    /// Codex's request, answered with the reply.
    request: Value,
}

/// The questions `params` asks, and the request the chat shows them with.
pub(super) fn ask(
    session: &str,
    request: Value,
    params: &Value,
) -> Result<(wire::CreateElicitationRequest, Asked), Unread> {
    let asked = params
        .get("questions")
        .and_then(Value::as_array)
        .filter(|asked| !asked.is_empty())
        .ok_or(Unread::Malformed)?;
    let mut fields: Vec<QuestionField> = Vec::with_capacity(asked.len());
    for question in asked {
        let field = field(question)?;
        // Codex answers each question by its own id, so two of them are one
        // answer.
        if fields.iter().any(|earlier| earlier.id == field.id) {
            return Err(Unread::Malformed);
        }
        fields.push(field);
    }
    let call = params
        .get("itemId")
        .and_then(Value::as_str)
        .filter(|call| !call.is_empty());
    let form = elicitation(session, call, message(&fields), &fields);
    Ok((form, Asked { fields, request }))
}

impl Asked {
    /// Codex's answer to its request: one answer per question, or an error
    /// saying why the user's answer is not one.
    pub(super) fn answer(self, result: &Result<Value, wire::Error>) -> Value {
        let reply = reply(result);
        let Some(answers) = reply.answers(&self.fields) else {
            return json!({
                "id": self.request,
                "error": {"code": UNANSWERED, "message": unanswered(&reply)},
            });
        };
        json!({"id": self.request, "result": {"answers": answers_object(&answers)}})
    }
}

/// One question of the request, as the shared model's field.
fn field(question: &Value) -> Result<QuestionField, Unread> {
    let id = question
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or(Unread::Malformed)?;
    let text = question
        .get("question")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or(Unread::Malformed)?;
    // A secret is typed for no one to read, which this chat does not show.
    if question.get("isSecret") == Some(&Value::Bool(true)) {
        return Err(Unread::Kind("secret".to_owned()));
    }
    // Codex offers a free-form answer beside every question's choices
    // (`isOther`), which the shared model has no field for: the choices are
    // what this chat shows.
    let options = options(question)?;
    if options.is_empty() {
        // Codex offers a free-form answer beside its choices, which the shared
        // model has no field for; it asks for choices, so a question with none
        // is not one this chat can show.
        return Err(Unread::Kind("free-form".to_owned()));
    }
    Ok(QuestionField {
        id: id.to_owned(),
        kind: QuestionKind::Select { options },
        label: text.to_owned(),
        // Codex waits for an answer to every question it asked.
        required: true,
    })
}

/// The choices `question` offers, each named by its label as Codex answers.
fn options(question: &Value) -> Result<Vec<QuestionOption>, Unread> {
    let mut options: Vec<QuestionOption> = Vec::new();
    for option in question
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let label = option
            .get("label")
            .and_then(Value::as_str)
            .filter(|label| !label.is_empty())
            .ok_or(Unread::Malformed)?;
        if options.iter().any(|earlier| earlier.id == label) {
            return Err(Unread::Malformed);
        }
        let description = option
            .get("description")
            .and_then(Value::as_str)
            .filter(|description| !description.is_empty())
            .map(str::to_owned);
        options.push(QuestionOption {
            description,
            id: label.to_owned(),
            label: label.to_owned(),
        });
    }
    Ok(options)
}

/// What the question says it asks: its one question, or how many there are.
fn message(fields: &[QuestionField]) -> String {
    match fields {
        [only] => only.label.clone(),
        fields => format!("Codex asks {} questions.", fields.len()),
    }
}

/// The answers Codex reads, by each question's id.
fn answers_object(answers: &[AnswerField<'_>]) -> Map<String, Value> {
    let mut content = Map::new();
    for answer in answers {
        let text = match answer.answered {
            Answered::One(text) => text.to_owned(),
            // A question offering several choices is not one Codex asks; its
            // choices are joined as one answer.
            Answered::Many(choices) => choices.join(", "),
        };
        content.insert(answer.id.to_owned(), json!({"answers": [text]}));
    }
    content
}

/// What Codex is told when its question has no answer from the user.
fn unanswered(reply: &Reply) -> &'static str {
    match reply {
        Reply::Declined => "The user chose not to answer.",
        Reply::Cancelled => "The user cancelled.",
        Reply::Refused => "This chat would not show the question.",
        Reply::Answered(_) => "The user's answer could not be read.",
    }
}
