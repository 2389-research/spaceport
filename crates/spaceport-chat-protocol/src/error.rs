use std::io;

use crate::{Cursor, EntryId, PermissionId, QuestionId};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{} activities already run", crate::MAX_ACTIVITIES)]
    ActivityLimit,
    #[error("an activity's text exceeds {} bytes", crate::MAX_ACTIVITY_TEXT)]
    ActivityText,
    #[error("permission request {0:?} is already pending")]
    DuplicatePermission(PermissionId),
    #[error("question {0:?} is already pending")]
    DuplicateQuestion(QuestionId),
    #[error("chat frame is empty")]
    EmptyFrame,
    #[error("pushed entry {id:?} does not follow the last entry {last:?}")]
    EntryOrder { id: EntryId, last: EntryId },
    #[error("chat frame of {len} bytes exceeds the limit")]
    FrameLimit { len: usize },
    #[error("not a chat endpoint id")]
    InvalidEndpoint,
    #[error("chat I/O failed")]
    Io(#[from] io::Error),
    #[error("chat message is not valid JSON for this protocol")]
    Json(#[from] serde_json::Error),
    #[error("the session has no modes")]
    NoModes,
    #[error("entry {0:?} has no text to append to")]
    NotText(EntryId),
    #[error("question answers in entry {0:?} exceed their count or text limit")]
    QuestionAnswersLimit(EntryId),
    #[error(
        "{} questions are already waiting for an answer",
        crate::MAX_PENDING_QUESTIONS
    )]
    QuestionLimit,
    #[error("question {0:?} exceeds its field or text limit")]
    QuestionSize(QuestionId),
    #[error("chat change {got:?} does not follow {after:?}")]
    StreamGap { after: Option<Cursor>, got: Cursor },
    #[error("no entry {0:?}")]
    UnknownEntry(EntryId),
    #[error("no pending permission request {0:?}")]
    UnknownPermission(PermissionId),
    #[error("no pending question {0:?}")]
    UnknownQuestion(QuestionId),
}
