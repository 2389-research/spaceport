// ABOUTME: Selects the agent session a Briefing roster row shows, by its opaque place.
// ABOUTME: Refuses a key the current projection lists twice, not at all, or one connection ago.
import Foundation

/// The opaque identity of one agent session among the readings a projection
/// publishes.
///
/// The three parts name a place, not a moment: the connection key the client
/// made from a saved account, host, port, session and pinned host key; the
/// daemon boot; and the pane inside that boot. A pane id is reused by another
/// boot, another connection and another agent started in the same pane, so all
/// three parts are kept. None of them is displayed, logged or decoded; a roster
/// joins the key with its own saved profile for a label. A reading's status,
/// state-change sequence, revision and times are facts the daemon reported, so
/// a status change never names a different key.
struct BriefingRosterKey: Hashable {
    let host: String
    let bootId: String
    let paneId: String

    /// The key for one published reading, or `nil` when it names no session:
    /// an empty host, boot or pane identifies nothing, and a missing id is
    /// never guessed.
    init?(_ observation: MobileAgentObservation) {
        guard !observation.host.isEmpty, !observation.bootId.isEmpty, !observation.paneId.isEmpty else {
            return nil
        }
        self.host = observation.host
        self.bootId = observation.bootId
        self.paneId = observation.paneId
    }
}

/// A person's choice in the Briefing roster: one place, and the connection
/// generation that offered it.
///
/// The selection keeps no reading of its own, so every answer is derived from
/// the projection in hand. A status that changed, an ended connection or a
/// restarted daemon is read from what the current projection publishes rather
/// than replayed from what was on screen when the row was tapped. A place the
/// current projection lists zero times, or more than once, is refused instead
/// of being replaced by a nearby reading. Selecting, resolving and reading it
/// all stay read-only: nothing here focuses, resizes, attaches to or captures
/// a terminal, and the displayed terminal and its input target remain the
/// separate gates they already are.
struct BriefingRosterSelection: Hashable {
    /// The agent session this selection names.
    let key: BriefingRosterKey
    private let generation: UUID

    /// The selection for `key` in the projection in hand, or `nil` when that
    /// projection does not publish exactly one reading of it.
    ///
    /// A key whose earlier reading the current projection has dropped, or now
    /// lists twice, cannot become a selection.
    init?(selecting key: BriefingRosterKey, in view: MobileView, generation: UUID) {
        guard Self.reading(for: key, in: view.observations) != nil else { return nil }
        self.key = key
        self.generation = generation
    }

    /// The reading this selection names in `view` for the connection generation
    /// `generation`, or `nil` when there is none to use.
    ///
    /// A projection read in another connection generation is not the one this
    /// choice was made in, so it is refused even when it names the same place
    /// again. The reading comes back as the daemon reported it: `done` and
    /// `idle` stay different statuses, and a retained interval stays different
    /// from a stated gap.
    func resolve(in view: MobileView?, generation: UUID) -> MobileAgentObservation? {
        guard isIn(generation: generation), let view else { return nil }
        return Self.reading(for: key, in: view.observations)
    }

    /// Whether this choice was made in `generation` — the connection whose
    /// projection the caller holds now.
    ///
    /// A choice made one connection ago is not a choice about this one, even
    /// when the same place is listed again, so a caller that names the
    /// connection it is reading refuses before it uses the place.
    func isIn(generation: UUID) -> Bool { generation == self.generation }

    /// The one reading of `key` among `observations`, or `nil` when they list
    /// it none or more than once.
    ///
    /// Two readings of one session name neither: no rule prefers the first
    /// listing, the later status or the higher revision, so the caller shows
    /// nothing instead.
    private static func reading(for key: BriefingRosterKey,
                                in observations: [MobileAgentObservation]) -> MobileAgentObservation? {
        var found: MobileAgentObservation?
        for observation in observations {
            guard BriefingRosterKey(observation) == key else { continue }
            guard found == nil else { return nil }
            found = observation
        }
        return found
    }
}
