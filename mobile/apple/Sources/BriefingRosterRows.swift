// ABOUTME: Prepares the Briefing roster's rows from the projection's own observations.
// ABOUTME: Keeps the daemon's order, reading and age, and states the listings it could not place.
import Foundation

/// One row of the Briefing roster: the session a person selects, and what the
/// daemon last said about it.
///
/// The row holds the projection's own ``MobileAgentObservation`` rather than a
/// copy of its fields, so the status, reading, coverage and times it draws are
/// the ones the snapshot published. Its identity is the place — the saved
/// connection, the daemon boot and the pane — and never a status, revision,
/// sequence or time, so a status change is the same row and a person's choice
/// is not replaced by a nearby one. A row names no display name, title, draft
/// or terminal cell, and preparing one activates nothing: no session is
/// focused, resized, attached to or asked for input.
struct BriefingRosterRow: Identifiable, Equatable {
    /// The place this row names, which is also all a selection keeps.
    let key: BriefingRosterKey

    /// The projection's own reading of that place.
    let observation: MobileAgentObservation

    /// How long before `nowMs` — the clock these rows were prepared against —
    /// this observation was read, or `nil` when that clock read earlier than
    /// the observation.
    ///
    /// A clock that stepped back states no age, because `0` would claim the
    /// reading was taken just now, which that clock cannot support. This is the
    /// client's own `Age::Unstated` rule, so a reading later than the question
    /// asked about it is refused rather than reordered into a fresh one. The
    /// age is measured from when the app read the snapshot, so an offline
    /// reading's age says how long ago the retained report was read and never
    /// that it still holds.
    let ageMs: UInt64?

    var id: BriefingRosterKey { key }

    /// The selection of this row's place in `view`, recorded in the connection
    /// `generation`, or `nil` when that projection names it none or more than
    /// once.
    ///
    /// The row delegates to the existing ``BriefingRosterSelection``, which
    /// revalidates the place against the projection in hand instead of
    /// replaying the reading this row was prepared with.
    func selection(in view: MobileView, generation: UUID) -> BriefingRosterSelection? {
        BriefingRosterSelection(selecting: key, in: view, generation: generation)
    }
}

/// The Briefing roster the projection in hand prepares: its rows, or the fact
/// that no reading arrived.
///
/// The two are kept apart because they are different facts: a reading that
/// listed no session answered the question, while an absent reading has not
/// answered it yet, and drawing one as the other would claim the daemon said
/// something it did not.
enum BriefingRosterRows: Equatable {
    /// No projection has been read for the connection in hand, so nothing is
    /// known about any session.
    case unread

    /// One reading's rows, in the order the daemon listed them, and what it
    /// could not place.
    ///
    /// `unidentified` counts the listings that named no session — an empty
    /// connection, boot or pane — and `ambiguous` counts the listings that
    /// named a place another listing named too. Neither kind becomes a row and
    /// neither is guessed: a list with fewer rows than its source listed says
    /// the rest could not be placed rather than reading as the whole one.
    case prepared(rows: [BriefingRosterRow], unidentified: Int, ambiguous: Int)

    /// The rows `view` publishes, with every age measured against `nowMs`, or
    /// `.unread` when no projection has been read.
    ///
    /// The rows keep the daemon's order, so two readings of one snapshot draw
    /// the same list. Every time comes from `nowMs`, so a client and a test
    /// decide each age and nothing here reads a clock of its own.
    init(_ view: MobileView?, at nowMs: UInt64) {
        guard let view, let stamp = view.rosterObservedAtMs, stamp > 0 else {
            self = .unread
            return
        }
        let observations = view.observations
        var listings: [BriefingRosterKey: Int] = [:]
        var unidentified = 0
        for observation in observations {
            guard let key = BriefingRosterKey(observation) else {
                unidentified += 1
                continue
            }
            listings[key, default: 0] += 1
        }
        var rows: [BriefingRosterRow] = []
        var ambiguous = 0
        for observation in observations {
            guard let key = BriefingRosterKey(observation) else { continue }
            // Two readings of one place name neither, so no rule here prefers
            // the first listing, the later status or the higher revision.
            guard listings[key, default: 0] == 1 else {
                ambiguous += 1
                continue
            }
            let ageMs: UInt64? = nowMs >= observation.lastSeenMs
                ? nowMs - observation.lastSeenMs : nil
            rows.append(BriefingRosterRow(key: key, observation: observation, ageMs: ageMs))
        }
        self = .prepared(rows: rows, unidentified: unidentified, ambiguous: ambiguous)
    }
}
