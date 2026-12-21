// ABOUTME: Draws a prepared Briefing roster keyed by session, with the caller's own names.
// ABOUTME: States unread, empty and unplaced readings and hands back the row a person chose.
import SwiftUI

/// What one prepared roster row says the session asks of the person.
///
/// The words are this client's own, and the states the app has merged by
/// accident stay apart: the daemon's `done` is finished work, never idle, and a
/// retained report is stated as unreachable rather than as the status it kept.
/// Nothing here names a request, an action or a terminal.
enum BriefingRosterStatus: Equatable {
    /// The agent waits for the person. It does not say what for.
    case waiting
    /// A change is in progress.
    case working
    /// Work finished and can be reviewed. Not reviewed, and not a claim that it
    /// succeeded.
    case finished
    /// The agent's last activity, which is not a claim of success.
    case idle
    /// The daemon answered without naming a status.
    case unknown
    /// No fresh answer was read, so what the row shows is the last report
    /// retained and nothing here claims it still holds.
    case offline

    /// The status `observation` publishes.
    ///
    /// A retained report wins over the status it kept: the connection ended, so
    /// the status is what the daemon last said and not what it says now.
    init(_ observation: MobileAgentObservation) {
        guard observation.reading != .offline else {
            self = .offline
            return
        }
        self = switch observation.status {
        case "blocked": .waiting
        case "working": .working
        case "done": .finished
        case "idle": .idle
        default: .unknown
        }
    }

    /// The row's word for this status.
    ///
    /// These are the client's catch-up words, shared with the other native
    /// rosters, so one observation reads the same on each client.
    var title: String {
        switch self {
        case .waiting: "Waiting for you"
        case .working: "Working"
        case .finished: "Finished for review"
        case .idle: "Idle"
        case .unknown: "Status unknown"
        case .offline: "Not reachable"
        }
    }

    /// The app's own activity dot for this status, or `nil` when its three
    /// activities have no word for it.
    ///
    /// Finished work carries the daemon's `done`, which the app's rows have
    /// always drawn with the idle dot; the word beside it is what keeps
    /// finished work apart from idle.
    var activity: PaneActivity? {
        switch self {
        case .waiting: .blocked
        case .working: .working
        case .finished, .idle: .idle
        case .unknown, .offline: nil
        }
    }
}

/// The app's own activity dot for a Briefing status, or the dashed circle its
/// rows use while a session's status is unknown.
struct BriefingStatusDot: View {
    let status: BriefingRosterStatus

    var body: some View {
        if let activity = status.activity {
            activity.dot
        } else {
            Circle().strokeBorder(style: StrokeStyle(lineWidth: 1.5, dash: [2, 2]))
                .foregroundStyle(.secondary).frame(width: 9, height: 9).accessibilityHidden(true)
        }
    }
}

/// One drawn row: the session it is, and the words it shows and announces.
///
/// `id` is the row's place — the saved connection, daemon boot and pane — and
/// this view never shows, announces or logs it. A name the caller has none for
/// is stated as an unnamed agent rather than falling back to an id.
struct BriefingRosterItem: Identifiable, Equatable {
    let id: BriefingRosterKey
    let name: String
    let status: BriefingRosterStatus
    /// The app's compact age for this report, or `nil` when the clock that
    /// ordered these rows read earlier than the report.
    let age: String?

    /// What a screen reader hears: the agent, what it asks of the person, and
    /// when it was last seen.
    var spoken: String {
        let seen = age.map { "last seen \($0) ago" } ?? "last seen at an unknown time"
        return "\(name), \(status.title), \(seen)"
    }

    /// What a screen reader hears when this row carries the local review
    /// marker: the row's own words, then whether it has been reviewed.
    func spoken(reviewed: Bool) -> String {
        reviewed ? "\(spoken), \(BriefingRosterView.reviewedText)" : spoken
    }
}

