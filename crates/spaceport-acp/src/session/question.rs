//! Structured questions: an agent's elicitation request becomes a shared
//! question, and the first answer settles it for every client.
//!
//! The request is ACP v1 form elicitation (`elicitation/create`, as published
//! by `agent-client-protocol-schema` 1.24.0). A request this chat cannot show,
//! and one that arrives while no attached client shows questions, is refused
//! with a typed error: it is never answered with a guess, and never answered
//! with an empty submission.

use acp::v1 as wire;
use serde_json::Value;
use spaceport_chat_protocol::{
    Answer, Change, NoticeLevel, Question, QuestionField, QuestionId, QuestionKind, QuestionOption,
    QuestionValue, Rejection,
};

use super::{Asking, ConnId, Session, Update};

impl<R: FnMut(Update)> Session<R> {
    /// Offers the agent's structured question to the clients that show one.
    pub(super) fn elicitation(&mut self, request: wire::RequestId, params: Value) {
        let Ok(asked) = serde_json::from_value::<wire::CreateElicitationRequest>(params) else {
            let _ = self
                .outbox
                .respond(&request, Err(wire::Error::invalid_params()));
            return;
        };
        self.next_question += 1;
        let id = QuestionId(self.next_question);
        let question = match self.question(id, &asked) {
            Ok(question) => question,
            Err(refusal) => return self.refuse(request, refusal),
        };
        if self.answering_clients() == 0 {
            return self.refuse(request, Refusal::NoClient);
        }
        self.questions.insert(id, Asking { request });
        self.emit(Change::QuestionAsked { question });
    }

    /// The shared question `asked` describes, when this chat can show it.
    fn question(
        &self,
        id: QuestionId,
        asked: &wire::CreateElicitationRequest,
    ) -> Result<Question, Refusal> {
        let wire::ElicitationMode::Form(form) = &asked.mode else {
            return Err(Refusal::NotAForm);
        };
        let wire::ElicitationScope::Session(scope) = &form.scope else {
            return Err(Refusal::NotAForm);
        };
        if self
            .phase
            .session()
            .is_none_or(|ours| *ours.0 != *scope.session_id.0)
        {
            return Err(Refusal::NotAForm);
        }
        let required = form.requested_schema.required.clone().unwrap_or_default();
        let mut fields = Vec::new();
        for (name, property) in &form.requested_schema.properties {
            let needed = required.iter().any(|needed| needed == name);
            fields.push(field(name, property, needed));
        }
        let question = Question {
            call_id: scope.tool_call_id.as_ref().map(|call| call.0.to_string()),
            fields,
            id,
            message: asked.message.clone(),
        };
        if let Some(field) = question.unsupported() {
            return Err(Refusal::Field(field.id.clone()));
        }
        if !question.fits() {
            return Err(Refusal::TooLarge);
        }
        Ok(question)
    }

    /// Answers one question. A question that is no longer waiting was settled
    /// by another client, or withdrawn, and the answer that loses is refused.
    pub(super) fn answer_question(
        &mut self,
        conn: ConnId,
        id: QuestionId,
        answer: Answer,
    ) -> Result<(), Rejection> {
        if !self
            .subscribers
            .iter()
            .any(|subscriber| subscriber.conn == conn && subscriber.questions)
        {
            // The question was never offered to a client that cannot show it.
            return Err(Rejection::NoQuestions);
        }
        if !self.questions.contains_key(&id) {
            return Err(Rejection::UnknownQuestion);
        }
        let fits = self
            .transcript
            .question(id)
            .is_some_and(|question| question.validate(&answer).is_ok());
        if !fits {
            return Err(Rejection::InvalidAnswer);
        }
        self.settle(id, answer);
        Ok(())
    }

    /// Settles the one question with this id: the agent hears the answer, and
    /// every client drops the question. A later answer finds nothing to settle.
    pub(super) fn settle(&mut self, id: QuestionId, answer: Answer) {
        let Some(asking) = self.questions.remove(&id) else {
            return;
        };
        let response = wire::CreateElicitationResponse::new(action(&answer));
        let result = serde_json::to_value(response).map_err(|_| wire::Error::internal_error());
        if let Err(error) = self.outbox.respond(&asking.request, result) {
            self.fail(&error.to_string());
        }
        self.emit(Change::QuestionResolved { id });
    }

    /// Withdraws every question still waiting, as cancelled: its turn ended,
    /// the chat reset the conversation, or the session closed.
    pub(super) fn withdraw_questions(&mut self) {
        let mut waiting: Vec<QuestionId> = self.questions.keys().copied().collect();
        waiting.sort();
        for id in waiting {
            self.settle(id, Answer::Cancel);
        }
    }

    /// Refuses an elicitation request this chat cannot show, saying why in the
    /// transcript and to the agent. Nothing is answered on the user's behalf.
    fn refuse(&mut self, request: wire::RequestId, refusal: Refusal) {
        let error = match refusal {
            // Not a form this session owns.
            Refusal::NotAForm => wire::Error::invalid_params(),
            Refusal::NoClient | Refusal::Field(_) | Refusal::TooLarge => {
                wire::Error::method_not_found()
            }
        };
        let _ = self.outbox.respond(&request, Err(error));
        let text = refusal.message(&self.config.agent);
        let notice = self.projector.notice(NoticeLevel::Warning, text);
        self.emit(notice);
    }
}

