// ABOUTME: Reads one chosen Briefing row's own facts: its name, reading, age and absent history.
// ABOUTME: Offers Terminal only for a route that verifies exactly the drawn row.
import SwiftUI

/// What a Briefing detail offers for the row it draws: the verified route to
/// that row's Terminal, or the reason there is none to offer.
///
/// The two are kept apart because they answer different questions about the
/// same row — a report still has a detail to read after its connection ended, so
/// the reason is stated beside the report it refuses to open, never in place of
/// it. Neither offers a substitute pane.
enum BriefingDetailTerminal<Anchor> {
    /// The exact destination this row's Terminal opens, and the caller's own
    /// anchor for the way back.
    case open(BriefingRoute<Anchor>)

    /// This row has no Terminal to open in the projection in hand, for the
    /// reason given.
    case unavailable(BriefingRouteRefusal)
}

/// What the detail draws for its row's local review marker.
///
/// The marker belongs to the caller's own local review path, not to the
/// projection: the detail draws the action or the existing marker, and changing
/// it is the person's deliberate step through the caller's callback. A row with
/// no local marker to change states nothing here.
enum BriefingReviewOffer: Equatable {
    /// No review marker applies to this row now: no row is chosen, the row is
    /// not current finished work, or the projection no longer verifies it.
    case none

    /// The row is current finished work and its local marker is not set; the
    /// detail offers one action that marks this exact row.
    case mark(BriefingRosterKey)

    /// The row already carries the local review marker.
    case marked(BriefingRosterKey)
}

/// The Briefing detail of the one row a visit chose: what the daemon last said
/// about that session, and the way to its terminal when a verified route names
/// it.
///
/// The detail states only facts the projection published — the caller's own name
/// for the session, the daemon's status, whether that is a current reading or the
/// last report retained, how long before the asking clock it was read, and that no
/// change history is held. It draws no summary, suggestion, question, draft or
/// excerpt, because none of them is a fact this client holds, and an absent
/// history is stated rather than left to read as an interval in which nothing
/// changed. It invents no place to return to: ``BriefingVisit`` carries the
/// caller's own anchor.
///
/// Drawing this reads no connection, clock, store or terminal. Nothing is
/// focused, resized, attached to, captured or sent input, and drawing marks no
/// row reviewed: the local review marker is only drawn from the caller's own
/// answer, and the one action that asks to change it is the person's deliberate
/// step through `markReviewed`. The Terminal is a separate target, drawn only
/// while `route` — the outcome the caller asked for this row in the same
/// connection generation — verifies exactly the row beside it; opening it is
/// the caller's own deliberate step through the navigation the rest of the app
/// already uses, and Command-Return triggers the same action.
/// ``BriefingRosterScreen`` presents this detail for the row its visit chose.
struct BriefingDetailView<Anchor>: View {
    /// The prepared row the visit selected, as
    /// ``BriefingVisit/detail(in:generation:at:)`` answers for it.
    let detail: BriefingRosterRow

    /// The caller's own name for a session, exactly as the roster is given it.
    let name: (BriefingRosterKey) -> String

    /// The route the visit answers for this row in the connection in hand, or
    /// the reason it refuses one.
    let route: BriefingRouteOutcome<Anchor>

    /// Receives the verified route when the person deliberately opens this row's
    /// Terminal.
    let openTerminal: (BriefingRoute<Anchor>) -> Void

    /// The caller's own label for the session's location, so the Terminal
    /// shortcut names its host when names collide.
    var location: String = ""

    /// What the local review marker permits for this row, from the caller's
    /// own marker path.
    var review: BriefingReviewOffer = .none

    /// Receives the person's deliberate step to mark this row reviewed.
    var markReviewed: () -> Void = {}

