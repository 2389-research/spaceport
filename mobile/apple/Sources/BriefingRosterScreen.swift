// ABOUTME: Draws the session's Briefing roster from the projection in hand and selects by stable key.
// ABOUTME: Ages rows against the client clock and offers the selected row's exact terminal on request.
import SwiftUI

/// What the Briefing roster offers for the row a person chose in the projection
/// in hand.
///
/// The three answers keep different facts apart: no row chosen yet, the chosen
/// row's exact live pane that Terminal opens, and the reason that row has no
/// Terminal now. The roster asks the same ``BriefingVisit/route(in:generation:)``
/// the detail does, so a replaced, ended, duplicated or unplaced pane stays in
/// Briefing with the reason instead of opening a substitute.
enum BriefingRosterOffer {
    /// No row is chosen, so no Terminal is offered.
    case none
    /// The chosen row is current in this connection generation, and Terminal
    /// opens this exact live pane for the item the roster draws.
    case terminal(BriefingRoute<BriefingRosterKey?>, BriefingRosterItem)
    /// The chosen row has no verified Terminal now; the reason says what changed.
    case unavailable(BriefingRouteRefusal)
}

/// The Briefing roster screen: the session's agents prepared from the
/// projection in hand, with the row a person chose remembered by its stable key.
///
/// The screen draws the prepared rows (``BriefingRosterView``) and reads no
/// connection, terminal, store or clock of its own: the caller passes the
/// projection, its connection generation and the clock the ages are measured
/// against. Selecting a row records ``BriefingVisit`` by the row's
/// ``BriefingRosterKey`` and nothing more — no pane is focused, resized,
/// attached to or sent input. A tap the projection does not confirm keeps the
/// previous selection rather than sliding to a nearby row. A visit that began
/// at an agent row via `seed` selects that exact row once the projection names
/// it, and never a same-named or nearby row in its place.
///
/// Terminal is a separate accessible target for the selected row, pinned in a
/// footer below the scrolling list so it stays reachable however many rows
/// there are, and Command-Return triggers the same action. It is offered only
/// when ``BriefingRosterOffer`` verifies the exact live pane, and the caller
/// opens it with the navigation the rest of the app already uses; this screen
/// never opens a preview, a replacement session, generated input or a replay.
/// Choosing a row opens that row's ``BriefingDetailView`` with the
/// projection's latest report and stated gap; the detail offers the caller's
/// local review marker path for one finished row, and returning to the roster
/// keeps the selection and every other row's marker as they were. Opening the
/// chosen row's Terminal leaves the visit through `leave`, and the screen
/// returning to Briefing takes it back once through `takeReturn`, choosing the
/// same row by its stable key and putting back its detail and reading position
/// while the projection still keeps it in this connection generation. This
/// screen never changes a marker itself.
struct BriefingRosterScreen: View {
    /// The projection of the session this roster shows, or `nil` before one is
    /// read.
    let view: MobileView?
    /// The connection generation the projection in hand was read in.
    let generation: UUID
    /// The caller's own label for this session's location, for the Terminal
    /// shortcut.
    let location: String
    /// The agent row the visit began at, when the visit named one, which this
    /// screen selects once the projection names that place.
    var seed: BriefingRosterSeed? = nil
    /// The clock the rows are aged against, in milliseconds.
    var now: () -> UInt64 = { HomeAgent.milliseconds(Date()) }
    /// Receives the verified route when the person deliberately opens the
    /// selected row's Terminal.
    let openTerminal: (BriefingRoute<BriefingRosterKey?>) -> Void
    /// Receives the visit the person left when they deliberately open the chosen
    /// row's Terminal, so the connection can keep it for the return.
    var leave: (BriefingReturn) -> Void = { _ in }
    /// Takes the visit this connection left for a Terminal, once, when this
    /// screen returns to Briefing; `nil` when none is waiting.
    var takeReturn: () -> BriefingReturn? = { nil }
    /// Whether the row `key` already carries the caller's local review marker.
    var reviewed: (BriefingRosterKey) -> Bool = { _ in false }
    /// Receives the one row the person deliberately marks reviewed.
    var markReviewed: (BriefingRosterKey) -> Void = { _ in }

    /// The row the person chose and the place they were in the roster before it.
    @State private var visit = BriefingVisit<BriefingRosterKey?>()
    /// The row at the top of the roster, which is the reading position a return
    /// puts back.
    @State private var anchor: BriefingRosterKey?
    /// Whether the compact layout is showing the chosen row's detail.
    @State private var showsDetail = false
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass

