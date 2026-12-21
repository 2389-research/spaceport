use super::*;
use crate::{Error, overview::Error as OverviewError};
use std::sync::Arc;

#[test]
fn every_overview_variant_shows_its_display() {
    assert_verbatim(
        &[
            OverviewError::InvalidMarks,
            OverviewError::Json(serde_json::from_str::<u8>("x").unwrap_err()),
            OverviewError::ReopenRequest(Arc::new(spaceport_client::Error::CommandBoot)),
            OverviewError::ReopenResponse,
        ]
        .map(Error::Overview),
    );
}
