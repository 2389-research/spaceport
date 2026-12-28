// ABOUTME: Defines the shared structured question model and validates its answers.
// ABOUTME: Keeps a question's fields, choices, and free text inside one frame.
//! A structured question an agent asks, kept apart from tool permission.
//!
//! The model follows ACP v1 form elicitation (`elicitation/create`, as
//! published by `agent-client-protocol-schema` 1.24.0) narrowed to what this
//! program shows: one or more fields, each of a kind the model carries and
//! each required or not, answered by a submission, a decline, or a cancel. A
//! field of any other kind becomes [`QuestionKind::Unsupported`], and a
//! question holding one is refused rather than answered with a guess.

use serde::{Deserialize, Serialize};

/// The most fields one question asks.
pub const MAX_QUESTION_FIELDS: usize = 16;
/// The most choices one field offers.
pub const MAX_QUESTION_OPTIONS: usize = 32;
/// The most text, in bytes, one question carries: the tool call it is about,
/// its message, each field's id and label, its choices' ids and descriptions,
/// and the name of a kind this program does not show.
pub const MAX_QUESTION_SIZE: usize = 16 * 1024;
/// The most free text, in bytes, one field's answer carries.
pub const MAX_ANSWER_SIZE: usize = 4 * 1024;
/// The most questions a transcript holds waiting for an answer.
pub const MAX_PENDING_QUESTIONS: usize = 8;

/// A question's identity, assigned by the program in increasing order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QuestionId(pub u64);

/// A question the agent asked and no client has answered yet.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Question {
    /// The tool call it is about, when the agent named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_id: Option<String>,
    pub fields: Vec<QuestionField>,
    pub id: QuestionId,
    /// What the agent asks for, in its own words.
    pub message: String,
}

impl Question {
    /// Whether this question is within the bounds a transcript keeps: its field
    /// count, the choices each field offers, and its text.
    pub fn fits(&self) -> bool {
        self.fields.len() <= MAX_QUESTION_FIELDS
            && self
                .fields
                .iter()
                .all(|field| field.choices().len() <= MAX_QUESTION_OPTIONS)
            && self.size() <= MAX_QUESTION_SIZE
    }

    /// The first field of a kind this program cannot show, when the question
    /// has one; a question holding it is refused, never partly answered.
    pub fn unsupported(&self) -> Option<&QuestionField> {
        self.fields
            .iter()
            .find(|field| matches!(field.kind, QuestionKind::Unsupported { .. }))
    }

    /// The field with this id, when the question asks one.
    pub fn field(&self, id: &str) -> Option<&QuestionField> {
        self.fields.iter().find(|field| field.id == id)
    }

    /// Whether `answer` answers this question, or why it does not.
    ///
    /// A required field answered with nothing — a multi-select answered with an
    /// empty list — counts as unanswered; an optional one may be submitted
    /// empty. A question holding a field of a kind this program cannot show
    /// refuses every submission, whether or not the answer carries that field.
    pub fn validate(&self, answer: &Answer) -> Result<(), AnswerError> {
        let Answer::Submit { answers } = answer else {
            // Declining and cancelling carry nothing to check.
            return Ok(());
        };
        if answers.len() > MAX_QUESTION_FIELDS {
            return Err(AnswerError::TooManyFields);
        }
        for (at, answer) in answers.iter().enumerate() {
            if answers[..at]
                .iter()
                .any(|earlier| earlier.field == answer.field)
            {
                return Err(AnswerError::DuplicateField {
                    field: answer.field.clone(),
                });
            }
            self.answered(answer)?;
        }
        self.fields
            .iter()
            .filter(|field| field.required)
            .find(|field| {
                !answers
                    .iter()
                    .any(|answer| answer.field == field.id && answer.value.is_answered())
            })
            .map_or(Ok(()), |field| {
                Err(AnswerError::MissingField {
                    field: field.id.clone(),
                })
            })?;
        // A field of a kind this program cannot show refuses the submission
        // even when the answer leaves it out: an optional field is still not
        // one this program can show or carry out.
        self.unsupported().map_or(Ok(()), |field| {
            Err(AnswerError::Unsupported {
                field: field.id.clone(),
            })
        })
    }

    /// Checks one field's answer against the kind of field the question asks.
    fn answered(&self, answer: &FieldAnswer) -> Result<(), AnswerError> {
        let field = self
            .field(&answer.field)
            .ok_or_else(|| AnswerError::UnknownField {
                field: answer.field.clone(),
            })?;
        field.accepts(&answer.value)
    }

    /// The bytes of text this question carries, each piece counted once.
    fn size(&self) -> usize {
        self.call_id.as_ref().map_or(0, String::len)
            + self.message.len()
            + self.fields.iter().map(QuestionField::size).sum::<usize>()
    }
}

/// One part of a question: a choice, several choices, or free text.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QuestionField {
    /// The name the answer names it by, as the agent wrote it.
    pub id: String,
    pub kind: QuestionKind,
    /// What the field asks, in the agent's own words.
    pub label: String,
    /// Whether an answer must carry this field.
    #[serde(default)]
    pub required: bool,
}

impl QuestionField {
    /// The choices this field offers; empty for free text.
    pub fn choices(&self) -> &[QuestionOption] {
        match &self.kind {
            QuestionKind::Select { options } | QuestionKind::MultiSelect { options, .. } => options,
            QuestionKind::Text { .. }
            | QuestionKind::Editor { .. }
            | QuestionKind::Unsupported { .. } => &[],
        }
    }

