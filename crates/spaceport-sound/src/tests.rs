//! Fixtures the crate's tests share.

#![allow(clippy::unwrap_used)]

use crate::Live;
use spaceport_protocol::{
    AgentStatus, ClientShellSnapshot, SemanticNotification, SemanticNotificationKind as Kind,
    SemanticNotificationSound as Sound,
};
use std::{
    collections::VecDeque,
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

/// The ten modules the About box ships, under the kit's own file names: the
/// scores [`tracker::decode`](crate::tracker::decode) reads, which the music
/// plays two loops of and the box's own table names scene by scene.
pub(crate) fn bundled() -> [(&'static str, &'static [u8]); 10] {
    [
        (
            "01.mod",
            include_bytes!("../../../assets/about/music/01.mod"),
        ),
        (
            "02.mod",
            include_bytes!("../../../assets/about/music/02.mod"),
        ),
        (
            "03.mod",
            include_bytes!("../../../assets/about/music/03.mod"),
        ),
        (
            "04.mod",
            include_bytes!("../../../assets/about/music/04.mod"),
        ),
        (
            "05.mod",
            include_bytes!("../../../assets/about/music/05.mod"),
        ),
        (
            "06.mod",
            include_bytes!("../../../assets/about/music/06.mod"),
        ),
        (
            "07.mod",
            include_bytes!("../../../assets/about/music/07.mod"),
        ),
        (
            "08.mod",
            include_bytes!("../../../assets/about/music/08.mod"),
        ),
        (
            "09.mod",
            include_bytes!("../../../assets/about/music/09.mod"),
        ),
        (
            "10.mod",
            include_bytes!("../../../assets/about/music/10.mod"),
        ),
    ]
}

/// One endpoint's live state as a poll reads it, owned by a test so it can
/// change between polls as a reconnection or a newer snapshot would.
pub(crate) struct Endpoint {
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) connection_cancel: Arc<AtomicBool>,
    pub(crate) connected: bool,
    pub(crate) reload: bool,
    pub(crate) events: VecDeque<(Instant, SemanticNotification)>,
    pub(crate) snapshot: Option<Arc<ClientShellSnapshot>>,
}

impl Endpoint {
    /// A connected endpoint whose first agent, on the fixture's pane, has
    /// `status`, focused in the fixture's workspace and tab.
    pub(crate) fn new(status: AgentStatus) -> Self {
        let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
            "../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
        ))
        .unwrap();
        snapshot.agents.truncate(1);
        snapshot.agents[0].pane_id = "pane".into();
        snapshot.agents[0].agent_status = status;
        snapshot.focused_tab_id = Some("tab".into());
        snapshot.focused_workspace_id = Some("workspace".into());
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            connection_cancel: Arc::new(AtomicBool::new(false)),
            connected: true,
            reload: false,
            events: VecDeque::new(),
            snapshot: Some(Arc::new(snapshot)),
        }
    }

    /// What a poll reads of this endpoint, and the queues it drains.
    pub(crate) fn live(&mut self) -> Live<'_> {
        Live {
            cancel: &self.cancel,
            connection_cancel: &self.connection_cancel,
            connected: self.connected,
            reload: &mut self.reload,
            events: &mut self.events,
            snapshot: self.snapshot.as_deref(),
        }
    }
}

/// A notification from the fixture's workspace, tab, and pane.
pub(crate) fn event(kind: Kind) -> SemanticNotification {
    SemanticNotification {
        kind,
        title: "test".into(),
        body: None,
        sound: Some(Sound::Done),
        agent: Some("claude".into()),
        workspace_id: Some("workspace".into()),
        tab_id: Some("tab".into()),
        pane_id: Some("pane".into()),
        position: None,
    }
}
