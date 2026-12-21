// ABOUTME: Draws Home's five alerts and its saved-host removal card over a synthetic screen.
// ABOUTME: Runs only in the fixture build configuration, on a simulator, with its environment flag.
#if SPACEPORT_ALERT_FIXTURE
import SwiftUI

#if !DEBUG || !targetEnvironment(simulator)
#error("Alert capture requires a Debug simulator build")
#endif

/// The real Home row and the five draft questions Home asks, staged without the saved catalog or
/// any connection that could reach a host. Every name ends in `.invalid`, and the questions are
/// built from `DraftLoss` values the fixture freezes itself, so the alerts Home presents and the
/// alerts captured here come from one implementation of each question.
struct AlertFixtureData {
    static let draftText = "review the alert before it is captured"

    /// The saved session `HomeSessionRow` draws.
    let session: SavedSession
    let removal: DraftLossQuestion
    let eviction: DraftLossQuestion
    let replacement: DraftLossQuestion
    /// The edit sheet's question when it saves the same rename over the same draft.
    let sessionEdit: DraftLossQuestion
    let leaving: DraftLossQuestion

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
        let removal = DraftLossQuestion(subject: .remove(victim), losses: [removalLoss], destination: nil,
                                        attachment: nil, askedAgain: false)
        let leaving = DraftLossQuestion(subject: .disconnect(victim), losses: [leaveLoss], destination: nil,
                                        attachment: nil, askedAgain: false)
        let request = SessionOpenRequest(agent: nil, browseSession: true)
        let eviction = DraftLossQuestion(subject: .open(opening: openingProfile, victim: victim,
                                                        request: request),
                                         losses: [evictionLoss], destination: nil, attachment: nil,
                                         askedAgain: false)

        self.session = saved
        self.removal = removal
        self.leaving = leaving
        self.eviction = eviction
        var edited = victim
        edited.session = "renamed"
        let loss = DraftLoss(session: victim.id, owner: DraftOwner(), ending: .replacement,
                             pane: nil, attachment: nil, text: Self.draftText)
        self.replacement = DraftLossQuestion(subject: .open(opening: edited, victim: victim, request: request),
                                             losses: [loss], destination: nil, attachment: nil,
                                             askedAgain: false)
        self.sessionEdit = DraftLossQuestion(subject: .edit(saved: victim, renamed: edited), losses: [loss],
                                             destination: nil, attachment: nil, askedAgain: false)
    }
}

/// The question Home's saved-host removal card draws, staged over frozen saved data: one saved host,
/// three saved sessions and the two unsent drafts one window retains of them. The saved catalog is a
/// value this fixture builds, and the drafts are staged in a scene that reaches no host: every name
/// ends in `.invalid`, `connection(for:)` opens no connection, Keychain item, saved default, roster
/// observer or socket, and `open(_:)` is never called.
@MainActor
struct HostRemovalCardFixture {
    static let draftText = "review the removal card before it is captured"
    static let companionDraftText = "send the release notes with it"

    /// The card's question, or `nil` when the staging named no draft: the write would then discard
    /// nothing and Home would leave its plain dialog to go ahead.
    let question: DraftLossQuestion?
    /// The scene holding the drafts the question quotes, kept for the fixture screen's lifetime so
    /// its connections retire only when the run ends.
    private let sessions: SceneSessions

    init(name: String = "Draft fixture", hostname: String = "draft-fixture.invalid") {
        let host = SavedHost(id: Self.fixedUUID(9),
                             address: SSHAddress(hostname: hostname, port: 22, username: "test"),
                             login: .password, name: name)
        let api = SavedSession(id: Self.fixedUUID(3), hostID: host.id, name: "api")
        let web = SavedSession(id: Self.fixedUUID(2), hostID: host.id, name: "web")
        // The third saved session stays unretained, so the card names a session it does not list.
        let docs = SavedSession(id: Self.fixedUUID(1), hostID: host.id, name: "docs")
        let catalog = HostCatalog(hosts: [host], sessions: [api, web, docs])
        let sessions = SceneSessions()
        sessions.connection(for: host.profile(session: api)).draft.text = Self.draftText
        sessions.connection(for: host.profile(session: web)).draft.text = Self.companionDraftText
        self.sessions = sessions
        question = sessions.removalQuestion(removing: host, from: catalog)
    }

    /// A saved session's ID that sorts the same way every launch, so the card lists its drafts in
    /// one order and its message names the sessions in one order too.
    private static func fixedUUID(_ last: UInt8) -> UUID {
        UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, last))
    }
}

/// Home's row for the staged session, with one button per alert the capture drives and one that
/// opens the saved-host removal card. The alert modifiers and the card are the ones `HostList`
/// uses, so a captured alert or card has the same title, message and buttons the app shows. The
/// fixture holds no store, so answering closes the alert or card and writes nothing; the answers
/// themselves are covered by the question unit tests.
@MainActor
struct AlertFixtureScene: View {
    private let data = AlertFixtureData()
    /// Held as state so one staging of the drafts outlives every render of the card.
    @State private var hostCard = HostRemovalCardFixture()
    @State private var removal: DraftLossQuestion?
    @State private var eviction: DraftLossQuestion?
    @State private var sessionEdit: DraftLossQuestion?
    @State private var leaving: LeavingRequest?
    @State private var hostCardShown = false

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
                    leaving = LeavingRequest(question: data.leaving, finish: {})
                }
                .accessibilityIdentifier("alertFixture.disconnect")
                Button("Replacement question") { eviction = data.replacement }
                    .accessibilityIdentifier("alertFixture.replacement")
                Button("Session edit question") { sessionEdit = data.sessionEdit }
                    .accessibilityIdentifier("alertFixture.rename")
            }
            Section("Fixture host removal") {
                Button("Host removal card") { hostCardShown = true }
                    .accessibilityIdentifier("hostCardFixture.show")
            }
        }
        .listStyle(.insetGrouped)
        .background(Color(uiColor: .systemGroupedBackground))
        .modifier(DraftLossQuestionAlert(question: $removal, confirm: { _ in }))
        .modifier(DraftLossQuestionAlert(question: $eviction, confirm: { _ in }))
        .modifier(DisconnectQuestionAlert(request: $leaving, answer: { _ in }))
        .modifier(DraftLossQuestionAlert(question: $sessionEdit, confirm: { _ in }))
        .overlay {
            if hostCardShown, let question = hostCard.question {
                HostRemovalQuestionCard(question: question) { _ in hostCardShown = false }
            }
        }
    }
}
#endif