/// The Briefing roster: the sessions one reading named, in the daemon's order.
///
/// The rows are the prepared state (``BriefingRosterRows``), so drawing this
/// reads no connection, no clock, no store and no terminal: nothing is focused,
/// resized, attached to or sent input, and drawing it marks nothing reviewed.
/// The displayed terminal and its input target stay the separate gates they
/// already are, and the local review marker is only drawn from the caller's own
/// `reviewed` answer — a deliberate action elsewhere is what changes it.
///
/// Each row is keyed by the session it names and hands that key to `select`, so
/// a reading that reorders its sessions draws the same session as the same row,
/// and a tap names the session of the row it was on rather than whichever
/// session now holds that place. Nothing here opens what was chosen: what a
/// selection becomes is the caller's decision. The Briefing roster screen
/// (#753) draws this list and selects a row by its key; #759 opens that row's
/// detail and hosts the review action.
struct BriefingRosterView: View {
    /// The reading to draw, or the fact that none arrived.
    let rows: BriefingRosterRows
    /// The caller's own name for a session, from facts this view does not hold:
    /// a title, a display name, or a fallback the caller words.
    let name: (BriefingRosterKey) -> String
    /// Receives the session of the row a person tapped.
    let select: (BriefingRosterKey) -> Void
    /// The row the caller draws as the person's choice, or `nil` when nothing
    /// is chosen. Only the row with this key is marked; a reading that moved
    /// the session draws it marked at its new place.
    var selected: BriefingRosterKey? = nil
    /// Whether the row with this key carries the caller's local review marker.
    /// The answer is the caller's own; drawing it marks nothing.
    var reviewed: (BriefingRosterKey) -> Bool = { _ in false }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            switch rows {
            case .unread:
                Self.statement(Self.unreadText)
            case let .prepared(prepared, unidentified, ambiguous):
                if prepared.isEmpty {
                    // An empty reading is stated only when nothing it listed was
                    // left unattributed: a reading that counted a listing it
                    // could not place did not say that no agent is running.
                    if unidentified == 0 && ambiguous == 0 {
                        Self.statement(Self.emptyText)
                    }
                } else {
                    VStack(spacing: 0) {
                        ForEach(Self.items(in: prepared, name: name)) { item in
                            let isSelected = selected == item.id
                            let isReviewed = reviewed(item.id)
                            Button { select(item.id) } label: {
                                row(item, selected: isSelected, reviewed: isReviewed)
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel(Text(verbatim: item.spoken(reviewed: isReviewed)))
                            .accessibilityAddTraits(isSelected ? .isSelected : [])
                            .accessibilityIdentifier("briefing.roster.row.\(item.id.paneId)")
                        }
                    }
                    // The rows are the scroll targets, so the roster's own
                    // `scrollPosition` names one session's stable key rather than
                    // a row number.
                    .scrollTargetLayout()
                }
                if unidentified > 0 { Self.statement(Self.unidentifiedText(unidentified)) }
                if ambiguous > 0 { Self.statement(Self.ambiguousText(ambiguous)) }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// The drawn rows of one prepared reading, in the daemon's order.
    static func items(in rows: [BriefingRosterRow],
                      name: (BriefingRosterKey) -> String) -> [BriefingRosterItem] {
        rows.map { item(for: $0, name: name) }
    }

    /// The facts one prepared row is drawn and announced with, so a screen that
    /// reads a single row states exactly what this roster states for it.
    static func item(for row: BriefingRosterRow,
                     name: (BriefingRosterKey) -> String) -> BriefingRosterItem {
        let named = name(row.key)
        return BriefingRosterItem(id: row.key,
                                  name: named.isEmpty ? Self.unnamedText : named,
                                  status: BriefingRosterStatus(row.observation),
                                  age: ageText(row.ageMs))
    }

    /// The app's compact age for a report — the same words its agent rows use —
    /// or `nil` when the clock that asked read earlier than the report.
    static func ageText(_ ageMs: UInt64?) -> String? {
        ageMs.map { HomeAgent.idleLabel(elapsedMs: $0, observedOnset: true) }
    }

    /// A connection that has published no reading yet. That claims nothing
    /// about any session, which is not the same as a session that listed none.
    static let unreadText = "Reading the agents in this session…"

    /// The reading listed no agent at all.
    static let emptyText = "No agents are running in this session."

    /// An agent the caller has no name for. Never the pane id the row is keyed by.
    static let unnamedText = "Unnamed agent"

    /// The local review marker a reviewed row shows and announces.
    static let reviewedText = "Reviewed"

    /// Listings the reading could not make a row of, stated rather than hidden.
    static func unidentifiedText(_ count: Int) -> String {
        count == 1
            ? "One agent named no pane, so it has no row."
            : "\(count) agents named no pane, so they have no rows."
    }

    /// A session the reading listed twice. Neither listing is chosen for it.
    static func ambiguousText(_ count: Int) -> String {
        count == 1
            ? "One agent is listed twice, so it has no row."
            : "\(count) agents are listed twice, so they have no rows."
    }

    private func row(_ item: BriefingRosterItem, selected: Bool, reviewed: Bool) -> some View {
        HStack(spacing: 10) {
            BriefingStatusDot(status: item.status)
            VStack(alignment: .leading, spacing: 3) {
                Text(verbatim: item.name).font(.headline)
                HStack(spacing: 4) {
                    Text(verbatim: item.status.title).font(.footnote).foregroundStyle(.secondary)
                    if reviewed {
                        Label(Self.reviewedText, systemImage: "checkmark.circle.fill")
                            .font(.caption).foregroundStyle(.secondary)
                    }
                }
            }
            Spacer(minLength: 4)
            if let age = item.age {
                Text(verbatim: age).font(.subheadline.monospacedDigit()).foregroundStyle(.secondary)
            }
            Image(systemName: "chevron.right").font(.caption.weight(.semibold)).foregroundStyle(.tertiary)
        }
        .padding(.vertical, 6).padding(.horizontal, 8)
        .background(selected ? Color(uiColor: .systemFill) : Color.clear, in: RoundedRectangle(cornerRadius: 10))
        .contentShape(Rectangle())
    }

    /// A sentence the roster states in place of, or beside, its rows.
    private static func statement(_ text: String) -> some View {
        Text(verbatim: text).font(.subheadline).foregroundStyle(.secondary).padding(.vertical, 3)
    }
}