    var body: some View {
        TimelineView(.periodic(from: .now, by: 30)) { _ in
            content
        }
        .onAppear {
            restoreReturn()
            chooseSeed()
        }
        .onChange(of: view?.version) { _, _ in
            restoreReturn()
            chooseSeed()
        }
        .onChange(of: generation) { _, _ in chooseSeed() }
        .background(Color(uiColor: .systemGroupedBackground))
        .accessibilityIdentifier("briefing.roster")
    }

    /// The reading and selection drawn together, so the roster, the chosen
    /// row's detail and the Terminal offer are answered from one projection and
    /// one clock.
    private var content: some View {
        let nowMs = now()
        let rows = BriefingRosterRows(view, at: nowMs)
        let name: (BriefingRosterKey) -> String = { Self.name(for: $0, in: view) }
        let offer = Self.offer(for: visit, in: view, generation: generation, at: nowMs, name: name)
        let review = Self.reviewOffer(for: visit, in: view, generation: generation, at: nowMs,
                                      reviewed: reviewed)
        return Group {
            if horizontalSizeClass == .regular {
                HStack(spacing: 0) {
                    roster(rows: rows, name: name, offer: offer)
                    Divider()
                    detail(offer: offer, review: review, at: nowMs, name: name)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                }
            } else if showsDetail {
                detail(offer: offer, review: review, at: nowMs, name: name)
            } else {
                roster(rows: rows, name: name, offer: offer)
            }
        }
    }

