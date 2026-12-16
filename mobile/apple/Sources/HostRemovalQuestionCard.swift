// ABOUTME: Draws Home's question before a saved-host removal discards the drafts it ends.
// ABOUTME: Lists every draft in one named group, and closes only on Cancel or the destructive answer.
import SwiftUI

/// The card Home shows before a saved-host removal writes its catalog change. A removal ends every
/// session the host groups, so several drafts can go at once and a system alert's single message
/// cannot list them: the app draws the question instead and owns the dimming, the focus and the
/// cancel role an alert would give for free.
///
/// A tap outside answers nothing, matching a system alert, and Cancel takes the screen reader's and
/// the keyboard's first stop, so neither Escape nor Return nor a resting finger removes a host.
struct HostRemovalQuestionCard: View {
    let question: HostRemovalQuestion
    /// The answer: `true` confirms the removal, `false` cancels it.
    let answer: (Bool) -> Void
    @AccessibilityFocusState private var cancelFocused: Bool

    var body: some View {
        ZStack {
            // Dims the screen behind and swallows taps: a question closes on its buttons only.
            Color.black.opacity(0.4).ignoresSafeArea().accessibilityHidden(true)
            VStack(spacing: 0) {
                ScrollView {
                    VStack(alignment: .leading, spacing: 12) {
                        Text(question.title)
                            .font(.headline).multilineTextAlignment(.center)
                            .frame(maxWidth: .infinity).accessibilityAddTraits(.isHeader)
                        Text(question.message).font(.subheadline).foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                        draftList
                    }.padding(20)
                }
                .frame(maxHeight: 320)
                Divider()
                HStack(spacing: 12) {
                    Button("Cancel") { answer(false) }
                        .keyboardShortcut(.cancelAction)
                        .accessibilityIdentifier("home.hostRemoval.cancel")
                        .accessibilityFocused($cancelFocused)
                    Spacer(minLength: 0)
                    Button(question.confirmLabel, role: .destructive) { answer(true) }
                        .accessibilityIdentifier("home.hostRemoval.confirm")
                }
                .padding(16)
            }
            .frame(maxWidth: 380)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 20))
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
            .accessibilityIdentifier("home.hostRemoval")
        }
        .onAppear { cancelFocused = true }
    }

    /// The drafts as one named group, so a screen reader reads the list before its lines and can
    /// walk them one at a time however large the text is.
    private var draftList: some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(question.drafts) { draft in
                HostRemovalDraftLine(draft: draft)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text(verbatim: question.draftsLabel))
        .accessibilityIdentifier("home.hostRemoval.drafts")
    }
}

/// One draft of the card's list: the session it belongs to, the text as the question quoted it and
/// whatever goes with it. The bytes stay in the draft.
private struct HostRemovalDraftLine: View {
    let draft: HostRemovalDraft

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(verbatim: draft.heading).font(.subheadline.weight(.medium))
            if !draft.preview.isEmpty {
                Text(verbatim: "“\(draft.preview)”").font(.footnote)
            }
            if let attachment = draft.attachment {
                Text(verbatim: attachment).font(.footnote).foregroundStyle(.secondary)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: draft.accessibilityLabel))
    }
}
