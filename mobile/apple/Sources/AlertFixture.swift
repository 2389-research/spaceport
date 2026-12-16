// ABOUTME: Draws Home's five alerts over a synthetic Home row for simulator capture.
// ABOUTME: Runs only in the fixture build configuration, on a simulator, with its environment flag.
#if SPACEPORT_ALERT_FIXTURE
import SwiftUI

#if !DEBUG || !targetEnvironment(simulator)
#error("Alert capture requires a Debug simulator build")
#endif

/// The real Home row and the four draft questions Home asks, staged without the saved catalog or
/// any connection that could reach a host. Every name ends in `.invalid`, and the questions are
/// built from `DraftLoss` values the fixture freezes itself, so the alerts Home presents and the
/// alerts captured here come from one implementation of each question.
struct AlertFixtureData {
    static let draftText = "review the alert before it is captured"

    /// The saved session `HomeSessionRow` draws.
    let session: SavedSession
    let removal: RemovalQuestion
    let eviction: EvictionQuestion
    let replacement: EvictionQuestion
    /// The edit sheet's question when it saves the same rename over the same draft.
    let sessionEdit: SavedSessionEditQuestion
    let leaving: DisconnectConfirmation

    init() {
        let host = SavedHost(id: UUID(),
                             address: SSHAddress(hostname: "alert-fixture.invalid", port: 22, username: "test"),
                             login: .password, name: "Alert fixture")
        let observed = Date(timeIntervalSince1970: 700)
        let saved = SavedSession(id: UUID(), hostID: host.id, name: "api", lastOpened: observed,
                                 lastStatus: SessionStatusSnapshot(seenAt: observed, blocked: 1, working: 1,
                                                                   hasIdle: true, location: []))
        let opening = SavedSession(id: UUID(), hostID: host.id, name: "docs")
        let victim = host.profile(session: saved)
        let openingProfile = host.profile(session: opening)
        let removalLoss = DraftLoss(session: victim.id, owner: DraftOwner(), ending: .removal, pane: nil,
                                    attachment: nil, text: AlertFixtureData.draftText)
        let leaveLoss = DraftLoss(session: victim.id, owner: DraftOwner(), ending: .leave, pane: nil,
                                  attachment: nil, text: AlertFixtureData.draftText)
        let evictionLoss = DraftLoss(session: victim.id, owner: DraftOwner(), ending: .eviction, pane: nil,
                                     attachment: nil, text: AlertFixtureData.draftText)
        let removal = RemovalQuestion(profile: victim, loss: removalLoss, destination: nil,
                                      attachment: nil, askedAgain: false)
        let leaving = DisconnectConfirmation(profile: victim, loss: leaveLoss, destination: nil,
                                             attachment: nil, askedAgain: false)
        let eviction = EvictionQuestion(approval: DraftLossOnOpen(opening: openingProfile, loss: evictionLoss),
                                        destination: nil,
                                        request: SessionOpenRequest(agent: nil, browseSession: true),
                                        victim: victim)

        self.session = saved
        self.removal = removal
        self.leaving = leaving
        self.eviction = eviction
        var edited = victim
        edited.session = "renamed"
        let loss = DraftLoss(session: victim.id, owner: DraftOwner(), ending: .replacement,
                             pane: nil, attachment: nil, text: Self.draftText)
        let approval = DraftLossOnOpen(opening: edited, loss: loss)
        self.replacement = EvictionQuestion(approval: approval, destination: nil,
                                            request: eviction.request, victim: victim)
        self.sessionEdit = SavedSessionEditQuestion(saved: victim, approval: approval,
                                                    destination: nil, attachment: nil, askedAgain: false)
    }
}

/// Home's row for the staged session, with one button per alert the capture drives. The alert
/// modifiers are the ones `HostList` and `HostEditor` use, so a captured alert has the same title,
/// message and buttons the app shows. The fixture holds no connection or catalog, so confirming an
/// alert only closes it; the answers themselves are covered by the question unit tests.
struct AlertFixtureScene: View {
    private let data = AlertFixtureData()
    @State private var removal: RemovalQuestion?
    @State private var eviction: EvictionQuestion?
    @State private var sessionEdit: SavedSessionEditQuestion?
    @State private var leaving: LeavingRequest?

    var body: some View {
        List {
            Section {
                HomeSessionRow(session: data.session, live: true)
            }
            Section("Fixture alerts") {
                Button("Removal question") { removal = data.removal }
                    .accessibilityIdentifier("alertFixture.removal")
                Button("Eviction question") { eviction = data.eviction }
                    .accessibilityIdentifier("alertFixture.eviction")
                Button("Disconnect question") {
                    leaving = LeavingRequest(confirmation: data.leaving, finish: {})
                }
                .accessibilityIdentifier("alertFixture.disconnect")
                Button("Replacement question") { eviction = data.replacement }
                    .accessibilityIdentifier("alertFixture.replacement")
                Button("Session edit question") { sessionEdit = data.sessionEdit }
                    .accessibilityIdentifier("alertFixture.rename")
            }
        }
        .listStyle(.insetGrouped)
        .background(Color(uiColor: .systemGroupedBackground))
        .modifier(RemovalQuestionAlert(question: $removal, confirm: { _ in }))
        .modifier(EvictionQuestionAlert(question: $eviction, answer: { _, _ in }))
        .modifier(DisconnectQuestionAlert(request: $leaving, answer: { _ in }))
        .modifier(SavedSessionEditQuestionAlert(question: $sessionEdit, confirm: { _ in }))
    }
}
#endif
