use spaceport_chat_protocol::AnswerError;

/// Why a request takes no answer from this caller. Each variant is one whole
/// refusal: none of them accepts part of an answer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    /// The answer does not match the fields the request asks; the question's
    /// own validation is kept as the source.
    #[error("the answer does not match the requested fields")]
    Answer(#[from] AnswerError),
    /// The request is dead at its deadline, so no answer of any kind goes out.
    #[error("the request expired at {expires_at_ms} ms")]
    Expired { expires_at_ms: u64 },
    /// The caller reads in another connection generation: `read` is the
    /// generation the request was held in, `now` the one asking.
    #[error("the request was read in connection generation {read}, not {now}")]
    Generation { read: u64, now: u64 },
    /// The request holds a field of a kind this program cannot show, so no
    /// part of the form may be submitted.
    #[error("this window cannot show the requested field {field}")]
    Unsupported { field: String },
    // keep-sorted end
}
