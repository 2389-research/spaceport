// ABOUTME: Guards the one-row Briefing review marker write against a stale saved row.
// ABOUTME: Refuses a tap that would write nothing silently and leaves other markers unchanged.
import Foundation

extension ProfileStore {
    /// Marks one Briefing row reviewed through the existing local marker path,
    /// or throws why nothing was recorded.
    ///
    /// The live projection reading and the saved agent row must both still be
    /// current finished work in the same daemon state: a tap whose live status
    /// moved off `done`, a retained report, a saved row that moved off `done`
    /// or a changed state-change sequence fails closed with
    /// `ProfileError.missingAgent` rather than recording nothing silently. The
    /// written marker is read back so a mark that did not record is refused
    /// too. Only that one row's marker changes; no terminal is written.
    func markBriefingReviewed(_ key: BriefingRosterKey, on profile: HostProfile,
                              live: MobileAgentObservation?) throws {
        guard let live, live.status == "done", live.reading == .reported else {
            throw ProfileError.missingAgent
        }
        let saved = try catalog()
        guard let row = saved.observedAgents.first(where: {
            $0.profile.id == profile.id && $0.agent.bootId == key.bootId &&
            $0.agent.paneId == key.paneId
        }), row.agent.status == "done",
              row.agent.stateChangeSeq == live.stateChangeSeq else {
            throw ProfileError.missingAgent
        }
        try mark(.settle(true), row: row)
        let updated = try catalog()
        guard updated.observedAgents.contains(where: {
            $0.profile.id == profile.id && $0.agent.bootId == key.bootId &&
            $0.agent.paneId == key.paneId && $0.agent.marks?.settled == true
        }) else {
            throw ProfileError.missingAgent
        }
    }
}
