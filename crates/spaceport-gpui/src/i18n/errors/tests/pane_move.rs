use super::*;
use crate::{
    Error,
    pane_move::{Error as PaneMoveError, Unchanged},
};

#[test]
fn every_pane_move_variant_shows_its_display() {
    assert_verbatim(
        &[
            PaneMoveError::UnsupportedHost,
            PaneMoveError::DevelopmentSession,
            PaneMoveError::InvalidId("--help".into()),
            PaneMoveError::Unchanged(Unchanged::SameTab),
            PaneMoveError::Refused {
                code: "pane_not_found".into(),
                message: "pane not found".into(),
            },
            PaneMoveError::MissingCli(spaceport_client::Error::ResponseType),
            PaneMoveError::Script(spaceport_client::Error::ResponseType),
            PaneMoveError::Decode(serde_json::from_str::<u8>("x").unwrap_err()),
            PaneMoveError::PartialTabMove {
                pane_id: "p_2".into(),
                created_tab_id: "t_9".into(),
                source: Box::new(PaneMoveError::UnsupportedHost),
            },
            PaneMoveError::Rename {
                tab_id: "t_9".into(),
                source: Box::new(PaneMoveError::Unchanged(Unchanged::ZoomedTab)),
            },
        ]
        .map(Error::PaneMove),
    );
}

#[test]
fn every_unchanged_reason_shows_its_display() {
    assert_verbatim(
        &[Unchanged::SameTab, Unchanged::ZoomedTab, Unchanged::Other]
            .map(PaneMoveError::Unchanged)
            .map(Error::PaneMove),
    );
}
