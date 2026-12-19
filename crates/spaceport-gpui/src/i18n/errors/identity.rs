// ABOUTME: Localizes the session identity record refusals.
// ABOUTME: Names the scheme, the slot, the taken slot and the duplicate owner.
//! Session identity restore refusals: `error-identity.ftl`. The record the
//! allocator cannot honour as written is the only thing that fails here, so
//! each variant says which part of the saved map was wrong.

use super::Localize;
use crate::{i18n::fl, identity::error::Error};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            // keep-sorted start
            Self::Duplicate { id, scope } => fl!(
                "error-identity-duplicate",
                id = id.as_str(),
                scope = scope.as_str()
            ),
            Self::Scheme { found, wanted } => fl!(
                "error-identity-scheme",
                found = i64::from(*found),
                wanted = i64::from(*wanted)
            ),
            Self::Slot { slot, slots } => fl!(
                "error-identity-slot",
                slot = i64::from(*slot),
                slots = i64::from(*slots)
            ),
            Self::Taken { slot } => fl!("error-identity-taken", slot = i64::from(*slot)),
            // keep-sorted end
        }
    }
}
