// ABOUTME: Presents Home's removal, eviction, disconnect and notice alerts.
// ABOUTME: Keeps each alert's copy and buttons in one modifier Home and its capture share.
import SwiftUI

/// One explicit Disconnect waiting for its answer, and the screen work that follows a real end.
struct LeavingRequest {
    let question: DraftLossQuestion
    let finish: () -> Void
}

/// Home's question before any ending that discards an unsent draft: a saved-session removal, an
/// explicit open or a saved-session edit. Cancelling closes the question without acting; its
/// owner refuses a stale answer and opens the fresh question once this alert has closed.
struct DraftLossQuestionAlert: ViewModifier {
    @Binding var question: DraftLossQuestion?
    let confirm: (DraftLossQuestion) -> Void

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

/// Home's question before an explicit Disconnect discards a session's draft. Cancelling ends
/// nothing and leaves the draft where it is.
struct DisconnectQuestionAlert: ViewModifier {
    @Binding var request: LeavingRequest?
    let answer: (LeavingRequest) -> Void

    func body(content: Content) -> some View {
        content.alert(request?.question.title ?? "",
                      isPresented: Binding(get: { request != nil }, set: { if !$0 { request = nil } }),
                      presenting: request) { asked in
            Button("Cancel", role: .cancel) { request = nil }
            Button(asked.question.confirmLabel, role: .destructive) { answer(asked) }
        } message: { asked in
            Text(asked.question.message)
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
