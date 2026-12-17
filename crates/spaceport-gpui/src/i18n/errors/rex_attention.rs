//! `rex::attention::Error`, from `error-rex-attention.ftl`.

use super::Localize;
use crate::{i18n::fl, rex::attention::Error};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Invalid => fl!("error-rex-attention-invalid"),
            Self::Json(error) => fl!("error-rex-attention-json", error = error.to_string()),
            Self::State(error) => fl!("error-rex-attention-state", error = error.to_string()),
        }
    }
}