    /// The bytes of text this field carries: its id, its label, its choices,
    /// and the name of a kind this program does not show.
    fn size(&self) -> usize {
        self.id.len()
            + self.label.len()
            + self
                .choices()
                .iter()
                .map(QuestionOption::size)
                .sum::<usize>()
            + match &self.kind {
                QuestionKind::Unsupported { kind } => kind.len(),
                _ => 0,
            }
    }

    /// Whether this field accepts `value`, or why it does not: its offered
    /// choices, its multi-select limit, its text byte limit, and a kind this
    /// program cannot show are all checked here.
    pub fn accepts(&self, value: &QuestionValue) -> Result<(), AnswerError> {
        let wrong = || AnswerError::WrongKind {
            field: self.id.clone(),
        };
        match (&self.kind, value) {
            (QuestionKind::Select { options }, QuestionValue::Choice { id }) => {
                offered_at(self, options, id)?;
                Ok(())
            }
            (QuestionKind::MultiSelect { options, max }, QuestionValue::Choices { ids }) => {
                // One mark per choice the field offers, so a repeated id is
                // caught as the answer gives it and the work stays linear in
                // the answer, however long that is.
                let mut chosen = vec![false; options.len()];
                for id in ids {
                    let at = offered_at(self, options, id)?;
                    if std::mem::replace(&mut chosen[at], true) {
                        return Err(AnswerError::DuplicateOption {
                            field: self.id.clone(),
                            option: id.clone(),
                        });
                    }
                }
                match max {
                    Some(max) if ids.len() > *max => Err(AnswerError::TooManyChoices {
                        field: self.id.clone(),
                        max: *max,
                    }),
                    _ => Ok(()),
                }
            }
            (
                QuestionKind::Text { max_length } | QuestionKind::Editor { max_length },
                QuestionValue::Text { text },
            ) => {
                let limit = max_length.unwrap_or(MAX_ANSWER_SIZE).min(MAX_ANSWER_SIZE);
                if text.len() > limit {
                    return Err(AnswerError::TextTooLong {
                        field: self.id.clone(),
                        max: limit,
                    });
                }
                Ok(())
            }
            (QuestionKind::Unsupported { .. }, _) => Err(AnswerError::Unsupported {
                field: self.id.clone(),
            }),
            _ => Err(wrong()),
        }
    }
}

/// The place `id` takes among `options`, or why it names none of them.
fn offered_at(
    field: &QuestionField,
    options: &[QuestionOption],
    id: &str,
) -> Result<usize, AnswerError> {
    options
        .iter()
        .position(|option| option.id == id)
        .ok_or_else(|| AnswerError::UnknownOption {
            field: field.id.clone(),
            option: id.to_owned(),
        })
}

/// What a field asks for, in the shapes this program shows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum QuestionKind {
    /// One of `options`.
    Select { options: Vec<QuestionOption> },
    /// Several of `options`, at most `max` when the agent sets one.
    MultiSelect {
        options: Vec<QuestionOption>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<usize>,
    },
    /// Free text on one line.
    Text {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_length: Option<usize>,
    },
    /// Free text over several lines.
    Editor {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_length: Option<usize>,
    },
    /// A field of a kind this program does not show, named as the agent
    /// named it. A question holding one is refused, never partly answered.
    Unsupported { kind: String },
}

/// One choice of a field, by the id an answer names and the label it shows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QuestionOption {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub id: String,
    pub label: String,
}

impl QuestionOption {
    fn size(&self) -> usize {
        self.id.len() + self.label.len() + self.description.as_ref().map_or(0, String::len)
    }
}

/// A client's answer to one question.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "answer")]
pub enum Answer {
    /// The user filled the question in.
    Submit { answers: Vec<FieldAnswer> },
    /// The user declined to answer.
    Decline,
    /// The user dismissed the question.
    Cancel,
}

/// One field's answer.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FieldAnswer {
    /// The id of the field it answers.
    pub field: String,
    pub value: QuestionValue,
}

/// What one field was answered with.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "value")]
pub enum QuestionValue {
    /// One choice's id.
    Choice {
        id: String,
    },
    /// Several choices' ids.
    Choices {
        ids: Vec<String>,
    },
    Text {
        text: String,
    },
}

impl QuestionValue {
    /// Whether this value answers with something: a choice, choices, or text.
    /// An empty list of choices chooses nothing, so it answers no field.
    fn is_answered(&self) -> bool {
        !matches!(self, Self::Choices { ids } if ids.is_empty())
    }
}

/// Why an answer does not fit the question it answers.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum AnswerError {
    #[error("the answer repeats field {field:?}")]
    DuplicateField { field: String },
    #[error("the answer names choice {option:?} of field {field:?} twice")]
    DuplicateOption { field: String, option: String },
    #[error("field {field:?} has no answer")]
    MissingField { field: String },
    #[error("field {field:?} takes at most {max} choices")]
    TooManyChoices { field: String, max: usize },
    #[error("the answer carries more than {} fields", MAX_QUESTION_FIELDS)]
    TooManyFields,
    #[error("field {field:?} takes at most {max} bytes")]
    TextTooLong { field: String, max: usize },
    #[error("field {field:?} is not one of the question's fields")]
    UnknownField { field: String },
    #[error("choice {option:?} is not one of field {field:?}'s choices")]
    UnknownOption { field: String, option: String },
    #[error("field {field:?} is of a kind this program cannot show")]
    Unsupported { field: String },
    #[error("field {field:?} does not take that kind of answer")]
    WrongKind { field: String },
}
