// ABOUTME: Presents Home's removal, eviction, disconnect and notice alerts.
// ABOUTME: Keeps each alert's copy and buttons in one modifier Home and its capture share.
import SwiftUI

/// One explicit Disconnect waiting for its answer, and the screen work that follows a real end.
struct LeavingRequest {
    let confirmation: DisconnectConfirmation
    let finish: () -> Void
}

/// Home's question before a saved-session removal writes its catalog change. A cancelled question
/// writes nothing; the confirm closure owns the answer and its stale check.
struct RemovalQuestionAlert: ViewModifier {
    @Binding var question: RemovalQuestion?
    let confirm: (RemovalQuestion) -> Void

    func body(content: Content) -> some View {
        content.alert(question?.title ?? "",
                      isPresented: Binding(get: { question != nil }, set: { if !$0 { question = nil } }),
                      presenting: question) { asked in
            Button(asked.confirmLabel, role: .destructive) { confirm(asked) }
            Button("Cancel", role: .cancel) { question = nil }
        } message: { asked in
            Text(asked.message)
        }
    }
}

/// Home's question before an explicit open ends another session's draft. Cancelling closes the
/// question without opening anything, whether the open freed capacity or replaced an edited
/// session.
struct EvictionQuestionAlert: ViewModifier {
    @Binding var question: EvictionQuestion?
    /// The answer: `true` confirms the open, `false` cancels it.
    let answer: (EvictionQuestion, Bool) -> Void

    func body(content: Content) -> some View {
        content.alert(question?.title ?? "",
                      isPresented: Binding(get: { question != nil }, set: { if !$0 { question = nil } }),
                      presenting: question) { asked in
            Button(asked.confirmLabel, role: .destructive) { answer(asked, true) }
            Button("Cancel", role: .cancel) {
                question = nil
                answer(asked, false)
            }
        } message: { asked in
            Text(asked.message)
        }
    }
}

/// Home's question before an explicit Disconnect discards a session's draft. Cancelling ends
/// nothing and leaves the draft where it is.
struct DisconnectQuestionAlert: ViewModifier {
    @Binding var request: LeavingRequest?
    let answer: (LeavingRequest) -> Void

    func body(content: Content) -> some View {
        content.alert(DisconnectConfirmation.title,
                      isPresented: Binding(get: { request != nil }, set: { if !$0 { request = nil } }),
                      presenting: request) { asked in
            Button("Cancel", role: .cancel) { request = nil }
            Button(DisconnectConfirmation.confirmTitle, role: .destructive) { answer(asked) }
        } message: { asked in
            Text(asked.confirmation.message)
        }
    }
}

/// Home's one-button notice for a refusal or a read that could not be answered.
struct SessionNoticeAlert: ViewModifier {
    @Binding var notice: String?

    func body(content: Content) -> some View {
        content.alert("Sessions", isPresented: $notice.presented) {
            Button("OK") { notice = nil }
        } message: {
            Text(notice ?? "")
        }
    }
}
