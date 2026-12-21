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
/// there are. It is offered only when ``BriefingRosterOffer`` verifies the
/// exact live pane, and the caller opens it with the navigation the rest of the
/// app already uses; this screen never opens a preview, a replacement session,
/// generated input or a replay. The selected row's detail is #759.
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

    /// The row the person chose and the place they were in the roster before it.
    @State private var visit = BriefingVisit<BriefingRosterKey?>()

    var body: some View {
        TimelineView(.periodic(from: .now, by: 30)) { _ in
            content
        }
        .onAppear { chooseSeed() }
        .onChange(of: view?.version) { _, _ in chooseSeed() }
        .onChange(of: generation) { _, _ in chooseSeed() }
        .background(Color(uiColor: .systemGroupedBackground))
        .accessibilityIdentifier("briefing.roster")
    }

    /// The reading and selection drawn together, so the rows, their ages and
    /// the Terminal offer are answered from one projection and one clock.
    private var content: some View {
        let nowMs = now()
        let rows = BriefingRosterRows(view, at: nowMs)
        let name: (BriefingRosterKey) -> String = { Self.name(for: $0, in: view) }
        let offer = Self.offer(for: visit, in: view, generation: generation, at: nowMs, name: name)
        return VStack(spacing: 0) {
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    Text(verbatim: location).font(.footnote).foregroundStyle(.secondary)
                    BriefingRosterView(rows: rows, name: name, select: choose,
                                       selected: visit.chosen?.selection.key)
                }
                .padding(.horizontal, 16).padding(.vertical, 12)
            }
            action(offer)
        }
    }

    @ViewBuilder private func action(_ offer: BriefingRosterOffer) -> some View {
        switch offer {
        case .none:
            EmptyView()
        case let .terminal(route, item):
            VStack(spacing: 0) {
                Divider()
                Button { openTerminal(route) } label: {
                    Label("Terminal", systemImage: "terminal").frame(maxWidth: .infinity, minHeight: 44)
                }
                .buttonStyle(.borderedProminent)
                .accessibilityLabel(Text(verbatim: Self.terminalSpeech(item, location: location)))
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

    private func choose(_ key: BriefingRosterKey) {
        guard let view else { return }
        visit.choose(key, in: view, generation: generation, drawnIn: generation,
                     from: visit.chosen?.selection.key)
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
        let place = location.trimmingCharacters(in: .whitespacesAndNewlines)
        return place.isEmpty ? "Terminal, \(item.name)" : "Terminal, \(item.name), \(place)"
    }
}