    /// The roster list with its pinned Terminal offer or refusal.
    private func roster(rows: BriefingRosterRows, name: @escaping (BriefingRosterKey) -> String,
                        offer: BriefingRosterOffer) -> some View {
        VStack(spacing: 0) {
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    Text(verbatim: location).font(.footnote).foregroundStyle(.secondary)
                    BriefingRosterView(rows: rows, name: name, select: choose,
                                       selected: visit.chosen?.selection.key,
                                       reviewed: reviewed)
                }
                .padding(.horizontal, 16).padding(.vertical, 12)
            }
            .scrollPosition(id: $anchor)
            action(offer)
        }
    }

    /// The chosen row's detail, with a visible way back on the compact layout
    /// where the roster is not beside it.
    private func detail(offer: BriefingRosterOffer, review: BriefingReviewOffer, at nowMs: UInt64,
                        name: @escaping (BriefingRosterKey) -> String) -> some View {
        VStack(spacing: 0) {
            if horizontalSizeClass != .regular {
                HStack {
                    Button { showsDetail = false } label: {
                        Label("Roster", systemImage: "chevron.backward").frame(minHeight: 44)
                    }
                    .accessibilityLabel(Text("Back to roster"))
                    .accessibilityIdentifier("briefing.detail.back")
                    Spacer()
                }
                .padding(.horizontal, 16).padding(.top, 6)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    Text(verbatim: location).font(.footnote).foregroundStyle(.secondary)
                    detailBody(offer: offer, review: review, at: nowMs, name: name)
                }
                .padding(.horizontal, 16).padding(.vertical, 12)
            }
        }
    }

    /// The chosen row's detail when the projection still names it, or the reason
    /// it cannot be read now.
    @ViewBuilder private func detailBody(offer: BriefingRosterOffer, review: BriefingReviewOffer,
                                         at nowMs: UInt64,
                                         name: @escaping (BriefingRosterKey) -> String) -> some View {
        if let view, let detail = visit.detail(in: view, generation: generation, at: nowMs) {
            let outcome = visit.route(in: view, generation: generation) ?? .refused(.noReading)
            BriefingDetailView(detail: detail, name: name, route: outcome,
                               openTerminal: { route in
                                   leaveForTerminal(route)
                                   openTerminal(route)
                               },
                               location: location, review: review,
                               markReviewed: { _ = Self.markReviewed(review, using: markReviewed) })
        } else if case let .unavailable(reason) = offer {
            Text(verbatim: reason.statement)
                .font(.subheadline).foregroundStyle(.secondary)
                .accessibilityIdentifier("briefing.detail.unavailable")
        } else {
            Text(verbatim: Self.chooseAgentText)
                .font(.subheadline).foregroundStyle(.secondary)
                .accessibilityIdentifier("briefing.detail.choose")
        }
    }

    @ViewBuilder private func action(_ offer: BriefingRosterOffer) -> some View {
        switch offer {
        case .none:
            EmptyView()
        case let .terminal(_, item):
            VStack(spacing: 0) {
                Divider()
                Button { activate(offer) } label: {
                    HStack(spacing: 8) {
                        Label("Terminal", systemImage: "terminal")
                        Spacer(minLength: 4)
                        BriefingTerminalKeyCap()
                    }
                    .frame(maxWidth: .infinity, minHeight: 44)
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(BriefingTerminalShortcut.key,
                                  modifiers: BriefingTerminalShortcut.modifiers)
                .accessibilityLabel(Text(verbatim: Self.terminalSpeech(item, location: location)))
                .accessibilityHint(Text(verbatim: BriefingTerminalShortcut.hint))
                .accessibilityIdentifier("briefing.roster.terminal")
                .padding(.horizontal, 16).padding(.vertical, 10)
            }
            .background(Color(uiColor: .secondarySystemGroupedBackground))
        case let .unavailable(reason):
            VStack(alignment: .leading, spacing: 0) {
                Divider()
                Text(verbatim: reason.statement)
                    .font(.subheadline).foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 16).padding(.vertical, 12)
                    .accessibilityIdentifier("briefing.roster.unavailable")
            }
            .background(Color(uiColor: .secondarySystemGroupedBackground))
        }
    }

    /// Activates the pinned Terminal shortcut through the shared wiring, which
    /// opens only a verified route and calls nothing for a refusal.
    private func activate(_ offer: BriefingRosterOffer) {
        let activation = BriefingTerminalShortcut.activation(for: offer)
        if case let .open(route) = activation { leaveForTerminal(route) }
        BriefingTerminalShortcut.run(activation, open: openTerminal)
    }

    private func choose(_ key: BriefingRosterKey) {
        guard let view else { return }
        guard visit.choose(key, in: view, generation: generation, drawnIn: generation,
                           from: anchor) != nil else { return }
        showsDetail = true
    }

    /// Keeps the visit the person is leaving when they open the chosen row's
    /// Terminal from `route`: its chosen row, the roster's reading position and
    /// whether the compact detail was showing.
    private func leaveForTerminal(_ route: BriefingRoute<BriefingRosterKey?>) {
        guard let chosen = visit.chosen?.selection.key, chosen == route.selection.key else { return }
        leave(BriefingReturn(generation: generation, selection: chosen,
                             anchor: anchor ?? visit.chosen?.anchor, detail: showsDetail))
    }

    /// Puts back the visit this connection left for a Terminal, once, when the
    /// projection in hand still keeps it in this connection generation.
    private func restoreReturn() {
        guard let view, let pending = takeReturn() else { return }
        let next = Self.returned(visit, to: pending.restore(in: view, generation: generation),
                                 in: view, generation: generation, anchor: anchor,
                                 detail: showsDetail)
        visit = next.visit
        anchor = next.anchor
        showsDetail = next.detail
    }

    /// The visit, reading position and compact detail state after a return to
    /// Briefing: the row `restored` keeps is chosen again by its stable key in
    /// `view` for `generation` with the reading position it came back to, and a
    /// stale generation or a replaced row leaves the visit and detail as they
    /// were.
    static func returned(_ visit: BriefingVisit<BriefingRosterKey?>,
                         to restored: BriefingReturn.Restored,
                         in view: MobileView?, generation: UUID,
                         anchor: BriefingRosterKey?, detail: Bool)
        -> (visit: BriefingVisit<BriefingRosterKey?>, anchor: BriefingRosterKey?, detail: Bool) {
        guard let view else { return (visit, anchor, detail) }
        var next = visit
        let position = restored.anchor ?? anchor
        guard let key = restored.selection,
              next.choose(key, in: view, generation: generation, drawnIn: generation,
                          from: restored.anchor) != nil else { return (next, position, detail) }
        return (next, position, restored.detail)
    }

    /// Selects the agent row this visit began at, once the reading in hand
    /// names that place.
    private func chooseSeed() {
        visit = Self.seeded(visit, seed: seed, in: view, generation: generation, at: now())
    }

    /// The visit after selecting the seeded row in `view`, or the visit
    /// unchanged.
    ///
    /// A visit with no seed, a reading that no longer lists that place, or a
    /// visit that already chose a row keeps what it has rather than selecting a
    /// same-named neighbour. The row is chosen by its stable key, so two
    /// sessions with one name select the one whose boot and pane the seed names.
    static func seeded(_ visit: BriefingVisit<BriefingRosterKey?>, seed: BriefingRosterSeed?,
                       in view: MobileView?, generation: UUID, at nowMs: UInt64)
        -> BriefingVisit<BriefingRosterKey?> {
        guard visit.chosen == nil, let seed, let view else { return visit }
        guard case let .prepared(rows, _, _) = BriefingRosterRows(view, at: nowMs),
              let row = rows.first(where: { seed.names($0.key) }) else { return visit }
        var next = visit
        next.choose(row.key, in: view, generation: generation, drawnIn: generation, from: nil)
        return next
    }

    /// The name this screen gives a row's session, from the projection's own
    /// pane labels: the agent's name, then its terminal title, then its pane
    /// title. A pane id is never shown; an empty answer lets the roster state an
    /// unnamed agent.
    static func name(for key: BriefingRosterKey, in view: MobileView?) -> String {
        guard let view, key.bootId == view.bootId,
              let pane = view.panes.first(where: { $0.id == key.paneId }) else { return "" }
        for candidate in [pane.agentName, pane.terminalTitle, pane.displayPaneTitle] {
            guard let candidate, !candidate.isEmpty, candidate != pane.id else { continue }
            return candidate
        }
        return ""
    }

    /// The Terminal offer for the visit's chosen row in `view` for `generation`,
    /// aged at `nowMs` and named by `name`.
    static func offer(for visit: BriefingVisit<BriefingRosterKey?>, in view: MobileView?,
                      generation: UUID, at nowMs: UInt64,
                      name: (BriefingRosterKey) -> String) -> BriefingRosterOffer {
        guard visit.chosen != nil else { return .none }
        guard let view else { return .unavailable(.offline) }
        guard let outcome = visit.route(in: view, generation: generation) else { return .none }
        switch outcome {
        case let .ready(route):
            guard case let .prepared(rows, _, _) = BriefingRosterRows(view, at: nowMs),
                  let row = rows.first(where: { $0.key == route.selection.key }) else {
                return .unavailable(.noReading)
            }
            return .terminal(route, BriefingRosterView.item(for: row, name: name))
        case let .refused(reason):
            return .unavailable(reason)
        }
    }

    /// What a screen reader hears on the selected row's Terminal, naming the
    /// agent the route opens and the location it belongs to.
    static func terminalSpeech(_ item: BriefingRosterItem, location: String) -> String {
        BriefingTerminalShortcut.controlSpeech(item, location: location)
    }

    /// What the detail says when the split layout has no row chosen yet.
    static let chooseAgentText = "Choose an agent to read its detail."

    /// What the chosen row's detail may do about its local review marker in
    /// `view` for `generation`, aged at `nowMs`, from the caller's own marker
    /// path.
    ///
    /// Only current finished work is marked reviewed with the local marker, and
    /// only while the projection in hand still verifies that exact row. Another
    /// generation, another boot or host, a retained report, a missing or
    /// duplicated row offers no action and moves no marker; a marker already on
    /// the row is still stated as `.marked`. A row already carrying the marker
    /// reports `.marked` rather than offering the action again.
    static func reviewOffer(for visit: BriefingVisit<BriefingRosterKey?>, in view: MobileView?,
                            generation: UUID, at nowMs: UInt64,
                            reviewed: (BriefingRosterKey) -> Bool) -> BriefingReviewOffer {
        guard let choice = visit.chosen, choice.selection.isIn(generation: generation),
              let view, view.bootId == choice.selection.key.bootId,
              view.observations.allSatisfy({ $0.host == choice.selection.key.host }),
              let row = visit.detail(in: view, generation: generation, at: nowMs) else {
            return .none
        }
        let marked = reviewed(row.key)
        guard !view.disconnected, view.hostChallenge == nil,
              BriefingRosterStatus(row.observation) == .finished else {
            return marked ? .marked(row.key) : .none
        }
        return marked ? .marked(row.key) : .mark(row.key)
    }

    /// Runs `mark` for the exact row `offer` says is ready, and answers the key
    /// it marked; every other offer marks nothing.
    @discardableResult
    static func markReviewed(_ offer: BriefingReviewOffer,
                             using mark: (BriefingRosterKey) -> Void) -> BriefingRosterKey? {
        guard case let .mark(key) = offer else { return nil }
        mark(key)
        return key
    }
}