/// Why an agent's elicitation request is not shown as a question.
enum Refusal {
    /// A field of a kind the shared model does not carry.
    Field(String),
    /// No attached client shows questions.
    NoClient,
    /// Not a form this session owns: a URL, another session's request, or a
    /// mode this program does not read.
    NotAForm,
    /// Larger than the shared model's bounds.
    TooLarge,
}

impl Refusal {
    /// What the transcript says about the request that was refused.
    fn message(&self, agent: &str) -> String {
        match self {
            Self::Field(field) => {
                format!("{agent} asked a question with a field this chat cannot show ({field}).")
            }
            Self::NoClient => format!(
                "{agent} asked a question, which this chat refused: no attached window shows questions."
            ),
            Self::NotAForm => format!("{agent} asked something this chat cannot show."),
            Self::TooLarge => {
                format!("{agent} asked a question larger than this chat keeps.")
            }
        }
    }
}

/// One field of the agent's form, as the shared model describes it.
fn field(name: &str, property: &wire::ElicitationPropertySchema, required: bool) -> QuestionField {
    let (label, kind) = match property {
        wire::ElicitationPropertySchema::String(schema) => (
            title(&schema.title, name),
            match (&schema.one_of, &schema.enum_values) {
                (Some(options), _) => QuestionKind::Select {
                    options: titled(options),
                },
                (None, Some(values)) => QuestionKind::Select {
                    options: named(values),
                },
                // A harness marks the field it shows over several lines, which
                // a form schema has no kind of its own to say.
                (None, None) if editor(&schema.meta) => QuestionKind::Editor {
                    max_length: count(schema.max_length.map(u64::from)),
                },
                (None, None) => QuestionKind::Text {
                    max_length: count(schema.max_length.map(u64::from)),
                },
            },
        ),
        wire::ElicitationPropertySchema::Array(schema) => {
            let label = title(&schema.title, name);
            let max = count(schema.max_items);
            match &schema.items {
                wire::MultiSelectItems::String(values) => (
                    label,
                    QuestionKind::MultiSelect {
                        max,
                        options: named(&values.values),
                    },
                ),
                wire::MultiSelectItems::Titled(items) => (
                    label,
                    QuestionKind::MultiSelect {
                        max,
                        options: titled(&items.options),
                    },
                ),
                _ => (label, unsupported("array")),
            }
        }
        // A kind the shared model has no field for is named, and the question
        // it belongs to is refused rather than partly shown.
        wire::ElicitationPropertySchema::Number(schema) => {
            (title(&schema.title, name), unsupported("number"))
        }
        wire::ElicitationPropertySchema::Integer(schema) => {
            (title(&schema.title, name), unsupported("integer"))
        }
        wire::ElicitationPropertySchema::Boolean(schema) => {
            (title(&schema.title, name), unsupported("boolean"))
        }
        wire::ElicitationPropertySchema::Other(other) => {
            (name.to_owned(), unsupported(&other.type_))
        }
        _ => (name.to_owned(), unsupported("unknown")),
    };
    QuestionField {
        id: name.to_owned(),
        kind,
        label,
        required,
    }
}

fn unsupported(kind: &str) -> QuestionKind {
    QuestionKind::Unsupported {
        kind: kind.to_owned(),
    }
}

/// Whether the harness that wrote this field marked it as text over several
/// lines.
fn editor(meta: &Option<wire::Meta>) -> bool {
    meta.as_ref()
        .and_then(|meta| meta.get(crate::harness::out::EDITOR))
        == Some(&Value::Bool(true))
}

/// The field's own words, or the name the agent gave it.
fn title(title: &Option<String>, name: &str) -> String {
    title.clone().unwrap_or_else(|| name.to_owned())
}

/// A schema's length or item ceiling, as the model counts it.
fn count(limit: Option<u64>) -> Option<usize> {
    limit.and_then(|limit| usize::try_from(limit).ok())
}

/// Titled choices, each with the value an answer names.
fn titled(options: &[wire::EnumOption]) -> Vec<QuestionOption> {
    options
        .iter()
        .map(|option| QuestionOption {
            description: option.description.clone(),
            id: option.value.clone(),
            label: option.title.clone(),
        })
        .collect()
}

/// Plain choices, whose value is their own label.
fn named(values: &[String]) -> Vec<QuestionOption> {
    values
        .iter()
        .map(|value| QuestionOption {
            description: None,
            id: value.clone(),
            label: value.clone(),
        })
        .collect()
}

/// The agent's answer for `answer`.
fn action(answer: &Answer) -> wire::ElicitationAction {
    match answer {
        Answer::Submit { answers } => {
            let content = answers
                .iter()
                .map(|answer| (answer.field.clone(), content(&answer.value)))
                .collect();
            wire::ElicitationAction::Accept(
                wire::ElicitationAcceptAction::new().content(Some(content)),
            )
        }
        Answer::Decline => wire::ElicitationAction::Decline,
        Answer::Cancel => wire::ElicitationAction::Cancel,
    }
}

/// One field's answer, as the agent's schema asked for it.
fn content(value: &QuestionValue) -> wire::ElicitationContentValue {
    match value {
        QuestionValue::Choice { id } => id.clone().into(),
        QuestionValue::Choices { ids } => ids.clone().into(),
        QuestionValue::Text { text } => text.clone().into(),
    }
}
