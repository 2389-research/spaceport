//! A harness that shares its provider's request budget leaves pictures out
//! of a prompt to stay inside it. The translator reports [`METHOD`] with
//! where those pictures came in the request the session sent, so the
//! transcript can say which of them the agent was never given.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Out;
use crate::rpc::Inbound;

/// The translator's notification: the agent left pictures out of the request
/// it was given.
pub(crate) const METHOD: &str = "herdr/pictures_omitted";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Omitted {
    /// The session the request was made in.
    pub session_id: String,
    /// Where in the request's pictures, oldest first, the ones it left out
    /// came.
    pub pictures: Vec<usize>,
}

/// Tells the session that the agent of `session` left out the pictures at
/// `pictures`, where they came in the request's pictures.
pub(crate) fn omitted(session: &str, pictures: &[usize]) -> Out {
    let params = Omitted {
        session_id: session.to_owned(),
        pictures: pictures.to_vec(),
    };
    Out::Session(Inbound::Notification {
        method: METHOD.to_owned(),
        params: serde_json::to_value(params).unwrap_or(Value::Null),
    })
}