    var body: some View {
        let item = BriefingRosterView.item(for: detail, name: name)
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 10) {
                BriefingStatusDot(status: item.status)
                VStack(alignment: .leading, spacing: 3) {
                    Text(verbatim: item.name).font(.headline)
                    Text(verbatim: item.status.title).font(.footnote).foregroundStyle(.secondary)
                }
                Spacer(minLength: 4)
                if let age = item.age {
                    Text(verbatim: age).font(.subheadline.monospacedDigit()).foregroundStyle(.secondary)
                }
            }
            ForEach(Self.statements(item.status), id: \.self) { statement in
                Text(verbatim: statement)
                    .font(.subheadline).foregroundStyle(.secondary)
            }
            switch review {
            case .none:
                EmptyView()
            case .mark:
                Button { markReviewed() } label: {
                    Label(Self.markReviewedText, systemImage: "checkmark.circle")
                        .frame(minHeight: 44)
                }
                .accessibilityLabel(Text(verbatim: Self.reviewSpeech(item)))
                .accessibilityIdentifier("briefing.detail.markReviewed")
            case .marked:
                Label(Self.reviewedText, systemImage: "checkmark.circle.fill")
                    .font(.subheadline).foregroundStyle(.secondary)
                    .accessibilityLabel(Text(verbatim: Self.reviewedSpeech(item)))
                    .accessibilityIdentifier("briefing.detail.reviewed")
            }
            if let terminal = Self.terminal(route, for: item) {
                switch terminal {
                case .open:
                    Button { activate(terminal) } label: {
                        HStack(spacing: 8) {
                            Label("Terminal", systemImage: "terminal")
                            BriefingTerminalKeyCap()
                        }
                        .frame(minHeight: 44)
                    }
                    .keyboardShortcut(BriefingTerminalShortcut.key,
                                      modifiers: BriefingTerminalShortcut.modifiers)
                    .accessibilityLabel(Text(verbatim: Self.terminalSpeech(item, location: location)))
                    .accessibilityHint(Text(verbatim: BriefingTerminalShortcut.hint))
                    .accessibilityIdentifier("briefing.detail.terminal")
                case let .unavailable(reason):
                    Text(verbatim: Self.unavailableText(reason))
                        .font(.subheadline).foregroundStyle(.secondary)
                        .accessibilityIdentifier("briefing.detail.terminal.unavailable")
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// Activates this detail's Terminal shortcut through the shared wiring,
    /// which opens only a verified route and calls nothing for a refusal.
    private func activate(_ terminal: BriefingDetailTerminal<Anchor>) {
        BriefingTerminalShortcut.run(BriefingTerminalShortcut.activation(for: terminal),
                                     open: openTerminal)
    }

    /// The Terminal this detail offers for `item`, from the outcome the caller
    /// asked for that same row in the same connection generation, or `nil` when
    /// that outcome verified another place.
    ///
    /// The gate compares the route's own key with the row's, so the drawn
    /// Terminal is always the row beside it. Generation, host, boot and pane are
    /// already decided by the visit the caller asked, which refuses a choice made
    /// one connection ago before this view sees it.
    static func terminal(_ outcome: BriefingRouteOutcome<Anchor>,
                         for item: BriefingRosterItem) -> BriefingDetailTerminal<Anchor>? {
        switch outcome {
        case let .ready(route):
            return route.selection.key == item.id ? .open(route) : nil
        case let .refused(reason):
            return .unavailable(reason)
        }
    }

    /// What a screen reader hears on this row's Terminal, naming the agent the
    /// route opens and, when the caller supplies one, the location that keeps
    /// duplicate names apart.
    static func terminalSpeech(_ item: BriefingRosterItem, location: String = "") -> String {
        BriefingTerminalShortcut.controlSpeech(item, location: location)
    }

    /// The action's word for marking this row reviewed.
    static var markReviewedText: String { "Mark reviewed" }

    /// The marker's word once this row is reviewed.
    static var reviewedText: String { BriefingRosterView.reviewedText }

    /// What a screen reader hears on this row's review action, naming the agent
    /// it marks rather than only the action.
    static func reviewSpeech(_ item: BriefingRosterItem) -> String {
        "\(markReviewedText), \(item.name)"
    }

    /// What a screen reader hears when this row already carries the marker.
    static func reviewedSpeech(_ item: BriefingRosterItem) -> String {
        "\(item.name), \(reviewedText)"
    }

    /// The sentences this detail states about the report it draws, in the order
    /// it states them.
    static func statements(_ status: BriefingRosterStatus) -> [String] {
        [readingText(status), noHistoryText]
    }

    /// What the detail states beside the status: whether the reading in hand is
    /// the daemon's current one or the last report a connection that ended kept.
    static func readingText(_ status: BriefingRosterStatus) -> String {
        status == .offline ? retainedReadingText : currentReadingText
    }

    /// A reading the projection in hand published. It claims the daemon said
    /// this, never that it still says it.
    static var currentReadingText: String { "Latest report for this session." }

    /// The last report retained after the connection ended: readable, and stated
    /// as not current rather than as the status it kept.
    static var retainedReadingText: String { "Offline. Showing the last report." }

    /// That this detail keeps no record of what changed, so a person reads one
    /// report rather than an absence they could mistake for a quiet interval.
    /// It names no connection, boot or pane, and asks for nothing.
    static var noHistoryText: String { "This session has no change history to show." }

    /// Why this row has no Terminal to offer, in this client's own words.
    static func unavailableText(_ reason: BriefingRouteRefusal) -> String {
        reason.statement
    }
}
